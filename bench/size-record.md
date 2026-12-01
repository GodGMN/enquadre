# Release size on macOS and Linux

Unpublished candidate based on 0.1.7 (`18b1dbe8`). All sizes are bytes.
The published baseline files matched the SHA-256 manifest for
[release v0.1.7](https://github.com/Microck/enquadre/releases/tag/v0.1.7).

## macOS arm64

| Tool | Download | Installed app |
| --- | ---: | ---: |
| Enquadre 0.1.7, published | 4,406,769 | 8,273,067 |
| Enquadre 0.1.7, candidate | **2,358,119** | **5,998,923** |
| Shottr 1.10.0 | 2,587,276 | 7,266,713 |
| CleanShot X 5.0.4 | 48,830,731 | 69,649,929 |
| Flameshot 15.0.0 | 38,997,972 | 92,224,726 |
| ksnip 1.10.1 | 14,585,428 | 30,828,607 |
| Skitch 2.9 | 30,439,603 | 55,484,434 |

The candidate ranks first on both measures among the six tools with measured archives
and app bundles. The prior competitor measurements and hashes are in
[mac-sizes.json](mac-sizes.json). Lightshot (723,808 bytes) and Monosnap (20,595,328)
have App Store catalog values only. Neither has a measured download or installed bundle
in this comparison.

The download is the DMG or zip length. Disk is the sum of regular-file lengths inside
the mounted app, excluding symlinks. The candidate app and DMG have timestamped Developer
ID signatures. Both passed strict signature verification, the DMG passed `hdiutil verify`,
and the mounted executable returned `Enquadre 0.1.7` for `--version`. The app and
Applications link had the expected Finder icon positions and HiDPI background.
The user keychain search list matched byte for byte before and after signing.
This local candidate has no notarization ticket.

## Linux amd64

Each column counts the bytes a user must download or add to the installed system.
The Ubuntu baseline answers the base-GNOME question. Its default desktop contains
no Qt packages. Mint Cinnamon already includes Qt, so its users get a different result.
Each row starts from a fresh copy of the same baseline. The portable tarball ranks first
on both Ubuntu metrics and third on both Mint metrics. The published 0.1.7 tarball
already ranks first on Ubuntu under this rule.

| Tool | Ubuntu download | Ubuntu disk | Ubuntu packages | Mint download | Mint disk | Mint packages |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Enquadre candidate | **4,365,108** | **15,146,930** | 1 | 4,365,108 | 15,146,930 | 1 |
| Flameshot 12.1.0 | 16,918,708 | 64,901,727 | 21 | **648,490** | **3,017,766** | 2 |
| ksnip 1.10.1 | 17,597,496 | 67,690,954 | 26 | 1,327,278 | 5,806,993 | 7 |
| Shutter 0.99.2 | 15,074,568 | 70,853,539 | 71 | 12,118,746 | 59,606,895 | 56 |
| Spectacle 23.08.5 | 124,169,860 | 434,809,954 | 229 | 80,573,584 | 286,712,820 | 163 |

Ubuntu Desktop 24.04.4 amd64 (20260210) defaults to `minimal.squashfs`. I used its
English locale layer. All 1,448 installed Debian package names and versions match the
two image manifests. Mint 22.3 Cinnamon uses its ISO's dpkg database minus the packages
in `filesystem.manifest-remove`. APT ran inside a disposable Ubuntu container with
each image's sources, preferences, indexes and package state, including recommended
packages. The Ubuntu ISO includes signed release metadata but omits some package lists.
I fetched the missing lists by their signed hashes and the configured backports suite
from Ubuntu's 20260210 snapshot. Mint used its embedded lists and the 20260109 snapshot.

All eight APT plans add packages without upgrades or removals. Each .deb matched its
index's length and SHA-256. Disk sums its logical installed regular-file lengths.
Enquadre adds one portable archive and zero system packages on both desktops. The amd64
CI executable resolved its ELF dependencies and exported a pixel-exact screenshot
fixture inside the mounted Ubuntu image. Caches, filesystem block rounding and optional
OCR downloads are excluded. [Every Ubuntu package, byte count and hash](linux-sizes.json)

The old main-package-only figures (download / disk) were 632,476 / 2,975,018 for
Flameshot, 578,158 / 2,938,204 for ksnip, 1,182,006 / 10,782,127 for Shutter and
1,490,770 / 3,465,197 for Spectacle.

## Release artifacts

| Platform and package | Published download | Candidate download | Published disk | Candidate disk |
| --- | ---: | ---: | ---: | ---: |
| macOS arm64 DMG | 4,406,769 | 2,358,119 | 8,273,067 | 5,998,923 |
| Linux arm64 tar | 8,091,578 | 4,046,228 | 16,407,386 | 12,802,906 |
| Linux arm64 AppImage | 8,378,888 | 6,461,960 | 8,378,888 | 6,461,960 |
| Linux arm64 Flatpak | 5,614,232 | 4,430,112 | 16,416,390 | 12,811,910 |
| Linux amd64 tar | 8,259,898 | 4,365,108 | 19,028,554 | 15,146,930 |
| Linux amd64 AppImage | 8,522,232 | 6,416,888 | 8,522,232 | 6,416,888 |
| Linux amd64 Flatpak | 5,799,208 | 4,602,568 | 19,037,556 | 15,155,932 |

AppImage disk usage is the length of the runnable compressed file. Tar disk usage is the
extracted binary, license, icon and desktop metadata. The Flatpak disk column counts regular files in the exported application commit,
including metadata and desktop exports. It excludes the shared runtime. Both the
AppImage and tarball contain the same executable as the Flatpak on each architecture.

## Where the savings came from

The published Mac executable contained 4,191,076 bytes of instructions, 254,388 bytes
of exception tables and 283,632 bytes of exception frames. Release builds already used
fat LTO, one codegen unit, size optimization and symbol stripping. The first candidate
added panic abort, borrowed the overlay's font bytes and painted the editor's decoded
frame directly. The resulting executable was 7,168,528 bytes and its ULMO DMG took 2,784,537 bytes. Its link map
contained the rav1e AV1 encoder and its 60,800-byte rate table. PNG-only operations
had retained the image crate's generic export path. Calling the PNG and lossless WebP
encoders directly removed unused export code and avoided cloning a screenshot for OCR.
Image import and all four bundled fonts retain their original formats and coverage.

The DMG uses Apple's ULMO compression (macOS 10.15+, within the app's macOS 12 minimum).
The Linux tarball uses xz with the architecture's instruction filter. AppImage uses
Zstandard level 19 with 1 MiB blocks. The pinned appimagetool rejected xz because its
SquashFS writer supports only Zstandard. The larger blocks saved another 299,008 bytes
on the arm64 AppImage compared with level 19 at the tool's default block size.
[Rust release profiles](https://doc.rust-lang.org/cargo/reference/profiles.html),
[AppImage packaging tool](https://github.com/AppImage/appimagetool),
[XZ instruction filters](https://tukaani.org/xz/man/xz.1.html).

The amd64 ELF contains 9,496,713 bytes of instructions (3,126,656 with the tarball's
xz settings), 2,807,883 bytes of read-only data, and no debug or symbol table. Its GPUI
editor includes both desktop backends. Vulkan, fonts and X11 already use system
libraries where applicable. Flameshot shares Qt on Mint, where its complete incremental
install is smaller than Enquadre's instructions alone. A .deb could express those same
library dependencies but would still have to ship the editor. [GPUI dependencies](https://docs.rs/crate/gpui/0.2.2/source/Cargo.toml),
[Flameshot build](https://github.com/flameshot-org/flameshot/blob/v12.1.0/src/CMakeLists.txt).

## Reproduction and verification

The six Linux artifacts came from native amd64 and arm64 GitHub runners at commit
`e23519c2e16b`, using rustc 1.100.1 and the release workflow's xattr patch.
The signed Mac artifact used Rust 1.97.1 and the same Rust sources on an M5.
[Linux build and artifact downloads](https://github.com/Microck/enquadre/actions/runs/46542878211)

```sh
gh run download 46542878211 --repo Microck/enquadre
cargo build --profile dist --locked --target aarch64-apple-darwin
packaging/macos/bundle.sh 0.1.7 arm64  # pinned dmgbuild and release signing environment
```

The GNOME ISO SHA-256 is `3a4c9877b483ab46d7c3fbe165a0db275e1ae3cfe56a5657e5a47c2f99a99d1e`.
The Ubuntu CD Image key signed its checksum file. The Mint ISO SHA-256 is
`a081ab202cfda17f6924128dbd2de8b63518ac0531bcfe3f1a1b88097c459bd4`.
To reproduce Ubuntu, start in a fresh directory inside a disposable Ubuntu 24.04
container with python3, apt, gpgv, 7z and unsquashfs. Set `repo`, `iso`, `published` and
`candidate` to the checkout, ISO, amd64 0.1.7 tar.gz and candidate tar.xz respectively.

```sh
7z x "$iso" 'casper/minimal.squashfs' 'casper/minimal.en.squashfs' 'casper/minimal*.manifest'
for layer in minimal minimal.en; do
  unsquashfs -f -d image "casper/$layer.squashfs" var/lib/dpkg/status var/lib/apt/lists etc/apt
done
python3 "$repo/bench/run-linux-2/complete-ubuntu-indexes.py" image
python3 "$repo/bench/run-linux-2/measure-sizes.py" --desktop ubuntu "$PWD" "$published" "$candidate"
```

For Mint, extract `casper/filesystem.manifest-remove` and the same paths from
`casper/filesystem.squashfs`, then run the measurement with `--desktop mint`.

On macOS, 62 tests passed. On each Linux CI runner, 70 passed and one X-server-only
test was ignored. Clippy completed with warnings. Both CI binaries opened the editor
in a private X server and copied all 28,800 source pixels exactly. Native Linux WebP
Save was also pixel-exact and JPEG Save averaged less than one level of error per RGB
channel. The Mac app and DMG passed signature verification and the DMG checksum passed.

The 36 ms Mac and approximately 64 ms Linux capture baselines still need a native
latency run. Panic code generation, font loading, editor painting and AppImage demand
decompression can affect timing.
