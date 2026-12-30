/**
 * "Keep my key on this device": the user's own speech-to-text key lives only in this browser.
 *
 * - The key is stored in IndexedDB, encrypted with an AES-GCM key that is itself stored as a
 *   non-extractable WebCrypto key (it can be used here but never read out or exported).
 * - The browser calls the provider directly (ElevenLabs allows cross-origin calls), so the key and
 *   the provider request never pass through Vaakya's servers. Only the provider's transcript (words
 *   and timings, no key) is sent on to build captions.
 * - Clearing this site's data, or "Remove", deletes it. Nothing to revoke on our side.
 *
 * Pure helpers (mask, scribeForm, scribeLanguage, checkScribeReply) have no browser dependencies and
 * are unit tested in tests/int/device-key.int.spec.ts.
 */

export type DeviceProvider = 'elevenlabs'

export const SCRIBE_URL = 'https://api.elevenlabs.io/v1/speech-to-text'
/** Newest first; the next is tried only when the account rejects the model id. */
export const SCRIBE_MODELS = ['scribe_v2', 'scribe_v1'] as const
/** ElevenLabs batch limit is 3 GB; the audio copy we send is far smaller. */
export const SCRIBE_MAX_BYTES = 3 * 1024 ** 3

const DB = 'vaakya-device-keys'
const STORE = 'keys'

export function mask(key: string): string {
  const k = key.trim()
  if (k.length <= 8) return '••••'
  return `${k.slice(0, 3)}••••${k.slice(-4)}`
}

/** ISO 639-1 as the app stores it ("te"), or empty for auto-detect. Scribe accepts 639-1 and 639-3. */
export function scribeLanguage(lang: string | null | undefined): string | null {
  const l = (lang ?? '').trim().toLowerCase()
  return /^[a-z]{2,3}$/.test(l) ? l : null
}

/** The multipart body for one Scribe batch request: word timings, no diarization, no audio tags. */
export function scribeForm(file: Blob, filename: string, lang: string | null, model: string): FormData {
  const f = new FormData()
  f.append('model_id', model)
  f.append('file', file, filename)
  f.append('timestamps_granularity', 'word')
  f.append('tag_audio_events', 'false')
  f.append('diarize', 'false')
  const l = scribeLanguage(lang)
  if (l) f.append('language_code', l)
  return f
}

export type ScribeReply = { language_code?: string; text?: string; words?: { text: string; start: number; end: number; type?: string }[] }

/** Throws a plain-words error when the reply cannot make captions. */
export function checkScribeReply(v: unknown): ScribeReply {
  if (!v || typeof v !== 'object') throw new Error('ElevenLabs sent back something we could not read.')
  const r = v as ScribeReply
  const words = Array.isArray(r.words) ? r.words.filter((w) => (w.type ?? 'word') === 'word' && String(w.text ?? '').trim()) : []
  if (!words.length) throw new Error('ElevenLabs found no speech in this file.')
  for (const w of words) if (!Number.isFinite(w.start) || !Number.isFinite(w.end)) throw new Error('ElevenLabs sent words without timings.')
  return r
}

/** Plain-words message for a provider HTTP error. */
export function scribeError(status: number, body: string): string {
  if (status === 401) return 'ElevenLabs refused the key. Check it, or create a new one with Speech to Text allowed.'
  if (status === 402 || /quota|credits|insufficient/i.test(body)) return 'Your ElevenLabs credits have run out. Top up in your ElevenLabs account.'
  if (status === 403) return 'This ElevenLabs key is not allowed to use Speech to Text. Turn it on for the key, or create a new one.'
  if (status === 413) return 'The file is too large for ElevenLabs.'
  if (status === 429) return 'ElevenLabs is busy or your plan limit was hit. Try again in a minute.'
  return `ElevenLabs error ${status}.`
}

// ---- browser storage (IndexedDB + WebCrypto) ----

function idb(): Promise<IDBDatabase> {
  return new Promise((ok, fail) => {
    const r = indexedDB.open(DB, 1)
    r.onupgradeneeded = () => r.result.createObjectStore(STORE)
    r.onsuccess = () => ok(r.result)
    r.onerror = () => fail(r.error)
  })
}

async function tx<T>(mode: IDBTransactionMode, fn: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const db = await idb()
  return new Promise((ok, fail) => {
    const t = db.transaction(STORE, mode)
    const req = fn(t.objectStore(STORE))
    t.oncomplete = () => (db.close(), ok(req.result))
    t.onerror = () => (db.close(), fail(t.error))
  })
}

async function wrapKey(): Promise<CryptoKey> {
  const have = (await tx('readonly', (s) => s.get('wrap'))) as CryptoKey | undefined
  if (have) return have
  const k = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt'])
  await tx('readwrite', (s) => s.put(k, 'wrap'))
  return k
}

type Sealed = { iv: Uint8Array; data: ArrayBuffer; masked: string; savedAt: string }

export async function saveDeviceKey(provider: DeviceProvider, key: string): Promise<string> {
  const k = key.trim()
  if (k.length < 16) throw new Error('That does not look like a full key.')
  const iv = crypto.getRandomValues(new Uint8Array(12))
  const data = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, await wrapKey(), new TextEncoder().encode(k))
  const rec: Sealed = { iv, data, masked: mask(k), savedAt: new Date().toISOString() }
  await tx('readwrite', (s) => s.put(rec, provider))
  return rec.masked
}

export async function deviceKeyInfo(provider: DeviceProvider): Promise<{ masked: string; savedAt: string } | null> {
  if (typeof indexedDB === 'undefined') return null
  const r = (await tx('readonly', (s) => s.get(provider)).catch(() => undefined)) as Sealed | undefined
  return r ? { masked: r.masked, savedAt: r.savedAt } : null
}

export async function removeDeviceKey(provider: DeviceProvider): Promise<void> {
  await tx('readwrite', (s) => s.delete(provider))
}

async function readKey(provider: DeviceProvider): Promise<string> {
  const r = (await tx('readonly', (s) => s.get(provider))) as Sealed | undefined
  if (!r) throw new Error('No key saved on this device.')
  const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: r.iv as BufferSource }, await wrapKey(), r.data)
  return new TextDecoder().decode(plain)
}

/** One free read-only call: the key works and may read the account. */
export async function testDeviceKey(provider: DeviceProvider): Promise<void> {
  const key = await readKey(provider)
  const r = await fetch('https://api.elevenlabs.io/v1/models', { headers: { 'xi-api-key': key } })
  if (!r.ok) throw new Error(scribeError(r.status, await r.text().catch(() => '')))
}

/** Transcribe in the browser with the device key. Returns Scribe's reply, which holds no key. */
export async function transcribeOnDevice(file: Blob, filename: string, lang: string | null, signal?: AbortSignal): Promise<ScribeReply> {
  if (file.size > SCRIBE_MAX_BYTES) throw new Error(scribeError(413, ''))
  const key = await readKey('elevenlabs')
  let last = ''
  for (const model of SCRIBE_MODELS) {
    const r = await fetch(SCRIBE_URL, { method: 'POST', headers: { 'xi-api-key': key }, body: scribeForm(file, filename, lang, model), signal })
    const body = await r.text()
    if (r.ok) return checkScribeReply(JSON.parse(body))
    last = scribeError(r.status, body)
    // try the older model only when this one is unknown to the account
    if (!(r.status === 400 || r.status === 422) || !/model/i.test(body)) break
  }
  throw new Error(last)
}
