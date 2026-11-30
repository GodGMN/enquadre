# Approved copy bank

Canonical public copy for enquadre, written to [TONE.md](TONE.md). Use this file when reworking the landing page, updating package manifests, or publishing release and launch blurbs. When new benchmark runs are published to `https://enquadre.micr.dev/benchmarks/`, update the numbers here first and sync downstream surfaces.

## Verified numbers (published on `/benchmarks/`)

Each platform is measured on one machine with every tool at default settings. Rank counts the tools in that platform's table.

**Windows** (Windows 10 Pro PC, Ryzen 5 5600X, enquadre 0.1.5 against 12 other tools; Windows 0.1.8 runs pending):

| Metric | enquadre | Rank | Other tools |
| --- | --- | --- | --- |
| Shortcut to capture screen (median) | 94 ms | #1 of 13 | 121 ms (ksnip) to 842 ms (PicPick) |
| First press | 144 ms | #1 of 13 | |
| Memory at idle | 1.2 MB | #1 of 13 | 5.4 MB to 162 MB |
| Memory after closing editor | 3.8 MB | #1 | |
| Installer download (0.1.8) | 2.2 MB | #1 | 2.8 MB (Lightshot) to 168 MB (ShareX 22.5) |

**macOS** (MacBook Pro M5, macOS 26.3, enquadre 0.1.8):

| Metric | enquadre | Rank | Other tools |
| --- | --- | --- | --- |
| Shortcut to capture screen (median) | 43 ms | #1 of 3 | 53 ms (Shottr), 58 ms (CleanShot X) |
| First press | 41 ms | #1 of 3 | 113 ms (Shottr), 129 ms (CleanShot X) |
| Memory at idle | 13.5 MB | #1 of 3 | 54.0 MB (CleanShot X), 60.4 MB (Shottr) |
| Download | 2.4 MB | #1 of 3 | 2.6 MB (Shottr), 48.8 MB (CleanShot X) |
| Disk | 6.0 MB | #1 of 3 | 7.3 MB (Shottr), 69.6 MB (CleanShot X) |
| Price | Free | | $12 (Shottr), $35 (CleanShot X) |

**Linux** (Ubuntu 24.04 VM, Cinnamon on X11, enquadre 0.1.8; sizes include dependencies on a stock Ubuntu 24.04 desktop):

| Metric | enquadre | Rank | Other tools |
| --- | --- | --- | --- |
| Shortcut to capture screen (median) | 68 ms | #1 of 5 | 137 ms (ksnip) to 745 ms (Shutter) |
| First press | 79 ms | #1 of 5 | 168 ms (ksnip) to 795 ms (Shutter) |
| Memory at idle | 7.7 MB | #1 of 4 | 25.9 MB (Flameshot) to 91.4 MB (Shutter) |
| Download | 4.4 MB | #1 of 5 | 15.1 MB (Shutter) to 124 MB (Spectacle) |
| Disk | 15.1 MB | #1 of 5 | 64.9 MB (Flameshot) to 435 MB (Spectacle) |

**Not #1, do not claim:** on Windows, disk size (enquadre 0.1.8 installs at 6.5 MB, Lightshot 4.1 MB), editor open time (116 ms, behind ksnip 81 ms and PicPick 104 ms) and memory while editing (38 MB, behind Lightshot 31.5 MB and Flameshot 35 MB). Work on these is in progress.

## One-liners and metadata

### GitHub repository description

> Fast, offline screenshot tool for Windows, macOS, and Linux. Opens in 94 ms and idles at 1.2 MB on Windows, with zero bloat.

### HTML metadata

- **Homepage `<title>`:** `enquadre: fast, bloat-free screenshot tool for Windows, macOS, and Linux`
- **Homepage `<meta name="description">`:** `Enquadre is a free, offline screenshot tool for Windows, macOS, and Linux. It opens in 94 ms, idles at 1.2 MB on Windows, and stays simple without cloud suites or bloat.`
- **Homepage `og:description`:** `Capture, annotate, and copy screenshots without a 500 MB suite. Enquadre opens in 94 ms, idles at 1.2 MB on Windows, and runs natively on macOS and Linux.`
- **Benchmarks `<title>`:** `Benchmarks: enquadre vs. 12 screenshot tools`
- **Benchmarks `<meta name="description">`:** `Shortcut-to-capture latency, idle memory, editor memory, and download size for enquadre and 12 other screenshot tools measured on the same machine.`

### Packaging descriptions

- **`Cargo.toml` `description`:** `Fast, offline screenshot tool for Windows, macOS, and Linux: capture, annotate, copy without bloat`
- **Homebrew cask `desc` / Scoop `description`:** `Fast, offline screenshot tool without bloat: capture, annotate, copy`
- **Linux `.desktop` `Comment` and `metainfo.xml` `<summary>`:** `Capture, annotate, and copy screenshots without bloat`
- **Linux `metainfo.xml` `<description>`:**
  > Enquadre is a fast, offline screenshot tool that lives in your tray without turning into a bloated desktop suite. Press a shortcut, drag a region or click a window, then copy it, save it, or open a separate editor window for arrows, text, redaction, numbered steps, OCR, and background frames. Updates stay focused on bug fixes and small quality-of-life improvements.

## Landing page copy kit

Prose and subheadlines below use natural, complete sentences and avoid staccato fragments so they drop cleanly into the reworked landing page.

### Hero

**Primary (recommended):**
- **H1:** The fastest screenshot tool, without the bloat
- **Subheadline:** Enquadre opens in 94 ms and idles at 1.2 MB on Windows, with native offline builds for macOS and Linux that stay focused on screenshots instead of turning into a 500 MB suite.
- **Primary CTA:** Download enquadre
- **Secondary CTA:** See the benchmarks

**Alternate A (shorter display headline):**
- **H1:** A screenshot tool that refuses to bloat
- **Subheadline:** Enquadre ranked #1 on capture latency (94 ms), idle memory (1.2 MB), and installer size (2.2 MB) across 13 Windows tools, and ships native builds for macOS and Linux.

**Alternate B (number-first headline):**
- **H1:** 94 ms to capture, 1.2 MB in your tray
- **Subheadline:** Enquadre measured 94 ms to capture and 1.2 MB at idle on Windows, and ships native offline builds for macOS and Linux that stay fast and simple instead of growing into a desktop suite.

### Benchmarks section

- **Heading:** Fastest to the capture screen, lightest in the tray
- **Lead:** Enquadre and 12 other Windows screenshot tools each ran alone on the same PC with default settings, measuring frame-accurate capture latency, idle RAM, and install footprint.
- **Race button:** Race them
- **Footer link:** Read the full benchmark table and methodology

*Template to swap in once macOS and Linux tables are live on `/benchmarks/`:*
> Measured across Windows, macOS, and Linux on default settings, enquadre beats the tools you already know on capture latency and idle memory without pulling a heavy runtime into RAM.

### Anti-bloat and architecture section

- **Heading:** Why it idles at 1.2 MB
- **Body:** Most screenshot tools start simple and slowly absorb screen recorders, cloud drives, accounts, and background services that sit in RAM all day. Enquadre keeps the tray in plain native code with no UI framework loaded, which is how it idles at 1.2 MB on Windows. The editor runs in a separate process and exits the moment you close it, leaving nothing behind in memory.
- **Offline note:** Everything stays on your machine with no account and no telemetry. Direct installs check GitHub Releases once a day and only tell you when a new version is out, while package-manager installs skip update checks completely. If you want uploads, plug in your own after-capture command.

### Scope and updates promise section

- **Heading:** A screenshot tool should stay simple
- **Body:** Enquadre is not chasing a bloated feature roadmap. Updates exist to fix bugs, shave milliseconds or megabytes, and smooth out small quality-of-life details that make daily captures better. You should understand the whole app in thirty seconds and trust that the next release will not bury it under gimmicks.

### Core workflow blocks

- **Capture:** Press your shortcut to drag a region or click a window, with automatic snapping to windows and panes, a pixel magnifier, and arrow-key nudging. Use quick copy or quick save to skip the action bar completely, or set a short delay to capture open menus.
- **Annotate:** Open captures in a fast editor window for arrows, text, rectangles, highlights, redaction, crop, numbered steps, spotlight, image layers, and background frames. Every drawing stays editable until you copy or save.
- **Copy text (OCR):** Press Ctrl+Shift+C to pull text straight out of a capture using system OCR (built-in Windows OCR or macOS Vision, or Tesseract on Linux when installed), or download offline PaddleOCR on demand if you want stronger multi-language recognition.
- **After capture:** Point enquadre at any shell command with `{file}` as the image path to upload captures or run a local workflow. If the command prints a URL, enquadre puts that link on your clipboard automatically.

### Closing download section and footer

- **Closing H2:** Download enquadre
- **Closing lead:** Enquadre is free, offline, and open source under the MIT license, with native builds for Windows, macOS, and Linux.
- **Primary CTA:** Download latest release
- **Footer tagline:** Enquadre captures screenshots offline on Windows, macOS, and Linux without the bloat.

## Short launch and directory blurbs

### Directory blurb (AlternativeTo, Awesome lists, package indices)

> Enquadre is a free, open-source screenshot tool for Windows, macOS, and Linux built in Rust. In side-by-side Windows benchmarks across 13 tools, it is the fastest to open its capture screen (94 ms), the lightest at idle (1.2 MB RAM), and the smallest installer (2.2 MB). It runs offline with region and window capture, annotations, system or offline PaddleOCR text copy, and an optional after-capture shell hook, with updates focused strictly on bug fixes and small quality-of-life refinements.

### Launch thread opener (Show HN / Reddit)

- **Title:** Show HN: Enquadre, an offline screenshot tool (94 ms capture, 1.2 MB idle on Windows)
- **Opener:** I built enquadre because screenshot tools keep growing into 500 MB suites with accounts, cloud storage, and background processes eating memory all day. The tray stays in plain native code with no UI framework loaded, and the GPUI editor spawns in a separate process that exits when you close it. On a Windows benchmark against 12 other tools (methodology and raw runs at enquadre.micr.dev/benchmarks/), it opens in 94 ms and idles at 1.2 MB, and native builds run on macOS and Linux too. Updates stay limited to bug fixes, performance work, and small quality-of-life polish so it stays a simple screenshot tool.

## Release note voice examples

Match the crisp, concrete style in [CHANGELOG.md](../CHANGELOG.md):

- **Latency / performance:** `On macOS, the tray now prepares the capture screen at launch, cutting first-press capture time from about 103 ms to 65-75 ms on an M5 Mac.`
- **Small QoL:** `Press Ctrl+C (or Cmd+C on macOS) directly on the capture screen to copy the selection even when Save or Edit has focus.`
- **Bug fix:** `Fixed a crash in the settings window when toggling switches rapidly on debug builds.`
