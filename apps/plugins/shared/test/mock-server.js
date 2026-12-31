// Tiny stand-in for the Vaakya API used by the plugin tests (NOT the real server).
// Run: node mock-server.js  -> prints "PORT <n>" once listening on 127.0.0.1.
// Routes mirror the real ones the plugins call; every route needs `Authorization: Bearer <KEY>`.
const http = require('node:http')
const fs = require('node:fs')
const path = require('node:path')

const KEY = ['vk', '0123456789ab', 'k'.repeat(32)].join('_') // fake test key (gitleaks:allow)
const SRT = fs.readFileSync(path.join(__dirname, 'fixtures', 'engine.srt'), 'utf8')
const log = []

const server = http.createServer((req, res) => {
  const chunks = []
  req.on('data', (c) => chunks.push(c))
  req.on('end', () => {
    const raw = Buffer.concat(chunks)
    const body = raw.toString('utf8')
    log.push({ method: req.method, url: req.url, auth: req.headers.authorization || '', type: req.headers['content-type'] || '', body, hex: raw.toString('hex') })
    const send = (status, data, type = 'application/json') => {
      res.writeHead(status, { 'content-type': type })
      res.end(typeof data === 'string' ? data : JSON.stringify(data))
    }
    if (req.url === '/__log') return send(200, log)
    if (req.headers.authorization !== `Bearer ${KEY}`) return send(401, { error: 'Please sign in.' })
    if (req.method === 'GET' && req.url === '/api/projects?depth=0&limit=50&sort=-updatedAt')
      return send(200, { docs: [{ id: 7, title: 'తెలుగు reel', status: 'done' }, { id: 8, title: 'Draft', status: 'processing' }] })
    if (req.method === 'GET' && req.url === '/api/me/summary') return send(200, { plan: 'pro', minutes: 100 })
    if (req.method === 'POST' && req.url === '/api/media-uploads') {
      const b = JSON.parse(body)
      return send(201, { id: 'u1', partSize: 4, totalParts: Math.max(1, Math.ceil(b.size / 4)), received: [], direct: false })
    }
    if (req.method === 'PUT' && /^\/api\/media-uploads\/u1\/parts\/\d+$/.test(req.url)) return send(200, { ok: true })
    if (req.method === 'POST' && req.url === '/api/media-uploads/u1/complete') return send(200, { id: 'u1', status: 'ready', error: null })
    if (req.method === 'POST' && req.url === '/api/projects?depth=0') return send(201, { doc: { id: 99, title: JSON.parse(body).title } })
    if (req.method === 'POST' && req.url === '/api/engine/projects/99/transcribe') return send(200, { jobId: 'j1' })
    const m = /^\/api\/engine\/projects\/(\d+)\/export-captions$/.exec(req.url)
    if (req.method === 'POST' && m) {
      if (m[1] === '8') return send(409, { error: 'No captions yet. Generate captions first.' })
      return send(200, SRT, 'text/plain; charset=utf-8')
    }
    send(404, { error: 'not found' })
  })
})
server.listen(0, '127.0.0.1', () => console.log(`PORT ${server.address().port}`))
