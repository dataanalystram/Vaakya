#!/bin/bash
# session 4: whisper small q5_1 on FLEURS world test 20/lang (260 clips), sequential, one model in RAM.
cd "$(dirname "$0")"
L=../logs/asr_measure8.log
run() { echo "=== $(date -u +%H:%M:%S) START $* avail=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)MB load=$(cut -d' ' -f1-3 /proc/loadavg)" >> $L
        "$@" >> $L 2>&1; echo "=== $(date -u +%H:%M:%S) DONE $* EXIT=$?" >> $L; }
run python3 measure_indic.py whisper@ggml-small-q5_1.bin fleurs_world
echo "=== CHAIN DONE" >> $L
