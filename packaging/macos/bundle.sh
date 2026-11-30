#!/usr/bin/env bash
# Builds Enquadre.app and enquadre-<version>-macos-<arch>.dmg for one architecture, signing and
# notarizing when credentials are present. Used by the release workflow; runs on any Mac with
# Xcode, after `cargo build --profile dist --target <aarch64|x86_64>-apple-darwin`.
#
#   packaging/macos/bundle.sh <version> <arm64|x64>
#
# Signing uses the environment the workflow sets: MACOS_CERTIFICATE (base64 .p12),
# MACOS_CERTIFICATE_PASSWORD, APPLE_API_KEY (.p8 contents), APPLE_API_KEY_ID, APPLE_API_ISSUER.
# Without them the app is ad-hoc signed, which runs after a right-click > Open.
set -euo pipefail
version=$1 arch=$2
case "$arch" in
  arm64) target=aarch64-apple-darwin ;;
  x64) target=x86_64-apple-darwin ;;
  *) echo "Unsupported macOS architecture: $arch" >&2; exit 1 ;;
esac
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$root/dist/macos
app=$out/Enquadre.app
rm -rf "$out" && mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

cp "$root/target/$target/dist/Enquadre" "$app/Contents/MacOS/Enquadre"
cp "$root/LICENSE" "$app/Contents/Resources/LICENSE"
sed "s/VERSION/$version/g" "$root/packaging/macos/Info.plist" > "$app/Contents/Info.plist"

# App icon from the 1024 px tile.
iconset=$out/Enquadre.iconset && mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z $size $size "$root/assets/logo/enquadre-1024.png" --out "$iconset/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) "$root/assets/logo/enquadre-1024.png" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Enquadre.icns"
rm -rf "$iconset"

if [[ -n "${MACOS_CERTIFICATE:-}" ]]; then
  keychain=$RUNNER_TEMP/signing.keychain-db
  password=$(openssl rand -hex 16)
  security create-keychain -p "$password" "$keychain"
  security set-keychain-settings -lut 3600 "$keychain"
  security unlock-keychain -p "$password" "$keychain"
  echo "$MACOS_CERTIFICATE" | base64 --decode > "$RUNNER_TEMP/certificate.p12"
  security import "$RUNNER_TEMP/certificate.p12" -k "$keychain" -P "$MACOS_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
  security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
  security list-keychains -d user -s "$keychain" $(security list-keychains -d user | tr -d '"')
  identity=$(security find-identity -v -p codesigning "$keychain" | awk -F'"' '/Developer ID Application/ {print $2; exit}')
  codesign --force --options runtime --timestamp --entitlements "$root/packaging/macos/entitlements.plist" --sign "$identity" "$app"
else
  codesign --force --sign - "$app"
fi
codesign --verify --deep --strict "$app"

# The disk image opens as a 640 x 400 window: the background (assets/dmg, drawn by
# dmg-background.html; 1x and 2x in one TIFF), the app at (160, 190) and the Applications link
# at (480, 190), where the background expects them. Finder stores that layout in the volume's
# .DS_Store, so the image is first made writable, laid out through Finder, then compressed.
dmg=$out/enquadre-$version-macos-$arch.dmg
staging=$out/dmg && mkdir -p "$staging/.background"
cp -R "$app" "$staging/" && ln -s /Applications "$staging/Applications"
tiffutil -cathidpicheck "$root/assets/dmg/background.png" "$root/assets/dmg/background@2x.png" \
  -out "$staging/.background/background.tiff" >/dev/null
writable=$out/writable.dmg
hdiutil create -volname Enquadre -srcfolder "$staging" -fs HFS+ -format UDRW -ov "$writable" >/dev/null
volume=$(hdiutil attach -readwrite -noverify -noautoopen "$writable" | awk -F'\t' '/\/Volumes\// {print $NF; exit}')
osascript <<APPLESCRIPT
tell application "Finder"
  tell disk "$(basename "$volume")"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    -- Bounds include the 28-point title bar above the 640 x 400 content.
    set bounds of container window to {200, 120, 840, 548}
    set options to icon view options of container window
    set arrangement of options to not arranged
    set icon size of options to 128
    set text size of options to 13
    set background picture of options to file ".background:background.tiff"
    set position of item "Enquadre.app" of container window to {160, 190}
    set position of item "Applications" of container window to {480, 190}
    update without registering applications
    delay 1
    close
  end tell
end tell
APPLESCRIPT
sync
hdiutil detach "$volume" >/dev/null
hdiutil convert "$writable" -format UDZO -o "$dmg" -ov >/dev/null
rm -rf "$staging" "$writable"

if [[ -n "${MACOS_CERTIFICATE:-}" && -n "${APPLE_API_KEY:-}" ]]; then
  codesign --force --timestamp --sign "$identity" "$dmg"
  key=$RUNNER_TEMP/notary.p8 && (umask 077 && printf '%s' "$APPLE_API_KEY" > "$key")
  xcrun notarytool submit "$dmg" --key "$key" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER" --wait --timeout 30m
  xcrun stapler staple "$dmg"
  xcrun stapler validate "$dmg"
  rm -f "$key"
fi
echo "$dmg"
