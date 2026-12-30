#!/usr/bin/env python3
"""Over-conversion check: native words the annotators did NOT tag as English, romanized with and without the English
loanword layer. A change means Vaakya spelled an untagged word the English way. Some are annotator misses
(ట్యాక్సీలు "taxis"), some are real false hits; the list is printed for review.
Usage: cm_precision.py <manifest> <romanize_lines bin> <lang>"""
import json, subprocess, sys, collections
man, binp, lang = sys.argv[1:4]
words = []
for l in open(man):
    m = json.loads(l)
    tagged = {w for w, _ in m["en"]}
    words += [w for w in m["ref"].split() if w not in tagged]
inp = "\n".join(words) + "\n"
on = subprocess.run([binp, lang], input=inp, capture_output=True, text=True).stdout.split("\n")
off = subprocess.run([binp, lang, "--no-loanwords"], input=inp, capture_output=True, text=True).stdout.split("\n")
ch = collections.Counter((w, a, b) for w, a, b in zip(words, on, off) if a != b)
n = sum(ch.values())
print(f"{lang}: untagged words {len(words)}, spelled English {n} ({100*n/len(words):.2f}%)")
for (w, a, b), c in ch.most_common(30):
    print(f"  {w} -> {a} (plain {b}) x{c}")
