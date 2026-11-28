<div align="center">
  <img src=".github/assets/enquadre-logo.png" width="128" height="128" alt="enquadre logo">
  <h1>enquadre</h1>
  <p>lightweight screenshot tool for windows, macos and linux: select, annotate, copy.</p>
  <p>
    <a href="https://github.com/Microck/enquadre/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/release/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=dark"><img src="https://shieldcn.dev/github/release/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=light" alt="release"></picture></a>
    <a href="https://github.com/Microck/enquadre/releases"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/downloads/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=dark"><img src="https://shieldcn.dev/github/downloads/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=light" alt="total downloads"></picture></a>
    <a href="https://github.com/Microck/enquadre/actions/workflows/release.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/ci/Microck/enquadre.svg?workflow=release.yml&amp;branch=main&amp;variant=secondary&amp;size=xs&amp;logo=false&amp;mode=dark"><img src="https://shieldcn.dev/github/ci/Microck/enquadre.svg?workflow=release.yml&amp;branch=main&amp;variant=secondary&amp;size=xs&amp;logo=false&amp;mode=light" alt="ci status"></picture></a>
    <a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/license/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=dark"><img src="https://shieldcn.dev/github/license/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=light" alt="license"></picture></a>
  </p>
</div>

---

enquadre runs in your tray. press the shortcut, drag a region or click a window, then copy, save, or open the capture in the editor to annotate. it works offline, idles at about 9 mb on windows, and opens the capture screen in under 100 ms.

[documentation](https://enquadre.micr.dev/docs) | [releases](https://github.com/Microck/enquadre/releases) | [changelog](CHANGELOG.md)

## why

most screenshot tools are either a bare snipping overlay or a heavy app with an account and an upload button. enquadre sits between those two. its capture screen is native code, and the editor only starts when you open it.

- snap to the window or pane under the pointer, or drag any region, with a magnifier for pixel-exact edges
- copy, save, or edit from a small bar under the selection, or skip the bar with quick copy and quick save
- annotate in the editor with arrows, text, rectangles, highlights, redaction, crop, numbered steps, and a background frame
- copy text from a capture with the system's own ocr
- run your own command after every capture, like uploading to your server and copying the link

## install

download the build for your system from [releases](https://github.com/Microck/enquadre/releases/latest).

| platform | package | default shortcut |
| --- | --- | --- |
| windows 10 and 11, x64 | installer (`-Setup.exe`) or portable zip | **Ctrl+PrtSc** |
| macos 12+, apple silicon | `.dmg` (arm64) | **Cmd+Shift+1** |
| macos 12+, intel | `.dmg` (x64) | **Cmd+Shift+1** |
| linux, amd64 and arm64 | AppImage, Flatpak or `.tar.gz` | **Super+Shift+S** |

release files use `enquadre-<version>-<platform>-<arch>`, and each release includes `SHA256SUMS.txt`. the installer does not need admin rights. the portable zip contains the same exe, and both store settings in the same folder. the macos apps are signed and notarized.

on first launch, a small welcome window lets you change the shortcut and enable start at login. on macos, it also asks for screen recording permission.

on linux, the tray needs a statusnotifieritem host: kde, xfce, cinnamon, or gnome with the appindicator extension. wayland does not give apps global shortcuts, so bind a key to `Enquadre --capture` in your desktop keyboard settings. the welcome window shows the exact command for your install.

## capture

| key | action |
| --- | --- |
| drag | select a region |
| click | select the window under the pointer |
| enter | copy the selection |
| tab, space | move between copy, save and edit, and press the focused one |
| arrows | move the selection by a pixel (ctrl: 10 px) |
| shift+arrows | resize the selection by a pixel (ctrl: 10 px) |
| space while dragging | move the selection instead of resizing it |
| r | bring back the last region |
| w | turn window snapping on or off |
| m | turn the magnifier on or off |
| esc | cancel and return to the previous window |

**quick copy** and **quick save** trigger as soon as you release the mouse button, on either the main shortcut or their own. **delay before capture** counts down 1 to 10 seconds first so you can open a menu or hover over a button. to find a saved file, click the "saved" notification or choose **show last saved file** from the tray menu.

## edit

the editor runs in its own process to keep the tray small. drawings stay editable until you copy or save, and you can select one to move, resize, restyle, reorder, duplicate, or delete it. **ctrl+shift+c** copies image text with windows.media.ocr on windows, vision on macos, or `tesseract` on linux. the [docs](https://enquadre.micr.dev/docs/editor) have the full shortcut list.

## after capture

enquadre can run a command after every copy or save. set it in **settings...** or `settings.txt`:

```text
after curl -s -F file=@{file} https://example.com/upload
```

enquadre replaces `{file}` with the quoted image path. if the command prints a link, enquadre copies that instead of the image.

## settings

all settings are under **settings...** in the tray menu. enquadre saves them as plain text to `settings.txt` in `%LOCALAPPDATA%\Enquadre` on windows, `~/Library/Application Support/Enquadre` on macos, or `~/.config/Enquadre` on linux.

## building from source

```bash
git clone https://github.com/Microck/enquadre.git
cd enquadre
cargo build --release --locked
```

windows needs the msvc toolchain and the windows sdk, while linux needs the gpui system libraries and a one-line `xattr` patch. the [build guide](https://enquadre.micr.dev/docs/building) covers both.

## credits

the editor layout is modeled on [edit.here](https://github.com/opencoredev/edit.here) (mit). icons come from [hugeicons](https://hugeicons.com) free icons (mit), and inter and jetbrains mono use the sil open font license.

## license

[mit](LICENSE)
