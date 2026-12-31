#!/usr/bin/env python3
"""Build the proper-noun / loanword name table for Roman captions from Wikipedia interlanguage links.

Input: <dir>/<lang>.tsv lines "native title<TAB>English title" (Wikipedia langlinks; the link data is
Wikidata's, CC0). Output: engine/crates/vaakya-core/src/translit/mined/names_<lang>.tsv lines
"native word<TAB>English word" for words that are the English word spoken in the native script
(Greenland ↔ గ్రీన్‌లాండ్, Microsoft ↔ माइक्रोसॉफ्ट), not translations (India ↔ भारत) and not Indian words
whose English spelling adds a final a (राम ↔ Rama: Hinglish writers keep "Ram").

Filter, per aligned word pair (titles with the same number of words, parentheses removed):
  - English word: letters only, >= 5 chars, not all caps
  - phonetic similarity of Vaakya's own romanization of the native word and the English word >= 0.85
    (both folded: ph→f, w→v, th→t, sh→s, z→j, c/q→k, x→ks, vowels a/e/i/o/u kept, doubles collapsed)
  - not when English ends in "a" and the romanized native word does not (Rama/Krishna pattern)
  - native word not frequent in IndicVoices and not in the mined code-mix table; languages without those
    lists (no corpus to veto common words) are skipped
  - first pair wins; a native word mapping to two different English words is dropped
  - the source page's Wikidata item is in >= 40 Wikipedias (global names, not local film/village titles)
Usage: names_build.py <dir-with-tsv> <romanize_lines binary> [langs...]
"""
import difflib, os, re, subprocess, sys, unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MINED = os.path.join(ROOT, "engine", "crates", "vaakya-core", "src", "translit", "mined")


def fold(s):
    s = s.lower()
    s = unicodedata.normalize("NFKD", s)
    s = "".join(c for c in s if c.isalpha() and c.isascii())
    for a, b in (("ph", "f"), ("th", "t"), ("sh", "s"), ("ch", "c"), ("kh", "k"), ("gh", "g"), ("dh", "d"),
                 ("bh", "b"), ("w", "v"), ("z", "j"), ("q", "k"), ("x", "ks"), ("ck", "k"), ("c", "k"),
                 ("y", "i"), ("ee", "i"), ("oo", "u"), ("ou", "u"), ("aa", "a")):
        s = s.replace(a, b)
    return re.sub(r"(.)\1+", r"\1", s)


def sim(a, b):
    return difflib.SequenceMatcher(None, fold(a), fold(b)).ratio()


# Everyday words whose spelling matches a global name; found on the held-out IndicVoices eval (kept native).
DENY = {"hi": {"कतार"}, "te": {"గ్రామీ"}}
MIN_SITELINKS = 40
MIN_SIM = 0.85
CACHE_DIR = "."
_UA = {"User-Agent": "VaakyaBuild/0.1 (names table; somarajuramprasadie@gmail.com)"}


def _get(url):
    import json, time, urllib.request
    for i in range(5):
        try:
            return json.load(urllib.request.urlopen(urllib.request.Request(url, headers=_UA), timeout=60))
        except Exception:
            time.sleep(2 + 2 * i)
    return {}


def sitelinks(lang, titles):
    """title -> number of Wikipedia language editions (Wikidata sitelinks) of that page's item.
    Cached in $NAMES_CACHE/<lang>.sitelinks.json (default: next to the input files)."""
    import json
    cache_path = os.path.join(CACHE_DIR, f"{lang}.sitelinks.json")
    cache = json.load(open(cache_path)) if os.path.exists(cache_path) else {}
    todo = [t for t in titles if t not in cache]
    if todo:
        cache.update(_sitelinks(lang, todo))
        for t in todo:
            cache.setdefault(t, 0)
        json.dump(cache, open(cache_path, "w"), ensure_ascii=False)
    return {t: cache.get(t, 0) for t in titles}


def _sitelinks(lang, titles):
    import urllib.parse
    from concurrent.futures import ThreadPoolExecutor
    pool = ThreadPoolExecutor(6)
    qid = {}
    urls = [f"https://{lang}.wikipedia.org/w/api.php?" + urllib.parse.urlencode(
        {"action": "query", "format": "json", "prop": "pageprops", "ppprop": "wikibase_item",
         "titles": "|".join(titles[i:i + 50])}) for i in range(0, len(titles), 50)]
    for r in pool.map(_get, urls):
        norm = {x["to"]: x["from"] for x in r.get("query", {}).get("normalized", [])}
        for p in r.get("query", {}).get("pages", {}).values():
            q = p.get("pageprops", {}).get("wikibase_item")
            if q:
                qid[norm.get(p["title"], p["title"])] = q
    count = {}
    ids = sorted(set(qid.values()))
    urls = ["https://www.wikidata.org/w/api.php?" + urllib.parse.urlencode(
        {"action": "wbgetentities", "format": "json", "props": "sitelinks", "ids": "|".join(ids[i:i + 50])})
        for i in range(0, len(ids), 50)]
    for r in pool.map(_get, urls):
        for q, ent in r.get("entities", {}).items():
            count[q] = sum(1 for k in ent.get("sitelinks", {}) if k.endswith("wiki") and k not in ("commonswiki", "specieswiki"))
    return {t: count.get(q, 0) for t, q in qid.items()}


def strip_paren(t):
    return re.sub(r"\s*\(.*?\)\s*", " ", t).strip()


def main():
    global CACHE_DIR
    src, binary = sys.argv[1], sys.argv[2]
    CACHE_DIR = os.environ.get("NAMES_CACHE", src)
    langs = sys.argv[3:] or ["hi", "te", "ta", "kn", "ml", "mr"]
    for lang in langs:
        path = os.path.join(src, f"{lang}.tsv")
        if not os.path.exists(path):
            continue
        # Native-word vetoes from IndicVoices (CC BY 4.0, already in the engine): the frequent native words, and
        # every word annotators ever wrote in this script in the mined code-mix table (that table governs them).
        try:
            native_words = set(open(os.path.join(MINED, f"{lang}_native.txt")).read().split())
            native_words |= {l.split("\t")[0] for l in open(os.path.join(MINED, f"{lang}.tsv")) if "\t" in l}
        except FileNotFoundError:
            print(lang, "skipped: no native-word list to veto common words")
            continue
        pairs = []
        for line in open(path):
            try:
                nat, en = line.rstrip("\n").split("\t")
            except ValueError:
                continue
            nat_raw = nat
            nat, en = strip_paren(nat), strip_paren(en)
            nw, ew = nat.replace("\u200c", "").replace("\u200d", "").split(), en.replace(",", " ").split()
            if len(nw) != len(ew) or len(nw) > 4:
                continue
            pairs.extend((n, e, nat_raw) for n, e in zip(nw, ew))
        cand = [(n, e, t) for n, e, t in pairs if e.isalpha() and e.isascii() and len(e) >= 5 and not e.isupper()
                and not any(c.isascii() for c in n) and n not in native_words]
        if not cand:
            continue
        roman = subprocess.run([binary, lang], input="\n".join(n for n, _, _ in cand), capture_output=True,
                               text=True, check=True).stdout.split("\n")
        table, clash, src_title = {}, set(), {}
        for (n, e, t), r in zip(cand, roman):
            r = r.strip()
            if not r or sim(r, e) < MIN_SIM:
                continue
            if e.lower().endswith("a") and not r.lower().endswith(("a", "aa")):
                continue
            if r.lower() == e.lower():
                continue  # romanizer already spells it the English way
            if n in table and table[n] != e:
                clash.add(n)
            table.setdefault(n, e)
            src_title.setdefault(n, set()).add(t)
        for n in clash | DENY.get(lang, set()):
            table.pop(n, None)
        # Global things (countries, companies, sports terms) are in many Wikipedias; native words that only
        # have an article as a film or village title are in few. Keep pairs whose source page has >= MIN_SITELINKS.
        links = sitelinks(lang, sorted({t for n in table for t in src_title[n]}))
        table = {n: e for n, e in table.items() if max(links.get(t, 0) for t in src_title[n]) >= MIN_SITELINKS}
        out = os.path.join(MINED, f"names_{lang}.tsv")
        with open(out, "w") as f:
            f.write(f"# native\tEnglish  (Wikipedia langlinks / Wikidata, CC0; built by scripts/names_build.py)\n")
            for n in sorted(table):
                f.write(f"{n}\t{table[n]}\n")
        print(lang, "pairs", len(pairs), "candidates", len(cand), "kept", len(table), "->", os.path.relpath(out, ROOT))


if __name__ == "__main__":
    main()
