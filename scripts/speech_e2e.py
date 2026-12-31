#!/usr/bin/env python3
"""Real speech, end to end, through the engine's HTTP API.

For each clip in engine/testdata/speech/refs.json (FLEURS, CC BY 4.0):
  1. mux the speech with a still portrait into an MP4 (what a creator uploads)
  2. POST /v1/media, POST /v1/jobs (language given, Roman script too), poll /v1/jobs/{id}
  3. check: language, WER of the native transcript vs the reference, word timings sane
     (monotonic, inside the clip, first word near the speech), Roman captions produced, SRT present
  4. POST /v1/renders with the recognised words + a preset, poll, GET the file
  5. check the output: H.264 video + audio, same duration as the input (+-0.25 s)
One clip also runs with language auto-detect.

Writes a JSON report (default reports/speech_e2e.json) and exits 1 when any check fails.

Usage: speech_e2e.py --engine http://127.0.0.1:8787 --token $TOKEN --photo portrait.jpg [--out DIR]
Thresholds: per-clip WER <= 0.45 and mean WER <= 0.25 (TinyASR measured 0.147 on 70 FLEURS clips).
"""
import argparse, json, os, subprocess, sys, tempfile, time, unicodedata, urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CLIPS = os.path.join(ROOT, "engine", "testdata", "speech")
MAX_CLIP_WER, MAX_MEAN_WER = 0.45, 0.25
PRESET = "golden-hook"


def norm(s):
    s = unicodedata.normalize("NFC", s).lower()
    return "".join(" " if unicodedata.category(c).startswith("P") else c for c in s).split()


def wer(ref, hyp):
    r, h = norm(ref), norm(hyp)
    d = list(range(len(h) + 1))
    for i, x in enumerate(r, 1):
        p, d[0] = d[0], i
        for j, y in enumerate(h, 1):
            p, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, p + (x != y))
    return d[len(h)] / max(1, len(r))


# talk to the engine directly, never through an HTTP(S)_PROXY from the environment
_OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))


class Engine:
    def __init__(self, url, token):
        self.url, self.token = url.rstrip("/"), token

    def call(self, method, path, body=None, headers=None, raw=False):
        h = {"authorization": f"Bearer {self.token}"}
        h.update(headers or {})
        data = body
        if isinstance(body, (dict, list)):
            data = json.dumps(body).encode()
            h["content-type"] = "application/json"
        req = urllib.request.Request(self.url + path, data=data, method=method, headers=h)
        try:
            with _OPENER.open(req, timeout=120) as r:
                b = r.read()
                return b if raw else json.loads(b)
        except urllib.error.HTTPError as e:
            raise RuntimeError(f"{method} {path} -> {e.code}: {e.read()[:400]!r}")

    def wait(self, path, timeout=300):
        t0 = time.time()
        while time.time() - t0 < timeout:
            j = self.call("GET", path)
            if j.get("status") in ("done", "failed"):
                return j
            time.sleep(0.5)
        raise RuntimeError(f"timeout waiting for {path}")


def probe(path):
    out = subprocess.check_output(["ffprobe", "-v", "error", "-print_format", "json", "-show_streams", "-show_format", path])
    return json.loads(out)


def make_upload(photo, audio, dst):
    subprocess.check_call([
        "ffmpeg", "-nostdin", "-v", "error", "-y", "-loop", "1", "-i", photo, "-i", audio,
        "-vf", "scale=720:1280:force_original_aspect_ratio=increase,crop=720:1280,fps=30,format=yuv420p",
        "-c:v", "libx264", "-preset", "veryfast", "-tune", "stillimage", "-c:a", "aac", "-shortest", dst,
    ])


def run_clip(eng, clip, photo, work, auto_detect=False):
    res = {"file": clip["file"], "lang": clip["lang"], "auto_detect": auto_detect, "checks": {}}
    ok = res["checks"]
    mp4 = os.path.join(work, clip["file"].replace(".ogg", ".mp4"))
    if not os.path.exists(mp4):
        make_upload(photo, os.path.join(CLIPS, clip["file"]), mp4)
    in_dur = float(probe(mp4)["format"]["duration"])
    up = eng.call("POST", "/v1/media", open(mp4, "rb").read(), {"x-filename": os.path.basename(mp4), "content-type": "video/mp4"})
    req = {"account": "speech-e2e", "media_path": up["media_path"], "script": "both"}
    if not auto_detect:
        req["language"] = clip["lang"]
    t0 = time.time()
    job = eng.call("POST", "/v1/jobs", req)
    j = eng.wait(f"/v1/jobs/{job['id']}")
    res["job_secs"] = round(time.time() - t0, 2)
    if j["status"] != "done":
        res["error"] = j.get("error")
        ok["job_done"] = False
        return res
    ok["job_done"] = True
    r = j["result"]
    tr = r["transcript"]
    words = tr["words"]
    hyp = " ".join(w["text"] for w in words)
    res.update(language=tr["language"], hyp=hyp, ref=clip["ref"], words=len(words), asr_provider=r.get("asr_provider"))
    res["wer"] = round(wer(clip["ref"], hyp), 3)
    ok["language"] = tr["language"] == clip["lang"]
    ok["wer_clip"] = res["wer"] <= MAX_CLIP_WER
    starts = [w["start"] for w in words]
    ok["timings_monotonic"] = all(a <= b + 1e-6 for a, b in zip(starts, starts[1:])) and all(w["end"] >= w["start"] for w in words)
    ok["timings_inside_clip"] = bool(words) and words[-1]["end"] <= in_dur + 0.3 and words[0]["start"] >= 0
    ok["first_word_early"] = bool(words) and words[0]["start"] < 2.5
    roman = r.get("roman_words") or []
    res["roman"] = " ".join(w["text"] for w in roman)
    ok["roman_captions"] = len(roman) > 0 and all(ch.isascii() for ch in res["roman"])
    ok["srt"] = "-->" in (r.get("srt") or "")
    if auto_detect:
        return res
    # burn the recognised words into the upload
    t0 = time.time()
    rj = eng.call("POST", "/v1/renders", {
        "account": "speech-e2e", "media_path": up["media_path"], "words": roman or words,
        "preset": PRESET, "aspect": "9:16", "resolution": 720, "fps": 30, "output": {"kind": "mp4"}, "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": False},
    })
    rd = eng.wait(f"/v1/renders/{rj['id']}")
    res["render_secs"] = round(time.time() - t0, 2)
    if rd.get("status") != "done":
        res["render_error"] = rd.get("error")
        ok["render_done"] = False
        return res
    ok["render_done"] = True
    out = os.path.join(work, "out-" + os.path.basename(mp4))
    open(out, "wb").write(eng.call("GET", f"/v1/renders/{rj['id']}/file", raw=True))
    p = probe(out)
    kinds = {s["codec_type"]: s["codec_name"] for s in p["streams"]}
    out_dur = float(p["format"]["duration"])
    ok["output_h264_with_audio"] = kinds.get("video") == "h264" and "audio" in kinds
    ok["output_duration"] = abs(out_dur - in_dur) <= 0.25
    res["output"] = out
    return res


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", default="http://127.0.0.1:8787")
    ap.add_argument("--token", required=True)
    ap.add_argument("--photo", required=True)
    ap.add_argument("--out", default=tempfile.mkdtemp(prefix="speech-e2e-"))
    ap.add_argument("--report", default=os.path.join(ROOT, "reports", "speech_e2e.json"))
    ap.add_argument("--preset", default=PRESET)
    a = ap.parse_args()
    globals()["PRESET"] = a.preset
    os.makedirs(a.out, exist_ok=True)
    eng = Engine(a.engine, a.token)
    health = eng.call("GET", "/health")
    clips = json.load(open(os.path.join(CLIPS, "refs.json")))
    results = [run_clip(eng, c, a.photo, a.out) for c in clips]
    results.append(run_clip(eng, clips[0], a.photo, a.out, auto_detect=True))
    wers = [r["wer"] for r in results if "wer" in r and not r["auto_detect"]]
    mean = round(sum(wers) / len(wers), 3) if wers else 1.0
    failed = [(r["file"], k) for r in results for k, v in r["checks"].items() if not v]
    report = {"engine": health, "clips": len(clips), "mean_wer": mean, "max_mean_wer": MAX_MEAN_WER,
              "max_clip_wer": MAX_CLIP_WER, "failed_checks": failed, "results": results}
    if mean > MAX_MEAN_WER:
        failed.append(("ALL", f"mean_wer {mean} > {MAX_MEAN_WER}"))
    os.makedirs(os.path.dirname(a.report), exist_ok=True)
    json.dump(report, open(a.report, "w"), ensure_ascii=False, indent=1)
    for r in results:
        bad = [k for k, v in r["checks"].items() if not v]
        print(f"{r['file']:<18} {'auto' if r['auto_detect'] else r['lang']:<4} wer={r.get('wer','-'):<6} "
              f"asr={r.get('job_secs','-')}s render={r.get('render_secs','-')}s {'OK' if not bad else 'FAIL ' + ','.join(bad)}")
    print(f"mean WER {mean} over {len(wers)} clips; failed checks: {len(failed)}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
