#!/bin/bash
# Continuation of chain 6 (session 3): waits for the running turbo fleurs_world job (pid in $1), then
# turbo on Indic FLEURS ur,ne only (turbo on hi..te dropped: ~12 min per 6 clips on the loaded box),
# then whisper small q5_1 on fleurs_world.
cd "$(dirname "$0")"
L=../logs/asr_measure6.log
while kill -0 "$1" 2>/dev/null; do sleep 20; done
echo "=== $(date -u +%H:%M:%S) DONE (pid $1) measure_indic.py whisper fleurs_world" >> $L
run() { echo "=== $(date -u +%H:%M:%S) START $* avail=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)MB load=$(cut -d' ' -f1-3 /proc/loadavg)" >> $L
        "$@" >> $L 2>&1; echo "=== $(date -u +%H:%M:%S) DONE $* EXIT=$?" >> $L; }
run python3 measure_indic.py whisper fleurs:ur,ne
run python3 measure_indic.py whisper@ggml-small-q5_1.bin fleurs_world
echo "=== CHAIN DONE" >> $L
