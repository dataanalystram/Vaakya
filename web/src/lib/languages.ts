/**
 * Languages offered in the app (upload language picker, Language & AI switcher).
 * `indic` = covered by the built-in Indic engine (engine vaakya-core translit::Lang / IndicConformer);
 * everything else is a "world" language served by the built-in general engine (Whisper) or the
 * user's own provider. Groups match engine/crates/vaakya-providers/src/routing.rs (indic / world / *).
 */
export type Lang = { code: string; name: string; native: string; group: 'indic' | 'world'; roman: boolean }

const L = (code: string, name: string, native: string, group: 'indic' | 'world', roman = group === 'indic'): Lang => ({ code, name, native, group, roman })

export const LANGUAGES: Lang[] = [
  // Indian languages (built-in Indic engine; Roman via Vaakya transliterator)
  L('hi', 'Hindi', 'हिन्दी', 'indic'),
  L('bn', 'Bengali', 'বাংলা', 'indic'),
  L('ta', 'Tamil', 'தமிழ்', 'indic'),
  L('te', 'Telugu', 'తెలుగు', 'indic'),
  L('mr', 'Marathi', 'मराठी', 'indic'),
  L('gu', 'Gujarati', 'ગુજરાતી', 'indic'),
  L('kn', 'Kannada', 'ಕನ್ನಡ', 'indic'),
  L('ml', 'Malayalam', 'മലയാളം', 'indic'),
  L('pa', 'Punjabi', 'ਪੰਜਾਬੀ', 'indic'),
  L('or', 'Odia', 'ଓଡ଼ିଆ', 'indic'),
  L('as', 'Assamese', 'অসমীয়া', 'indic'),
  L('ur', 'Urdu', 'اردو', 'indic'),
  L('ne', 'Nepali', 'नेपाली', 'indic'),
  L('sa', 'Sanskrit', 'संस्कृतम्', 'indic'),
  L('kok', 'Konkani', 'कोंकणी', 'indic'),
  L('mai', 'Maithili', 'मैथिली', 'indic'),
  L('doi', 'Dogri', 'डोगरी', 'indic'),
  L('brx', 'Bodo', 'बड़ो', 'indic'),
  L('sd', 'Sindhi', 'سنڌي', 'indic'),
  L('ks', 'Kashmiri', 'کٲشُر', 'indic'),
  L('mni', 'Manipuri', 'মৈতৈলোন্', 'indic'),
  L('sat', 'Santali', 'ᱥᱟᱱᱛᱟᱲᱤ', 'indic'),
  // World languages (built-in general engine)
  L('en', 'English', 'English', 'world'),
  L('es', 'Spanish', 'Español', 'world'),
  L('fr', 'French', 'Français', 'world'),
  L('de', 'German', 'Deutsch', 'world'),
  L('pt', 'Portuguese', 'Português', 'world'),
  L('it', 'Italian', 'Italiano', 'world'),
  L('nl', 'Dutch', 'Nederlands', 'world'),
  L('ru', 'Russian', 'Русский', 'world'),
  L('uk', 'Ukrainian', 'Українська', 'world'),
  L('pl', 'Polish', 'Polski', 'world'),
  L('tr', 'Turkish', 'Türkçe', 'world'),
  L('ar', 'Arabic', 'العربية', 'world'),
  L('fa', 'Persian', 'فارسی', 'world'),
  L('he', 'Hebrew', 'עברית', 'world'),
  L('zh', 'Chinese', '中文', 'world'),
  L('ja', 'Japanese', '日本語', 'world'),
  L('ko', 'Korean', '한국어', 'world'),
  L('id', 'Indonesian', 'Bahasa Indonesia', 'world'),
  L('ms', 'Malay', 'Bahasa Melayu', 'world'),
  L('th', 'Thai', 'ไทย', 'world'),
  L('vi', 'Vietnamese', 'Tiếng Việt', 'world'),
  L('fil', 'Filipino', 'Filipino', 'world'),
  L('si', 'Sinhala', 'සිංහල', 'world'),
  L('my', 'Burmese', 'မြန်မာ', 'world'),
  L('km', 'Khmer', 'ខ្មែរ', 'world'),
  L('sw', 'Swahili', 'Kiswahili', 'world'),
  L('am', 'Amharic', 'አማርኛ', 'world'),
  L('yo', 'Yoruba', 'Yorùbá', 'world'),
  L('ha', 'Hausa', 'Hausa', 'world'),
  L('zu', 'Zulu', 'isiZulu', 'world'),
  L('af', 'Afrikaans', 'Afrikaans', 'world'),
  L('el', 'Greek', 'Ελληνικά', 'world'),
  L('cs', 'Czech', 'Čeština', 'world'),
  L('sk', 'Slovak', 'Slovenčina', 'world'),
  L('hu', 'Hungarian', 'Magyar', 'world'),
  L('ro', 'Romanian', 'Română', 'world'),
  L('bg', 'Bulgarian', 'Български', 'world'),
  L('sr', 'Serbian', 'Српски', 'world'),
  L('hr', 'Croatian', 'Hrvatski', 'world'),
  L('sv', 'Swedish', 'Svenska', 'world'),
  L('no', 'Norwegian', 'Norsk', 'world'),
  L('da', 'Danish', 'Dansk', 'world'),
  L('fi', 'Finnish', 'Suomi', 'world'),
  L('et', 'Estonian', 'Eesti', 'world'),
  L('lv', 'Latvian', 'Latviešu', 'world'),
  L('lt', 'Lithuanian', 'Lietuvių', 'world'),
  L('ca', 'Catalan', 'Català', 'world'),
  L('eu', 'Basque', 'Euskara', 'world'),
  L('gl', 'Galician', 'Galego', 'world'),
  L('cy', 'Welsh', 'Cymraeg', 'world'),
  L('ga', 'Irish', 'Gaeilge', 'world'),
  L('is', 'Icelandic', 'Íslenska', 'world'),
  L('kk', 'Kazakh', 'Қазақ', 'world'),
  L('uz', 'Uzbek', 'Oʻzbek', 'world'),
  L('az', 'Azerbaijani', 'Azərbaycan', 'world'),
  L('hy', 'Armenian', 'Հայերեն', 'world'),
  L('ka', 'Georgian', 'ქართული', 'world'),
  L('mn', 'Mongolian', 'Монгол', 'world'),
  L('ps', 'Pashto', 'پښتو', 'world'),
]

export const langByCode = (code: string | null | undefined) => LANGUAGES.find((l) => l.code === code)
export const isIndic = (code: string | null | undefined) => langByCode(code)?.group === 'indic'
export const langLabel = (code: string | null | undefined) => {
  const l = langByCode(code)
  return l ? `${l.name} · ${l.native}` : code ? code.toUpperCase() : 'Auto-detect'
}
