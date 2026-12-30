#!/usr/bin/env python3
"""OFFLINE. Verifies candidate caption fonts against the google/fonts repo licence folders
(ofl/ apache/ ufl/ listings fetched 2026-12-23 via GitHub git-trees API into research/gf_*.txt).
Writes reports/data/font_candidates.csv."""
import csv, re, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
lic = {}
for l, f in [("OFL-1.1", "gf_ofl.txt"), ("Apache-2.0", "gf_apache.txt"), ("UFL-1.0", "gf_ufl.txt")]:
    for d in (ROOT / "research" / f).read_text().split():
        lic[d] = l
G = {
"Indic script coverage (Noto + native designs)": "Noto Sans Devanagari|Noto Serif Devanagari|Noto Sans Bengali|Noto Serif Bengali|Noto Sans Gurmukhi|Noto Sans Gujarati|Noto Sans Oriya|Noto Sans Tamil|Noto Serif Tamil|Noto Sans Telugu|Noto Sans Kannada|Noto Sans Malayalam|Noto Nastaliq Urdu|Noto Naskh Arabic|Noto Sans Arabic|Hind|Hind Siliguri|Hind Madurai|Hind Guntur|Hind Vadodara|Mukta|Mukta Malar|Mukta Vaani|Baloo 2|Baloo Bhai 2|Baloo Bhaina 2|Baloo Chettan 2|Baloo Da 2|Baloo Paaji 2|Baloo Tamma 2|Baloo Tammudu 2|Baloo Thambi 2|Tiro Devanagari Hindi|Tiro Bangla|Tiro Gurmukhi|Tiro Kannada|Tiro Tamil|Tiro Telugu|Anek Devanagari|Anek Bangla|Anek Tamil|Anek Telugu|Anek Kannada|Anek Malayalam|Anek Gujarati|Anek Gurmukhi|Anek Odia|Yatra One|Rozha One|Kalam|Laila|Martel|Amita|Sahitya|Khand|Rajdhani|Gotu|Galada|Atma|Mina|Rasa|Mogra|Kavivanar|Catamaran|Meera Inimai|Pavanam|Arima|Gurajada|Ramabhadra|Mallanna|Tenali Ramakrishna|Suranna|Mandali|NTR|Gidugu|Akaya Kanadaka|Akaya Telivigala|Gayathri|Chilanka|Manjari|Lateef|Gulzar|Noto Sans Egyptian Hieroglyphs",
"Gen Z / bold display": "Anton|Bebas Neue|Archivo Black|Bricolage Grotesque|Syne|Space Grotesk|Unbounded|Rubik Mono One|Bungee|Bungee Shade|Righteous|Russo One|Lilita One|Titan One|Luckiest Guy|Bangers|Chewy|Fredoka|Dela Gothic One|Climate Crisis|Rubik Glitch|Rubik Bubbles|Sora|Big Shoulders Display|Tilt Warp|Nabla|Honk|Bagel Fat One|Shrikhand|Paytone One|Black Ops One|Silkscreen|Press Start 2P|VT323|Major Mono Display|Teko",
"Retro / ancient / old-world": "Cinzel|Cinzel Decorative|Uncial Antiqua|UnifrakturMaguntia|UnifrakturCook|Pirata One|IM Fell English|IM Fell DW Pica|Almendra|MedievalSharp|Metamorphous|Grenze Gotisch|Jacquard 24|Macondo|Cormorant Garamond|EB Garamond|Marcellus|Forum|Abril Fatface|Rye|Sancreek|Monoton|Bungee Inline|Limelight|Poiret One|Fascinate|Diplomata",
"Egyptian-inspired display (slab 'Egyptian' faces + temple-carving caps; hieroglyph ornaments)": "Alfa Slab One|Rokkitt|Arvo|Zilla Slab|Josefin Slab|Ultra|Bevan|Holtwood One SC|Marcellus SC|Aboreto|Philosopher|Federo|Cinzel|Noto Sans Egyptian Hieroglyphs",
"Handwritten / script": "Caveat|Caveat Brush|Patrick Hand|Indie Flower|Shadows Into Light|Permanent Marker|Rock Salt|Gloria Hallelujah|Homemade Apple|Dancing Script|Pacifico|Great Vibes|Satisfy|Sacramento|Allura|Alex Brush|Yellowtail|Kaushan Script|Marck Script|Nothing You Could Do|Reenie Beanie|Covered By Your Grace|Gochi Hand|Architects Daughter|Mynerve|Delicious Handrawn|Kalam|Amita",
"Editorial / serif": "Playfair Display|Instrument Serif|DM Serif Display|Fraunces|Libre Caslon Text|Libre Bodoni|Bodoni Moda|Lora|Merriweather|Newsreader|Source Serif 4|Literata|Crimson Pro|Spectral|Young Serif|Gloock",
"Clean sans (default / UI-safe)": "Inter|Geist|Manrope|DM Sans|Plus Jakarta Sans|Work Sans|Figtree|Onest|Montserrat|Poppins|Noto Sans|Roboto Flex|Atkinson Hyperlegible|Lexend|Outfit|Roboto",
"Mono / tech": "JetBrains Mono|Space Mono|IBM Plex Mono|Fira Code|Martian Mono",
}
rows, seen = [], set()
for g, names in G.items():
    for n in names.split("|"):
        slug = re.sub(r"[^a-z0-9]", "", n.lower())
        rows.append({"group": g, "family": n, "gf_dir": slug if slug in lic else "", "licence": lic.get(slug, "NOT FOUND in google/fonts"),
                     "duplicate_of_earlier_group": n in seen})
        seen.add(n)
out = ROOT / "reports/data/font_candidates.csv"
with open(out, "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=list(rows[0])); w.writeheader(); w.writerows(rows)
uniq = {r["family"]: r for r in rows}
found = [r for r in uniq.values() if r["gf_dir"]]
print("unique families", len(uniq), "found", len(found), "by licence", {l: sum(1 for r in found if r["licence"] == l) for l in set(lic.values())})
print("missing:", [r["family"] for r in uniq.values() if not r["gf_dir"]])
