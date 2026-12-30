#!/bin/sh
# Telugish / Hinglish caption eval. Needs: data built by cm_extract.py / cm_extract_mucs.py, tinyasr packs.
#   CM=<data/cm> TINYASR_DIR=<packs> BIN=<target/release/examples> sh scripts/cm_eval.sh <tag> [sets...]
# Writes $CM/out/<tag>/<set>.{asr.jsonl,hyp_roman.txt,ref_roman.txt,score.json,errors.tsv}. ASR output is reused
# when present (re-scoring after a romanizer change needs no new decode).
set -e
TAG=$1; shift; SETS=${*:-"te hi hien"}
HERE=$(cd "$(dirname "$0")" && pwd)
O=$CM/out/$TAG; mkdir -p "$O"
for s in $SETS; do
  case $s in te) lang=te pack=ta-te-kn-ml;; hi|hien) lang=hi pack=hi-mr-ur;; esac
  A=$CM/out/asr/$s.asr.jsonl; mkdir -p "$CM/out/asr"
  [ -s "$A" ] || "$BIN/tinyasr_bench" "$TINYASR_DIR/$pack.tzf" "$TINYASR_DIR/silero_vad.onnx" $lang 4 "$CM/$s"/*.wav > "$A"
  python3 -c "import json,sys;[print(json.loads(l)['hyp']) for l in open('$A')]" | "$BIN/romanize_lines" $lang > "$O/$s.hyp_roman.txt"
  python3 -c "import json;[print(w) for l in open('$CM/$s/manifest.jsonl') for w,e in json.loads(l)['en']]" \
    | "$BIN/romanize_lines" $lang > "$O/$s.refw_roman.txt"
  python3 - "$CM/$s/manifest.jsonl" "$O/$s.refw_roman.txt" "$O/$s.ref_roman.txt" <<'PY'
import json,sys
w=open(sys.argv[2]).read().split("\n");k=0;o=open(sys.argv[3],"w")
for l in open(sys.argv[1]):
    n=len(json.loads(l)["en"]);o.write("\t".join(w[k:k+n])+"\n");k+=n
PY
  python3 "$HERE/cm_score.py" "$CM/$s/manifest.jsonl" "$A" "$O/$s.hyp_roman.txt" "$O/$s.ref_roman.txt" "$O/$s.errors.tsv" > "$O/$s.score.json"
  echo "== $TAG $s"; head -12 "$O/$s.score.json"
done
