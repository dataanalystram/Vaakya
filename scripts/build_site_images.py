#!/usr/bin/env python3
"""Offline tooling: default OG card, logo and icons for the marketing site (web/public/site)."""
import os
from PIL import Image, ImageDraw, ImageFont
V = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(V, 'web/public/site')
F = os.path.join(V, 'fonts')
PAPER, INK, SAFF, NIGHT = (243, 238, 228), (23, 20, 15), (224, 83, 26), (20, 17, 13)

def bricolage(size, wght=800):
    f = ImageFont.truetype(os.path.join(F, 'bricolagegrotesque/BricolageGrotesque[opsz,wdth,wght].ttf'), size)
    try: f.set_variation_by_axes([96, wght, 88])
    except Exception: pass
    return f

def mark(d, x, y, s, bg=INK, fg=PAPER):
    # caption-bar logo scaled from the 30x22 SVG
    k = s / 30
    d.rounded_rectangle([x + 1*k, y + 1*k, x + 29*k, y + 21*k], radius=5*k, fill=bg)
    d.rounded_rectangle([x + 5*k, y + 7*k, x + 13*k, y + 10*k], radius=1.5*k, fill=SAFF)
    d.rounded_rectangle([x + 15*k, y + 7*k, x + 25*k, y + 10*k], radius=1.5*k, fill=fg)
    d.rounded_rectangle([x + 8*k, y + 12.5*k, x + 22*k, y + 15.5*k], radius=1.5*k, fill=tuple(int(a*0.55 + b*0.45) for a, b in zip(fg, bg)))

# OG card 1200x630
img = Image.new('RGB', (1200, 630), PAPER); d = ImageDraw.Draw(img)
for x in range(0, 1200, 12): d.line([(x, 600), (x, 606 if x % 60 else 614)], fill=(180, 170, 155))
mark(d, 80, 70, 84)
d.text((185, 66), 'vaakya', font=bricolage(78), fill=INK)
d.text((80, 230), 'Captions that speak', font=bricolage(92), fill=INK)
fi = ImageFont.truetype(os.path.join(F, 'instrumentserif/InstrumentSerif-Italic.ttf'), 104)
d.text((80, 340), 'every Indian language.', font=fi, fill=(166, 58, 11))
fm = ImageFont.truetype(os.path.join(F, 'jetbrainsmono/JetBrainsMono[wght].ttf'), 26)
d.text((80, 520), 'Native script · Roman script · both, from one transcription', font=fm, fill=(95, 87, 75))
img.save(os.path.join(OUT, 'og-default.png'), optimize=True)

def icon(size, path, pad=0.14):
    im = Image.new('RGBA', (size, size), PAPER + (255,)); dd = ImageDraw.Draw(im)
    s = size * (1 - 2 * pad); mark(dd, size * pad, size * pad + (s - s * 22 / 30) / 2, s)
    im.convert('RGB').save(path, optimize=True)
icon(180, os.path.join(OUT, 'apple-touch-icon.png'))
icon(512, os.path.join(OUT, 'logo-512.png'))
icon(192, os.path.join(OUT, 'icon-192.png'))
print('ok')
