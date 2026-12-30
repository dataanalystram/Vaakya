#!/usr/bin/env python3
"""Offline tooling (never shipped): download the licence-vetted caption fonts.

Reads reports/data/font_candidates.csv (google/fonts dir + licence verified in Stage A), fetches each family's
METADATA.pb from raw.githubusercontent.com/google/fonts, downloads the upright files we need for captions
(variable fonts as-is; static families: weights 400-900 upright + 400/700 italic) plus the licence file,
and writes fonts/<dir>/... and fonts/manifest.json.  Re-runnable: skips files already present.
"""
import csv, json, os, re, sys, urllib.request, concurrent.futures as cf, hashlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'fonts')
RAW = 'https://raw.githubusercontent.com/google/fonts/main/'
LIC_DIR = {'OFL-1.1': 'ofl', 'Apache-2.0': 'apache'}
LIC_FILE = {'OFL-1.1': 'OFL.txt', 'Apache-2.0': 'LICENSE.txt'}

SCRIPT_SUBSETS = {
    'devanagari': 'Devanagari', 'bengali': 'Bengali', 'gurmukhi': 'Gurmukhi', 'gujarati': 'Gujarati',
    'oriya': 'Odia', 'tamil': 'Tamil', 'telugu': 'Telugu', 'kannada': 'Kannada', 'malayalam': 'Malayalam',
    'arabic': 'Arabic', 'latin': 'Latin', 'cyrillic': 'Cyrillic', 'greek': 'Greek', 'egyptian-hieroglyphs': 'Egyptian',
    'vietnamese': 'Vietnamese',
}


def get(url, binary=False):
    req = urllib.request.Request(url, headers={'User-Agent': 'vaakya-font-fetch'})
    with urllib.request.urlopen(req, timeout=60) as r:
        data = r.read()
    return data if binary else data.decode('utf-8')


def parse_meta(text):
    meta = {'fonts': [], 'subsets': []}
    m = re.search(r'^name: "(.*)"', text, re.M); meta['name'] = m.group(1) if m else None
    m = re.search(r'^designer: "(.*)"', text, re.M); meta['designer'] = m.group(1) if m else ''
    m = re.search(r'^category: "(.*)"', text, re.M); meta['category'] = (m.group(1) if m else '').lower()
    meta['subsets'] = re.findall(r'^subsets: "(.*)"', text, re.M)
    for block in re.findall(r'^fonts \{(.*?)^\}', text, re.M | re.S):
        f = dict(re.findall(r'(\w+): "?([^"\n]*)"?', block))
        meta['fonts'].append({'style': f.get('style', 'normal'), 'weight': int(f.get('weight', 400)),
                              'filename': f['filename']})
    meta['axes'] = re.findall(r'axes \{\s*tag: "(\w+)"\s*min_value: ([\d.]+)\s*max_value: ([\d.]+)', text)
    return meta


def wanted(meta):
    files = []
    for f in meta['fonts']:
        fn = f['filename']
        variable = '[' in fn
        if variable:
            if f['style'] == 'normal' or 'Italic' in fn:
                files.append(f)
        elif f['style'] == 'normal' and f['weight'] >= 400:
            files.append(f)
        elif f['style'] == 'italic' and f['weight'] in (400, 700):
            files.append(f)
    # dedupe filenames
    seen, out = set(), []
    for f in files:
        if f['filename'] not in seen:
            seen.add(f['filename']); out.append(f)
    return out


def fetch_family(row):
    d = row['gf_dir']; lic = row['licence']
    base = RAW + LIC_DIR[lic] + '/' + d + '/'
    dest = os.path.join(OUT, d)
    os.makedirs(dest, exist_ok=True)
    meta = parse_meta(get(base + 'METADATA.pb'))
    files = wanted(meta)
    for f in files:
        p = os.path.join(dest, f['filename'])
        if not os.path.exists(p) or os.path.getsize(p) == 0:
            data = get(base + urllib.request.quote(f['filename']), binary=True)
            with open(p + '.part', 'wb') as fh:
                fh.write(data)
            os.replace(p + '.part', p)
        f['bytes'] = os.path.getsize(p)
        f['sha256'] = hashlib.sha256(open(p, 'rb').read()).hexdigest()[:16]
    lp = os.path.join(dest, LIC_FILE[lic])
    if not os.path.exists(lp):
        with open(lp, 'w') as fh:
            fh.write(get(base + LIC_FILE[lic]))
    weights = sorted({f['weight'] for f in files})
    for tag, lo, hi in meta['axes']:
        if tag == 'wght':
            weights = [int(float(lo)), int(float(hi))]
    scripts = sorted({SCRIPT_SUBSETS[s] for s in meta['subsets'] if s in SCRIPT_SUBSETS})
    return {
        'id': d, 'family': meta['name'] or row['family'], 'group': row['group'], 'category': meta['category'],
        'designer': meta['designer'], 'licence': lic, 'licence_file': f'{d}/{LIC_FILE[lic]}',
        'scripts': scripts, 'variable': any('[' in f['filename'] for f in files), 'weight_range': weights,
        'files': [{'file': f"{d}/{f['filename']}", 'weight': f['weight'], 'style': f['style'], 'bytes': f['bytes'],
                   'sha256_16': f['sha256']} for f in files],
        'source': base,
    }


def main():
    rows, seen = [], set()
    with open(os.path.join(ROOT, 'reports/data/font_candidates.csv')) as fh:
        for r in csv.DictReader(fh):
            if r['gf_dir'] in seen:
                continue
            seen.add(r['gf_dir']); rows.append(r)
    os.makedirs(OUT, exist_ok=True)
    fams, errors = [], []
    with cf.ThreadPoolExecutor(8) as ex:
        futs = {ex.submit(fetch_family, r): r for r in rows}
        for fu in cf.as_completed(futs):
            r = futs[fu]
            try:
                fams.append(fu.result()); print('ok', r['gf_dir'], flush=True)
            except Exception as e:  # noqa
                errors.append({'id': r['gf_dir'], 'error': str(e)}); print('ERR', r['gf_dir'], e, flush=True)
    fams.sort(key=lambda f: f['family'].lower())
    with open(os.path.join(OUT, 'manifest.full.json'), 'w') as fh:
        json.dump({'families': fams, 'errors': errors}, fh, indent=1, ensure_ascii=False)
    print('families', len(fams), 'errors', len(errors))


if __name__ == '__main__':
    main()
