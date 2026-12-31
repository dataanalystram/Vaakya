# Caption styles research — 31 Dec 2026

For Vaakya (Rust renderer, JSON style specs). Tools used: web_search, web_fetch, curl to public GitHub/Google endpoints. No browser, no git clones. All pages read 31 Dec 2026 unless noted.
Legend: **[V]** verified from the source itself · **[I]** my inference · **[U]** unverified (search excerpt only / not opened).

---

## 1. FluxoCut (fluxocut.com)

### Fonts: 1,942 = the Google Fonts catalogue as of their July 2026 launch
- Homepage says "1,942 caption fonts · add your own" and "the whole Google library, plus your own brand font". [V] https://fluxocut.com
- Changelog, Web v1.0, 11 Jul 2026: "1,942 fonts plus your own font uploads". [V] http://fluxocut.com/changelog
- Their client bundle `https://fluxocut.com/_next/static/chunks/5376-fab7ad1b7b1ecaad.js` has a hard-coded list of font family names. It holds **exactly 1,942** names that match current Google Fonts families. The 19 GF families it lacks (Redaction ×7, Xmind, Kripa, Firjar, Isometra, Valley Sans, Tiny5 Duo, etc.) are the ones added after their launch. In today's GF metadata, exactly **1,942** families have `dateAdded` < 2026-07-11. [V] (count), [I] (that it is a frozen snapshot of the GF list from launch day).
- The homepage loads a featured set from the Google Fonts CSS2 API: Inter, Montserrat, Poppins, Anton, Bebas Neue, Oswald, Archivo Black, Rubik, Teko, Russo One, Luckiest Guy, Bangers, Kanit, Playfair Display, Space Mono, Open Sans, Instrument Sans, Alex Brush, Imperial Script, Fira Sans, Roboto, Shrikhand, Mea Culpa, Alfa Slab One, Birthstone, Allison, Mansalva, Great Vibes, Satisfy, Sofia Sans Extra Condensed, Goldman. [V] (homepage HTML `<link>`)
- The in-app font picker's featured list, from the bundle: Geist (default), Inter, Montserrat, Poppins, Anton, Bebas Neue, Oswald, Archivo Black, Rubik, Teko, Russo One, Luckiest Guy, Bangers, Chewy, Alex Brush, Imperial Script, Fira Sans, Shrikhand, Alfa Slab One, Mea Culpa, Birthstone, Goldman, Kanit, Instrument Serif, Playfair Display, JetBrains Mono, Space Mono. [V]

### Template / style names (reference only, we do not reuse these names)
- Homepage: "Browse all 65 styles", 21 shown plus "+44 more waiting in the app". [V]
  Shown on the homepage: Lyrical Pop (New), Center Script (New), Script Lessons (New), Hand Wiggle (New), Hand Underline (New), Red Signature (New), Glow Caps (New), Italic Glow (New), Mint Pop (New), Paper Tags (New), Ekdam, Kinetic Stack, Trio Lockup, Neon Script, Zyada, Magazine, Ink Flow, Editorial, Viral Minimalist, Script Duo (Popular), Pop Viral. [V]
- There is no public /templates page (404; /styles is also 404). The full list lives only in the app bundle. Names found in the bundle [V]: Zyada, Kinetic Stack, Ekdam, Pop Viral, Active Box, Italic Glow, Center Script, Script Lessons, Hand Wiggle, Hand Underline, Mint Pop, Paper Tags, Word Scatter, Letter Slide, Punch Line, Lyrical Pop, Slide Up Words, Word Fill, Bold Pop, Flux Glow, Shadow Fade, Pill Pop, Bold Punch, Karaoke, Minimal, Neon Night, Beast, Serif Story, Typewriter, Outline, Gradient, Spotlight, Chip, Clean, Impact, MrBeast, Hormozi, Read Along, TikTok. Plus families that have variants: Editorial, Magazine, Ink Flow, Neon Script, Trio Lockup, Script Duo, Red Signature, Glow Caps, Word Stairs, Slide Glow (and one more, prefix "Typo…"). Animation presets: Bounce up, Fade up/down, Scale + fade, Scale + rotation snap, Blur in up/down, Color slide in, Color bounce up/down, Characters, Characters snap, Characters snap + color, Type.
- No category taxonomy is exposed on their pages or in the bundle (no `category:` field). The only labels are New and Popular. [V]
- How the engine works (what we learned, no code copied) [V, from bundle structure]: CSS-like spec per template, with colour slots (text/accent/secondary), base/active/highlight blocks, entrance {kind: cut|fade|slide-up/down/left/right, durationMs, distanceEm, easing out|spring, blur}, charReveal, "lockup" layouts (3 rows with size multipliers such as [0.8, 2, 0.95], with the longest word put in the middle), autoHighlightLongest, lineZoom, gradient text through background-clip, and glow through stacked text-shadow. This is close to Vaakya's JSON spec model, so we are on the same track.
- Changelog features worth matching [V]: Shine (a continuous light sweep, adjustable colour/speed/width/intensity, on the line or the highlighted words only), per-word styling (font/colour/glow/shine/uppercase), Auto-fit to frame, the Reels safe-zone overlay, Glow, letter spacing, stroke, "Blend with video", Pop Viral auto-highlighting the longest word, plus new templates Punch Line (the last word pops big and gold), Word Stairs, Word Scatter, Slide Glow (By Word/By Letter/Altogether), Letter Slide.

---

## 2. Open-source caption-style sources

Licences were read from each repo's LICENSE file (GitHub `/license` endpoint download_url) on 31 Dec 2026.

| Source | Licence (LICENSE read) | Styles it has | Reuse? |
|---|---|---|---|
| quietcircuit-labs/caption-styles — https://github.com/quietcircuit-labs/caption-styles | MIT © 2026 quietcircuit-labs | 50 styles (51 files incl. index) in groups Everyday/Loud/Effects/Retro/Playful/Cinematic, each as an **.ass file** plus JS: highlight-pill, masked-rise, karaoke-fill, one-word, marker-swipe, side-bar, neon-sign, gold-foil, split-flap, typewriter, underline-draw, water-fill, word-stack, glitch, vhs, synthwave, block-3d, ransom-note, redacted, speech-bubble, text-message, caution-tape, on-fire, lyric-scroll, gravity-drop, etc. | **Yes**: code and the ASS files (keep the MIT notice). The best ASS/libass reference set found. |
| T3-Venture-Labs-Limited/popcaps — https://github.com/T3-Venture-Labs-Limited/popcaps | MIT © 2026 T3 Venture Labs | 15 **JSON presets** (`src/popcaps/engine/presets/`): bounce, boxed, clean, comic, glass, headline, karaoke, lowkey, marker, neon, punch, reveal, spotlight, sticker, subtitle. Fields: font, size (fraction of height), case, text/active/emphasis colour, outline, shadow, blur, box, max_words, max_chars, lines, enter, active_anim, active_scale, position. | **Yes**: the closest schema to ours; values can be ported (keep the notice). |
| ItisShikhar/captioncat — https://github.com/ItisShikhar/captioncat | MIT © 2026 Shikhar Srivastava | 36 presets (CaptionPreset.*: Punch, Karaoke, Impact, Clean, Banger, BreakingNews, Chic, GoldenTicket, HipHop, Imessage, IgSticker, IgTypewriter, Snapchat, TwitchClassic, Vintage, YoutubeClassic, …) as JSON, plus a Preset Studio. Skia renderer. | **Yes** for code/presets. Bundled font assets carry their own licences [U, not checked]. Several preset names are platform brand names, so don't copy names. |
| Fats403/remotion-captions-kit — https://github.com/Fats403/remotion-captions-kit | MIT © 2026 Brayden Blackwell | TikTokPage, PopHighlight, HighlightBox, Bounce, OneWord, PopIn, KaraokeFill, KineticSlam, PillKaraoke, WeightShift, NeonGlow, EditorialEmphasis; pagination logic; Noto fallbacks incl. Devanagari. | Kit code: **yes (MIT)**, but it runs on Remotion (see below). For us: **ideas plus a port of the pagination logic**. |
| neutral-Stage/remotion-captioneer — https://github.com/neutral-Stage/remotion-captioneer | MIT © 2026 Shuvo Roy | 14 animation styles (Word Highlight, Karaoke, Typewriter, Bounce, Wave, Glow, Erase, Pill, Flicker, Highlighter, Blur, Rainbow, Scale, Spotlight) and 23 presets (tiktok, podcast-clean, cinematic-gold, music-karaoke, education-highlighter, retro-flicker…). | Same as above: MIT, built on Remotion. **Ideas / port.** |
| muneebkhan08/Capite — https://github.com/muneebkhan08/Capite | MIT © 2026 Capite Contributors | 27 styles with hex colours in the README (e.g. White/Cyan #00FFFF, White/Crimson #DC2626, Cream #FEF9C3/Purple #A855F7, Off-white/Gold #D97706) and 7 motion engines. ASS export. | Code **yes**. Preset **names** use real creators' names, so **don't reuse names**. |
| aniruddhaadak80/OpenCaptions — https://github.com/aniruddhaadak80/OpenCaptions | MIT © 2026 Aniruddha Adak | 38 animated styles (3D, gradient, neon, karaoke box, highlighter, lower-third, typewriter, stamp, wave). Browser, Whisper. | **Yes** (MIT). |
| tmoroney/auto-subs — https://github.com/tmoroney/auto-subs | MIT © 2023 Tom Moroney (4.7k★) | DaVinci Resolve plugin with preset styles plus per-speaker styles. | Code **yes**. Optional MMS alignment weights are **CC BY-NC 4.0**: do not ship them commercially. |
| pt-svg/viral-captions-ass — https://github.com/pt-svg/viral-captions-ass | MIT (GitHub API) | ASS presets punch, pulse, mix, stack, glow, bar, news; safe-area fit (scales down to 60%) with an ffmpeg frame check. | **Yes**. Safe-area auto-fit is a good idea. |
| shrine2/AutoCaptions, gaffywakeel/caption-forge, tiagomaker/legendaai | MIT (GitHub API; LICENSE not opened) | 7 / few / 5 presets; caption-forge has good grouping rules (max words, max chars, silence breaks, no orphan word: 3+1 becomes 2+2). | Yes (MIT). caption-forge's grouping rules are worth adopting. |
| OpenCut-app/editor (formerly OpenCut) — https://github.com/OpenCut-app/editor | MIT © 2026 OpenCut | README does not mention caption presets. [U] whether it has any. | Code yes, but no caption-style value found. |
| francozanardi/tscaps — https://github.com/francozanardi/tscaps | **AGPL-3.0** | 50+ templates in 5 families (Modern, Magazine, Viral, Classic, Lab). | **Ideas only.** No code: AGPL would force us to open Vaakya's source. |
| remotion-dev/template-tiktok — https://github.com/remotion-dev/template-tiktok | No separate LICENSE; the README points to the **Remotion License** | TikTok-style word-highlight captions. | **Ideas only** for a commercial Rust product. The Remotion licence is free for individuals and companies with ≤3 employees; larger for-profits need a company licence; it disallows selling a derivative of Remotion. https://github.com/remotion-dev/remotion/blob/main/LICENSE.md |

Bottom line: quietcircuit (ASS) and popcaps (JSON) are the best MIT sources to port values from. Keep a THIRD_PARTY_NOTICES entry for any values or code we port. Don't use brand or person names (Hormozi, MrBeast, TikTok, IG, Snapchat).

---

## 3. What creators like in 2026 (short-form)

Evidence:
- Submagic counted caption fonts in its exports from 15 Oct to 14 Nov 2026: Montserrat 34.8% of videos (51.5% of creators), Arial 9.2%, Poppins 6.6%, Anton 6.0%, Gabarito 5.0%, Fira Sans Condensed 4.9%, Circular 3.5%, Inter Tight 2.5%, Instrument Serif 2.1%, Barlow 1.4%. Montserrat is inflated because it is Submagic's default. TikTok Sans has been free on Google Fonts since 2025 (Latin/Greek/Cyrillic only). [V] https://www.submagic.co/blog/best-font-for-subtitle
- Blitzcut "TikTok caption trends 2026" (Jun 2026). Rising: minimal bold, pill/box backgrounds, TikTok Sans, lowercase "quiet" captions. Saturated: the full Hormozi package. Out: shake on every word, static full sentences. [U] (search excerpt; the URL redirected to a different Blitzcut article when fetched) https://blitzcutai.com/blog/tiktok-caption-trends-2026
- The fetched Blitzcut page (updated 11 Nov 2026): word-by-word, white with black outline or yellow with black outline, lower-middle, one key word highlighted. [V] https://blitzcutai.com/blog/best-caption-style-tiktok
- Captions Bro's 12 styles with exact px for 1080×1920 (updated 30 Dec 2026), plus the BBC 9:16 line height of 3.9–4.5% and ~25 characters per line, and safe zones. [V] https://captionsbro.app/blog/caption-styles-guide
- FilmScribe viral spec table (fonts, px, outline, entrance ms). [V] https://filmscribe.ai/en/caption-styles/viral
- Hormozi-look specs from several guides: Montserrat Black/Anton, #FFD93D or green #4CFF5B, 8–10 px stroke, 1–3 words. [U] (search excerpts: ascynd.io, captiononreel.com, cliphi.com, sablate.com)
- A Reddit thread (r/ContentCreators, Apr 2026) names Komika Axis for MrBeast's look; that font is not OFL. Bangers is the free alternative. [U] (excerpt)
- Descript has Active/Future word styling and word-level animation (Jul 2026). Kapwing has 100+ presets. [U] (excerpts)

### Top-12 looks: generic specs for building our own originals
Sizes are for 1080×1920. Outline = % of font size. "Pos" = centre of the text, measured from the top. Our names are working names only.

| # | Look (working name) | Font (OFL on Google Fonts) | Colours | Outline/shadow | Highlight behaviour | Words/line | Animation |
|---|---|---|---|---|---|---|---|
| 1 | **Bold word-highlight** (the default) | Montserrat 900 or ExtraBold, UPPER | #FFFFFF; active gold #FFD114–#FFD93D | 9–10 px black (~10%); shadow 14% blur, 65% black | active word changes colour; optional scale 1.05–1.1 | 3 (max 16 chars), ≤2 lines | group pop 180–200 ms; pos 58–66% |
| 2 | **Moving pill / box** | Montserrat/Poppins 800, upper or normal | white text; pill #DB332E red or violet/yellow (black text on yellow #FFEB3B) | none, or 8 px | a rounded box glides to the active word (spring ~200 ms); radius 0.25em, padding 20–30% | 3 | pill slide, text static |
| 3 | **Karaoke fill** | Montserrat 800, normal case | upcoming words white at 60–100%; spoken words fill #FFD23F | 8% outline, 4% shadow | colour sweeps left to right across each word over its duration | 5–7, 2 lines | fade-in line |
| 4 | **One giant word** | Anton or Archivo Black, UPPER | white, or the keyword in lime #C6FF33 | 8 px plus soft shadow | n/a | 1 | stomp/pop 220 ms (scale 1.3 to 1.0, spring); 150–170 px; pos 55% |
| 5 | **Condensed caps + emphasis** | Anton 400 / Bebas Neue, UPPER | white; power word yellow or green #4CFF5B | 5–8 px | one keyword per phrase in colour plus 1.2–1.35× size | 3, 2 lines | slide-up 240 ms |
| 6 | **Boxed line (podcast)** | Inter/Poppins Bold, normal case | white on #0B0B12 at 62–82% | none | active word mint #8AFFC1 or none | 4–6, 2 lines | fade/slide 200 ms; 64–68 px |
| 7 | **Neon glow** | Montserrat ExtraBold / Kanit, upper | near-white text; glow cyan #00F2FF or magenta #FF4FD8 | glow radius 12–16% (stacked: 0.07em, 0.28em) | active word glow pulses or pops 1.08 | 2–3 | fade; dark footage only |
| 8 | **Comic pop** | Bangers / Luckiest Guy, UPPER | yellow #FFE01A plus white | 11–12 px black | highlight colour rotates each phrase | 2 | bounce-in with ±4–6° tilt, 220 ms; 96–136 px |
| 9 | **Typewriter** | JetBrains Mono / Space Mono | white; cursor in an accent colour | tight shadow | n/a | 1 phrase, left-aligned | per-character reveal, ~30–40 ms per character |
| 10 | **Editorial serif italic** | Instrument Serif / DM Serif Display / Playfair italic, lowercase | white | soft shadow only | keyword in italic or swapped to a script font | 3–4 | slow fade 300–400 ms; 92 px |
| 11 | **Quiet lowercase / minimal** (rising) | Poppins or Inter 600–700, lowercase | white; words not yet spoken dimmed to ~50% | soft shadow | weight shift (600 to 800) or dimming, no colour | 3–4 | fade 140–160 ms |
| 12 | **Gradient keyword / 3-row lockup** | heavy sans for the keyword plus a script font for the small rows | keyword in a vertical gradient (e.g. #FFD84D → #FB8B24 → #F25C05) plus glow | drop-shadow 0.05em | the longest word is put in a middle row at 1.5–2× size | 3 in 3 rows | rows slide in from alternate sides 300–360 ms; optional shine sweep |

Universal rules (cross-source consensus [V]): white plus black outline is the safest; one accent colour; 2–4 words; ≤2 lines; ≤~25 characters per line on 9:16; keep within the safe box 120 px from the left and 288 px from the top, 660×960 (Captions Bro); timing accuracy matters more than the font (Reddit dev thread [U]); don't animate every word. For Indic text, the font must cover the script. Noto Sans *script*, Mukta and Anek are the OFL options.

---

## 4. Google Fonts facts

- **Family count: 1,961** families in `https://fonts.google.com/metadata/fonts` (`familyMetadataList`), fetched 31 Dec 2026. The latest `dateAdded` is 2026-11-10 and the latest `lastModified` is 2026-12-10. Categories: Sans Serif 723, Display 474, Handwriting 359, Serif 354, Monospace 51. 212 are Noto. All are flagged `isOpenSource: true`. 21 have colour capabilities. [V]
- Indic coverage (families per subset) [V]: Devanagari 63, Telugu 27, Tamil 17, Gujarati 13, Kannada 11, Bengali 11, Gurmukhi 10, Malayalam 9, Oriya 6; Arabic (for Urdu) 59.
- **Licences** [V], from https://github.com/google/fonts README: the top-level directory is the licence. Directory counts in google/fonts `main` (31 Dec 2026): **ofl/ 2,025, apache/ 44, ufl/ 5** (Ubuntu fonts). That is 2,074 directories, more than the 1,961 served families; some directories are not served [I]. Most fonts are under SIL OFL 1.1, some carry a **Reserved Font Name**, which matters if we subset or modify and redistribute under the same name. `cc-by-sa/` holds only the knowledge base, not fonts. Every family directory has a LICENSE/OFL.txt file and a `METADATA.pb` (name, designer, license, category, date_added, fonts{filename, weight, style, post_script_name}, subsets, axes).
- **Machine-readable sources** [V]:
  1. `https://fonts.google.com/metadata/fonts`: JSON (~2.7 MB): family, category, subsets, axes, designers, popularity, dateAdded, isNoto. No file URLs.
  2. `https://github.com/google/fonts`: `{ofl|apache|ufl}/<lowercasefamilynospaces>/METADATA.pb` plus TTFs. Raw TTF example (returns 200): `https://raw.githubusercontent.com/google/fonts/main/ofl/montserrat/Montserrat%5Bwght%5D.ttf` (a variable font; the filename comes from METADATA.pb).
  3. **Per-family file list with gstatic TTF URLs:** `https://fonts.google.com/download/list?family=Anek%20Telugu`. It returns JSON with a `)]}'` XSSI prefix (strip the first line). `manifest.fileRefs[]` = {filename (incl. `static/...ttf`), url `https://fonts.gstatic.com/s/...ttf`}, and `manifest.files[]` includes the licence text. Undocumented, internal endpoint [I]: it could change.
  4. **CSS2 API with an old user agent gives TTF:** `curl -A "Wget/1.0" "https://fonts.googleapis.com/css2?family=Montserrat:wght@900"` returns `src: url(https://fonts.gstatic.com/s/montserrat/v31/....ttf) format('truetype')`. This is a supported public API, the easiest way to get one static weight per URL.
  5. Also available: the Developer API `https://www.googleapis.com/webfonts/v1/webfonts?key=…` (needs an API key, not tested) [U]; the whole repo as a zip, >1 GB (https://github.com/google/fonts/archive/main.zip); Fontsource npm packages.
- Recommendation [I]: build a fonts index from `metadata/fonts` (family, category, subsets). Resolve and download a family on demand with CSS2 (static weights) or download/list (all files). Cache the TTF and store the licence text from download/list or from the GitHub OFL.txt. Prefer the github raw path when we need the variable font.

---

## Sources (all read 31 Dec 2026)
- https://fluxocut.com · http://fluxocut.com/changelog · https://fluxocut.com/_next/static/chunks/5376-fab7ad1b7b1ecaad.js (names/counts only)
- https://fonts.google.com/metadata/fonts · https://raw.githubusercontent.com/google/fonts/main/README.md · https://api.github.com/repos/google/fonts/git/trees/main · https://raw.githubusercontent.com/google/fonts/main/ofl/montserrat/METADATA.pb · https://fonts.google.com/download/list?family=Anek%20Telugu · https://fonts.googleapis.com/css2?family=Montserrat:wght@900
- GitHub repos and LICENSE files listed in §2; https://github.com/remotion-dev/remotion/blob/main/LICENSE.md
- https://www.submagic.co/blog/best-font-for-subtitle · https://captionsbro.app/blog/caption-styles-guide · https://filmscribe.ai/en/caption-styles/viral · https://blitzcutai.com/blog/best-caption-style-tiktok
- Search excerpts only [U]: blitzcutai.com/blog/tiktok-caption-trends-2026, ascynd.io/en/blog/hormozi-captions, captiononreel.com/templates/hormozi-captions, cliphi.com/tools/hormozi-style-captions, reddit r/ContentCreators/1sogqh6, reddit r/NewTubers/1x8azeb, descript.com blog, kapwing.com resources.
