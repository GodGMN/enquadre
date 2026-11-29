#!/bin/bash
# One Linux tool, as on Windows and macOS: start it fresh with the other tools closed (resident
# ones), idle 180 s, sample memory 12 x 5 s, then time 21 captures with the pattern timer.
# The harness starts each tool's capture command itself: Cinnamon's custom-shortcut launcher stalls
# the screen for ~160 ms whatever it starts, which made every tool read the same. A tool with a
# global shortcut of its own (enquadre) is pressed instead: pass its keys and "-" as the command.
# Usage: run-tool.sh <name> <keys> <procs> <resident command or -> <capture command or ->
set -u
. ~/bench-linux/env.sh
name=$1 keys=$2 procs=$3 resident=$4 command=$5
out=~/bench-linux/results; mkdir -p $out
for p in Enquadre flameshot ksnip shutter spectacle; do pkill -x $p; done; pkill -f '[g]nome-screenshot'; sleep 2
[ "$resident" != "-" ] && { nohup bash -c "$resident" >/dev/null 2>&1 & }
echo "$(date +%T) $name: idle 180 s"; sleep 180
[ "$resident" != "-" ] && ~/bench-linux/linux-latency mem --procs "$procs" --out $out/$name-mem.jsonl
echo "$(date +%T) $name: captures"
if [ "$command" = "-" ]; then
  ~/bench-linux/linux-latency pattern --keys "$keys" --procs "$procs" --runs 21 --gap 2500 --window 2500 --out $out/$name-pattern.jsonl
else
  ~/bench-linux/linux-latency pattern --keys run --run "$command" --procs "$procs" --runs 21 --gap 2500 --window 2500 --out $out/$name-pattern.jsonl
fi
for p in ${procs//,/ }; do pkill -x $p; done
echo "$(date +%T) $name: done"
