# Fonts & caption-style plan (Stage B input — planning only, no renderer code yet)

Requirement (user, 2026-12-23 03:53): 150–200 curated free/OFL fonts incl. Noto Indic for every script,
grouped (Gen Z, retro/ancient, Egyptian-inspired display, handwritten, editorial…), colour systems, and
**original** style names (no competitor names, colours or layouts — see CLEANROOM.md §2.1).

## 1. Candidate fonts — verified licences
- `reports/data/font_candidates.csv` lists **221 unique candidate families**, every one confirmed present in the
  google/fonts repository and assigned the licence of the folder it lives in (`ofl/` = SIL Open Font License 1.1,
  `apache/` = Apache-2.0). Listings fetched 2026-12-23 via the GitHub git-trees API
  (https://api.github.com/repos/google/fonts/git/trees/main → `research/gf_ofl.txt`, `gf_apache.txt`, `gf_ufl.txt`);
  checker: `scripts/check_fonts.py`.
- Result: **213 OFL-1.1, 8 Apache-2.0** (Chewy, Homemade Apple, Luckiest Guy, Permanent Marker, Rock Salt,
  Satisfy, Ultra, Yellowtail), **0 UFL, 0 not found.** The launch set trims this to ≤200 after a render test
  (tofu/conjunct check per script, Stage B).
- Licence notes: OFL fonts may be bundled, embedded and burned into video commercially; the font files may not be
  sold on their own and modified versions must not use the Reserved Font Name. Apache-2.0: keep the licence/NOTICE.
  Burned-in captions are images, so no licence travels with exported videos. Ship each font's licence file in the
  app's "third-party notices". Users' own uploaded fonts are their responsibility (ToS clause).

| group | candidates | notes |
|---|---|---|
| Indic script coverage | 83 | Noto Sans/Serif for Devanagari, Bengali(+Assamese), Gurmukhi, Gujarati, Oriya, Tamil, Telugu, Kannada, Malayalam; Noto Nastaliq Urdu + Noto Naskh Arabic + Lateef + Gulzar (Urdu/Sindhi); native designs: Hind ×5, Mukta ×3, Baloo 2 family ×9 (one per script), Tiro ×6, Anek ×9, plus Yatra One, Rozha One, Kalam, Laila, Martel, Galada, Atma, Mina, Rasa, Mogra, Kavivanar, Catamaran, Arima, Gurajada, Ramabhadra, Mallanna, Tenali Ramakrishna, Suranna, Mandali, NTR, Gidugu, Akaya ×2, Gayathri, Chilanka, Manjari … |
| Gen Z / bold display | 36 | Anton, Bebas Neue, Archivo Black, Bricolage Grotesque, Syne, Unbounded, Bungee (+Shade), Dela Gothic One, Climate Crisis, Rubik Glitch/Bubbles, Nabla (colour font), Honk, Bagel Fat One, Press Start 2P, Silkscreen, VT323 … |
| Retro / ancient | 27 | Cinzel (+Decorative), Uncial Antiqua, UnifrakturMaguntia/Cook, Pirata One, IM Fell, Almendra, MedievalSharp, Grenze Gotisch, Jacquard 24, Cormorant Garamond, EB Garamond, Limelight, Poiret One, Monoton … |
| Egyptian-inspired display | 14 | historical "Egyptian" slab serifs (Alfa Slab One, Rokkitt, Arvo, Zilla Slab, Josefin Slab, Ultra, Bevan, Holtwood One SC) + carved-caps (Marcellus SC, Aboreto, Federo, Cinzel); **Noto Sans Egyptian Hieroglyphs** (OFL) only as decorative ornaments/dividers, never as fake "text" |
| Handwritten / script | 28 | Caveat (+Brush), Patrick Hand, Permanent Marker, Rock Salt, Dancing Script, Pacifico, Great Vibes, Sacramento, Allura, Alex Brush, Yellowtail, Kaushan Script, Gochi Hand, Delicious Handrawn; Kalam/Amita for Devanagari handwriting |
| Editorial / serif | 16 | Playfair Display, Instrument Serif, DM Serif Display, Fraunces, Libre Caslon, Bodoni Moda, Newsreader, Source Serif 4, Literata, Young Serif, Gloock … |
| Clean sans (defaults) | 16 | Inter, Geist, Manrope, DM Sans, Plus Jakarta Sans, Figtree, Onest, Atkinson Hyperlegible (accessibility), Lexend, Noto Sans … |
| Mono / tech | 5 | JetBrains Mono, Space Mono, IBM Plex Mono, Fira Code, Martian Mono |

**Script fallback rule (must-have):** every style declares a Latin face + a per-script fallback chain
(e.g. Gen Z → Anton / Baloo 2-for-script / Noto Sans-for-script) so Roman, native and mixed captions never
render tofu. Stage B adds an automated "render every gold-set sentence in every style" tofu check.

## 2. Colour systems (original palettes, defined as tokens, not copied)
| system | idea | example tokens |
|---|---|---|
| Spectrum | per-word rainbow/gradient fill, hue rotates along the line | `spectrum.warm` (coral→amber→lime), `spectrum.cool` (cyan→violet) |
| Duotone | two-ink text + shadow pairs | `duo.ink-saffron`, `duo.teal-blush` |
| Neon | high-chroma fill + outer glow on dark | `neon.ultraviolet`, `neon.acid` |
| Earthy | terracotta, indigo dye, turmeric, khadi off-white — Indian craft dyes | `earth.terracotta`, `earth.indigo`, `earth.haldi` |
| Mono | white/black with tuned stroke for any footage | `mono.clean`, `mono.inverse` |
Each palette ships WCAG-contrast-checked active/inactive word colours and a safe stroke for bright footage.

## 3. Original style names (first draft; to be reviewed against CLEANROOM.md §2.1 do-not-use list)
Chai Break · Monsoon Ink · Auto-Rickshaw · Rangoli Pop · Night Bazaar · Filmi Title · Dhaba Board · Temple Caps ·
Reed Paper · Scarab Slab · Kolam Line · Haldi Glow · Indigo Dye · Neon Mela · Tiffin Box · Postcard 1975 ·
Old Telly · Typewriter Diary · Margin Notes · Chalkboard · Sticker Bomb · Glitch Bhai · Pixel Arcade ·
Headline Serif · Quiet Subtitle · Karaoke Lantern · Bounce Board · Spotlight Word · Duo Stack · Big Number
(Stage B designs ~65+ originals; names checked for collisions before release.)

## 4. Status
Planning only. Renderer, previews and the curated set are Stage B. NOT TESTED: glyph coverage / conjunct
shaping of each font with our Roman + native output.
