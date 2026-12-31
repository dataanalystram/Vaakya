"""Build fonts/catalog.json: every Google Fonts family (OFL / Apache / UFL) as FontDb entries that the engine
downloads on first use from github.com/google/fonts (pinned commit). Launch-pack families (fonts/manifest.json)
are skipped; they ship on disk.

  python3 scripts/build_font_catalog.py <git-tree.json> <fonts.google.com-metadata.json> <commit-sha>
"""
import json, re, sys, os
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
tree, meta, sha = json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), sys.argv[3]
LIC = {"ofl": "OFL-1.1", "apache": "Apache-2.0", "ufl": "UFL-1.0"}
SCRIPT = {"latin": "Latin", "latin-ext": "Latin", "cyrillic": "Cyrillic", "greek": "Greek", "vietnamese": "Vietnamese",
          "devanagari": "Devanagari", "bengali": "Bengali", "tamil": "Tamil", "telugu": "Telugu", "kannada": "Kannada",
          "malayalam": "Malayalam", "gujarati": "Gujarati", "gurmukhi": "Gurmukhi", "oriya": "Oriya", "arabic": "Arabic",
          "hebrew": "Hebrew", "thai": "Thai", "japanese": "Japanese", "korean": "Korean", "chinese-simplified": "Chinese",
          "chinese-traditional": "Chinese", "sinhala": "Sinhala", "khmer": "Khmer", "ol-chiki": "Ol Chiki"}
CAT = {"Sans Serif": "sans_serif", "Serif": "serif", "Display": "display", "Handwriting": "handwriting", "Monospace": "monospace"}
key = lambda s: re.sub(r"[^a-z0-9]", "", s.lower())
have = {key(f["family"]) for f in json.load(open(f"{ROOT}/fonts/manifest.json"))["families"]}
files = {}
for x in tree["tree"]:
    p = x["path"]
    if p.endswith(".ttf") and p.split("/")[0] in LIC and p.count("/") == 2:
        files.setdefault(p.rsplit("/", 1)[0], []).append((p, x.get("size", 0)))
WEIGHT = {"thin": 100, "extralight": 200, "light": 300, "regular": 400, "medium": 500, "semibold": 600, "bold": 700, "extrabold": 800, "black": 900}
def parse(fn):
    stem = fn.rsplit("/", 1)[1][:-4]
    var = "[" in stem
    style = "italic" if "italic" in stem.lower() else "normal"
    sub = stem.split("-", 1)[1].lower().replace("italic", "") if "-" in stem else ""
    return var, style, WEIGHT.get(sub or "regular", 400)
out = []
for fam in meta["familyMetadataList"]:
    name = fam["family"]
    if key(name) in have or not fam.get("isOpenSource", True):
        continue
    d = next((dd for lic in LIC for dd in [f"{lic}/{key(name)}"] if dd in files), None)
    if not d:
        continue
    fl = []
    for p, size in sorted(files[d]):
        var, style, w = parse(p)
        fl.append({"file": f"gf/{p}", "weight": w, "style": style, "bytes": size})
    if any("[" in f["file"] for f in fl):  # variable files cover every weight; drop the statics
        fl = [f for f in fl if "[" in f["file"]]
    weights = sorted({int(k.rstrip("i")) for k in fam["fonts"]}) or [400]
    scripts = sorted({SCRIPT[s] for s in fam.get("subsets", []) if s in SCRIPT})
    out.append({"id": f"gf-{key(name)}", "family": name, "group": "Google Fonts library", "category": CAT.get(fam.get("category"), "display"),
                "designer": ", ".join(fam.get("designers") or []), "licence": LIC[d.split("/")[0]], "licence_file": "",
                "scripts": scripts or ["Latin"], "variable": any("[" in f["file"] for f in fl), "weight_range": [weights[0], weights[-1]],
                "files": fl, "source": f"https://raw.githubusercontent.com/google/fonts/{sha}/", "popularity": fam.get("popularity", 9999)})
out.sort(key=lambda f: f["popularity"])
json.dump({"generated_from": f"github.com/google/fonts@{sha} + fonts.google.com/metadata/fonts", "families": out},
          open(f"{ROOT}/fonts/catalog.json", "w"), ensure_ascii=False, separators=(",", ":"))
print(len(out), "catalog families;", len(have), "on disk")
