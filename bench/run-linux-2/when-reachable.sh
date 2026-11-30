#!/usr/bin/env bash
# Run on the controller with a frozen copy of the bench scripts and C sources.
set -euo pipefail
cd "$(dirname "$0")"
# Gives up at 09:00 the next morning, when the owner is likely back on the laptop.
cutoff=$(TZ=Europe/Madrid date --date='2026-12-01 09:00:00' +%s)
host=(ssh -o BatchMode=yes -o ConnectTimeout=5 -o ServerAliveInterval=5 -o ServerAliveCountMax=2 panasonic)
root='bench-linux/round-2-20261130'
log() { printf '%s %s\n' "$(date -Is)" "$*"; }
while (( $(date +%s) < cutoff )); do
    if "${host[@]}" true; then
        log "connected to panasonic"
        # If the connection drops after starting, check for the run before any retry.
        if "${host[@]}" 'test -e bench-linux/round-2-20261130/run-linux-2/results/progress.log'; then
            log 'run already started'; touch SCHEDULED; exit
        fi
        if "${host[@]}" "mkdir -p bench-linux; if mkdir $root; then cd $root && tar -xf -; else cd $root && tar -df -; fi" < suite.tar &&
           "${host[@]}" "bash $root/run-linux-2/schedule.sh"; then
            log "started the run"; touch SCHEDULED; exit
        fi
        log 'remote setup failed; see stderr above'
    else
        log 'panasonic unreachable'
    fi
    remaining=$((cutoff - $(date +%s)))
    (( remaining > 0 )) || break
    sleep "$(( remaining < 180 ? remaining : 180 ))"
done
log 'cutoff reached without reaching the laptop'
touch FAILED
