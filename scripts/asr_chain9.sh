#!/bin/bash
# session 4: after chain 8 (small q5_1), whisper base (f16, 142 MB) on the same FLEURS world 20/lang set,
# to get the size/accuracy curve base → small → turbo.
cd "$(dirname "$0")"
L=../logs/asr_measure8.log
while kill -0 "$1" 2>/dev/null; do sleep 20; done
run() { echo "=== $(date -u +%H:%M:%S) START $* avail=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)MB load=$(cut -d' ' -f1-3 /proc/loadavg)" >> $L
        "$@" >> $L 2>&1; echo "=== $(date -u +%H:%M:%S) DONE $* EXIT=$?" >> $L; }
run python3 measure_indic.py whisper@ggml-base.bin fleurs_world
echo "=== CHAIN9 DONE" >> $L
