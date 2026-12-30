import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { MIN_WORD, retime, retimeDetailed, retimeRange, tokenize, weight, type TimedWord } from '../../src/app/(app)/_ui/retime'

const W = (...v: [string, number, number][]): TimedWord[] => v.map(([text, start, end]) => ({ text, start, end }))
const line = () => W(['the', 0, 0.2], ['quick', 0.2, 0.6], ['brown', 0.7, 1.0], ['fox', 1.0, 1.4])
const roundMs = (x: number) => Math.round(x * 1000) / 1000
const simple = (v: TimedWord[]) => v.map((w) => ({ text: w.text, start: roundMs(w.start), end: roundMs(w.end) }))

function checkInvariants(old: TimedWord[], text: string, out: ReturnType<typeof retimeDetailed>) {
  const toks = tokenize(text)
  expect(out.map((r) => r.word.text)).toEqual(toks)
  if (!old.length || !out.length) return
  const lo = old[0].start
  const hi = old[old.length - 1].end
  out.forEach((r, k) => {
    expect(r.word.start).toBeLessThanOrEqual(r.word.end)
    expect(r.word.start).toBeGreaterThanOrEqual(lo)
    expect(r.word.end).toBeLessThanOrEqual(hi)
    if (k > 0) expect(out[k - 1].word.end).toBeLessThanOrEqual(r.word.start)
    if (r.kept !== null) expect(r.word).toEqual(old[r.kept])
  })
  const kept = out.map((r) => r.kept).filter((x): x is number => x !== null)
  for (let i = 1; i < kept.length; i++) expect(kept[i - 1]).toBeLessThan(kept[i])
  if (hi - lo >= toks.length * MIN_WORD)
    for (const r of out) if (r.kept === null) expect(r.word.end - r.word.start).toBeGreaterThanOrEqual(MIN_WORD - 0.0011)
}

describe('retime', () => {
  it('keeps unchanged text verbatim', () => {
    expect(retime(line(), 'the quick brown fox')).toEqual(line())
    expect(retime(line(), '  the\tquick\n brown  fox ')).toEqual(line())
  })
  it('replaced word takes the gap between its neighbours', () => {
    const out = retime(line(), 'the slow brown fox')
    expect(out[1]).toEqual({ text: 'slow', start: 0.2, end: 0.7 })
    expect(out[0]).toEqual(line()[0])
    expect(out[3]).toEqual(line()[3])
  })
  it('typing two words into one chip splits its span', () => {
    const old = W(['ab', 0, 0.5], ['cd', 0.5, 1])
    const out = retimeDetailed(old, 'ab xy cd')
    checkInvariants(old, 'ab xy cd', out)
    expect(out[0].kept).toBeNull()
    expect([out[0].word.start, out[0].word.end, out[1].word.start, out[1].word.end]).toEqual([0, 0.25, 0.25, 0.5])
    expect(out[2].kept).toBe(1)
  })
  it('deletes and merges', () => {
    expect(retime(line(), 'the brown fox')).toEqual([line()[0], line()[2], line()[3]])
    expect(retime(line(), 'the quickbrown fox')[1]).toEqual({ text: 'quickbrown', start: 0.2, end: 1.0 })
  })
  it('handles edits at start/end, all-new and empty text', () => {
    for (const t of ['so the quick brown fox', 'the quick brown fox jumps', 'a quick brown dog', 'aaaa b']) checkInvariants(line(), t, retimeDetailed(line(), t))
    expect(retime(line(), 'aaaa b')[0].end).toBe(1.048)
    expect(retime(line(), '')).toEqual([])
    expect(retime([], 'x y')[1]).toEqual({ text: 'y', start: 0.12, end: 0.24 })
  })
  it('weights Indic text by visible letters', () => {
    expect(weight('క్ష')).toBe(2)
    expect(weight('నమస్కారం')).toBe(5)
    expect(weight('नमस्ते')).toBe(4)
    expect(weight('क्\u200dष')).toBe(2)
    expect(weight('\u094d')).toBe(1)
  })
  it('Telugu and Hindi edits', () => {
    const te = W(['నేను', 0, 0.4], ['ఇంటికి', 0.4, 0.9], ['వెళ్తున్నాను', 0.9, 1.8])
    const t1 = 'నేను రేపు ఇంటికి వెళ్తాను'
    const o1 = retimeDetailed(te, t1)
    checkInvariants(te, t1, o1)
    expect(o1[2].kept).toBe(1)
    const hi = W(['मैं', 1, 1.3], ['घर', 1.5, 1.8], ['जा', 1.8, 2], ['रहा', 2, 2.3], ['हूँ', 2.3, 2.6])
    const t2 = 'मैं कल घर जा रहा था'
    const o2 = retimeDetailed(hi, t2)
    checkInvariants(hi, t2, o2)
    expect(o2[1].word).toEqual({ text: 'कल', start: 1.3, end: 1.5 })
  })
  it('range variant touches only the line and keeps extra fields', () => {
    const all = [...line(), ...W(['jumps', 2, 2.4], ['over', 2.4, 2.7])].map((w) => ({ ...w, prob: 0.5 }))
    const out = retimeRange(all, 0, 4, 'the quick red fox')
    expect(out.slice(4)).toEqual(all.slice(4))
    expect(out[2]).toEqual({ text: 'red', start: 0.6, end: 1.0 })
    expect(retimeRange(all, 4, 6, '')).toEqual(all.slice(0, 4))
    expect(retime(all.slice(0, 2), 'the quick ly')[1]).toMatchObject({ text: 'quick', prob: 0.5 })
  })

  it('property: random edits stay sorted, non-overlapping, in span, anchors untouched', () => {
    const vocab = ['నేను', 'ఇంటికి', 'వెళ్తాను', 'క్ష', 'मैं', 'घर', 'जा', 'नमस्ते', 'क्\u200dष', 'the', 'fox', 'a', 'ok', 'ഫോൺ', 'x']
    let s = 0x9e3779b97f4a7c15n
    const M = (1n << 64n) - 1n
    const next = () => {
      s ^= (s << 13n) & M
      s ^= s >> 7n
      s ^= (s << 17n) & M
      return s
    }
    const below = (n: number) => Number(next() % BigInt(n))
    for (let c = 0; c < 3000; c++) {
      const n = 1 + below(9)
      let t = below(5000) / 1000
      const old: TimedWord[] = []
      for (let k = 0; k < n; k++) {
        t += [0, 0, 0.05, 0.3, 0.8][below(5)]
        const d = [0, 0.03, 0.12, 0.25, 0.6][below(5)]
        old.push({ text: vocab[below(vocab.length)], start: roundMs(t), end: roundMs(t + d) })
        t = roundMs(t + d)
      }
      let toks = old.map((w) => w.text)
      const edits = 1 + below(4)
      for (let e = 0; e < edits; e++) {
        const pos = below(toks.length + 1)
        const v = vocab[below(vocab.length)]
        const op = below(5)
        if (op === 0 && pos < toks.length) toks.splice(pos, 1)
        else if (op === 1 && pos < toks.length) toks[pos] = v
        else if (op === 2 && pos < toks.length) toks.splice(pos, 1, toks[pos], v)
        else toks.splice(pos, 0, v)
      }
      if (c % 97 === 0) toks = []
      const text = toks.join(c % 2 === 0 ? ' ' : '  \t')
      checkInvariants(old, text, retimeDetailed(old, text))
      expect(retime(old, old.map((w) => w.text).join(' '))).toEqual(old)
    }
  })
})

describe('shared fixture engine/testdata/retime_cases.json (Rust ↔ TS)', () => {
  const path = fileURLToPath(new URL('../../../engine/testdata/retime_cases.json', import.meta.url))
  const f = JSON.parse(readFileSync(path, 'utf8')) as {
    min_word: number
    cases: { name: string; old: TimedWord[]; text: string; range?: [number, number]; expected: TimedWord[] }[]
  }
  it('uses the same minimum word length', () => expect(f.min_word).toBe(MIN_WORD))
  it('has enough cases', () => expect(f.cases.length).toBeGreaterThanOrEqual(20))
  for (const c of f.cases)
    it(c.name, () => {
      const got = c.range ? retimeRange(c.old, c.range[0], c.range[1], c.text) : retime(c.old, c.text)
      expect(simple(got)).toEqual(c.expected)
    })
})
