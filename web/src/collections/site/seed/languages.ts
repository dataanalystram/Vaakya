/** Programmatic language pages. Quality statements use ONLY measured numbers (reports/ASR_INDIC_NOTES.md,
 * reports/data/translit_eval_first_run.json); languages without a measurement say so. */
type S = { native: string; roman: string; english: string }
export type LangSeed = {
  slug: string
  headline: string
  language: string
  nativeName: string
  iso: string
  script: string
  mode: 'native' | 'roman' | 'both'
  intro: string
  samples: S[]
  asr?: string
  translit?: [number, number]
  extraFaq?: { question: string; answer: string }[]
  related: string[]
  /** World (non-Indian) language: native script only, accuracy not measured unless reports/ASR_QUALITY.md has a number. */
  world?: { countries: string; rtl?: boolean }
}

const NEW: Record<string, S> = {
  hi: { native: 'आज हम एक नया वीडियो बना रहे हैं', roman: 'aaj hum ek naya video bana rahe hain', english: "Today we're making a new video" },
  ta: { native: 'இன்னைக்கு ஒரு புது வீடியோ பண்றோம்', roman: 'innaikku oru pudhu video panrom', english: "Today we're making a new video" },
  te: { native: 'ఈ రోజు ఒక కొత్త వీడియో చేస్తున్నాం', roman: 'ee roju oka kotta video chestunnam', english: "Today we're making a new video" },
  bn: { native: 'আজ আমরা একটা নতুন ভিডিও বানাচ্ছি', roman: 'aaj amra ekta notun video banacchi', english: "Today we're making a new video" },
  mr: { native: 'आज आपण एक नवीन व्हिडिओ बनवतोय', roman: 'aaj aapan ek naveen video banavtoy', english: "Today we're making a new video" },
  gu: { native: 'આજે આપણે એક નવો વીડિયો બનાવીએ છીએ', roman: 'aaje aapne ek navo video banaviye chhiye', english: "Today we're making a new video" },
  kn: { native: 'ಇವತ್ತು ನಾವು ಒಂದು ಹೊಸ ವಿಡಿಯೋ ಮಾಡ್ತಿದ್ದೀವಿ', roman: 'ivattu naavu ondu hosa video maadtiddeevi', english: "Today we're making a new video" },
  ml: { native: 'ഇന്ന് നമ്മൾ ഒരു പുതിയ വീഡിയോ ചെയ്യുന്നു', roman: 'innu nammal oru puthiya video cheyyunnu', english: "Today we're making a new video" },
  pa: { native: 'ਅੱਜ ਅਸੀਂ ਇੱਕ ਨਵੀਂ ਵੀਡੀਓ ਬਣਾ ਰਹੇ ਹਾਂ', roman: 'ajj asin ikk navin video bana rahe haan', english: "Today we're making a new video" },
  or: { native: 'ଆଜି ଆମେ ଗୋଟିଏ ନୂଆ ଭିଡିଓ ବନାଉଛୁ', roman: 'aaji aame gotie nua video banauchhu', english: "Today we're making a new video" },
  ur: { native: 'آج ہم ایک نیا ویڈیو بنا رہے ہیں', roman: 'aaj hum ek naya video bana rahe hain', english: "Today we're making a new video" },
  as: { native: 'আজি এটা নতুন ভিডিঅ’', roman: 'aaji eta notun video', english: 'Today, a new video' },
  ne: { native: 'आज हामी एउटा नयाँ भिडियो बनाउँदैछौं', roman: 'aaja haami euta nayaan video banaundaichhaun', english: "Today we're making a new video" },
  sa: { native: 'अद्य वयं नूतनं चलचित्रं रचयामः', roman: 'adya vayam nutanam chalachitram rachayamah', english: 'Today we create a new video' },
}
const EASY: Record<string, S> = {
  hi: { native: 'ये ट्रिक सच में बहुत आसान है', roman: 'ye trick sach mein bahut aasaan hai', english: 'This trick is honestly very easy' },
  ta: { native: 'இது ரொம்ப ஈஸி', roman: 'idhu romba easy', english: 'This is really easy' },
  te: { native: 'ఇది చాలా సులభం', roman: 'idi chala sulabham', english: 'This is very easy' },
  bn: { native: 'এটা সত্যিই খুব সহজ', roman: 'eta sottii khub sohoj', english: 'This is honestly very easy' },
  mr: { native: 'हे खरंच खूप सोपं आहे', roman: 'he kharach khoop sopa aahe', english: 'This is honestly very easy' },
  gu: { native: 'આ ખરેખર ખૂબ સરળ છે', roman: 'aa kharekhar khub saral chhe', english: 'This is honestly very easy' },
  kn: { native: 'ಇದು ತುಂಬಾ ಸುಲಭ', roman: 'idu tumba sulabha', english: 'This is very easy' },
  ml: { native: 'ഇത് വളരെ എളുപ്പമാണ്', roman: 'ithu valare eluppamaanu', english: 'This is very easy' },
  pa: { native: 'ਇਹ ਸੱਚਮੁੱਚ ਬਹੁਤ ਸੌਖਾ ਹੈ', roman: 'ih sachmuch bahut saukha hai', english: 'This is honestly very easy' },
  or: { native: 'ଏହା ବହୁତ ସହଜ', roman: 'eha bahuta sahaja', english: 'This is very easy' },
  ur: { native: 'یہ واقعی بہت آسان ہے', roman: 'yeh waqai bahut aasaan hai', english: 'This is honestly very easy' },
  ne: { native: 'यो साँच्चै सजिलो छ', roman: 'yo saanchchai sajilo chha', english: 'This is honestly easy' },
}
const two = (c: string) => [NEW[c], EASY[c]].filter(Boolean)

const FLEURS = (wer: string, n: number, note = '') =>
  `In our first test of the speech model we plan to ship for Indian languages (IndicConformer, ${n} real recordings from the public FLEURS test set), word error rate was ${wer}${note}. That is a small sample; a larger human-recorded test is in progress.`

export const LANGS: LangSeed[] = [
  { slug: 'hindi-captions', headline: 'Hindi captions, in Devanagari or Hinglish', language: 'Hindi', nativeName: 'हिन्दी', iso: 'hi', script: 'Devanagari', mode: 'both', intro: 'Auto-captions for Hindi videos in Devanagari, in Roman Hinglish, or both from one transcription — then style, trim and export.', samples: two('hi'), asr: FLEURS('6.4%', 12), translit: [66, 70], related: ['hinglish-subtitles', 'marathi-captions', 'urdu-captions'] },
  { slug: 'hinglish-subtitles', headline: 'Hinglish subtitles that read the way people type', language: 'Hindi (Roman)', nativeName: 'Hinglish', iso: 'hi', script: 'Latin', mode: 'roman', intro: 'Hindi speech written in Roman letters — "aaj hum ek naya video bana rahe hain" — with English words left as English. Built for reels, shorts and talking-head videos.', samples: two('hi'), asr: FLEURS('6.4%', 12, ' (measured on the Devanagari text, before Roman conversion)'), translit: [66, 70], extraFaq: [{ question: 'Can I choose how Hinglish words are spelled?', answer: 'Yes. You can keep long vowels (aa, ee) or use the shorter style, and fix any word once — the fix sticks for that project.' }], related: ['hindi-captions', 'tanglish-subtitles'] },
  { slug: 'tamil-captions', headline: 'Tamil captions, in Tamil script or Tanglish', language: 'Tamil', nativeName: 'தமிழ்', iso: 'ta', script: 'Tamil', mode: 'both', intro: 'Caption Tamil videos in Tamil script, in Roman "Tanglish", or both at once — with styles that keep Tamil letters crisp at small sizes.', samples: two('ta'), asr: FLEURS('39.7%', 5, ' — one long clip repeats its sentence and inflates this number; we have not reviewed it by ear yet'), translit: [13, 14], related: ['tanglish-subtitles', 'malayalam-captions', 'telugu-captions'] },
  { slug: 'tanglish-subtitles', headline: 'Tanglish subtitles: Tamil in Roman letters', language: 'Tamil (Roman)', nativeName: 'Tanglish', iso: 'ta', script: 'Latin', mode: 'roman', intro: 'Tamil speech written the way it is texted — "innaikku oru pudhu video panrom" — so viewers who do not read Tamil script can follow along.', samples: two('ta'), translit: [13, 14], related: ['tamil-captions', 'hinglish-subtitles'] },
  { slug: 'telugu-captions', headline: 'Telugu captions, native or Roman', language: 'Telugu', nativeName: 'తెలుగు', iso: 'te', script: 'Telugu', mode: 'both', intro: 'Telugu auto-captions in Telugu script or Roman letters, timed word by word for short-form video.', samples: two('te'), asr: FLEURS('1.9%', 4), translit: [11, 11], related: ['kannada-captions', 'tamil-captions'] },
  { slug: 'bengali-captions', headline: 'Bengali captions in Bangla script or Roman', language: 'Bengali', nativeName: 'বাংলা', iso: 'bn', script: 'Bengali', mode: 'both', intro: 'Bangla captions for reels, vlogs and lessons — native script, Roman, or both in one export.', samples: two('bn'), asr: FLEURS('2.9%', 5), translit: [18, 20], related: ['assamese-captions', 'odia-captions'] },
  { slug: 'marathi-captions', headline: 'Marathi captions in Devanagari or Roman', language: 'Marathi', nativeName: 'मराठी', iso: 'mr', script: 'Devanagari', mode: 'both', intro: 'Marathi auto-captions in Devanagari or Roman letters, with the same styles and Auto Trim as every other language.', samples: two('mr'), asr: FLEURS('8.7%', 5), translit: [18, 20], related: ['hindi-captions', 'gujarati-captions'] },
  { slug: 'gujarati-captions', headline: 'Gujarati captions, native or Roman', language: 'Gujarati', nativeName: 'ગુજરાતી', iso: 'gu', script: 'Gujarati', mode: 'both', intro: 'Gujarati captions in Gujarati script or Roman letters for creators, shops and teachers.', samples: two('gu'), translit: [9, 12], related: ['marathi-captions', 'hindi-captions'] },
  { slug: 'kannada-captions', headline: 'Kannada captions in Kannada script or Roman', language: 'Kannada', nativeName: 'ಕನ್ನಡ', iso: 'kn', script: 'Kannada', mode: 'both', intro: 'Kannada auto-captions with clean line breaks and fonts that render every conjunct correctly.', samples: two('kn'), translit: [9, 9], related: ['telugu-captions', 'malayalam-captions'] },
  { slug: 'malayalam-captions', headline: 'Malayalam captions, native or Manglish', language: 'Malayalam', nativeName: 'മലയാളം', iso: 'ml', script: 'Malayalam', mode: 'both', intro: 'Malayalam captions in Malayalam script or Roman "Manglish", styled for vertical video.', samples: two('ml'), translit: [10, 10], related: ['tamil-captions', 'kannada-captions'] },
  { slug: 'punjabi-captions', headline: 'Punjabi captions in Gurmukhi or Roman', language: 'Punjabi', nativeName: 'ਪੰਜਾਬੀ', iso: 'pa', script: 'Gurmukhi', mode: 'both', intro: 'Punjabi captions in Gurmukhi or Roman letters — for music clips, vlogs and comedy.', samples: two('pa'), translit: [9, 13], related: ['hindi-captions', 'urdu-captions'] },
  { slug: 'odia-captions', headline: 'Odia captions, native or Roman', language: 'Odia', nativeName: 'ଓଡ଼ିଆ', iso: 'or', script: 'Odia', mode: 'both', intro: 'Odia captions in Odia script or Roman letters, with fonts checked for every Odia character.', samples: two('or'), translit: [6, 8], related: ['bengali-captions', 'assamese-captions'] },
  { slug: 'urdu-captions', headline: 'Urdu captions, right-to-left or Roman', language: 'Urdu', nativeName: 'اردو', iso: 'ur', script: 'Perso-Arabic', mode: 'both', intro: 'Urdu captions in right-to-left Nastaliq-style script or in Roman letters for wider audiences.', samples: two('ur'), translit: [19, 21], related: ['hindi-captions', 'punjabi-captions'] },
  { slug: 'assamese-captions', headline: 'Assamese captions, native or Roman', language: 'Assamese', nativeName: 'অসমীয়া', iso: 'as', script: 'Bengali–Assamese', mode: 'both', intro: 'Assamese captions in Assamese script or Roman letters.', samples: [NEW.as], related: ['bengali-captions', 'odia-captions'] },
  { slug: 'nepali-captions', headline: 'Nepali captions in Devanagari or Roman', language: 'Nepali', nativeName: 'नेपाली', iso: 'ne', script: 'Devanagari', mode: 'both', intro: 'Nepali captions in Devanagari or Roman letters, using the same tools as Hindi and Marathi.', samples: two('ne'), related: ['hindi-captions', 'marathi-captions'] },
  { slug: 'sanskrit-captions', headline: 'Sanskrit captions with readable Roman', language: 'Sanskrit', nativeName: 'संस्कृतम्', iso: 'sa', script: 'Devanagari', mode: 'both', intro: 'Sanskrit captions for chanting, lessons and talks — Devanagari with an easy-to-read Roman line underneath.', samples: [NEW.sa], related: ['hindi-captions', 'nepali-captions'] },
]

/** World languages for the largest non-Indian creator markets. reports/ASR_QUALITY.md (checked 2026-12-24) has NO
 * measured numbers for es/ar/pt/fr/id, so every page states accuracy is not measured yet. */
const W = (native: string, english: string): S => ({ native, roman: '', english })
export const WORLD_LANGS: LangSeed[] = [
  { slug: 'spanish-captions', headline: 'Spanish captions for reels, shorts and long videos', language: 'Spanish', nativeName: 'Español', iso: 'es', script: 'Latin', mode: 'native', intro: 'Auto-captions for Spanish videos — for creators in Mexico, Spain, the United States, Colombia, Argentina and everywhere else Spanish is spoken. Style, trim and export in 1080p.', samples: [W('Hoy vamos a hacer un video nuevo', "Today we're making a new video"), W('Este truco es muy fácil, de verdad', 'This trick is really easy, honestly')], related: ['portuguese-captions', 'french-captions'], world: { countries: 'Mexico, Spain, the United States, Colombia and Argentina' } },
  { slug: 'arabic-captions', headline: 'Arabic captions, right to left', language: 'Arabic', nativeName: 'العربية', iso: 'ar', script: 'Arabic', mode: 'native', intro: 'Auto-captions for Arabic videos, set right to left with fonts that join every letter correctly — for creators in Egypt, Saudi Arabia, the UAE, Morocco and across the Arab world.', samples: [W('اليوم سنصنع فيديو جديدًا', "Today we're making a new video"), W('هذه الحيلة سهلة جدًا فعلًا', 'This trick is honestly very easy')], related: ['urdu-captions', 'french-captions'], world: { countries: 'Egypt, Saudi Arabia, the UAE and Morocco', rtl: true } },
  { slug: 'portuguese-captions', headline: 'Portuguese captions for Brazil and Portugal', language: 'Portuguese', nativeName: 'Português', iso: 'pt', script: 'Latin', mode: 'native', intro: 'Auto-captions for Portuguese videos — Brazilian and European — with word-timed lines for vertical video and subtitle files for YouTube.', samples: [W('Hoje vamos fazer um vídeo novo', "Today we're making a new video"), W('Esse truque é muito fácil, sério', 'This trick is really easy, seriously')], related: ['spanish-captions', 'french-captions'], world: { countries: 'Brazil, Portugal, Angola and Mozambique' } },
  { slug: 'french-captions', headline: 'French captions, accents included', language: 'French', nativeName: 'Français', iso: 'fr', script: 'Latin', mode: 'native', intro: 'Auto-captions for French videos — for creators in France, Canada, Belgium, Switzerland and French-speaking Africa — with accents and French punctuation spacing kept intact.', samples: [W('Aujourd’hui, on fait une nouvelle vidéo', "Today we're making a new video"), W('Cette astuce est vraiment très simple', 'This trick is really very simple')], related: ['spanish-captions', 'portuguese-captions'], world: { countries: 'France, Canada, Belgium, Switzerland and West Africa' } },
  { slug: 'indonesian-captions', headline: 'Indonesian captions for everyday Bahasa', language: 'Indonesian', nativeName: 'Bahasa Indonesia', iso: 'id', script: 'Latin', mode: 'native', intro: 'Auto-captions for Indonesian videos, including the casual Bahasa people use on reels and shorts — styled, trimmed and exported in 1080p.', samples: [W('Hari ini kita bikin video baru', "Today we're making a new video"), W('Trik ini beneran gampang banget', 'This trick is honestly super easy')], related: ['spanish-captions', 'portuguese-captions'], world: { countries: 'Indonesia' } },
]
export const ALL_LANGS: LangSeed[] = [...LANGS, ...WORLD_LANGS]

export function qualityStatement(l: LangSeed): { statement: string; source: string } {
  if (l.world)
    return {
      statement: `Accuracy for ${l.language}: not measured yet. We have not run our own test on real ${l.language} recordings, so we do not publish a number. When we measure it, the result and its sample size will appear here.`,
      source: 'No Vaakya measurement yet (status checked December 2026).',
    }
  const parts: string[] = []
  parts.push(l.asr ?? `We have not yet measured speech-recognition accuracy for ${l.language} on real recordings. We will publish the number here when we have.`)
  if (l.translit) parts.push(`Roman spelling: our transliterator got ${l.translit[0]} of ${l.translit[1]} words exactly right on a small test set we wrote ourselves (not yet checked by native speakers).`)
  else parts.push(`Roman spelling for ${l.language} works but has no test set yet.`)
  return { statement: parts.join(' '), source: 'Vaakya internal measurements, December 2026 (FLEURS test set, CC-BY-4.0; self-authored transliteration set).' }
}

export function faqsFor(l: LangSeed) {
  if (l.world)
    return [
      { question: `How accurate are ${l.language} captions?`, answer: `We have not measured it yet, so we do not quote a number. Every caption can be edited before you export, and we will publish our measured accuracy for ${l.language} with its sample size once we have it.` },
      { question: `Which fonts work for ${l.language}?`, answer: `Every caption style has a font that covers ${l.script} letters${l.world.rtl ? ', laid out right to left' : ''}, and we check each style so no letter shows up as an empty box.` },
      { question: `Can I use a different AI just for ${l.language}?`, answer: `Yes. If you connect your own AI keys, you can pick a different provider for each language — for example one for ${l.language} and another for Hindi. See “Use your own AI”.` },
      { question: `How much does it cost to caption ${l.language} videos?`, answer: 'The free plan gives you 10 minutes every month at 1080p with no watermark. Paid plans start at ₹15 for a week. You can also connect your own AI key and use it without spending your minutes.' },
    ]
  const base = [
    { question: `Can I get ${l.language} captions in both scripts at once?`, answer: `Yes. One transcription gives you native script, Roman script, or both — for example as two subtitle files or two lines on screen. You only use your minutes once.` },
    { question: `Which fonts work for ${l.language}?`, answer: `Every caption style has a font that covers ${l.script} letters, and we check each style so no letter shows up as an empty box.` },
    { question: `How much does it cost to caption ${l.language} videos?`, answer: 'The free plan gives you 10 minutes every month at 1080p with no watermark. Paid plans start at ₹15 for a week. You can also connect your own AI key and use it without spending your minutes.' },
  ]
  return [...base, ...(l.extraFaq ?? [])]
}
