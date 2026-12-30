#!/usr/bin/env python3
"""Mirror web/ sources (canonical copy on /workspace) <-> fast local build copy /var/tmp/vw.
Usage: sync_web.py [to|back]   (default: to = workspace -> /var/tmp/vw). node_modules/.next etc. never copied."""
import os, shutil, sys
SRC = '/workspace/projects/1f589162-2f54-42c3-aeb4-d10fbfbfca99/work/Vaakya/web'
DST = os.environ.get('VW_DST', '/var/tmp/vw')
EX = {'node_modules', '.next', '.open-next', 'media', 'test-results', 'playwright-report', '.wrangler', '.pnpm-store'}
EXF = ('.db', '.db-journal', 'next-env.d.ts', 'tsconfig.tsbuildinfo')
a, b = (SRC, DST) if (sys.argv[1:] or ['to'])[0] == 'to' else (DST, SRC)
seen = set(); n = 0
for root, dirs, files in os.walk(a):
    dirs[:] = [d for d in dirs if d not in EX]
    rel = os.path.relpath(root, a)
    os.makedirs(os.path.join(b, rel), exist_ok=True)
    for f in files:
        if f.endswith(EXF): continue
        s = os.path.join(root, f); d = os.path.join(b, rel, f); seen.add(os.path.normpath(d))
        try:
            st = os.stat(s); dt = os.stat(d)
            if st.st_size == dt.st_size and int(st.st_mtime) <= int(dt.st_mtime): continue
        except FileNotFoundError: pass
        shutil.copy2(s, d); n += 1
for root, dirs, files in os.walk(b):
    dirs[:] = [d for d in dirs if d not in EX]
    for f in files:
        p = os.path.normpath(os.path.join(root, f))
        if f.endswith(EXF): continue
        if p not in seen: os.remove(p); n += 1
print(f'synced {n} file(s) {a} -> {b}')
