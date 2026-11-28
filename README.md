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

enquadre is an unbloated screenshot tool for windows, macos and linux that is ready before you are. press a shortcut to drag a region or click a window, then copy, save or open the editor. it runs offline with no account and makes network calls only when you set up your own command to run after a capture.

[documentation](https://enquadre.micr.dev/docs) | [releases](https://github.com/Microck/enquadre/releases) | [changelog](CHANGELOG.md)

## why

on the same pc, enquadre opened its capture screen in a 59 ms median, the fastest of the five tools measured. in the same test, flameshot took 105 ms, sharex took 112 ms, lightshot took 140 ms and greenshot took 250 ms. at idle, enquadre used 1.2 mb of memory compared with 6.1 to 23.4 mb for the others. the windows installer is 2.5 mb compared with 168 mb for sharex, and builds for windows, macos and linux are free under the mit license.

- press a shortcut to drag a region or click a window, with snapping to windows and panes and a magnifier for pixel-exact edges
- pick copy, save or edit from a small bar under the selection, or skip the bar with quick copy and quick save
- mark up captures in the editor with arrows, text, rectangles, highlights, redaction, crop, numbered steps and a background frame
- copy the text in a capture with the system's own ocr
- run your own command after every capture, for example an upload that copies the link

## install

download the build for windows, macos or linux from [releases](https://github.com/Microck/enquadre/releases/latest).

| platform | package | default shortcut |
| --- | --- | --- |
| windows 10 and 11, x64 and arm64 | installer (`-Setup.exe`) or portable zip | **Ctrl+PrtSc** |
| macos 12+, apple silicon | `.dmg` (arm64) | **Cmd+Shift+1** |
| macos 12+, intel | `.dmg` (x64) | **Cmd+Shift+1** |
| linux, amd64 and arm64 | AppImage, Flatpak or `.tar.gz` | **Super+Shift+S** |

release files follow `enquadre-<version>-<platform>-<arch>`, and each release includes `SHA256SUMS.txt`. the windows installer is 2.5 mb and needs no admin rights. the portable zip holds the same executable, and both read settings from the same folder. macos builds are signed and notarized.

the first launch opens a welcome window where you can set the shortcut and turn on start at login. on macos, that window also requests screen recording permission.

on linux, the tray requires a statusnotifieritem host such as kde, xfce, cinnamon or gnome with the appindicator extension. wayland does not provide global shortcuts to apps, so bind a key to `Enquadre --capture` in your desktop keyboard settings. the welcome window displays the exact command for your install.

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

**quick copy** and **quick save** skip the bar under the selection and run as soon as you release the mouse button, on either the main shortcut or their own. **delay before capture** counts down 1 to 10 seconds first so you can open a menu or hover over a button. click the "saved" notification or pick **show last saved file** from the tray menu to find a saved file.

## edit

the editor runs in its own process so the tray stays small while idle. every drawing stays editable until you copy or save, so you can select it to move, resize, restyle, reorder, duplicate or delete it. press **ctrl+shift+c** to copy text from the capture using windows.media.ocr on windows, vision on macos or `tesseract` on linux. see the [docs](https://enquadre.micr.dev/docs/editor) for the full shortcut list.

## after capture

enquadre makes no network calls on its own, and can run your command after every copy or save. set the command in **settings...** or `settings.txt`:

```text
after curl -s -F file=@{file} https://example.com/upload
```

enquadre replaces `{file}` with the quoted path to the image. when the command prints a link, enquadre puts that link on the clipboard in place of the image.

## settings

open **settings...** in the tray menu to change any option. enquadre stores settings as plain text in `settings.txt` inside `%LOCALAPPDATA%\Enquadre` on windows, `~/Library/Application Support/Enquadre` on macos or `~/.config/Enquadre` on linux.

## building from source

```bash
git clone https://github.com/Microck/enquadre.git
cd enquadre
cargo build --release --locked
```

building on windows requires the msvc toolchain and the windows sdk. building on linux requires the gpui system libraries and a one-line `xattr` patch. read the [build guide](https://enquadre.micr.dev/docs/building) for setup steps.

## credits

the editor layout follows [edit.here](https://github.com/opencoredev/edit.here), licensed under mit. icons come from [hugeicons](https://hugeicons.com) free icons under mit, and the inter and jetbrains mono fonts use the sil open font license.

## license

[mit](LICENSE)
