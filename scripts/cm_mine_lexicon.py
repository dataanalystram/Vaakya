#!/usr/bin/env python3
"""Mine native-script -> English spellings of English words spoken inside Indic speech, from the human tags in
IndicVoices TRAIN transcripts (`హలో [hello]`). Reads only the transcript column over HTTP range requests.
The eval set (IndicVoices valid) is never read here, so the lexicon is not fitted on test utterances.

Usage: cm_mine_lexicon.py <telugu|hindi> <max shards> <out.tsv>
out.tsv: native<TAB>english<TAB>count<TAB>share<TAB>tagged  (pairs seen >= MIN times)
"""
import collections, json, re, sys, time, urllib.request
import fsspec, requests, pyarrow.parquet as pq

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from cm_extract import english_pairs  # same tag parsing as the eval set

MIN = 2
lang, cap, outp = sys.argv[1], int(sys.argv[2]), sys.argv[3]
api = f"https://huggingface.co/api/datasets/ai4bharat/IndicVoices/tree/main/{lang}"
files = sorted(x["path"] for x in json.load(urllib.request.urlopen(api)) if "/train-" in x["path"])[:cap]
fs = fsspec.filesystem("http", block_size=2 << 20)
pairs = collections.Counter()
seen = collections.Counter()
rows = 0
for p in files:
    t0 = time.time()
    r = requests.head(f"https://huggingface.co/datasets/ai4bharat/IndicVoices/resolve/main/{p}", allow_redirects=False)
    url = r.headers.get("location") or r.url
    if url.startswith("/"):
        url = "https://huggingface.co" + url
    with fs.open(url, size=None) as fh:
        col = pq.ParquetFile(fh).read(columns=["unsanitized_normalized"]).column(0).to_pylist()
    rows += len(col)
    for s in col:
        for w, e in english_pairs(s):
            pairs[(w, e)] += 1
        for w in re.sub(r"[<\[][^\]>]*[>\]]", " ", s or "").replace("\u200d", "").replace("\u200c", "").split():
            seen[w] += 1
    print(p, len(col), "rows", f"{time.time() - t0:.1f}s", "pairs", len(pairs), file=sys.stderr, flush=True)
per_word = collections.Counter()
for (w, e), c in pairs.items():
    per_word[w] += c
with open(outp, "w", encoding="utf-8") as o:
    for (w, e), c in sorted(pairs.items(), key=lambda x: -x[1]):
        if c >= MIN:
            # share: of the word's tags, this English; tagged: of all its occurrences, how many were tagged English
            o.write(f"{w}\t{e}\t{c}\t{c / per_word[w]:.3f}\t{per_word[w] / max(seen[w], 1):.3f}\n")
# Everyday native words: frequent and (almost) never tagged English. Used to veto loose hand-lexicon hits such as
# Telugu లేక "or" -> "like".
with open(outp.rsplit(".", 1)[0] + ".native.tsv", "w", encoding="utf-8") as o:
    for w, c in seen.most_common():
        if c < 20:
            break
        if per_word[w] / c < 0.1 and len(w) >= 2:
            o.write(f"{w}\t{c}\n")
print(lang, "shards", len(files), "rows", rows, "distinct pairs", len(pairs), file=sys.stderr)
