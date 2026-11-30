#!/bin/bash
# Usage: run-tool.sh <name> <keys> <procs> <resident command or -> <capture command or ->
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
if [[ ${1:-} != --session ]]; then
    # Cinnamon imports the current login's DISPLAY, XAUTHORITY and ICE socket
    # into the user manager. A saved SESSION_MANAGER can cost Qt a second per launch.
    exec systemd-run --user --wait --pipe --quiet --collect -p TimeoutStopSec=3s \
        -- /bin/bash "$base/run-tool.sh" --session "$@"
fi
shift
name=$1 keys=$2 procs=$3 resident=$4 command=$5
out="$base/results"
mkdir -p "$out"
for tool in Enquadre flameshot ksnip shutter spectacle; do
    if pgrep -u "$UID" -x "$tool" >/dev/null; then
        echo "$tool already running; close it before benchmarking" >&2
        exit 1
    fi
done

# The transient unit owns the resident and command processes, including Shutter's
# Perl interpreter. systemd cleans them up when this script exits.
if [[ $resident != - ]]; then
    bash -c "$resident" >"$out/$name-resident.log" 2>&1 &
fi
echo "$(date -Is) $name: idle 180 s"
sleep 180
"$base/linux-latency" mem --procs "$procs" --out "$out/$name-mem.jsonl"
jq -es --arg resident "$resident" \
    'length == 12 and all(if $resident == "-" then .processes == 0 else .processes > 0 end)' \
    "$out/$name-mem.jsonl" >/dev/null
echo "$(date -Is) $name: captures"
trigger=(--keys "$keys")
if [[ $command != - ]]; then trigger=(--keys run --run "$command"); fi
"$base/linux-latency" pattern "${trigger[@]}" --procs "$procs" --runs 21 --gap 2500 \
    --window 2500 --out "$out/$name-pattern.jsonl"
jq -es 'length == 21 and all(.frozen != null and .source_frame_ms != null and .closed == "escape")' \
    "$out/$name-pattern.jsonl" >/dev/null
