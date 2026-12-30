import { describe, expect, it } from 'vitest'
import { checkScribeReply, mask, SCRIBE_MODELS, scribeError, scribeForm, scribeLanguage } from '../../src/lib/device-key'
import { checkDeviceTranscript } from '../../src/lib/transcribe'

// "Key stays on my device": pure parts of the browser flow and the server-side shape check.
describe('device key (ElevenLabs Scribe in the browser)', () => {
  it('masks keys and never returns the middle', () => {
    expect(mask('sk_1234567890abcdef7777')).toBe('sk_••••7777')
    expect(mask('short')).toBe('••••')
    expect(mask('sk_1234567890abcdef7777')).not.toContain('567890')
  })

  it('builds the Scribe request with word timings and the language hint', async () => {
    const f = scribeForm(new Blob(['x'], { type: 'audio/wav' }), 'a.wav', 'te', SCRIBE_MODELS[0])
    expect(f.get('model_id')).toBe('scribe_v2')
    expect(f.get('timestamps_granularity')).toBe('word')
    expect(f.get('language_code')).toBe('te')
    expect(f.get('diarize')).toBe('false')
    expect((f.get('file') as File).name).toBe('a.wav')
    // the key is a header, never a form field
    expect([...f.keys()].some((k) => /key/i.test(k))).toBe(false)
    expect(scribeForm(new Blob(['x']), 'a.wav', null, 'scribe_v2').has('language_code')).toBe(false)
    expect(scribeLanguage('auto')).toBeNull()
    expect(scribeLanguage('HI')).toBe('hi')
  })

  it('accepts real Scribe replies and rejects empty ones in plain words', () => {
    const r = checkScribeReply({ language_code: 'tel', words: [{ text: 'నమస్తే', start: 0.1, end: 0.5, type: 'word' }, { text: ' ', start: 0.5, end: 0.6, type: 'spacing' }] })
    expect(r.language_code).toBe('tel')
    expect(() => checkScribeReply({ words: [{ text: ' ', start: 0, end: 1, type: 'spacing' }] })).toThrow(/no speech/)
    expect(() => checkScribeReply({ words: [{ text: 'a', start: 'x', end: 1 }] })).toThrow(/timings/)
    expect(() => checkScribeReply(null)).toThrow()
  })

  it('explains provider errors', () => {
    expect(scribeError(401, '')).toMatch(/refused the key/)
    expect(scribeError(400, 'quota exceeded')).toMatch(/credits/)
    expect(scribeError(429, '')).toMatch(/busy/)
  })

  it('server keeps only words and timings from a device transcript', () => {
    const d = checkDeviceTranscript({
      provider: 'elevenlabs',
      raw: { language_code: 'hin', text: 'x', extra: 'drop me', words: [{ text: 'नमस्ते', start: 0.1, end: 0.5, type: 'word', logprob: -0.2, speaker_id: 's1' }] },
    })
    expect(d.raw.words).toEqual([{ text: 'नमस्ते', start: 0.1, end: 0.5, type: 'word', logprob: -0.2 }])
    expect(JSON.stringify(d)).not.toContain('drop me')
    expect(() => checkDeviceTranscript({ provider: 'groq', raw: { words: [{}] } })).toThrow()
    expect(() => checkDeviceTranscript({ provider: 'elevenlabs', raw: { words: [] } })).toThrow()
  })
})
