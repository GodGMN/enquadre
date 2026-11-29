#!/bin/sh
# Builds MacBench.app (the macOS latency harness) next to this script.
# SIGN_ID names a codesigning identity; a real one keeps the Screen Recording and Accessibility
# grants across rebuilds, while ad-hoc signing ("-", the default) loses them on every build.
set -e
cd "$(dirname "$0")"
app=MacBench.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cat > "$app/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>dev.micr.enquadre.macbench</string>
  <key>CFBundleName</key><string>MacBench</string>
  <key>CFBundleExecutable</key><string>mac-latency</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>1.0</string>
  <key>LSUIElement</key><true/>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
</dict></plist>
EOF
swiftc -O -target arm64-apple-macos14 -o "$app/Contents/MacOS/mac-latency" main.swift
codesign --force --sign "${SIGN_ID:--}" "$app"
echo "built $(pwd)/$app"
