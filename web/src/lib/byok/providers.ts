/**
 * "Use your own AI" provider catalogue. Key pages checked 2026-12-23 (HTTP 200 / login redirect).
 * `test` describes one lightweight, free validation request (list models / account info) — never a
 * transcription or generation call. In tests every request goes to BYOK_MOCK_URL instead.
 */
export type ProviderKind = 'asr' | 'llm' | 'tts'

export interface Provider {
  id: string
  name: string
  kinds: ProviderKind[]
  oneLiner: string
  freeTier: boolean
  local?: boolean
  keyUrl: string
  steps: string[]
  needsKey: boolean
  needsBaseUrl?: boolean
  defaultBaseUrl?: string
  keyPattern?: RegExp
  test: { method: 'GET'; url: (base: string, key: string) => string; headers: (key: string) => Record<string, string> } | null
}

const bearer = (k: string) => ({ authorization: `Bearer ${k}` })

export const PROVIDERS: Provider[] = [
  {
    id: 'groq', name: 'Groq', kinds: ['asr', 'llm'], freeTier: true,
    oneLiner: 'Very fast Whisper transcription and open models. Has a free tier.',
    keyUrl: 'https://console.groq.com/keys',
    steps: ['Open the Groq console and sign in (Google works).', 'Click “Create API Key”, name it “Vaakya”.', 'Copy the key (starts with gsk_) and paste it below.'],
    needsKey: true, keyPattern: /^gsk_[A-Za-z0-9]{20,}$/, defaultBaseUrl: 'https://api.groq.com/openai/v1',
    test: { method: 'GET', url: (b) => `${b}/models`, headers: bearer },
  },
  {
    id: 'openai', name: 'OpenAI', kinds: ['asr', 'llm', 'tts'], freeTier: false,
    oneLiner: 'Whisper / GPT transcription, caption polish and natural voices.',
    keyUrl: 'https://platform.openai.com/api-keys',
    steps: ['Sign in to the OpenAI platform.', 'Open “API keys” and click “Create new secret key”.', 'Add a little credit under Billing if you have none.', 'Copy the key (starts with sk-) and paste it below.'],
    needsKey: true, keyPattern: /^sk-[A-Za-z0-9_-]{20,}$/, defaultBaseUrl: 'https://api.openai.com/v1',
    test: { method: 'GET', url: (b) => `${b}/models`, headers: bearer },
  },
  {
    id: 'gemini', name: 'Google Gemini (AI Studio)', kinds: ['asr', 'llm'], freeTier: true,
    oneLiner: 'Free-tier Gemini for Hinglish polish, translation and transcription.',
    keyUrl: 'https://aistudio.google.com/app/apikey',
    steps: ['Open Google AI Studio and sign in with your Google account.', 'Click “Create API key”.', 'Copy the key (starts with AIza) and paste it below.'],
    needsKey: true, keyPattern: /^AIza[0-9A-Za-z_-]{30,}$/, defaultBaseUrl: 'https://generativelanguage.googleapis.com/v1beta',
    test: { method: 'GET', url: (b) => `${b}/models?pageSize=1`, headers: (k) => ({ 'x-goog-api-key': k }) },
  },
  {
    id: 'deepgram', name: 'Deepgram', kinds: ['asr'], freeTier: true,
    oneLiner: 'Accurate multilingual transcription with word timings. Free starter credit.',
    keyUrl: 'https://console.deepgram.com/',
    steps: ['Sign up at the Deepgram console.', 'Open your project → “API Keys” → “Create a New API Key”.', 'Copy the key and paste it below.'],
    needsKey: true, defaultBaseUrl: 'https://api.deepgram.com/v1',
    test: { method: 'GET', url: (b) => `${b}/projects`, headers: (k) => ({ authorization: `Token ${k}` }) },
  },
  {
    id: 'assemblyai', name: 'AssemblyAI', kinds: ['asr'], freeTier: true,
    oneLiner: 'Transcription with speaker labels. Free starter credit.',
    keyUrl: 'https://www.assemblyai.com/dashboard/api-keys',
    steps: ['Create a free AssemblyAI account.', 'Open the dashboard → “API Keys”.', 'Copy your key and paste it below.'],
    needsKey: true, defaultBaseUrl: 'https://api.assemblyai.com/v2',
    test: { method: 'GET', url: (b) => `${b}/transcript?limit=1`, headers: (k) => ({ authorization: k }) },
  },
  {
    id: 'elevenlabs', name: 'ElevenLabs', kinds: ['asr', 'tts'], freeTier: true,
    oneLiner: 'Scribe transcription and lifelike voice-overs. Free monthly allowance.',
    keyUrl: 'https://elevenlabs.io/app/developers/api-keys',
    steps: ['Sign in to ElevenLabs.', 'Open Developers → “API Keys” → “Create API key”.', 'Copy the key and paste it below.'],
    needsKey: true, defaultBaseUrl: 'https://api.elevenlabs.io/v1',
    test: { method: 'GET', url: (b) => `${b}/models`, headers: (k) => ({ 'xi-api-key': k }) },
  },
  {
    id: 'sarvam', name: 'Sarvam AI', kinds: ['asr', 'llm'], freeTier: true,
    oneLiner: 'Made for Indian languages: speech-to-text and translation.',
    keyUrl: 'https://dashboard.sarvam.ai/',
    steps: ['Sign in to the Sarvam dashboard.', 'Open “API Keys” and create a key.', 'Copy the key and paste it below.'],
    needsKey: true, defaultBaseUrl: 'https://api.sarvam.ai',
    // No free “who am I” endpoint is documented: we only check the format, never spend credit.
    test: null,
  },
  {
    id: 'anthropic', name: 'Anthropic Claude', kinds: ['llm'], freeTier: false,
    oneLiner: 'Careful caption polish, translation and Hinglish clean-up.',
    keyUrl: 'https://console.anthropic.com/settings/keys',
    steps: ['Sign in to the Claude developer console.', 'Open “API keys” → “Create key”.', 'Copy the key (starts with sk-ant-) and paste it below.'],
    needsKey: true, keyPattern: /^sk-ant-[A-Za-z0-9_-]{20,}$/, defaultBaseUrl: 'https://api.anthropic.com/v1',
    test: { method: 'GET', url: (b) => `${b}/models?limit=1`, headers: (k) => ({ 'x-api-key': k, 'anthropic-version': '2023-06-01' }) },
  },
  {
    id: 'openrouter', name: 'OpenRouter', kinds: ['llm'], freeTier: true,
    oneLiner: 'One key for many models, including some free ones.',
    keyUrl: 'https://openrouter.ai/keys',
    steps: ['Sign in to OpenRouter.', 'Open “Keys” → “Create Key”.', 'Copy the key (starts with sk-or-) and paste it below.'],
    needsKey: true, keyPattern: /^sk-or-[A-Za-z0-9_-]{20,}$/, defaultBaseUrl: 'https://openrouter.ai/api/v1',
    test: { method: 'GET', url: (b) => `${b}/key`, headers: bearer },
  },
  {
    id: 'ollama', name: 'Ollama (on your computer)', kinds: ['llm'], freeTier: true, local: true,
    oneLiner: 'Free: run open models on your own computer. Nothing leaves your machine.',
    keyUrl: 'https://ollama.com/download',
    steps: ['Download and install Ollama.', 'In a terminal run: ollama pull llama3.2', 'Keep Ollama running and use the address below (default http://localhost:11434).'],
    needsKey: false, needsBaseUrl: true, defaultBaseUrl: 'http://localhost:11434',
    test: { method: 'GET', url: (b) => `${b}/api/tags`, headers: () => ({}) },
  },
  {
    id: 'lmstudio', name: 'LM Studio (on your computer)', kinds: ['llm'], freeTier: true, local: true,
    oneLiner: 'Free desktop app for local models with an OpenAI-style server.',
    keyUrl: 'https://lmstudio.ai/',
    steps: ['Install LM Studio and download a model.', 'Open the Developer tab and start the local server.', 'Use the address shown (default http://localhost:1234/v1).'],
    needsKey: false, needsBaseUrl: true, defaultBaseUrl: 'http://localhost:1234/v1',
    test: { method: 'GET', url: (b) => `${b}/models`, headers: () => ({}) },
  },
  {
    id: 'whispercpp', name: 'Local whisper.cpp / Vaakya desktop', kinds: ['asr'], freeTier: true, local: true,
    oneLiner: 'Free: transcribe on your own computer with whisper.cpp or the Vaakya desktop app.',
    keyUrl: 'https://github.com/ggml-org/whisper.cpp',
    steps: ['Install the Vaakya desktop app, or build whisper.cpp and run its server.', 'Start the server (whisper.cpp default http://127.0.0.1:8080).', 'Paste the address below.'],
    needsKey: false, needsBaseUrl: true, defaultBaseUrl: 'http://127.0.0.1:8080',
    test: { method: 'GET', url: (b) => `${b}/`, headers: () => ({}) },
  },
  {
    id: 'openai-compatible', name: 'Any OpenAI-compatible server', kinds: ['asr', 'llm', 'tts'], freeTier: true, local: true,
    oneLiner: 'vLLM, LocalAI, Jan… anything that speaks the OpenAI API.',
    keyUrl: 'https://platform.openai.com/docs/api-reference',
    steps: ['Start your server.', 'Paste its base URL (ending in /v1).', 'Add a key only if your server needs one.'],
    needsKey: false, needsBaseUrl: true, defaultBaseUrl: 'http://localhost:8000/v1',
    test: { method: 'GET', url: (b) => `${b}/models`, headers: (k) => (k ? bearer(k) : {}) },
  },
]

export const providerById = (id: string) => PROVIDERS.find((p) => p.id === id)

/** Public catalogue for the wizard (no functions). */
export const catalogue = () =>
  PROVIDERS.map(({ test, keyPattern, ...p }) => ({ ...p, testable: Boolean(test), keyHint: keyPattern ? keyPattern.source.slice(1, 8).replace(/\\/g, '') : null }))
