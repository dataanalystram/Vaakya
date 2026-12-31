"""Contact sheets of caption fonts and colours (for review): python3 scripts/style_samples.py"""
import json, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
M = json.load(open(f"{ROOT}/fonts/manifest.json")); FAM = {f["family"]: f for f in (M["families"] if isinstance(M, dict) else M)}
OUT = f"{ROOT}/reports/style_samples"
def font(fam, size, w=700):
    f = FAM[fam]; files = f["files"]; best = min(files, key=lambda x: abs(x["weight"] - w))
    ft = ImageFont.truetype(f"{ROOT}/fonts/{best['file']}", size)
    try:
        if f.get("variable"):
            ax = ft.get_variation_axes()
            ft.set_variation_by_axes([max(a["minimum"], min(a["maximum"], w)) if "ght" in str(a.get("name", b"")) or len(ax) == 1 else a["default"] for a in ax])
    except Exception as e: print("axis", fam, e)
    return ft
def bg(w, h):
    im = Image.new("RGB", (w, h)); d = ImageDraw.Draw(im)
    for y in range(h): d.line([(0, y), (w, y)], fill=(int(30 + 40 * y / h), int(34 + 20 * y / h), int(52 + 30 * y / h)))
    return im
def text(d, xy, s, ft, fill, stroke=None, sw=0, anchor="mm"):
    d.text(xy, s, font=ft, fill=fill, stroke_width=sw, stroke_fill=stroke, anchor=anchor)

# 1. fonts
FONTS = [("Bangers", "Anime / action"), ("Luckiest Guy", "Kids / toy"), ("Chewy", "Funny"), ("Rubik Bubbles", "Bubbly kids"),
         ("Anton", "Meme classic"), ("Bebas Neue", "Bold impact"), ("Montserrat", "Clean creator"), ("Poppins", "Modern"),
         ("Playfair Display", "Premium serif"), ("Cinzel", "Epic / fantasy"), ("Pacifico", "Handwritten"), ("Permanent Marker", "Marker"),
         ("Press Start 2P", "Retro game"), ("Monoton", "Neon"), ("Rozha One", "Filmi"), ("Rubik Glitch", "Glitch")]
cw, ch, cols = 640, 170, 2
im = bg(cw * cols, ch * (len(FONTS) // cols) + 90); d = ImageDraw.Draw(im)
text(d, (im.width // 2, 45), "Vaakya caption fonts (16 of 199)", font("Inter", 36), (255, 255, 255))
for i, (fam, label) in enumerate(FONTS):
    x, y = (i % cols) * cw + cw // 2, 90 + (i // cols) * ch
    sz = {"Press Start 2P": 20, "Monoton": 30}.get(fam, 46)
    text(d, (x, y + 70), "Hello friends, let's go!", font(fam, sz), (255, 255, 255), (0, 0, 0), 4)
    text(d, (x, y + 135), f"{fam}  ·  {label}", font("Inter", 20, 500), (180, 190, 210))
im.save(f"{OUT}/fonts.png")

# 2. Indian scripts
IND = [("Anek Telugu", "నమస్తే అందరికీ", "Telugu"), ("Ramabhadra", "ఈ వీడియో చూడండి", "Telugu display"),
       ("Tiro Devanagari Hindi", "नमस्ते दोस्तों", "Hindi"), ("Yatra One", "चलो शुरू करें", "Hindi display"),
       ("Anek Tamil", "வணக்கம் நண்பர்களே", "Tamil"), ("Baloo Chettan 2", "എല്ലാവർക്കും നമസ്കാരം", "Malayalam"),
       ("Baloo Tamma 2", "ಎಲ್ಲರಿಗೂ ನಮಸ್ಕಾರ", "Kannada"), ("Galada", "সবাইকে নমস্কার", "Bengali")]
im = bg(cw * cols, ch * (len(IND) // cols) + 90); d = ImageDraw.Draw(im)
text(d, (im.width // 2, 45), "Indian-script fonts", font("Inter", 36), (255, 255, 255))
for i, (fam, s, label) in enumerate(IND):
    x, y = (i % cols) * cw + cw // 2, 90 + (i // cols) * ch
    text(d, (x, y + 70), s, font(fam, 38 if "Tamil" in fam or "Chettan" in fam else 48), (255, 255, 255), (0, 0, 0), 4)
    text(d, (x, y + 135), f"{fam}  ·  {label}", font("Inter", 20, 500), (180, 190, 210))
im.save(f"{OUT}/indic-fonts.png")

# 3. colours: text colour + highlight word + outline
COL = [("White + yellow word", "#FFFFFF", "#FFE14D", "#000000"), ("Yellow + white word", "#FFE14D", "#FFFFFF", "#000000"),
       ("White + pink word", "#FFFFFF", "#FF4D6D", "#000000"), ("White + green word", "#FFFFFF", "#34C759", "#000000"),
       ("Black on white card", "#111111", "#D7263D", None), ("Cyan + white word", "#3BC8FF", "#FFFFFF", "#0A2A4A"),
       ("Purple outline", "#FFFFFF", "#FFC8DD", "#7B2CBF"), ("Orange fire", "#FF9F1C", "#FFFFFF", "#2B0A00")]
cw2, ch2 = 640, 150
im = bg(cw2 * 2, ch2 * 4 + 90); d = ImageDraw.Draw(im)
text(d, (im.width // 2, 45), "Text colour, highlight word, outline", font("Inter", 36), (255, 255, 255))
ft = font("Montserrat", 50, 800)
for i, (label, fill, hl, st) in enumerate(COL):
    x, y = (i % 2) * cw2 + cw2 // 2, 90 + (i // 2) * ch2
    words = ["THIS", "IS", "AMAZING"]; widths = [d.textlength(w + " ", font=ft) for w in words]; tot = sum(widths)
    if st is None: d.rounded_rectangle([x - tot / 2 - 20, y + 25, x + tot / 2 + 10, y + 95], 14, fill="#FFFFFF")
    cx = x - tot / 2
    for w, wd, c in zip(words, widths, [fill, fill, hl]):
        d.text((cx, y + 60), w, font=ft, fill=c, stroke_width=0 if st is None else 5, stroke_fill=st, anchor="lm"); cx += wd
    text(d, (x, y + 122), label, font("Inter", 20, 500), (180, 190, 210))
im.save(f"{OUT}/colours.png")

# 4. gradients & rainbow
im = bg(1280, 580); d = ImageDraw.Draw(im)
text(d, (640, 45), "Gradients and rainbow", font("Inter", 36), (255, 255, 255))
def grad_text(cx, cy, s, ft, cols, per_char=False):
    mask = Image.new("L", im.size); md = ImageDraw.Draw(mask); md.text((cx, cy), s, font=ft, anchor="mm", fill=255)
    box = mask.getbbox(); x0, x1 = box[0], box[2]
    d.text((cx, cy), s, font=ft, anchor="mm", fill=(0, 0, 0), stroke_width=6, stroke_fill=(0, 0, 0))
    g = Image.new("RGB", im.size)
    gd = ImageDraw.Draw(g)
    rgb = [tuple(int(c[i:i + 2], 16) for i in (1, 3, 5)) for c in cols]
    for x in range(x0, x1 + 1):
        t = (x - x0) / max(1, x1 - x0); k = t * (len(rgb) - 1); a = int(min(k, len(rgb) - 2)); f = k - a
        if per_char: f = 0; a = min(int(t * len(rgb)), len(rgb) - 1)
        c = tuple(int(rgb[a][j] * (1 - f) + rgb[min(a + 1, len(rgb) - 1)][j] * f) for j in range(3))
        gd.line([(x, 0), (x, im.height)], fill=c)
    im.paste(g, (0, 0), mask)
grad_text(640, 150, "SUNSET VIBES", font("Bebas Neue", 96), ["#FF5F6D", "#FFC371"])
grad_text(640, 270, "Power Surge!", font("Russo One", 80), ["#FF6A00", "#FFD000"])
hf = font("Lilita One", 84); cols5 = ["#FF3B3B", "#FFC93C", "#3BFF8F", "#3BC8FF", "#C23BFF"]; word = "Holi colours"
tw = d.textlength(word, font=hf); cx = 640 - tw / 2; k = 0
for ch_ in word:
    d.text((cx, 390), ch_, font=hf, fill=cols5[k % 5] if ch_ != " " else None, stroke_width=6, stroke_fill="#000000", anchor="lm")
    cx += d.textlength(ch_, font=hf); k += ch_ != " "
grad_text(640, 505, "Royal Violet", font("Montserrat", 60, 800), ["#8E2DE2", "#4A00E0"])
im.save(f"{OUT}/gradients.png")
print("ok", os.listdir(OUT))
