#!/usr/bin/env bash
# Renders the GPUI editor on Linux without a display and saves a screenshot.
#
#   scripts/linux-preview.sh <input.png> <screenshot.png> [steps...]
#
# Starts Xvfb, runs the editor's Linux preview (`Enquadre <input.png> <output.png>`), runs each
# step, then captures the window to <screenshot.png>. A step is an xdotool command line with
# coordinates relative to the window (for example "key 3" or "mousemove 400 400 mousedown 1
# mousemove 600 500 mouseup 1"), or "shot <file.png>" to capture an intermediate state. Vulkan
# renders through Mesa's lavapipe, so no GPU is needed. Needs: Xvfb, xdotool, ImageMagick
# `import`, mesa-vulkan-drivers and GPUI's X11 build dependencies.
set -euo pipefail
cd "$(dirname "$0")/.."
input=$1 shot=$2
shift 2

# GPUI 0.2.2 pulls xattr 0.2.3 (through gpui_http_client), which reads `libc::ENOATTR`; current
# libc releases no longer define it for Linux, where it always equaled ENODATA. Build against a
# patched copy outside the repository instead of vendoring it. Windows builds never compile xattr.
patched=${XDG_CACHE_HOME:-$HOME/.cache}/enquadre/xattr-0.2.3
if [ ! -d "$patched" ]; then
  cargo fetch -q
  source=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/xattr-0.2.3 | head -1)
  mkdir -p "$(dirname "$patched")"
  cp -r "$source" "$patched"
  sed -i 's/::libc::ENOATTR;/::libc::ENODATA;/' "$patched/src/sys/mod.rs"
fi
cargo build --config "patch.crates-io.xattr.path=\"$patched\""

display=:${PREVIEW_DISPLAY:-77}
Xvfb "$display" -screen 0 1600x1000x24 >/dev/null 2>&1 &
xvfb=$!
trap 'kill $app $xvfb 2>/dev/null || true' EXIT
export DISPLAY=$display XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/tmp}
sleep 1
target/debug/Enquadre --preview "$input" "${PREVIEW_OUTPUT:-/tmp/enquadre-out.png}" &
app=$!
window=$(xdotool search --sync --onlyvisible --name Enquadre | head -1)
sleep "${PREVIEW_SETTLE:-3}"
# Under Xvfb the first presented frame never reaches the window; any input forces a redraw.
# The parking spot is empty stage in the window's bottom-left corner.
eval "$(xdotool getwindowgeometry --shell "$window")"
xdotool mousemove --window "$window" 8 $((HEIGHT - 8))
sleep 0.6
for step in "$@"; do
  if [[ $step == shot\ * ]]; then
    import -window "$window" "${step#shot }"
    continue
  fi
  # Coordinates in mousemove steps are relative to the window.
  # shellcheck disable=SC2086 # each step is an xdotool command line
  xdotool ${step//mousemove /mousemove --window $window }
  sleep 0.5
done
import -window "$window" "$shot"
