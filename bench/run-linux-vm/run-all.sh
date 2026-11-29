#!/bin/bash
# Final Linux run inside the benchmark VM: every tool, then the floors and the self-test.
cd ~/bench-linux; rm -rf results; mkdir -p results
./run-tool.sh enquadre ctrl+shift+F9 Enquadre "ENQUADRE_SETTINGS_DIR=$HOME/bench-linux/enq-settings $HOME/enquadre-src/target/dist/Enquadre" -
./run-tool.sh flameshot - flameshot flameshot "flameshot gui"
./run-tool.sh ksnip - ksnip ksnip "ksnip -r"
./run-tool.sh shutter - shutter "shutter --min_at_startup" "shutter -s"
./run-tool.sh spectacle - spectacle - "spectacle -r"
. ./env.sh
./calibrate 1 & cp=$!; sleep 1
./linux-latency pattern --keys ctrl+shift+F11 --procs calibrate --runs 21 --gap 1200 --window 1200 --out results/floor-key.jsonl
kill $cp
./linux-latency pattern --keys run --run "$HOME/bench-linux/cover" --procs cover --runs 21 --gap 1200 --window 1200 --out results/floor-run.jsonl
./linux-latency pattern --keys selftest --procs none --runs 11 --gap 800 --window 800 --out results/selftest.jsonl
echo ALLDONE
