#!/bin/bash
# OFFLINE measurement chain (session 3). Sequential: one model in RAM at a time.
cd "$(dirname "$0")"
L=../logs/asr_measure6.log
run() { echo "=== $(date -u +%H:%M:%S) START $* avail=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)MB load=$(cut -d' ' -f1-3 /proc/loadavg)" >> $L
        "$@" >> $L 2>&1; echo "=== $(date -u +%H:%M:%S) DONE $* EXIT=$?" >> $L; }
run python3 measure_ctc_lm.py fleurs "0.1:0.5"
run python3 measure_indic.py whisper fleurs_world
run python3 measure_indic.py whisper fleurs:hi,bn,ta,mr,te,ur,ne
run python3 measure_indic.py whisper@ggml-small-q5_1.bin fleurs_world
echo "=== CHAIN DONE" >> $L
