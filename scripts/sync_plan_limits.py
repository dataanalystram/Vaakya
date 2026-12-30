#!/usr/bin/env python3
"""Copy deploy/plan_limits.json (pricing model output) into the web app bundle (web/src/lib/plan-limits.json).
Run after the pricing model changes; the web app reads only the bundled copy (works on Workers, no fs)."""
import json, pathlib
root = pathlib.Path(__file__).resolve().parents[1]
src = json.loads((root / 'deploy/plan_limits.json').read_text())
(root / 'web/src/lib/plan-limits.json').write_text(json.dumps(src, indent=1, ensure_ascii=False) + '\n')
print('plans:', [p['id'] for p in src['plans']])
