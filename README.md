<div align="center">
  <img src=".github/assets/enquadre-logo.png" width="128" height="128" alt="enquadre logo">
  <h1>enquadre</h1>
  <p>lightweight screenshot tool for windows, macos and linux: select, annotate, copy.</p>
  <p>
    <a href="https://github.com/Microck/enquadre/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/release/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=dark"><img src="https://shieldcn.dev/github/release/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=light" alt="release"></picture></a>
    <a href="https://github.com/Microck/enquadre/actions/workflows/release.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/ci/Microck/enquadre.svg?workflow=release.yml&amp;branch=main&amp;variant=secondary&amp;size=xs&amp;logo=false&amp;mode=dark"><img src="https://shieldcn.dev/github/ci/Microck/enquadre.svg?workflow=release.yml&amp;branch=main&amp;variant=secondary&amp;size=xs&amp;logo=false&amp;mode=light" alt="ci status"></picture></a>
    <a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/github/license/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=dark"><img src="https://shieldcn.dev/github/license/Microck/enquadre.svg?variant=secondary&amp;size=xs&amp;logo=false&amp;mode=light" alt="license"></picture></a>
  </p>
</div>

---

enquadre lives in your tray. press a key, drag across a region or click a window, then copy it, save it, or open it in the editor to mark it up. it runs offline, idles at about 9 mb on windows, and opens the capture screen in well under 100 ms on real hardware.

[documentation](https://enquadre.micr.dev/docs) | [releases](https://github.com/Microck/enquadre/releases) | [changelog](CHANGELOG.md)

## why

most screenshot tools are either a bare snipping overlay or a heavy app with an account and an upload button. enquadre sits in between: the capture screen is plain native code, and the editor only starts when you ask for it.

- snap to the window or pane under the pointer, or drag any region, with a magnifier for pixel-exact edges
- copy, save or edit from a small bar under the selection, or skip the bar entirely with quick copy and quick save
- an editor with arrows, text, rectangles, highlights, redaction, crop, numbered steps and a background frame
- copy the text in a capture with the system's own ocr
- run your own command after every capture, for example to upload to your server and copy the link

## install

download the build for your system from [releases](https://github.com/Microck/enquadre/releases/latest).

| platform | package | default shortcut |
| --- | --- | --- |
| windows 10 and 11, x64 | installer (`-Setup.exe`) or portable zip | **Ctrl+PrtSc** |
| macos 12+, apple silicon | `.dmg` (arm64) | **Cmd+Shift+1** |
| macos 12+, intel | `.dmg` (x64) | **Cmd+Shift+1** |
| linux, amd64 and arm64 | AppImage, Flatpak or `.tar.gz` | **Super+Shift+S** |

every file is named `enquadre-<version>-<platform>-<arch>`, and each release has a `SHA256SUMS.txt`. the installer needs no admin rights; the portable zip is the same exe, and both keep settings in the same place.

the first launch opens a small welcome window where you can change the shortcut and turn on start at login. on macos the first capture asks for screen recording permission.

on linux the tray needs a statusnotifieritem host (kde, xfce, cinnamon, or gnome with the appindicator extension). wayland gives apps no global shortcuts, so bind a key to `Enquadre --capture` in your desktop's keyboard settings; the welcome window shows the exact command for your install.

## capture

| key | action |
| --- | --- |
| drag / click | select a region, or the window under the pointer |
| enter | copy the selection |
| tab, space | move between copy, save and edit, and press the focused one |
| arrows / shift+arrows | move / resize the selection by a pixel (ctrl: 10 px) |
| space while dragging | move the selection instead of resizing it |
| r | bring back the last region |
| w / m | toggle window snapping / the magnifier |
| esc | cancel and return to the previous window |

**quick copy** and **quick save** act as soon as you let go of the mouse, either on the main shortcut or on a shortcut of their own. **delay before capture** counts down 1 to 10 seconds first, for open menus and hover states. clicking a "saved" notification, or **show last saved file** in the tray menu, opens the file in explorer, finder or your file manager.

## edit

the editor opens in its own process, so the tray stays small. drawings stay editable until you copy or save: select one to move, resize, restyle, reorder, duplicate or delete it. **ctrl+shift+c** copies the text in the image with windows.media.ocr, macos vision, or `tesseract` on linux. the full shortcut list is in the [docs](https://enquadre.micr.dev/docs/editor).

## after capture

enquadre can run a command after every copy or save. set it in **settings...** or in `settings.txt`:

```text
after curl -s -F file=@{file} https://example.com/upload
```

`{file}` becomes the quoted path of the image. if the command prints a link, enquadre copies the link instead of the image.

## settings

everything is in **settings...** in the tray menu, stored as plain text in `%LOCALAPPDATA%\Enquadre\settings.txt`, `~/Library/Application Support/Enquadre` or `~/.config/Enquadre`.

## building from source

```bash
git clone https://github.com/Microck/enquadre.git
cd enquadre
cargo build --release --locked
```

windows needs the msvc toolchain and the windows sdk. linux needs the gpui system libraries and a one-line `xattr` patch; both are in the [build guide](https://enquadre.micr.dev/docs/building).

## credits

the editor's layout is modeled on [edit.here](https://github.com/opencoredev/edit.here) (mit). icons come from [hugeicons](https://hugeicons.com) free icons (mit). inter and jetbrains mono are under the sil open font license.

## license

[mit](LICENSE)
