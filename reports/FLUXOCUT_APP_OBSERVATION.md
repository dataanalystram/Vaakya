# FluxoCut (fluxocut.com) — competitive product review notes

Session: fresh browser, 2026-12-23 (Europe/Dublin). Account: somrajulaxmanprasad101@gmail.com (email code sign-in; no Google button used).

## Homepage (https://fluxocut.com/)
- Title: "FluxoCut: Hinglish, Telugish & Roman Caption Generator | 82 Languages"
- Nav: fluxoCut home, Languages, Templates, Auto Trim, Pricing, Plugins, Creators (earn) BETA, theme toggle, Log in, **Start free** (-> https://fluxocut.com/app)
- Hero: "The only captioning tool you always needed." / "14 Indian languages. 68 international. One tool." Rated 4.5/5, "Trusted by 50K+ users".
- Claims: 82 languages supported; 14 Indian languages (native script or Roman); **1,942 caption fonts** ("whole Google library, plus your own brand font"); **65 caption styles** ("Browse all 65 styles"); word-level timing ("every word lands on the millisecond it's spoken"); export "Video or .srt"; 3 editor plugins (Premiere Pro, After Effects, DaVinci Resolve), free, Windows & macOS.
- Named template styles on homepage: Lyrical Pop, Center Script, Script Lessons, Hand Wiggle, Hand Underline, Red Signature, Glow Caps, Italic Glow, Mint Pop, Paper Tags (all NEW), Ekdam, Kinetic Stack, Trio Lockup, Neon Script, Zyada, Magazine, Ink Flow, Editorial, Viral Minimalist, Script Duo (POPULAR), Pop Viral + "+44 more waiting in the app."
- Auto Trim marketing: cuts silences/dead air, fillers and stumbles (um, uh, matlab), false starts and repeated takes; "Every cut shown. One click restores." Example 4:12 raw -> 2:47 after Auto Trim. Caveat: "Auto Trim works from speech... No spoken words in the file? Then it won't guess."
- Analytics-consent dialog on first load: "PRIVACY FIRST — Can we use anonymous analytics…"; buttons **Allow** / **No thanks** (no dark pattern; dismissed with No thanks).

## Sign-in screen (reached via "Start free" -> https://fluxocut.com/login?next=%2Fapp)
- Left panel: "Get Started with Us" + 3 steps: 1 Log in with your email, 2 Start a project, 3 Caption & cut.
- Right panel heading "Welcome to fluxoCut". Sign-in options shown (screenshot taken):
  1. **Google** button (with Google G logo)
  2. divider "OR"
  3. **Email** label + email text field (placeholder "eg. arjun@gmail.com") + **Send Login Code** button (disabled until a valid email is entered)
  4. Fine print: "By continuing you agree to our terms and privacy policy."
- So it is NOT Google-only: an email / magic-code (OTP) path exists. Google button was NOT clicked.
- After Send Login Code -> heading "**Check Your Inbox**", "We emailed a 6-digit code to <email>. It expires in a few minutes." 6-digit single code field (placeholder 123456), **Verify & Continue** (disabled until filled), **Resend code** (disabled, counts down "Resend code in 59s"), "← Change email".
- Code arrives by email (no magic link observed). Sign-in succeeded and landed on https://fluxocut.com/app (title "Projects · FluxoCut").
- Note: the vault's previously saved login held "somarajulaxmanprasad101@gmail.com" (extra "a"); the user corrected it to somrajulaxmanprasad101@gmail.com, which FluxoCut accepted.

## Dashboard / Projects (https://fluxocut.com/app)
- First-load modal: "**Device limit reached** — Your plan allows **1 device/sessions**. Remove one below to use FluxoCut here, or upgrade for more seats." Shows "6 removes left this month", a listed session ("Chrome · macOS", "active 9m ago") with a **Remove** button, and link "Need more devices? See plans" -> /pricing. Removed the stale session to continue; dialog closed and dashboard became usable.
- Header: fluxoCut logo + "PROJECTS" label; right side: **Affiliate** button, chat/report-a-problem button, theme toggle, account avatar. No other nav items inside the app (single-screen projects hub).
- Main drop zone card: "Free plan" tag, cloud icon, "Drop your media, start generating." / "Video or audio. Captions and Auto Trim inside." + green "**+ New project**" button.
- Stat cards (2x2): **PROJECTS ON DEVICE: 0**, **FOOTAGE IN REEL: —**, **CAPTION TIME LEFT: 2 min**, **YOUR PLAN: Free**.
- "YOUR PROJECTS" section, empty state: "Nothing here yet — drop your first video above."
- Footer note: "All your captions, media and project data are stored locally on this device. Deleting the media or clearing browser storage removes your projects — export anything you want to keep." (local-first storage; no cloud project storage)
- Free tier allowance observed: **2 minutes** of caption time (8.5 s Hindi clip is well inside it).

## New project flow (2 steps, in-app dialog)
- Step 1 of 2 "Pick your video": drop zone "Drop a video or audio file, or click to browse" — "MP4 · MOV · WebM · MP3 · WAV · up to 2 GB".
- Step 2 of 2 "Frame & background": first-frame preview; aspect buttons **9:16** (Reels · Shorts · TikTok, default selected), **Original** (Keep source ratio), **1:1** (Square feed posts), **4:5** (Instagram feed), **16:9** (YouTube · landscape); background ColorWell + hex field (#0b0b0d) + Copy hex; note "This can be edited afterwards — nothing to worry about."; Back / Create project.
- Project created instantly → URL https://fluxocut.com/app/p/dcfabb95-df9a-4375-a8e2-82f6a2bc9baa (project id; local project, no cloud URL).

## Editor layout (project screen)
- Top bar: Back to projects, editable Project title (hindi_test_clip), "Free plan" tag, **Caption usage** button, Report a problem, theme toggle, frame pop-up button (9:16), **Player right** (moves player to right, full height), **Export**, **Account**.
- Left rail tabs: **Media · Text · Auto Trim · Silence**.
- Center: preview stage (Video + 2 canvas layers), under-stage buttons: **Original**, **Auto-trimmed** (disabled until Auto Trim), **Behind subject** (needs caption layers selected), **Text tracking** (+ options), **Camera tracking** ("Pan the video to follow a face — click Camera tracking, then click a face in the preview" + options), Zoom preview out/in with % readout, **Rule-of-thirds grid**, **Safe zone** ("Reels caption safe zone").
- Right dock (when a clip is selected): **Transform** panel with Reset; sliders SCALE, WIDTH, HEIGHT, X POSITION, Y POSITION, ROTATE, OPACITY, CROP (TOP/RIGHT/BOTTOM/LEFT) and QUICK FIT (Fit frame / Fill frame). Note: "The frame stays fixed — the media moves inside it."
- Right dock (when caption layer selected): **Templates** and **Text** tabs.
  - Templates: "APPLY TO: All / Selected", **Presets** (save this look as a preset, or apply a saved one), searchable grid ("Search templates…", "Show favorites only"), each card shows a live preview of the words, template name and its animation; a per-template animation dropdown appears under cards (e.g. None, Smooth Fade, Slide Up, Pop, Slide Right, Basic). Caption: "Pick now — it applies the moment captions are generated."
  - Template inventory found in editor: 66 template buttons listed, incl. None, Lyrical Pop, Center Script, Script Lessons, Hand Wiggle, Hand Underline, Red Signature, Glow Caps, Italic Glow, Mint Pop, Paper Tags, Ekdam, Kinetic Stack, Trio Lockup, Neon Script, Zyada, Magazine, Ink Flow, Editorial, Viral Minimalist, Script Duo, Pop Viral, Active Box, Typo Stairs, Word Stairs, Word Scatter, Slide Glow By Word, Letter Slide, Punch Line, Bounce up, Fade up, Fade down, Scale + fade, Scale + rotation snap, Blur in up, Blur in down, Color slide in, Color bounce up, Color bounce down, Characters, Characters snap, Characters snap + color, Type, Slide Up Words, Word Fill, Bold Pop, Flux Glow, Shadow Fade, Pill Pop, Bold Punch, Karaoke, Minimal, Neon Night, Beast, Serif Story, Typewriter, Outline, Gradient, Spotlight, Chip, Clean, Impact, MrBeast, Hormozi, Read Along, TikTok. (Marketing says 65 styles; editor list includes a "None" option, so 65 real styles + None.)
- Timeline: time readout 00:00.0 / 00:08.51 (shows selected layer, "VIDEO LAYER"), Jump to start / Play / Jump to end, timeline zoom slider + Zoom out/in, Fit, **Fill gaps** ("extend every caption to meet the next one", appears once captions exist), lanes **V1** (with eye control: "Hide video layer — captions on background color") and **A1** (waveform), caption lane under it, Undo/Redo, **Split at playhead (S)**, **Delete selection (Del)**; shortcut legend "SHIFT+CLICK / DRAG = MULTI-SELECT · S SPLIT · DEL · CTRL+Z/Y · HOME/END".
- Editor tour on first open: 6-step coachmark tour ("1/6 Your stage — What you see here is exactly what exports…", "2/6 The timeline — Trim, split and scrub. The eye on the V1 lane hides the video layer for captions-on-colour exports."), with Skip tour / Next.

## Text tab: language + caption generation
- Panel header "Text"; after selecting the V1 clip: "Layer 1 · hindi_test_clip." and "9s will be transcribed".
- **SPOKEN LANGUAGE**: combo box, default "Auto detect"; "Indian" filter switch (Indian languages only). Full list = Auto detect + **82 languages**: Indian (14) Hindi, Telugu, Tamil, Kannada, Malayalam, Bengali, Marathi, Gujarati, Punjabi, Odia, Assamese, Urdu, Nepali, Sindhi; international (68) English, Spanish, French, German, Italian, Portuguese, Dutch, Russian, Ukrainian, Polish, Turkish, Arabic, Persian, Hebrew, Chinese (Mandarin), Cantonese, Japanese, Korean, Indonesian, Malay, Filipino, Vietnamese, Thai, Khmer, Burmese, Lao, Swahili, Hausa, Yoruba, Igbo, Amharic, Greek, Czech, Slovak, Hungarian, Romanian, Bulgarian, Serbian, Croatian, Bosnian, Slovenian, Macedonian, Albanian, Danish, Swedish, Norwegian, Finnish, Estonian, Latvian, Lithuanian, Icelandic, Irish, Welsh, Catalan, Galician, Basque, Azerbaijani, Kazakh, Kyrgyz, Uzbek, Mongolian, Armenian, Georgian, Belarusian, Afrikaans, Javanese, Cebuano, Māori.
- **CAPTION OUTPUT**: three toggles — **Native**, **Roman (abc)** (disabled until an Indian source language is chosen; relabels to **Hinglish** when Hindi is selected), **Translate**.
- Generate button ("Generate captions"); privacy note: "Audio is processed securely and deleted right after processing. On iPhone/iPad we also keep a 48-hour copy of your video so it can be restored if Safari clears its storage."
- Generation ran in two stages on the Free plan: "Transcribing…" → "Transliterating 1/1…" (Roman/Hinglish output needs a second pass). No charge; free balance was 2 min, clip is 9 s.

## Generated captions (exact text + word timings)
- Caption panel: "Captions", meta line "**5 lines · hin · roman**", Captions on/off switch, tab group "Captions view" with tabs **Edit captions** / **Settings**, and a **Select words** button (word-level selection mode).
- Caption lines and listed timings (line → per-word buttons):
  1. 0:00 → 0:00 — "Namaste" / "doston,"
  2. 0:01 → 0:01 — "aaj" / "hum" / "ek" / "naya"
  3. 0:01 → 0:03 — "video" / "bana" / "rahe" / "hain."
  4. 0:03 → 0:04 — "to" / "chaliye" / "shuru" / "karte" / "hain"
  5. 0:05 → 0:06 — "matlab" / "ye" / "bahut" / "pasand" / "hai"
- Full Hinglish (Roman-script) transcript: "Namaste doston, aaj hum ek naya video bana rahe hain. to chaliye shuru karte hain matlab ye bahut pasand hai"
- Timeline shows 5 caption blocks on a captions lane beneath V1 (A1 shows the audio waveform). Each word is its own selectable button → word-level timing/editing.

## Captions panel — "Edit captions" tab
- Header "Captions" + on/off switch; meta "5 lines · hin · roman"; tab group **Captions view**: **Edit captions** / **Settings**.
- **Select words** button toggles word-selection mode (becomes "Selecting words (1)" with a **Clear** button). Each caption line is a card showing "1 · 0:00 → 0:00" etc., and every word is an individually clickable button → per-word selection for styling. Selecting a word in a card also highlights it in the preview.
- Footer of panel: "LAYER 1 · HINDI_TEST_CLIP. · 9S" and **Generate for selected layer** (re-transcribe).

## Captions panel — "Settings" tab
- **Max words per caption** stepper (Fewer/More words) — default 6 (line-length control; no explicit character-limit control found).
- **Intelligent captions** switch (on by default).
- **Caption delay** slider with All / Selected scope and "0 ms" readout.
- **Reset to original** ("Remove every manual split and delay, back to the plain max-words-per-caption grouping"), **Regenerate captions** (re-transcribe selected layer).
- Timeline toolbar gains **Fill gaps** ("extend every caption to meet the next one") once captions exist; caption blocks appear on their own lane under V1.

## Right dock — Text styling panel (captions selected)
- APPLY TO: **All** / **Selected layers** / **Selected words (1)**; **Auto-fit** ("Shrink any caption that's spilling outside the frame back down to fit"), **Reset** (to template default), **Presets** (save/apply). Hint: "Editing ALL captions — every layer, every export."
- **FONT** button (opens font picker), **SIZE** 100%, **WEIGHT** (AUTO, slider 700), **X** 4, **Y** 70 (position sliders), **LINE SPACING** 1.30, **WORD SPACING** 4PX, **LETTER SPACING** 0.00EM.
- **COLORS**: BASE (#ffffff), HIGHLIGHT / ACTIVE (#22c55e), each with ColorWell + hex field + Copy hex.
- Effect switches: **UPPERCASE (ABC)**, **CAPITALISE (ABC)**, **DROP SHADOW**, **GLOW**, **STROKE**, **VIRAL BLEND**, **SHINE**.
- **HIGHLIGHTED WORDS** group: COLOR (#22c55e), **PILL BACKGROUND** switch, SIZE 110%, WEIGHT AUTO, VIRAL BLEND, SHINE.
- Word highlight behaviour: template "Karaoke" colours the currently-spoken word in the HIGHLIGHT/ACTIVE colour (#22c55e) — visible in preview at 0:04.1 ("to chaliye **shuru** karte hain" with shuru green) and mirrored in the caption card.

## Font picker
- Search field "Search 1,900+ Google Fonts…"; groups **YOUR FONTS** (empty; labelled "Week Pass+" — uploading your own font is a paid/week-pass feature), **FEATURED** (Geist (default), Inter, Montserrat, Poppins, Anton, Bebas Neue, Oswald, Archivo Black, Rubik, Teko, Russo One, Luckiest Guy, Bangers, Chewy, Alex Brush, Imperial Script, Fira Sans, Shrikhand, Alfa Slab One, Mea Culpa, Birthstone, Goldman, Kanit, Instrument Serif, Playfair Display, JetBrains Mono, Space Mono), **POPULAR ON GOOGLE FONTS** (Roboto, Raleway, Work Sans, DM Sans, Outfit, Sora, Alfa Slab One, Satisfy, each with its category), **ALL FONTS (1,942)** list. Every font has a Favorite (heart) control.
- In-app feedback prompt appeared: "How is Fluxocut working for so far? Let us know!" with 1–5 stars, optional text, Send feedback, and a "Close without sharing?" confirm (Keep writing / Yes, close). No paywall in the way.

## image_url from the result
- Projects · FluxoCut: https://lh3.googleusercontent.com/a/ACg8ocJw088t-5eCqwVoRY_0L6VoK41A_PZ743AnwQVtrmF65iSPdA=s96-c
- https://lh3.googleusercontent.com/a/ACg8ocJw088t-5eCqwVoRY_0L6VoK41A_PZ743AnwQVtrmF65iSPdA=s96-c
