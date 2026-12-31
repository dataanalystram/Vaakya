// Runs premiere/index.js in Node with a MOCK Premiere Pro UXP host (premierepro + uxp modules and a
// minimal DOM) against the mock Vaakya server. This checks the panel's own logic (key storage,
// project list, SRT written + importFiles call, sequence-audio export -> upload -> project), NOT
// that it works in Premiere Pro. NOT TESTED in Premiere Pro.
const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const vm = require('node:vm')
const { spawn } = require('node:child_process')

const DIR = path.join(__dirname, '..')
const SRC = fs.readFileSync(path.join(DIR, 'index.js'), 'utf8')
const KEY = ['vk', '0123456789ab', 'k'.repeat(32)].join('_') // fake test key (gitleaks:allow)
let server
let base

test.before(async () => {
  server = spawn(process.execPath, [path.join(DIR, '..', 'shared', 'test', 'mock-server.js')], { stdio: ['ignore', 'pipe', 'inherit'] })
  base = await new Promise((resolve) => server.stdout.on('data', (d) => (/PORT (\d+)/.exec(String(d)) ? resolve(`http://127.0.0.1:${/PORT (\d+)/.exec(String(d))[1]}`) : null)))
})
test.after(() => server && server.kill())
const serverLog = async () => (await fetch(`${base}/__log`)).json()

function el(id) {
  const e = {
    id,
    value: '',
    textContent: '',
    className: '',
    checked: id === 'transcribe',
    options: [],
    selectedIndex: 0,
    handlers: {},
    addEventListener(t, fn) {
      this.handlers[t] = fn
    },
    appendChild(o) {
      this.options.push(o)
    },
    set innerHTML(_) {
      this.options = []
    },
  }
  if (id === 'project' || id === 'script')
    Object.defineProperty(e, 'value', { get() { return this.options[this.selectedIndex] ? this.options[this.selectedIndex].value : this._v || '' }, set(v) { this._v = v } })
  return e
}

function fileEntry(p) {
  return {
    name: path.basename(p),
    nativePath: p,
    isFile: true,
    async write(data) {
      fs.writeFileSync(p, data)
    },
    async read(o) {
      const b = fs.readFileSync(p)
      return o && o.format === 'binary' ? b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) : b.toString('utf8')
    },
    async getMetadata() {
      return { size: fs.statSync(p).size }
    },
    async delete() {
      fs.unlinkSync(p)
    },
  }
}

function makeHost({ savedKey, savedServer } = {}) {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'vaakya-ppro-'))
  const els = {}
  const store = savedServer ? { 'vaakya.server': savedServer } : {}
  const secure = savedKey ? { 'vaakya.key': Uint8Array.from(Buffer.from(savedKey)) } : {}
  const imports = []
  const exports = []
  const folder = {
    nativePath: tmp,
    async createFile(name) {
      return fileEntry(path.join(tmp, name))
    },
    async getEntry(name) {
      const p = path.join(tmp, name)
      if (!fs.existsSync(p)) throw new Error('not found')
      return fileEntry(p)
    },
  }
  const presetPath = path.join(tmp, 'Waveform Audio 48kHz 16-bit.epr')
  fs.writeFileSync(presetPath, '<preset/>')
  const project = {
    async getInsertionBin() {
      return { name: 'bin' }
    },
    async importFiles(paths, suppressUI, bin, stills) {
      imports.push({ paths, suppressUI, bin, stills, contents: paths.map((p) => fs.readFileSync(p, 'utf8')) })
      return true
    },
    async getActiveSequence() {
      return { name: 'Seq 1' }
    },
  }
  const modules = {
    premierepro: {
      Project: { getActiveProject: async () => project },
      Constants: { ExportType: { IMMEDIATELY: 'IMMEDIATELY' } },
      EncoderManager: {
        getExportFileExtension: async () => '.wav',
        getManager: () => ({
          async exportSequence(seq, type, out, preset, full) {
            exports.push({ seq: seq.name, type, out, preset, full })
            setTimeout(() => fs.writeFileSync(out, Buffer.from('RIFFaudio')), 5) // finishes after the promise
            return true
          },
        }),
      },
    },
    uxp: {
      entrypoints: { setup() {} },
      storage: {
        formats: { utf8: 'utf8', binary: 'binary' },
        localFileSystem: {
          getTemporaryFolder: async () => folder,
          getFileForOpening: async () => fileEntry(presetPath),
          createPersistentToken: async (f) => `tok:${f.nativePath}`,
          getEntryForPersistentToken: async (t) => fileEntry(t.slice(4)),
        },
        secureStorage: {
          getItem: async (k) => {
            if (!(k in secure)) throw new Error('none')
            return secure[k]
          },
          setItem: async (k, v) => (secure[k] = Uint8Array.from(Buffer.from(v))),
          removeItem: async (k) => delete secure[k],
        },
      },
    },
  }
  const ctx = {
    document: { getElementById: (id) => (els[id] = els[id] || el(id)), createElement: () => ({ value: '', textContent: '' }) },
    localStorage: { getItem: (k) => (k in store ? store[k] : null), setItem: (k, v) => (store[k] = String(v)), removeItem: (k) => delete store[k] },
    setTimeout: (fn, ms) => setTimeout(fn, Math.min(ms, 20)),
    console,
    require: (m) => modules[m] || require(path.join(DIR, m)),
  }
  vm.createContext(ctx)
  vm.runInContext(SRC, ctx, { filename: 'index.js' })
  const click = (id) => els[id].handlers.click()
  return { els, store, secure, imports, exports, tmp, click, $: ctx.document.getElementById }
}

const settle = () => new Promise((r) => setTimeout(r, 50))

test('connect stores the key in secure storage, lists projects, reports the plan', async () => {
  const h = makeHost()
  h.$('server').value = base
  h.$('key').value = ` ${KEY} `
  await h.click('connect')
  assert.match(h.$('status').textContent, /^Connected \(pro plan\)\.$/)
  assert.equal(Buffer.from(h.secure['vaakya.key']).toString(), KEY)
  assert.equal(h.store['vaakya.server'], base)
  assert.equal(h.$('work').className, '')
  assert.deepEqual(h.$('project').options.map((o) => [o.value, o.textContent]), [['7', 'తెలుగు reel'], ['8', 'Draft (processing)']])
  await h.click('forget')
  assert.equal(h.secure['vaakya.key'], undefined)
  assert.equal(h.$('work').className, 'hidden')
})

test('a saved key reconnects on load', async () => {
  const h = makeHost({ savedKey: KEY, savedServer: base })
  await settle()
  assert.equal(h.$('key').value, KEY)
  assert.equal(h.$('project').options.length, 2)
})

test('import: exports SRT (chosen script), writes it to the temp folder, imports into the insertion bin', async () => {
  const h = makeHost()
  h.$('server').value = base
  h.$('key').value = KEY
  await h.click('connect')
  h.$('script').options = [{ value: 'native' }, { value: 'roman' }]
  h.$('script').selectedIndex = 1
  await h.click('import')
  assert.match(h.$('status').textContent, /^Imported "తెలుగు reel \(roman\)\.srt" \(3 captions\) into the project bin\./)
  assert.equal(h.imports.length, 1)
  assert.deepEqual([h.imports[0].suppressUI, h.imports[0].bin, h.imports[0].stills], [true, { name: 'bin' }, false])
  assert.equal(h.imports[0].paths[0], path.join(h.tmp, 'తెలుగు reel (roman).srt'))
  assert.match(h.imports[0].contents[0], /^1\n00:00:00,000 --> 00:00:01,840\nనమస్కారం అందరికీ/)
  const log = await serverLog()
  assert.deepEqual(JSON.parse(log.filter((r) => /export-captions/.test(r.url)).pop().body), { format: 'srt', script: 'roman' })
})

test('import errors are shown (project without captions)', async () => {
  const h = makeHost()
  h.$('server').value = base
  h.$('key').value = KEY
  await h.click('connect')
  h.$('project').selectedIndex = 1
  await h.click('import')
  assert.equal(h.$('status').textContent, 'Importing captions failed: No captions yet. Generate captions first.')
  assert.equal(h.$('status').className, 'error')
  assert.equal(h.imports.length, 0)
})

test('send audio: needs a preset, exports the active sequence, uploads, creates a project, starts captions', async () => {
  const h = makeHost()
  h.$('server').value = base
  h.$('key').value = KEY
  await h.click('connect')
  await h.click('send')
  assert.match(h.$('status').textContent, /Choose an audio export preset/)
  await h.click('preset')
  assert.equal(h.$('presetName').textContent, 'Preset: Waveform Audio 48kHz 16-bit.epr')
  await h.click('send')
  assert.equal(h.$('status').textContent, 'Created Vaakya project 99 from "Seq 1". Captions are being made; refresh the list in a minute.')
  assert.equal(h.exports.length, 1)
  assert.deepEqual([h.exports[0].seq, h.exports[0].type, h.exports[0].full], ['Seq 1', 'IMMEDIATELY', true])
  assert.equal(h.exports[0].out, `${h.tmp}/Seq 1-vaakya.wav`)
  const log = await serverLog()
  const create = log.filter((r) => r.url === '/api/media-uploads').pop()
  assert.deepEqual(JSON.parse(create.body), { filename: 'Seq 1-vaakya.wav', size: 9, mime: 'audio/wav' })
  const parts = log.filter((r) => /\/api\/media-uploads\/u1\/parts\//.test(r.url)).slice(-3)
  assert.equal(Buffer.from(parts.map((p) => p.hex).join(''), 'hex').toString(), 'RIFFaudio')
  assert.deepEqual(JSON.parse(log.filter((r) => r.url === '/api/projects?depth=0').pop().body), { title: 'Seq 1', upload: 'u1' })
  assert.ok(log.some((r) => r.url === '/api/engine/projects/99/transcribe'))
  assert.equal(fs.existsSync(path.join(h.tmp, 'Seq 1-vaakya.wav')), false, 'temp audio removed')
})
