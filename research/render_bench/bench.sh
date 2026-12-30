#!/usr/bin/env bash
# OFFLINE measurement (not shipped). Multi-track composite render speed on this box.
# Usage: bench.sh <width> <height> <seconds> <tag>
set -euo pipefail
W=$1; H=$2; T=$3; TAG=$4; D=/tmp/vbench; mkdir -p $D
# sources: two "camera" tracks with noise (so the encoder does real work), music + voice audio
[ -f $D/a_${W}.mp4 ] || ffmpeg -loglevel error -y -f lavfi -i "testsrc2=s=${W}x${H}:r=30,noise=alls=25:allf=t" -t $T -c:v libx264 -preset ultrafast -crf 18 $D/a_${W}.mp4
[ -f $D/b_${W}.mp4 ] || ffmpeg -loglevel error -y -f lavfi -i "mandelbrot=s=${W}x${H}:r=30" -t $T -c:v libx264 -preset ultrafast -crf 18 $D/b_${W}.mp4
[ -f $D/voice.wav ] || ffmpeg -loglevel error -y -f lavfi -i "sine=f=220:d=$T" -ar 48000 $D/voice.wav
[ -f $D/music.wav ] || ffmpeg -loglevel error -y -f lavfi -i "sine=f=440:d=$T" -ar 48000 $D/music.wav
PW=$((W/3)); PH=$((H/3))
FILTER="[0:v]eq=contrast=1.1:saturation=1.2,format=yuv420p[base];[1:v]scale=${PW}:${PH},fade=in:0:15[pip];[base][pip]overlay=W-w-40:40[v1];[v1]drawbox=x=0:y=ih*0.75:w=iw:h=ih*0.12:color=black@0.5:t=fill,drawtext=text='Vaakya caption lane':fontcolor=white:fontsize=h/18:x=(w-tw)/2:y=h*0.78[vout];[3:a]volume=0.3[m];[2:a][m]sidechaincompress=threshold=0.05:ratio=8[duck];[2:a][duck]amix=inputs=2[aout]"
S=$(date +%s.%N)
ffmpeg -loglevel error -y -i $D/a_${W}.mp4 -i $D/b_${W}.mp4 -i $D/voice.wav -i $D/music.wav -filter_complex "$FILTER" -map "[vout]" -map "[aout]" -c:v libx264 -preset veryfast -crf 21 -threads 2 -c:a aac -b:a 160k $D/out_${TAG}.mp4
E=$(date +%s.%N)
WALL=$(python3 -c "print(round($E-$S,3))")
echo "{\"tag\":\"$TAG\",\"w\":$W,\"h\":$H,\"fps\":30,\"seconds\":$T,\"wall_s\":$WALL,\"rt_factor\":$(python3 -c "print(round($T/$WALL,3))"),\"load_avg\":\"$(cut -d' ' -f1-3 /proc/loadavg)\",\"nproc\":$(nproc),\"arch\":\"$(uname -m)\",\"ffmpeg\":\"$(ffmpeg -version | head -1 | cut -d' ' -f3)\"}"
