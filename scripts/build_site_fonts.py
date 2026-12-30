#!/usr/bin/env python3
"""Offline tooling (not product code): subset OFL fonts from fonts/ into woff2 for the marketing site.
Output: web/public/site/fonts/*.woff2 + OFL licence copies. Re-run after changing the list."""
import os, shutil
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

V = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(V, 'fonts')
OUT = os.path.join(V, 'web/public/site/fonts')
os.makedirs(OUT, exist_ok=True)
LATIN = 'U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+0304,U+0308,U+0329,U+2000-206F,U+20AC,U+20B9,U+2122,U+2190-2193,U+2212,U+2215,U+FEFF,U+FFFD,U+0100-017F'
JOBS = [
  # (out name, src dir, file, unicodes, axis limits)
  ('bricolage-latin', 'bricolagegrotesque', 'BricolageGrotesque[opsz,wdth,wght].ttf', LATIN.replace(',U+0100-017F',''), {'opsz': 96, 'wght': (500, 800), 'wdth': 88}),
  ('figtree-latin', 'figtree', 'Figtree[wght].ttf', LATIN, {'wght': (400, 700)}),
  ('instrument-serif-italic', 'instrumentserif', 'InstrumentSerif-Italic.ttf', LATIN, None),
  ('jetbrains-mono', 'jetbrainsmono', 'JetBrainsMono[wght].ttf', 'U+0020-007E,U+00B7,U+2013-2014,U+2192,U+20B9', {'wght': (400, 600)}),
  ('noto-devanagari', 'notosansdevanagari', 'NotoSansDevanagari[wdth,wght].ttf', 'U+0900-097F,U+1CD0-1CF9,U+200C-200D,U+20B9,U+25CC,U+A830-A839,U+A8E0-A8FF', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-bengali', 'notosansbengali', 'NotoSansBengali[wdth,wght].ttf', 'U+0951-0952,U+0964-0965,U+0980-09FE,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-tamil', 'notosanstamil', 'NotoSansTamil[wdth,wght].ttf', 'U+0964-0965,U+0B82-0BFA,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-telugu', 'notosanstelugu', 'NotoSansTelugu[wdth,wght].ttf', 'U+0951-0952,U+0964-0965,U+0C00-0C7F,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-gujarati', 'notosansgujarati', 'NotoSansGujarati[wdth,wght].ttf', 'U+0951-0952,U+0964-0965,U+0A80-0AFF,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-kannada', 'notosanskannada', 'NotoSansKannada[wdth,wght].ttf', 'U+0951-0952,U+0964-0965,U+0C80-0CF2,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-malayalam', 'notosansmalayalam', 'NotoSansMalayalam[wdth,wght].ttf', 'U+0951-0952,U+0964-0965,U+0D00-0D7F,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-gurmukhi', 'notosansgurmukhi', 'NotoSansGurmukhi[wdth,wght].ttf', 'U+0951-0952,U+0964-0965,U+0A01-0A76,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-oriya', 'notosansoriya', 'NotoSansOriya[wdth,wght].ttf', 'U+0951-0952,U+0964-0965,U+0B01-0B77,U+200C-200D,U+25CC', {'wdth': 100, 'wght': (400, 700)}),
  ('noto-arabic', 'notosansarabic', 'NotoSansArabic[wdth,wght].ttf', 'U+0600-06FF,U+0750-077F,U+200C-200E,U+FB50-FDFF,U+FE70-FEFC', {'wdth': 100, 'wght': (400, 700)}),
]

def uni(spec):
    out = []
    for part in spec.split(','):
        part = part.strip().replace('U+', '')
        if '-' in part:
            a, b = part.split('-'); out += range(int(a, 16), int(b, 16) + 1)
        else:
            out.append(int(part, 16))
    return out

for name, d, f, u, axes in JOBS:
    font = TTFont(os.path.join(SRC, d, f))
    if axes and 'fvar' in font:
        font = instancer.instantiateVariableFont(font, axes)
        import io; b = io.BytesIO(); font.save(b); b.seek(0); font = TTFont(b)
    opts = subset.Options(); opts.flavor = 'woff2'; opts.layout_features = ['*']; opts.name_IDs = ['*']; opts.notdef_outline = True
    s = subset.Subsetter(opts); s.populate(unicodes=uni(u)); s.subset(font)
    path = os.path.join(OUT, name + '.woff2'); font.flavor = 'woff2'; font.save(path)
    lic = os.path.join(SRC, d, 'OFL.txt')
    if os.path.exists(lic): shutil.copy(lic, os.path.join(OUT, f'{name}.OFL.txt'))
    print(name, os.path.getsize(path))
