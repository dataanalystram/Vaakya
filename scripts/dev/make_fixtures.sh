# Builds the local media fixtures the engine integration test uses (not committed: audio from IndicVoices,
# CC BY 4.0, hi valid split, first 8-20 s clip). Needs PYTHONPATH with pyarrow and the parquet in DATA.
set -e
ROOT=$(cd "$(dirname "$0")/../.." && pwd); DATA=${DATA:-/workspace/work/data/iv/hindi-valid.parquet}
mkdir -p "$ROOT/benchmark_inputs" "$ROOT/data/speech"; cd "$ROOT/benchmark_inputs"
python3 - "$DATA" <<'PY'
import sys, pyarrow.parquet as pq
for r in pq.read_table(sys.argv[1]).slice(0, 60).to_pylist():
    if 8 <= (r.get('duration') or 0) <= 20:
        a = r['audio_filepath']; open('hi.src', 'wb').write(a['bytes'] if isinstance(a, dict) else a); break
PY
ffmpeg -loglevel error -y -f lavfi -i color=c=0x223344:s=640x360:r=25 -i hi.src -shortest -c:v libx264 -pix_fmt yuv420p -c:a aac hindi_test_clip.mp4
ffmpeg -loglevel error -y -i hi.src -t 6 -ar 16000 -ac 1 "$ROOT/data/speech/espeak_en.wav"
rm -f hi.src; echo fixtures ok
