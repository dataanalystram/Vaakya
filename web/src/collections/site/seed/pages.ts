/** Original marketing copy for Vaakya (no competitor names, text or layouts — reports/CLEANROOM.md). */
import { md } from './lexical'
import { BYOK_FAQ } from './providers'

const L = (label: string, href: string, trackAs?: string, style = 'primary') => ({ label, href, trackAs, style })

const DEMO_LINES = [
  { language: 'Hindi', native: 'आज हम एक नया वीडियो बना रहे हैं', roman: 'aaj hum ek naya video bana rahe hain' },
  { language: 'Tamil', native: 'இன்னைக்கு ஒரு புது வீடியோ பண்றோம்', roman: 'innaikku oru pudhu video panrom' },
  { language: 'Bengali', native: 'আজ আমরা একটা নতুন ভিডিও বানাচ্ছি', roman: 'aaj amra ekta notun video banacchi' },
  { language: 'Telugu', native: 'ఈ రోజు ఒక కొత్త వీడియో చేస్తున్నాం', roman: 'ee roju oka kotta video chestunnam' },
  { language: 'Marathi', native: 'आज आपण एक नवीन व्हिडिओ बनवतोय', roman: 'aaj aapan ek naveen video banavtoy' },
]

export const METRICS = {
  blockType: 'metricsStrip',
  heading: 'Measured, not claimed',
  items: [
    { value: '15', label: 'Indian languages with Roman-script output', source: 'Transliteration rules shipped in the engine, incl. Sanskrit' },
    { value: '6.4%', label: 'Hindi word error rate, first test', source: 'IndicConformer on 12 FLEURS test recordings — small sample', measuredOn: '2026-12-23T00:00:00.000Z' },
    { value: '90.4%', label: 'Roman spelling exactly right', source: '208-word set we wrote; not yet native-checked', measuredOn: '2026-12-23T00:00:00.000Z' },
    { value: '10 min', label: 'free every month, 1080p, no watermark', source: 'Free plan' },
    { value: '—', label: 'Accuracy on our human-recorded Indic test set', source: 'Not measured yet — shown only in preview', isPlaceholder: true },
  ],
  footnote: 'Numbers come from our own test runs and are published with their sample size. On one synthetic Hindi clip another caption app still beats us today; we will update these as we measure more.',
}

const LANG_SHOWCASE = {
  blockType: 'languageShowcase',
  eyebrow: 'Languages',
  heading: 'Every script, and the way people actually type it',
  intro: 'One transcription gives you native script, Roman script, or both. Spellings follow how people write in comments and chats — and you can correct any word once.',
  languages: [
    { name: 'Hindi', code: 'hi', native: 'ये ट्रिक सच में बहुत आसान है', roman: 'ye trick sach mein bahut aasaan hai', href: '/languages/hindi-captions' },
    { name: 'Tamil', code: 'ta', native: 'இது ரொம்ப ஈஸி', roman: 'idhu romba easy', href: '/languages/tamil-captions' },
    { name: 'Telugu', code: 'te', native: 'ఇది చాలా సులభం', roman: 'idi chala sulabham', href: '/languages/telugu-captions' },
    { name: 'Bengali', code: 'bn', native: 'এটা সত্যিই খুব সহজ', roman: 'eta sottii khub sohoj', href: '/languages/bengali-captions' },
    { name: 'Malayalam', code: 'ml', native: 'ഇത് വളരെ എളുപ്പമാണ്', roman: 'ithu valare eluppamaanu', href: '/languages/malayalam-captions' },
    { name: 'Punjabi', code: 'pa', native: 'ਇਹ ਸੱਚਮੁੱਚ ਬਹੁਤ ਸੌਖਾ ਹੈ', roman: 'ih sachmuch bahut saukha hai', href: '/languages/punjabi-captions' },
  ],
  footnote: 'Also: Marathi, Gujarati, Kannada, Odia, Urdu, Assamese, Nepali and Sanskrit — plus English and other world languages.',
}

const STYLES = {
  blockType: 'styleGallery',
  eyebrow: 'Styles',
  heading: 'Caption looks with a point of view',
  intro: 'Original styles grouped by mood, each tested with every Indian script so no letter falls back to an empty box. Change any colour, font or animation — or start from scratch.',
  styles: [
    { name: 'Highlighter', group: 'Bold', look: 'marker', sample: 'this changed everything' },
    { name: 'Night market', group: 'Neon', look: 'neon', sample: 'abhi shuru karte hain' },
    { name: 'Monsoon', group: 'Duotone', look: 'duotone', sample: 'romba nalla irukku' },
    { name: 'Field notes', group: 'Editorial', look: 'typewriter', sample: 'step one, honestly' },
    { name: 'Terracotta', group: 'Earthy', look: 'earth', sample: 'slow mornings only' },
    { name: 'Hollow', group: 'Minimal', look: 'outline', sample: 'wait for it' },
    { name: 'Word chips', group: 'Playful', look: 'pill', sample: 'ek dum perfect' },
    { name: 'Prism', group: 'Spectrum', look: 'spectrum', sample: 'colour me loud' },
  ],
  footnote: 'Style names and designs are our own. Fonts are open-licence, including Noto for every Indian script.',
}

const HOME_FAQ = {
  blockType: 'faq',
  eyebrow: 'Questions',
  heading: 'Straight answers',
  items: [
    { question: 'What are “minutes”?', answer: 'Minutes are the length of video we process for you. Captions and Auto Trim use the same minutes, so there is one number to watch. There are no credits or tokens.' },
    { question: 'Is the free plan really free?', answer: 'Yes. You get 10 minutes every month, export in 1080p with no watermark, and download SRT and VTT subtitle files. No card needed.' },
    { question: 'Can I use Vaakya without paying for minutes at all?', answer: 'Yes — connect your own AI key (several have free allowances) or run a model on your own computer. Those jobs do not use your minutes.\n\nSee “Use your own AI” for step-by-step guides.' },
    { question: 'Is it more accurate than other caption apps?', answer: 'Not on everything yet, and we would rather say so. We publish our measured numbers with their sample sizes, including the test we currently lose. Our goal is to beat the best app on a human-recorded Indian-language test before we call ourselves the most accurate.' },
    { question: 'Does it work on my phone?', answer: 'Yes. The web app works in any modern mobile browser, and on iPhone you can add it to your home screen. The Android app is in testing.' },
    { question: 'What happens to my videos?', answer: 'They are used only to make your captions and edits, never sold, and deleted automatically after your plan’s retention period. You can delete anything sooner.' },
  ],
}

const FINAL_CTA = {
  blockType: 'cta',
  heading: 'Your next video, captioned in minutes.',
  body: 'Start free. No card, no watermark, no credits to decode.',
  primary: L('Start free', '/sign-up', 'cta_bottom_start_free'),
  secondary: L('See pricing', '/pricing', 'cta_bottom_pricing', 'secondary'),
  tone: 'ink',
}

export const HOME = {
  title: 'Home',
  slug: 'home',
  translationKey: 'home',
  meta: {
    title: 'Vaakya — captions for every Indian language, native or Roman',
    description: 'Auto-captions in Hindi, Tamil, Telugu, Bengali and 11 more Indian languages — native script, Hinglish-style Roman, or both. Styles, Auto Trim, 1080p free with no watermark.',
  },
  layout: [
    {
      blockType: 'hero',
      eyebrow: 'Captions · Auto Trim · Styles',
      heading: 'Captions that speak',
      headingAccent: 'your language.',
      subheading: 'Upload a video in Hindi, Tamil, Bengali or any of 15 Indian languages. Get word-timed captions in native script, Roman script, or both — styled, trimmed and ready to post.',
      primaryCta: L('Start free', '/sign-up', 'hero_start_free'),
      secondaryCta: L('See how it works', '#how-it-works', 'hero_how', 'secondary'),
      note: '10 free minutes every month · 1080p · no watermark',
      visual: 'caption-demo',
      demoLines: DEMO_LINES,
    },
    METRICS,
    {
      blockType: 'featureGrid',
      anchor: 'features',
      eyebrow: 'What you get',
      heading: 'Everything between “recorded” and “posted”',
      columns: '3',
      features: [
        { icon: 'script', title: 'Native, Roman or both', body: 'Hindi in Devanagari and Hinglish from the same job. Same for Tamil, Bengali, Telugu and the rest. Fix a spelling once and it sticks.' },
        { icon: 'captions', title: 'Word-timed captions', body: 'Lines break where people pause, stay readable at any speed, and never leave one lonely word on a line.' },
        { icon: 'trim', title: 'Auto Trim', body: 'Removes silences, “umm”, “matlab” and repeated takes. Every cut is reversible, and it uses the same minutes as captions.' },
        { icon: 'styles', title: 'Styles with character', body: 'Original looks — neon, duotone, editorial, earthy — tested with every Indian script. Make your own and save it.', href: '/features' },
        { icon: 'export', title: 'Export your way', body: 'MP4 up to 4K on higher plans, plus SRT, VTT, ASS and TXT subtitle files — free plan included.' },
        { icon: 'key', title: 'Use your own AI', body: 'Connect Groq, Gemini, Deepgram, Sarvam and more, or run a model on your own computer. Those jobs do not use your minutes.', badge: 'Free', href: '/use-your-own-ai' },
      ],
    },
    {
      blockType: 'steps',
      anchor: 'how-it-works',
      eyebrow: 'How it works',
      heading: 'Three steps. No timeline wrangling.',
      steps: [
        { title: 'Drop in your video', body: 'Upload from your phone or computer. Pick the language, or let us detect it.' },
        { title: 'Choose script and style', body: 'Native, Roman or both. Pick a look, tweak colours and fonts, trim the silences.' },
        { title: 'Export and post', body: 'Download the video with captions burned in, or just the subtitle files.' },
      ],
    },
    LANG_SHOWCASE,
    STYLES,
    {
      blockType: 'comparisonTable',
      eyebrow: 'Why Vaakya',
      heading: 'Fair by default',
      intro: 'What we changed after trying the caption apps creators use today.',
      columns: [{ label: 'Vaakya', highlight: true }, { label: 'Typical caption apps' }],
      rows: [
        { feature: 'Free tier', cells: [{ value: '10 min every month, 1080p, no watermark' }, { value: 'A few minutes, 720p, watermark' }] },
        { feature: 'Subtitle files (SRT/VTT) on free', cells: [{ value: 'yes' }, { value: 'no' }] },
        { feature: 'Native + Roman script in one job', cells: [{ value: 'yes' }, { value: 'One per job' }] },
        { feature: 'Captions and trimming', cells: [{ value: 'One minute allowance' }, { value: 'Separate allowances' }] },
        { feature: 'Signed in on more than one device', cells: [{ value: 'yes' }, { value: 'Often one on free' }] },
        { feature: 'Use your own AI key or a local model', cells: [{ value: 'yes' }, { value: 'no' }] },
        { feature: 'Speech processed by', cells: [{ value: 'Our own models by default' }, { value: 'Third-party AI services' }] },
      ],
      footnote: '“Typical caption apps” reflects public pricing pages and free-tier use of popular caption apps in December 2026. Features differ by app.',
    },
    HOME_FAQ,
    FINAL_CTA,
  ],
}

export const PRICING = {
  title: 'Pricing',
  slug: 'pricing',
  translationKey: 'pricing',
  meta: { title: 'Pricing — plans in minutes, from ₹0', description: 'Free 10 minutes every month with no watermark. 7-day passes from ₹15, monthly plans from ₹249, top-ups of 120 minutes for ₹49 that never expire. Captions and Auto Trim share one minute allowance.' },
  layout: [
    {
      blockType: 'hero',
      eyebrow: 'Pricing',
      heading: 'Pay for minutes.',
      headingAccent: 'Nothing to decode.',
      subheading: 'Every plan is a number of minutes. Captions and Auto Trim use the same minutes. Prices include GST.',
      primaryCta: L('Start free', '/sign-up', 'pricing_hero_start'),
      secondaryCta: L('Use your own AI instead', '/use-your-own-ai', 'pricing_hero_byok', 'secondary'),
      visual: 'none',
    },
    {
      blockType: 'pricingTable',
      eyebrow: 'Plans',
      heading: 'Pick what fits this month',
      show: 'all',
      ctaLabel: 'Choose plan',
      ctaHref: '/sign-up',
      byokNote: 'Prefer your own AI account? Connect a key from Groq, Google Gemini, Deepgram, ElevenLabs, AssemblyAI, Sarvam or OpenAI — or run a model on your own computer — and those jobs don’t use your minutes.',
      byokHref: '/use-your-own-ai',
      footnote: 'Web prices shown. Prices in the iOS and Android apps are higher because app stores take a fee. Unused minutes count towards an upgrade. Top-up minutes never expire.',
    },
    {
      blockType: 'faq',
      eyebrow: 'Billing questions',
      heading: 'About plans and minutes',
      items: [
        { question: 'How are minutes counted?', answer: 'By the length of audio we process, rounded up to the second. If a job fails on our side, the minutes come back automatically.' },
        { question: 'What if I run out?', answer: 'New captions stop the moment your minutes run out, so you are never charged for more than you bought. Buy a top-up (120 minutes for ₹49, never expires) or upgrade. Editing and exporting projects you already captioned keeps working.' },
        { question: 'What is Best accuracy?', answer: 'An optional premium transcription engine for tricky audio. Each minute of audio uses 2 minutes from your plan.' },
        { question: 'Can I cancel any time?', answer: 'Yes. You keep your plan until the end of the period you paid for.' },
        { question: 'Why do app prices differ?', answer: 'Apple and Google take a fee on purchases made in their apps. The web price is always the lowest.' },
        { question: 'Can I use it free forever?', answer: 'Yes: the free plan renews every month, and jobs on your own AI key or a local model don’t use minutes at all (up to a fair-use limit).' },
      ],
    },
    FINAL_CTA,
  ],
}

export const FEATURES = {
  title: 'Features',
  slug: 'features',
  translationKey: 'features',
  meta: { title: 'Features — captions, Auto Trim, styles and export', description: 'Native and Roman captions in 15 Indian languages, captions behind you, Auto Trim, 172 caption styles, 1,956 fonts, music with ducking, editor plugins and every export format you need.' },
  layout: [
    {
      blockType: 'hero',
      eyebrow: 'Features',
      heading: 'Built for how India',
      headingAccent: 'actually talks.',
      subheading: 'Mixed languages, two scripts, fast cuts. Here is everything Vaakya does — and what is still on the way.',
      primaryCta: L('Try it free', '/sign-up', 'features_hero_start'),
      visual: 'none',
    },
    {
      blockType: 'featureGrid',
      eyebrow: 'Captions',
      heading: 'Captions that respect the language',
      columns: '3',
      features: [
        { icon: 'languages', title: '15 Indian languages + English', body: 'Hindi, Bengali, Marathi, Telugu, Tamil, Gujarati, Kannada, Malayalam, Punjabi, Odia, Urdu, Assamese, Nepali, Sindhi and Sanskrit, plus English and other world languages.' },
        { icon: 'script', title: 'Two scripts, one job', body: 'Export a native-script file and a Roman file together, or show both lines on screen.' },
        { icon: 'captions', title: 'Readable by design', body: 'Set characters per line, lines per caption and reading speed. Lines are balanced and break at natural pauses.' },
        { icon: 'privacy', title: 'Script guard', body: 'If a result comes back in the wrong script, we retry and warn you instead of shipping gibberish.' },
        { icon: 'help', title: 'Help that stays out of the way', body: 'A short tour you can skip, and a “Show me” button that explains any tool in one line.' },
        { icon: 'search', title: 'Search everything', body: 'Find any tool, style or font by typing. No hunting through menus.' },
        { icon: 'captions', title: 'Captions behind you', body: 'Words pass behind the person on screen, like a magazine cover. One switch at export.' },
        { icon: 'languages', title: 'English words stay English', body: 'In Telugish and Hinglish captions, words like “video” and “office” keep their English spelling.' },
        { icon: 'privacy', title: 'Best accuracy, when you need it', body: 'Switch on a premium transcription engine for noisy or fast audio. It uses 2 minutes per minute of audio.' },
      ],
    },
    {
      blockType: 'featureGrid',
      eyebrow: 'Editing',
      heading: 'An editor that does not need a tutorial',
      columns: '3',
      features: [
        { icon: 'trim', title: 'Auto Trim', body: 'Silences, fillers (including Indian ones like “matlab” and “basically”) and repeated takes removed — every cut reversible.' },
        { icon: 'timeline', title: 'Multi-track timeline', body: 'Video, audio, music, text and caption tracks. Split, trim, speed, volume, fades and ducking.' },
        { icon: 'music', title: 'Music', body: 'Add royalty-free tracks from the built-in library or upload your own; voices duck automatically.' },
        { icon: 'styles', title: '172 styles, 1,956 fonts', body: 'Anime, funny, kids, world, premium, neon, editorial and more, plus the whole Google Fonts library and every Indian script. Move captions anywhere, change colours, add a shine. Upload your own brand font too.' },
        { icon: 'export', title: 'Premiere Pro, After Effects and DaVinci Resolve', body: 'Bring your Vaakya captions straight into your editor with our plugins.', badge: 'Beta' },
        { icon: 'mcp', title: 'Edit with your AI assistant', body: 'Connect Claude or any MCP-compatible assistant to edit your projects by chatting.', badge: 'Beta' },
        { icon: 'devices', title: 'Any screen', body: 'Use it in the browser on phone or desktop and stay signed in on more than one device. On iPhone, add it to your home screen. The Android app is in testing.' },
      ],
    },
    {
      blockType: 'featureGrid',
      eyebrow: 'Export & storage',
      heading: 'Take your work anywhere',
      columns: '2',
      features: [
        { icon: 'export', title: 'Every format', body: 'MP4, MOV and WebM; SRT, VTT, ASS and TXT subtitles; captions-only video with transparency for other editors; audio-only.' },
        { icon: 'cloud', title: 'Cloud projects', body: 'Projects sync across devices with storage set by your plan. Big uploads resume if your connection drops.' },
      ],
    },
    FINAL_CTA,
  ],
}

export const BYOK = {
  title: 'Use your own AI',
  slug: 'use-your-own-ai',
  translationKey: 'use-your-own-ai',
  breadcrumbLabel: 'Use your own AI',
  meta: { title: 'Use Vaakya free with your own AI key or a local model', description: 'Connect Groq, Google Gemini, Deepgram, ElevenLabs, AssemblyAI, Sarvam or OpenAI — or run Ollama on your computer — and caption videos without spending Vaakya minutes. Step-by-step guides.' },
  layout: [
    {
      blockType: 'hero',
      eyebrow: 'Bring your own key',
      heading: 'Use Vaakya free',
      headingAccent: 'with your own AI.',
      subheading: 'Already have an account with an AI company — or happy to make a free one? Connect it to Vaakya and caption videos without using your minutes. Or keep everything on your own computer.',
      primaryCta: L('Start free', '/sign-up', 'byok_hero_start'),
      secondaryCta: L('Pick a provider', '#providers', 'byok_hero_pick', 'secondary'),
      note: 'Jobs on your own key don’t use your Vaakya minutes. The provider bills you directly.',
      visual: 'none',
    },
    {
      blockType: 'steps',
      eyebrow: 'How it works',
      heading: 'Four steps, about two minutes',
      steps: [
        { title: 'Pick a provider', body: 'Choose one below. Several have free allowances.' },
        { title: 'Make a key', body: 'Sign in on their website and create an “API key” — a long password for apps.' },
        { title: 'Paste it in Vaakya', body: 'Settings → Use your own AI. We check the key and store it encrypted.' },
        { title: 'Caption as usual', body: 'Pick your provider when you start a job. Your minutes stay untouched.' },
      ],
    },
    { blockType: 'providerDirectory', anchor: 'providers', eyebrow: 'Cloud', heading: 'Use a key from an AI company', intro: 'Free allowances are set by each company and change often — we show what their own pages said when we last checked.', kind: 'cloud', showSteps: true },
    { blockType: 'providerDirectory', anchor: 'local', eyebrow: 'On your computer', heading: 'Or keep it all on your machine', intro: 'Free, private and offline. Speed depends on your computer.', kind: 'local', showSteps: true },
    {
      blockType: 'featureGrid',
      anchor: 'switch-ai-per-language',
      eyebrow: 'Switch AI per language',
      heading: 'A different AI for each language — switch any time',
      intro: 'No single AI is best at everything. Once your keys are connected, choose which one handles each language or task, and change it whenever you like.',
      columns: '3',
      features: [
        { icon: 'languages', title: 'Pick per language', body: 'For example: one provider for Hindi and Hinglish, another for Tamil, a third for English or Spanish.' },
        { icon: 'key', title: 'Pick per task', body: 'Use one AI for captions and another for translation or voice — each job uses the provider you chose for it.' },
        { icon: 'speed', title: 'Switch instantly', body: 'Change the choice in the Language & AI switcher and the next job uses it. No re-setup, no new key needed.' },
      ],
    },
    { blockType: 'faq', eyebrow: 'Questions', heading: 'Using your own AI, explained', items: BYOK_FAQ },
    FINAL_CTA,
  ],
}

export const HOME_HI = {
  title: 'होम',
  slug: 'home',
  locale: 'hi',
  translationKey: 'home',
  meta: { title: 'Vaakya — हर भारतीय भाषा में कैप्शन', description: 'हिंदी, तमिल, तेलुगु, बांग्ला और 11 और भारतीय भाषाओं में ऑटो-कैप्शन — अपनी लिपि में, रोमन (Hinglish) में, या दोनों में। हर महीने 10 मिनट मुफ़्त।' },
  layout: [
    {
      blockType: 'hero',
      eyebrow: 'कैप्शन · ऑटो ट्रिम · स्टाइल',
      heading: 'कैप्शन, जो बोलें',
      headingAccent: 'आपकी भाषा।',
      subheading: 'हिंदी, तमिल, बांग्ला या 15 भारतीय भाषाओं में से किसी में भी वीडियो डालिए। शब्द-दर-शब्द टाइम किए गए कैप्शन पाइए — अपनी लिपि में, रोमन में, या दोनों में।',
      primaryCta: L('मुफ़्त शुरू करें', '/sign-up', 'hi_hero_start_free'),
      secondaryCta: L('कीमतें देखें', '/pricing', 'hi_hero_pricing', 'secondary'),
      note: 'हर महीने 10 मिनट मुफ़्त · 1080p · कोई वॉटरमार्क नहीं',
      visual: 'caption-demo',
      demoLines: DEMO_LINES,
    },
    {
      blockType: 'featureGrid',
      heading: 'रिकॉर्ड से पोस्ट तक, सब कुछ',
      columns: '3',
      features: [
        { icon: 'script', title: 'देवनागरी, Hinglish या दोनों', body: 'एक ही काम से दोनों लिपियाँ। किसी शब्द की स्पेलिंग एक बार ठीक करें, वह याद रहेगी।' },
        { icon: 'trim', title: 'ऑटो ट्रिम', body: 'चुप्पी, “umm”, “matlab” और दोहराए गए टेक अपने-आप हटें — हर कट वापस लिया जा सकता है।' },
        { icon: 'key', title: 'अपनी AI key से मुफ़्त', body: 'अपनी key जोड़ें या अपने कंप्यूटर पर मॉडल चलाएँ — आपके मिनट खर्च नहीं होंगे।', href: '/use-your-own-ai' },
      ],
    },
    { blockType: 'cta', heading: 'अगला वीडियो, मिनटों में कैप्शन के साथ।', body: 'मुफ़्त शुरू करें। कोई कार्ड नहीं, कोई वॉटरमार्क नहीं।', primary: L('मुफ़्त शुरू करें', '/sign-up', 'hi_cta_start'), tone: 'ink' },
  ],
}

export const POSTS = [
  {
    title: 'Hinglish, Tanglish and the Roman-script problem',
    slug: 'hinglish-tanglish-roman-script',
    excerpt: 'Most Indians read their language in two scripts. Why captions should too — and why “just transliterate it” is harder than it sounds.',
    category: 'languages',
    publishedAt: '2026-12-23T09:00:00.000Z',
    content: md(`
Scroll through the comments on any Indian creator’s reel and you will see it: Hindi written in English letters, Tamil written in English letters, sometimes in the same sentence as English itself. For a lot of viewers, that is the most natural way to read their own language on a phone.

## Two scripts, one audience
A Devanagari caption looks beautiful and is exactly right for many viewers. For others — younger audiences, people who grew up in another state, the diaspora — "aaj hum ek naya video bana rahe hain" is faster to read than आज हम एक नया वीडियो बना रहे हैं. Creators should not have to choose.

## Why it is harder than it sounds
Textbook transliteration schemes are precise but nobody types "āja hama" in a chat. People write **aaj hum**. They keep English words as English: "video", not "vīḍiyo". They shorten vowels some of the time and not others. A good Roman caption has to follow those habits, not a standard.

## What we do
- Transcribe once, then produce native script and Roman script from the same words, so timings match exactly.
- Follow everyday spelling, keep English loanwords in English, and let you fix a word once for the whole project.
- Publish how often our spelling is exactly right on a test set — today 90.4% of 208 words, on a set we wrote ourselves. Native speakers will check it next.

If you make videos in more than one script, try both side by side and tell us which words look wrong. That list is how this gets better.
`),
  },
  {
    title: 'How we measure caption accuracy — including where we lose',
    slug: 'how-we-measure-caption-accuracy',
    excerpt: 'Word error rate, sample sizes and why we publish a test we currently lose.',
    category: 'engineering',
    publishedAt: '2026-12-23T10:00:00.000Z',
    content: md(`
"99% accurate" means nothing without three things: what was measured, on which audio, and how much of it. Here is how we report accuracy, so you can judge the numbers on our site.

## Word error rate
We count the words a system gets wrong — substituted, missing or extra — and divide by the number of words that were actually said. Lower is better. 5% means about one mistake in twenty words.

## Sample size matters
Our first Hindi number, 6.4%, comes from 12 recordings in a public test set. That is a useful early signal, not a guarantee. We always print the sample size next to the number.

## Where we lose today
On one synthetic Hindi clip, another caption app produced a perfect Roman transcript while our best model got many words wrong. We publish that result because it tells us exactly what to fix: speech models trained for Indian languages, and a test set recorded by real people.

## What comes next
- A larger, human-recorded test set across Indian languages.
- Native-speaker checks of our Roman spellings.
- Updating the numbers on this site whenever we measure again.
`),
  },
]

export const CHANGELOG = [
  {
    title: 'Captions behind you, 172 styles, 1,956 fonts and editor plugins',
    version: '0.3.0',
    date: 'Thu 2026-12-31 1:00 AM GMT (UTC+00:00)',
    tags: ['new'],
    summary: 'Captions that pass behind the speaker, five new style groups, the full Google Fonts library, Telugish and Hinglish that keep English words in English, and plugins for Premiere Pro, After Effects and DaVinci Resolve.',
    body: md(`
- Captions behind you: words pass behind the person on screen (MP4 export).
- 38 new styles in Anime, Funny, Kids, World and Premium groups, plus shine, stair and scatter animations.
- Customize any style: move captions up or down, change size, text colour, highlight colour and outline.
- The whole Google Fonts library: 1,956 fonts, downloaded the first time you use one.
- Telugish and Hinglish captions keep English words in English spelling.
- Best accuracy: an optional premium transcription engine at 2 minutes per minute of audio.
- Reels and Shorts safe-zone guide in the editor.
- Plugins for Premiere Pro, After Effects and DaVinci Resolve (beta).
`),
  },
  {
    title: 'Caption styles, fonts and the public website',
    version: '0.2.0',
    date: '2026-12-23T22:00:00.000Z',
    tags: ['new'],
    summary: 'A style renderer with original caption styles tested against every Indian script, a curated open-licence font library, and this website.',
    body: md(`
- Original caption styles in mood groups, each checked so no Indian-script letter falls back to an empty box.
- Open-licence font library, including Noto fonts for every Indian script.
- Exports with transparency for use in other editors.
- This website, with pages for every supported Indian language.
`),
  },
  {
    title: 'Engine foundations',
    version: '0.1.0',
    date: '2026-12-23T04:00:00.000Z',
    tags: ['new'],
    summary: 'Speech recognition, Roman-script output for 15 Indian languages, readable caption line-breaking, Auto Trim and subtitle exports.',
    body: md(`
- Roman-script output for 15 Indian languages, including Sanskrit.
- Caption line-breaking by characters per line, reading speed and natural pauses.
- Auto Trim for silences, fillers and repeated takes, with reversible cuts.
- SRT, VTT, ASS and JSON exports.
`),
  },
]
