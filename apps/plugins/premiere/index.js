/*
 * Vaakya Captions — Premiere Pro UXP panel. NOT TESTED inside Premiere Pro (no Adobe apps in the
 * build sandbox); the shared parser/API client in lib/ is unit-tested with node --test.
 *
 * Premiere UXP API calls used (developer.adobe.com/premiere-pro/uxp/ppro-reference, Premiere 25.6+):
 *   Project.getActiveProject(), project.getInsertionBin(), project.importFiles(paths, suppressUI, bin, asNumberedStills),
 *   project.getActiveSequence(), sequence.name,
 *   EncoderManager.getManager(), EncoderManager.getExportFileExtension(sequence, presetPath),
 *   encoderManager.exportSequence(sequence, Constants.ExportType.IMMEDIATELY, outputFile, presetFile, exportFull)
 * UXP: require('uxp').storage.localFileSystem / secureStorage / formats, fetch (network permission "all").
 */
const ppro = require('premierepro')
const uxp = require('uxp')
const { localFileSystem, secureStorage, formats } = uxp.storage
const Shared = require('./lib/vaakya-shared.js')
const { createClient } = require('./lib/vaakya-api.js')

const $ = (id) => document.getElementById(id)
let client = null

function status(msg, isError) {
  const el = $('status')
  el.textContent = msg
  el.className = isError ? 'error' : ''
}

async function guarded(label, fn) {
  try {
    status(`${label}…`)
    await fn()
  } catch (e) {
    status(`${label} failed: ${e && e.message ? e.message : e}`, true)
  }
}

async function loadSaved() {
  $('server').value = localStorage.getItem('vaakya.server') || 'https://vaakya.app'
  try {
    const bytes = await secureStorage.getItem('vaakya.key')
    if (bytes && bytes.length) $('key').value = String.fromCharCode.apply(null, Array.from(bytes)) // key is ASCII
  } catch (_) {
    /* nothing saved yet */
  }
  const preset = localStorage.getItem('vaakya.presetName')
  if (preset) $('presetName').textContent = `Preset: ${preset}`
  if ($('key').value) await connect()
}

async function connect() {
  await guarded('Connecting', async () => {
    const server = $('server').value
    const key = $('key').value
    client = createClient({ server, key })
    const s = await client.summary()
    localStorage.setItem('vaakya.server', server)
    await secureStorage.setItem('vaakya.key', Shared.trim(key))
    $('work').className = ''
    await refresh()
    const free = s && s.plan === 'free'
    status(`Connected (${s && s.plan ? s.plan : 'unknown'} plan).${free ? ' Free-plan keys are read-only: caption export and uploads will be refused until you upgrade.' : ''}`)
  })
}

async function forget() {
  try {
    await secureStorage.removeItem('vaakya.key')
  } catch (_) {}
  $('key').value = ''
  client = null
  $('work').className = 'hidden'
  status('Key removed from this computer.')
}

async function refresh() {
  if (!client) return
  const projects = await client.listProjects(50)
  const sel = $('project')
  sel.innerHTML = ''
  for (const p of projects) {
    const o = document.createElement('option')
    o.value = String(p.id)
    o.textContent = `${p.title}${p.status === 'done' ? '' : ` (${p.status})`}`
    sel.appendChild(o)
  }
  if (!projects.length) status('No projects in this Vaakya account yet.')
}

async function importCaptions() {
  await guarded('Importing captions', async () => {
    if (!client) throw new Error('Connect first.')
    const sel = $('project')
    const id = sel.value
    if (!id) throw new Error('Pick a project.')
    const title = sel.options[sel.selectedIndex].textContent
    const script = $('script').value
    const srt = await client.exportCaptions(id, 'srt', script)
    const cues = Shared.parseSrt(srt)
    if (!cues.length) throw new Error('Vaakya returned no caption cues for this project.')
    const project = await ppro.Project.getActiveProject()
    if (!project) throw new Error('Open a Premiere project first.')
    const tmp = await localFileSystem.getTemporaryFolder()
    const name = `${Shared.safeName(title)} (${script}).srt`
    const file = await tmp.createFile(name, { overwrite: true })
    await file.write(srt, { format: formats.utf8 })
    const bin = await project.getInsertionBin()
    const ok = await project.importFiles([file.nativePath], true, bin, false)
    if (!ok) throw new Error('Premiere did not import the .srt file.')
    status(`Imported "${name}" (${cues.length} captions) into the project bin.\nDrag it onto the active sequence to create the caption track.`)
  })
}

async function choosePreset() {
  await guarded('Choosing preset', async () => {
    const f = await localFileSystem.getFileForOpening({ types: ['epr'] })
    if (!f || Array.isArray(f)) return status('No preset chosen.')
    localStorage.setItem('vaakya.presetToken', await localFileSystem.createPersistentToken(f))
    localStorage.setItem('vaakya.presetName', f.name)
    $('presetName').textContent = `Preset: ${f.name}`
    status('Preset saved.')
  })
}

const MIME = { wav: 'audio/wav', mp3: 'audio/mpeg', aac: 'audio/aac', m4a: 'audio/mp4', aif: 'audio/aiff', aiff: 'audio/aiff', mp4: 'video/mp4' }
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

/** Wait until the exported file exists and its size stops changing (export may finish after the promise). */
async function waitForFile(folder, name, timeoutMs) {
  const t0 = Date.now()
  let last = -1
  let stable = 0
  while (Date.now() - t0 < timeoutMs) {
    try {
      const e = await folder.getEntry(name)
      const meta = await e.getMetadata()
      if (meta.size > 0 && meta.size === last) {
        if (++stable >= 3) return e
      } else stable = 0
      last = meta.size
    } catch (_) {
      /* not there yet */
    }
    await sleep(1000)
  }
  throw new Error('The audio export did not finish in time.')
}

async function sendAudio() {
  await guarded('Sending sequence audio', async () => {
    if (!client) throw new Error('Connect first.')
    const token = localStorage.getItem('vaakya.presetToken')
    if (!token) throw new Error('Choose an audio export preset (.epr) first.')
    const preset = await localFileSystem.getEntryForPersistentToken(token)
    const project = await ppro.Project.getActiveProject()
    const seq = project && (await project.getActiveSequence())
    if (!seq) throw new Error('Open a sequence first.')
    let ext = 'wav'
    try {
      ext = String(await ppro.EncoderManager.getExportFileExtension(seq, preset.nativePath)).replace(/^\./, '') || 'wav'
    } catch (_) {}
    const tmp = await localFileSystem.getTemporaryFolder()
    const name = `${Shared.safeName(seq.name)}-vaakya.${ext}`
    try {
      await (await tmp.getEntry(name)).delete()
    } catch (_) {}
    const out = `${tmp.nativePath}/${name}`.replace(/\\/g, '/')
    const enc = ppro.EncoderManager.getManager()
    status('Exporting sequence audio…')
    const started = await enc.exportSequence(seq, ppro.Constants.ExportType.IMMEDIATELY, out, preset.nativePath, true)
    if (started === false) throw new Error('Premiere refused the export (check the preset is an audio preset).')
    const file = await waitForFile(tmp, name, 30 * 60 * 1000)
    const bytes = new Uint8Array(await file.read({ format: formats.binary }))
    status(`Uploading ${(bytes.byteLength / 1048576).toFixed(1)} MB…`)
    const r = await client.uploadAndCreate({
      bytes,
      filename: name,
      mime: MIME[ext.toLowerCase()] || 'application/octet-stream',
      title: seq.name,
      startTranscription: $('transcribe').checked,
      onProgress: (p) => status(`Uploading… ${Math.round(p * 100)}%`),
    })
    try {
      await file.delete()
    } catch (_) {}
    let msg = `Created Vaakya project ${r.projectId} from "${seq.name}".`
    if (r.transcription) msg += r.transcription.started ? ' Captions are being made; refresh the list in a minute.' : ` Captions did not start: ${r.transcription.error}`
    status(msg, Boolean(r.transcription && !r.transcription.started))
    await refresh()
  })
}

$('connect').addEventListener('click', connect)
$('forget').addEventListener('click', forget)
$('refresh').addEventListener('click', () => guarded('Refreshing', async () => (await refresh(), status('List updated.'))))
$('import').addEventListener('click', importCaptions)
$('preset').addEventListener('click', choosePreset)
$('send').addEventListener('click', sendAudio)

uxp.entrypoints.setup({ panels: { vaakyaPanel: { show() {} } } })
loadSaved()
