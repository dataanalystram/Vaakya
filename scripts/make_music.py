#!/usr/bin/env python3
"""Generate Vaakya's small original background-music library with ffmpeg synthesis (no samples, no
third-party audio). Released by us under CC0-1.0 (see assets/music/LICENSE.txt). Offline tooling only."""
import json, pathlib, subprocess
out = pathlib.Path(__file__).resolve().parents[1] / 'assets/music'
out.mkdir(parents=True, exist_ok=True)
# (id, title, mood, bpm, chord roots Hz, seconds)
TRACKS = [
  ('chai-morning', 'Chai Morning', 'warm, light', 92, [220.0, 174.6, 196.0, 164.8], 32),
  ('neon-auto', 'Neon Auto', 'upbeat, electronic', 120, [261.6, 207.7, 233.1, 196.0], 32),
  ('monsoon-drift', 'Monsoon Drift', 'calm, ambient', 70, [146.8, 130.8, 164.8, 123.5], 40),
  ('market-run', 'Market Run', 'energetic, punchy', 128, [196.0, 233.1, 174.6, 207.7], 30),
  ('study-lamp', 'Study Lamp', 'focus, lo-fi', 84, [164.8, 196.0, 146.8, 174.6], 36),
  ('rooftop-golden', 'Rooftop Golden', 'hopeful, cinematic', 100, [130.8, 196.0, 174.6, 220.0], 36),
]
meta = []
for tid, title, mood, bpm, roots, secs in TRACKS:
    beat = 60.0 / bpm
    bar = beat * 4
    parts = []
    for i, r in enumerate(roots):
        # chord pad: root + fifth + octave with slow tremolo, changes every bar
        expr = f"(0.18*sin(2*PI*{r}*t)+0.10*sin(2*PI*{r*1.5}*t)+0.07*sin(2*PI*{r*2}*t))*(0.75+0.25*sin(2*PI*0.5*t))"
        parts.append(f"if(eq(mod(floor(t/{bar:.4f}),{len(roots)}),{i}),{expr},0)")
    pad = '+'.join(parts)
    kick = f"0.5*sin(2*PI*55*t)*exp(-18*mod(t,{beat:.4f}))"
    hat = f"0.05*(random(0)-0.5)*exp(-60*mod(t+{beat/2:.4f},{beat:.4f}))"
    expr = f"({pad})+{kick}+{hat}"
    dst = out / f'{tid}.m4a'
    subprocess.run(['ffmpeg', '-hide_banner', '-loglevel', 'error', '-y', '-f', 'lavfi', '-i', f"aevalsrc='{expr}':s=44100:d={secs}",
                    '-af', f'afade=t=in:d=1,afade=t=out:st={secs-2}:d=2,aecho=0.6:0.5:60:0.25,alimiter=limit=0.9,aformat=channel_layouts=stereo',
                    '-c:a', 'aac', '-b:a', '128k', str(dst)], check=True)
    meta.append({'id': tid, 'title': title, 'mood': mood, 'bpm': bpm, 'duration': secs, 'file': f'{tid}.m4a', 'licence': 'CC0-1.0', 'author': 'Vaakya (generated)'})
(out / 'library.json').write_text(json.dumps(meta, indent=1) + '\n')
(out / 'LICENSE.txt').write_text('Vaakya Originals music library\n\nThese tracks were synthesised from scratch with ffmpeg (scripts/make_music.py); they contain no samples or\nthird-party recordings. To the extent possible under law, the Vaakya authors waive all copyright and related\nrights to these tracks under CC0 1.0 Universal: https://creativecommons.org/publicdomain/zero/1.0/\n')
print(len(meta), 'tracks')
