// node --test apps/plugins/shared/test
const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const S = require('../vaakya-shared.js')

const fx = (n) => fs.readFileSync(path.join(__dirname, 'fixtures', n), 'utf8')

test('parses the SRT the Vaakya engine writes (engine/crates/vaakya-core/src/export.rs to_srt)', () => {
  const cues = S.parseSrt(fx('engine.srt'))
  assert.equal(cues.length, 3)
  assert.deepEqual(cues[0], { index: 1, start: 0, end: 1.84, text: 'నమస్కారం అందరికీ' })
  assert.equal(cues[1].text, 'ఈ video లో\nమనం office గురించి')
  assert.equal(cues[1].start, 1.84)
  assert.equal(cues[2].end, 5.02)
  assert.equal(cues[2].text, 'नमस्ते दोस्तों')
})

test('tolerates BOM, CRLF, dot millis, cue settings, missing index; skips garbage and end<=start', () => {
  const cues = S.parseSrt(fx('messy.srt'))
  assert.deepEqual(
    cues.map((c) => [c.index, c.start, c.end, c.text]),
    [
      [1, 1.5, 2.25, 'Line one'],
      [2, 3, 4, 'no index line'],
      [8, 360000, 360001, 'long hours'],
    ],
  )
})

test('empty / non-string input gives no cues', () => {
  assert.deepEqual(S.parseSrt(''), [])
  assert.deepEqual(S.parseSrt(null), [])
  assert.deepEqual(S.parseSrt('just text\nno timing'), [])
})

test('timestamps round-trip and match the engine format', () => {
  assert.equal(S.parseTimestamp('00:01:02,345'), 62.345)
  assert.equal(S.parseTimestamp('1:2:3.4'), 3723.4)
  assert.equal(S.parseTimestamp('00:61:00,000'), null)
  assert.equal(S.parseTimestamp('nope'), null)
  assert.equal(S.formatTimestamp(3723.4), '01:02:03,400')
  assert.equal(S.formatTimestamp(-1), '00:00:00,000')
  for (const t of [0, 0.001, 1.84, 59.999, 3600, 7322.5]) assert.equal(S.parseTimestamp(S.formatTimestamp(t)), t)
})

test('hexToRgb for After Effects fill colour', () => {
  assert.deepEqual(S.hexToRgb('#FFFFFF'), [1, 1, 1])
  assert.deepEqual(S.hexToRgb('000'), [0, 0, 0])
  assert.deepEqual(S.hexToRgb(' #ff0000 '), [1, 0, 0])
  assert.equal(S.hexToRgb('#12345'), null)
  assert.equal(S.hexToRgb('red'), null)
})

test('apiRoot normalises the server address; plain http only for localhost', () => {
  assert.equal(S.apiRoot('vaakya.app'), 'https://vaakya.app/api')
  assert.equal(S.apiRoot('https://vaakya.app/'), 'https://vaakya.app/api')
  assert.equal(S.apiRoot('https://Vaakya.app/api/'), 'https://vaakya.app/api')
  assert.equal(S.apiRoot('https://x.example/sub'), 'https://x.example/sub/api')
  assert.equal(S.apiRoot('http://localhost:3000'), 'http://localhost:3000/api')
  assert.equal(S.apiRoot('http://127.0.0.1:3000/api'), 'http://127.0.0.1:3000/api')
  assert.equal(S.apiRoot('http://vaakya.app'), null)
  assert.equal(S.apiRoot(''), null)
  assert.equal(S.apiRoot('ftp://x'), null)
})

test('key shape matches web/src/lib/auth/apikey.ts', () => {
  assert.equal(S.keyLooksValid('vk_0123456789ab_' + 'A'.repeat(32)), true)
  assert.equal(S.keyLooksValid(' vk_0123456789ab_' + 'a-_'.repeat(8) + ' '), true)
  assert.equal(S.keyLooksValid('vk_0123456789AB_' + 'A'.repeat(32)), false)
  assert.equal(S.keyLooksValid('vk_0123456789ab_short'), false)
  assert.equal(S.keyLooksValid('sk-abc'), false)
})

test('exportBody only sends formats/scripts the endpoint knows', () => {
  assert.deepEqual(S.exportBody('SRT', 'Roman'), { format: 'srt', script: 'roman' })
  assert.deepEqual(S.exportBody('exe', 'klingon'), { format: 'srt', script: 'native' })
  assert.deepEqual(S.exportBody(), { format: 'srt', script: 'native' })
})

test('safeName strips path characters', () => {
  assert.equal(S.safeName('My/Reel: take 2?'), 'My-Reel- take 2-')
  assert.equal(S.safeName('   '), 'captions')
})

test('errorText reads API error shapes', () => {
  assert.equal(S.errorText(402, '{"error":"SRT export isn\'t in your plan.","upgrade":true}'), "SRT export isn't in your plan.")
  assert.equal(S.errorText(400, { errors: [{ message: 'Bad' }] }), 'Bad')
  assert.match(S.errorText(401, ''), /API key was refused/)
  assert.equal(S.errorText(500, '<html>'), 'Vaakya answered HTTP 500.')
})

test('parseJsonStrict (ExtendScript fallback) matches JSON.parse and rejects junk', () => {
  const samples = ['{"docs":[{"id":3,"title":"తెలుగు \\"reel\\"","n":-1.5e2,"ok":true,"x":null}],"t":[]}', '[]', '"\\u0c24\\n"', '0', '{}']
  for (const s of samples) assert.deepEqual(S.parseJsonStrict(s), JSON.parse(s))
  for (const bad of ['{', '{"a":}', 'tru', '[1,]', '{"a":1} x', "{'a':1}"]) assert.throws(() => S.parseJsonStrict(bad))
})

test('shared file is ES3-friendly (no trailing comma in the export object, no let/const/arrow)', () => {
  const src = fs.readFileSync(path.join(__dirname, '..', 'vaakya-shared.js'), 'utf8')
  const code = src.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:\\])\/\/.*$/gm, '$1')
  assert.doesNotMatch(code, /\b(let|const|class)\s/)
  assert.doesNotMatch(code, /=>/)
  assert.doesNotMatch(code, /`/)
  assert.doesNotMatch(code, /\.trim\(\)|\.map\(|\.forEach\(|\.filter\(/)
  assert.doesNotMatch(code, /,\s*[}\]]/)
})
