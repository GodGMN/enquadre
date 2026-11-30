#!/bin/bash
# Run inside the Lima VM after the Mac run: all tools' capture timing (run-all.sh with the chosen
# enquadre binary), then the idle-memory and editor-timing suite (run-linux-2/run.sh).
set -u
. ~/bench-linux/env.sh
cd ~/bench-linux
# ENQUADRE_BENCH_BINARY picks the enquadre build; the default is the 0.1.6 release.
bin=${ENQUADRE_BENCH_BINARY:-$HOME/bench-linux/v016/enquadre-0.1.6-linux-arm64/Enquadre}
suite=$HOME/bench-linux/round-2-20261130/run-linux-2
# Cinnamon locks the screen after 15 idle minutes, and every capture then lands on the lock
# screen. Keep it awake for the run and put the owner's settings back afterwards.
delay=$(gsettings get org.cinnamon.desktop.session idle-delay)
lock=$(gsettings get org.cinnamon.desktop.screensaver lock-enabled)
restore() { gsettings set org.cinnamon.desktop.session idle-delay "${delay#uint32 }"; gsettings set org.cinnamon.desktop.screensaver lock-enabled "$lock"; }
trap restore EXIT
gsettings set org.cinnamon.desktop.session idle-delay 0
gsettings set org.cinnamon.desktop.screensaver lock-enabled false
cinnamon-screensaver-command -d >/dev/null 2>&1
[ -d results ] && mv results "results-before-$(date +%Y%m%d%H%M)"
sed "s#\$HOME/enquadre-src/target/dist/Enquadre#$bin#" run-all.sh > run-all-016.sh
grep -q "$bin" run-all-016.sh || { echo "binary substitution failed"; exit 1; }
bash run-all-016.sh > run-016.log 2>&1
mv results "results-016-pattern-$(date +%H%M)"
# run-tool.sh stops tools by process name; Shutter runs as perl and survives it.
pkill -9 -f '^/usr/bin/perl /usr/bin/shutter'
[ -d "$suite/results" ] && mv "$suite/results" "$suite/results-before-$(date +%H%M)"
ENQUADRE_BENCH_BINARY=$bin bash "$suite/schedule.sh"
until [ -e "$suite/results/DONE" ] || [ -e "$suite/results/FAILED" ]; do sleep 30; done
echo "suite $(ls "$suite/results" | grep -E 'DONE|FAILED')"
