#!/usr/bin/env bash
# Run on the Mint X11 laptop from the benchmark user's graphical session.
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
out="$base/results"
if [[ ${1:-} != --session ]]; then
    export ENQUADRE_BENCH_BINARY=${ENQUADRE_BENCH_BINARY:-"$HOME/bench-linux/native-x11/native-bin/Enquadre"}
    # Keep tool settings and any captures inside this run. DBus-activated helpers inherit these paths.
    export XAUTHORITY=${XAUTHORITY:-"$HOME/.Xauthority"}
    export HOME="$out/home" XDG_CONFIG_HOME="$out/home/config" XDG_DATA_HOME="$out/home/data" XDG_CACHE_HOME="$out/home/cache"
    export ENQUADRE_SETTINGS_DIR="$out/home/enquadre" GSETTINGS_BACKEND=memory
    export XDG_RUNTIME_DIR="$out/runtime"
    mkdir -p "$HOME/Pictures" "$ENQUADRE_SETTINGS_DIR"
    mkdir -m 700 -p "$XDG_RUNTIME_DIR"
    exec dbus-run-session -- "$0" --session
fi
mkdir -p "$out"
if [[ -e "$out/progress.log" ]]; then echo "result directory already used" >&2; exit 1; fi
exec >>"$out/progress.log" 2>&1
log() { printf '%s %s\n' "$(date -Is)" "$*"; }
ok=0
resident=
cleanup() {
    if [[ -n "$resident" ]]; then kill "$resident" 2>/dev/null || :; wait "$resident" || :; resident=; fi
}
finish() {
    cleanup
    if [[ -n ${previous_focus:-} ]]; then xdotool windowactivate "$previous_focus" || ok=0; fi
    if [[ -n ${pointer_x:-} ]]; then xdotool mousemove "$pointer_x" "$pointer_y" || ok=0; fi
    if ((ok)); then date -Is >"$out/DONE"; else date -Is >"$out/FAILED"; fi
}
trap finish EXIT
trap 'exit 1' INT TERM
[[ ${XDG_SESSION_TYPE:-} == x11 && -n ${DISPLAY:-} ]] || { log "no native X11 session"; exit 1; }
tray=$ENQUADRE_BENCH_BINARY
[[ -x "$tray" ]] || { log "benchmark binary missing: $tray"; exit 1; }
for app in Enquadre ksnip flameshot shutter gnome-screenshot spectacle; do
    if pgrep -u "$(id -u)" -x "${app:0:15}" >/dev/null; then log "$app already running; preserving it"; exit 1; fi
done
previous_focus=$(xdotool getactivewindow 2>/dev/null || :)
read -r pointer_x pointer_y < <(xdotool getmouselocation --shell | awk -F= '/^X=/{x=$2}/^Y=/{print x,$2}')
dpkg-query -W -f='${Package}\t${Version}\n' flameshot ksnip gnome-screenshot shutter kde-spectacle >"$out/packages.tsv"
printf 'onboarded on\nfolder %s\n' "$HOME/Pictures" >"$ENQUADRE_SETTINGS_DIR/settings.txt"
timer="$base/linux-latency"
failed=0
one() {
    local name=$1 procs=$2 action=$3 command=$4
    shift 4
    log "$name starting"
    if (($#)); then "$@" >"$out/$name.log" 2>&1 & resident=$!; sleep 2; fi
    if [[ "$name" == enquadre ]]; then
        sleep 180
        "$timer" mem --procs "$procs" --out "$out/$name-mem.jsonl"
        jq -es 'length == 12 and all(.processes > 0)' "$out/$name-mem.jsonl" >/dev/null || failed=1
    fi
    local -a trigger=(--keys ctrl+shift+F9)
    if [[ -n "$command" ]]; then trigger=(--run "$command"); fi
    if [[ "$name" == shutter ]]; then trigger+=(--confirm return --preview-title-suffix " - Shutter" --editor-title-suffix " - Shutter DrawingTool"); fi
    if ! "$timer" editor --procs "$procs" "${trigger[@]}" --action "$action" --runs 11 --out "$out/$name-editor.jsonl"; then
        log "$name incomplete"; failed=1
    fi
    cleanup
}
one enquadre Enquadre shift+Tab,return '' "$tray"
one ksnip ksnip release 'ksnip -r' ksnip
one flameshot flameshot overlay 'flameshot gui' flameshot
one shutter shutter preview:ctrl+e 'shutter -s' shutter --min_at_startup
one spectacle spectacle overlay 'spectacle -r'
log 'GNOME Screenshot has no annotation editor. Editor timing and edit-state memory are not applicable.'
((failed == 0)) || exit 1
ok=1
