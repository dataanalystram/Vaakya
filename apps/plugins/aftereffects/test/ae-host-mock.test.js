// Runs "Vaakya Captions.jsx" in Node with a MOCK After Effects / ScriptUI host. This checks the
// script's own logic (UI wiring, curl config + real curl against a mock Vaakya server, cue -> layer
// timing, text style) — it does NOT prove the script works in After Effects. NOT TESTED in AE.
const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const vm = require('node:vm')
const { spawn, execSync } = require('node:child_process')

const SRC = fs.readFileSync(path.join(__dirname, '..', 'Vaakya Captions.jsx'), 'utf8')
const FIX = path.join(__dirname, '..', '..', 'shared', 'test', 'fixtures')
const KEY = ['vk', '0123456789ab', 'k'.repeat(32)].join('_') // fake test key (gitleaks:allow)
let server
let base

test.before(async () => {
  server = spawn(process.execPath, [path.join(__dirname, '..', '..', 'shared', 'test', 'mock-server.js')], { stdio: ['ignore', 'pipe', 'inherit'] })
  base = await new Promise((resolve, reject) => {
    server.stdout.on('data', (d) => {
      const m = /PORT (\d+)/.exec(String(d))
      if (m) resolve(`http://127.0.0.1:${m[1]}`)
    })
    server.on('error', reject)
  })
})
test.after(() => server && server.kill())

class El {
  constructor(type, text, props) {
    this.type = type
    this.children = []
    this.items = []
    this._sel = null
    this.value = false
    this.props = props || {}
    this.layout = { layout() {} }
    if (type === 'dropdownlist' && Array.isArray(text)) {
      text.forEach((t) => this.add('item', t))
      this.text = ''
    } else this.text = text === undefined ? '' : String(text)
  }
  add(type, a, b, c) {
    if (this.type === 'dropdownlist' && type === 'item') {
      const it = { text: a, index: this.items.length }
      this.items.push(it)
      return it
    }
    const el = new El(type, b, c)
    this.children.push(el)
    return el
  }
  removeAll() {
    this.items = []
    this._sel = null
  }
  get selection() {
    return this._sel
  }
  set selection(v) {
    this._sel = typeof v === 'number' ? this.items[v] : v
  }
  all() {
    return [this, ...this.children.flatMap((c) => c.all())]
  }
}

function makeHost({ withJson = true } = {}) {
  const windows = []
  const layers = []
  const calls = []
  const settings = {}
  const undo = { begin: 0, end: 0 }
  class Window extends El {
    constructor(type, title) {
      super('window', title)
      windows.push(this)
    }
    center() {}
    show() {}
  }
  class Panel extends El {}
  class CompItem {
    constructor() {
      this.width = 1080
      this.height = 1920
      this.duration = 4
      this.time = 0
      this.layers = {
        addText: (text) => {
          const doc = { text, resetCharStyle() { this.reset = true } }
          const layer = {
            name: '',
            startTime: 1.5, // as if "Create Layers at Composition Start Time" were off
            inPoint: 1.5,
            outPoint: 4,
            source: { value: doc },
            position: null,
            property(n) {
              if (n === 'Source Text') return { value: { ...this.source.value }, setValue: (v) => (this.source.value = v) }
              if (n === 'ADBE Transform Group') return { property: (p) => (p === 'ADBE Position' ? { setValue: (v) => (this.position = v) } : null) }
              return null
            },
          }
          layers.push(layer)
          return layer
        },
      }
    }
  }
  const comp = new CompItem()
  class File {
    constructor(p) {
      this.fsName = p
      this.encoding = ''
    }
    get exists() {
      return fs.existsSync(this.fsName)
    }
    open(m) {
      this.m = m
      this.buf = ''
      return m !== 'r' || fs.existsSync(this.fsName)
    }
    read() {
      return fs.readFileSync(this.fsName, 'utf8')
    }
    write(t) {
      this.buf += t
    }
    close() {
      if (this.m === 'w') fs.writeFileSync(this.fsName, this.buf, 'utf8')
    }
    remove() {
      fs.unlinkSync(this.fsName)
    }
  }
  File.dialogResult = null
  File.openDialog = () => File.dialogResult
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'vaakya-ae-'))
  const ctx = {
    $: { os: 'Macintosh OS 15.0' },
    app: {
      project: { activeItem: comp },
      settings: {
        haveSetting: (s, k) => `${s}/${k}` in settings,
        getSetting: (s, k) => settings[`${s}/${k}`],
        saveSetting: (s, k, v) => (settings[`${s}/${k}`] = v),
      },
      beginUndoGroup: () => undo.begin++,
      endUndoGroup: () => undo.end++,
    },
    CompItem,
    Panel,
    Window,
    File,
    Folder: { temp: { fsName: tmp } },
    ParagraphJustification: { CENTER_JUSTIFY: 'CENTER' },
    system: {
      callSystem: (cmd) => {
        calls.push(cmd)
        try {
          return execSync(cmd, { encoding: 'utf8' })
        } catch (e) {
          return `${e.stdout || ''}${e.stderr || ''}`
        }
      },
    },
  }
  vm.createContext(ctx)
  if (!withJson) vm.runInContext('delete this.JSON', ctx)
  vm.runInContext(SRC, ctx, { filename: 'Vaakya Captions.jsx' })
  const w = windows[0]
  const all = w.all()
  const edits = all.filter((e) => e.type === 'edittext')
  const button = (t) => all.find((e) => e.type === 'button' && e.text === t)
  const ui = {
    server: edits[0],
    key: edits[1],
    font: edits[2],
    size: edits[3],
    colour: edits[4],
    height: edits[5],
    remember: all.filter((e) => e.type === 'checkbox')[0],
    atPlayhead: all.filter((e) => e.type === 'checkbox')[1],
    projects: all.filter((e) => e.type === 'dropdownlist')[0],
    script: all.filter((e) => e.type === 'dropdownlist')[1],
    info: all.find((e) => e.type === 'statictext' && e.props.multiline),
    connect: button('Connect / refresh'),
    create: button('Create text layers'),
    file: button('Load .srt file…'),
  }
  return { ui, comp, layers, calls, settings, undo, tmp, File, ctx }
}

const serverLog = async () => (await fetch(`${base}/__log`)).json()

for (const withJson of [true, false]) {
  test(`connect lists projects through real curl; key stays out of the command line${withJson ? '' : ' (no JSON global, ES3 fallback parser)'}`, () => {
    const h = makeHost({ withJson })
    h.ui.server.text = base
    h.ui.key.text = KEY
    h.ui.connect.onClick()
    assert.equal(h.ui.info.text, 'Pick a project, then Create text layers.')
    assert.deepEqual(h.ui.projects.items.map((i) => i.text), ['తెలుగు reel', 'Draft (processing)'])
    assert.equal(h.calls.length, 1)
    assert.ok(!h.calls[0].includes(KEY), 'key not on the command line')
    assert.deepEqual(fs.readdirSync(h.tmp), [], 'temp config/output files removed')
    assert.equal(h.settings['Vaakya Captions/key'], '', 'key not remembered unless asked')
  })
}

test('creates one text layer per cue with in/out points, font, size, colour, position (Roman script)', async () => {
  const h = makeHost()
  h.ui.server.text = base
  h.ui.key.text = KEY
  h.ui.remember.value = true
  h.ui.connect.onClick()
  h.ui.script.selection = 1
  h.ui.font.text = 'NotoSansTelugu-Bold'
  h.ui.size.text = '72'
  h.ui.colour.text = '#ff0000'
  h.ui.create.onClick()
  assert.equal(h.ui.info.text, 'Created 3 text layers.')
  assert.deepEqual(h.layers.map((l) => [l.startTime, l.inPoint, l.outPoint]), [
    [0, 0, 1.84],
    [0, 1.84, 3.5],
    [0, 3.5, 4], // cue ends at 5.02, clamped to the 4 s comp
  ])
  const d = h.layers[1].source.value
  assert.equal(d.text, 'ఈ video లో\nమనం office గురించి')
  assert.equal(d.font, 'NotoSansTelugu-Bold')
  assert.equal(d.fontSize, 72)
  assert.deepEqual(Array.from(d.fillColor), [1, 0, 0])
  assert.equal(d.applyFill, true)
  assert.equal(d.justification, 'CENTER')
  assert.equal(d.reset, true)
  assert.deepEqual(Array.from(h.layers[0].position), [540, 1920 * 0.85])
  assert.equal(h.layers[0].name, 'Vaakya 1: నమస్కారం అందరికీ')
  assert.deepEqual(h.undo, { begin: 1, end: 1 })
  assert.equal(h.settings['Vaakya Captions/key'], KEY)
  const log = await serverLog()
  const exp = log.filter((r) => r.url === '/api/engine/projects/7/export-captions').pop()
  assert.equal(exp.method, 'POST')
  assert.equal(exp.type, 'application/json')
  assert.deepEqual(JSON.parse(exp.body), { format: 'srt', script: 'roman' })
  assert.equal(exp.auth, `Bearer ${KEY}`)
  assert.deepEqual(fs.readdirSync(h.tmp), [])
})

test('server errors reach the panel (no captions yet; wrong key)', () => {
  const h = makeHost()
  h.ui.server.text = base
  h.ui.key.text = KEY
  h.ui.connect.onClick()
  h.ui.projects.selection = 1
  h.ui.create.onClick()
  assert.equal(h.ui.info.text, 'No captions yet. Generate captions first.')
  assert.equal(h.layers.length, 0)
  h.ui.key.text = ['vk', 'ffffffffffff', 'z'.repeat(32)].join('_')
  h.ui.connect.onClick()
  assert.equal(h.ui.info.text, 'Please sign in.')
})

test('input checks before any network call', () => {
  const h = makeHost()
  h.ui.server.text = 'http://example.com'
  h.ui.key.text = KEY
  h.ui.connect.onClick()
  assert.match(h.ui.info.text, /Enter your Vaakya address/)
  h.ui.server.text = base
  h.ui.key.text = 'nope'
  h.ui.connect.onClick()
  assert.match(h.ui.info.text, /does not look like a Vaakya API key/)
  assert.equal(h.calls.length, 0)
})

test('Load .srt file: offline path, playhead offset, cues past the comp end are skipped', () => {
  const h = makeHost()
  h.File.dialogResult = new h.File(path.join(FIX, 'messy.srt'))
  h.comp.time = 1
  h.ui.atPlayhead.value = true
  h.ui.file.onClick()
  // messy.srt valid cues: 1.5-2.25, 3-4, 360000-360001; +1 s playhead offset on a 4 s comp
  assert.equal(h.ui.info.text, 'Created 1 text layer; 2 cue(s) past the end of the comp were skipped.')
  assert.deepEqual(h.layers.map((l) => [l.inPoint, l.outPoint]), [[2.5, 3.25]])
})

test('bad colour / size are refused without touching the comp', () => {
  const h = makeHost()
  h.File.dialogResult = new h.File(path.join(FIX, 'engine.srt'))
  h.ui.colour.text = 'red'
  h.ui.file.onClick()
  assert.match(h.ui.info.text, /Colour must look like/)
  h.ui.colour.text = '#fff'
  h.ui.size.text = '0'
  h.ui.file.onClick()
  assert.match(h.ui.info.text, /Size must be between/)
  assert.equal(h.layers.length, 0)
  assert.deepEqual(h.undo, { begin: 0, end: 0 })
})
