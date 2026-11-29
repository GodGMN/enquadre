#!/bin/bash
# One tool, as bench/windows.ps1 does it: start it fresh with the other tools closed, idle 180 s,
# sample memory 12 x 5 s, then time 21 presses with the content-checked pattern timer.
# Usage: run-pattern-tool.sh <name> <app bundle> <keys> <out dir>
set -u
name=$1 app=$2 keys=$3 out=$4
B=~/bench-mac/mac-latency/MacBench.app
mkdir -p "$out"
for a in "CleanShot X" Shottr Enquadre; do osascript -e "quit app \"$a\"" >/dev/null 2>&1; done
sleep 3; pkill -f "/Applications/Enquadre.app/" 2>/dev/null
open -a "$app"
echo "$(date +%T) $name: idle 180 s"; sleep 180
open -W "$B" --args mem --app "$app" --out "$out/$name-mem.jsonl"
echo "$(date +%T) $name: presses"
open -W "$B" --args pattern --app "$app" --keys "$keys" --runs 21 --out "$out/$name-pattern.jsonl"
osascript -e "quit app \"$(basename "$app" .app)\"" >/dev/null 2>&1
echo "$(date +%T) $name: done"
