/*
 * Vaakya app API client for editor plugins (Premiere Pro UXP panel; Node for tests).
 * Same endpoints the Vaakya MCP server uses (engine/crates/vaakya-mcp/src/tools.rs):
 *   GET  /api/me/summary                              check the key, read the plan
 *   GET  /api/projects?depth=0&limit=..&sort=-updatedAt  the key owner's projects (Payload REST)
 *   POST /api/engine/projects/:id/export-captions      {format, script} -> caption file text
 *   POST /api/media-uploads {filename,size,mime}       resumable upload; then parts, then /complete
 *   POST /api/projects {title, upload}                 create a project from an upload
 *   POST /api/engine/projects/:id/transcribe           start captioning (uses minutes)
 * Auth: `Authorization: Bearer vk_...` (Settings > API keys). Free-plan keys are read-only, so
 * export-captions / uploads (POST) answer 403 on Free.
 * Copy lives in premiere/lib/; a unit test fails if it drifts. Edit here, then run scripts/sync-shared.sh.
 */
'use strict'

const Shared = typeof VaakyaShared !== 'undefined' ? VaakyaShared : require('./vaakya-shared.js') // eslint-disable-line no-undef

class VaakyaApiError extends Error {
  constructor(status, message, upgrade) {
    super(message)
    this.status = status
    this.upgrade = Boolean(upgrade)
  }
}

function createClient({ server, key, fetchImpl }) {
  const root = Shared.apiRoot(server)
  if (!root) throw new VaakyaApiError(0, 'Enter your Vaakya address, e.g. https://vaakya.app (http only for localhost).')
  const k = Shared.trim(key || '')
  if (!Shared.keyLooksValid(k)) throw new VaakyaApiError(0, 'That does not look like a Vaakya API key (vk_…). Create one in Vaakya > Settings > API keys.')
  const doFetch = fetchImpl || (typeof fetch !== 'undefined' ? fetch : null)
  if (!doFetch) throw new VaakyaApiError(0, 'No fetch() in this host.')
  const auth = { authorization: `Bearer ${k}` }

  async function call(method, path, { json, body, headers, text } = {}) {
    const h = { ...auth, ...(headers || {}) }
    let payload = body
    if (json !== undefined) {
      h['content-type'] = 'application/json'
      payload = JSON.stringify(json)
    }
    let res
    try {
      res = await doFetch(`${root}/${path}`, { method, headers: h, body: payload })
    } catch (e) {
      throw new VaakyaApiError(0, `Could not reach ${root}: ${e && e.message ? e.message : e}`)
    }
    const raw = await res.text()
    if (!res.ok) {
      let upgrade = false
      try {
        upgrade = Boolean(JSON.parse(raw).upgrade)
      } catch (_) {}
      throw new VaakyaApiError(res.status, Shared.errorText(res.status, raw), upgrade)
    }
    if (text) return raw
    try {
      return raw ? JSON.parse(raw) : {}
    } catch (_) {
      throw new VaakyaApiError(res.status, 'Vaakya sent a reply that is not JSON.')
    }
  }

  return {
    root,
    summary: () => call('GET', 'me/summary'),

    /** [{id, title, status, language, updatedAt}] newest first. */
    async listProjects(limit = 50) {
      const r = await call('GET', `projects?depth=0&limit=${Math.max(1, Math.min(100, limit | 0))}&sort=-updatedAt`)
      return (r.docs || []).map((p) => ({ id: p.id, title: p.title || `Project ${p.id}`, status: p.status || 'draft', language: p.language || '', updatedAt: p.updatedAt || '' }))
    },

    /** Caption file text (SRT by default). */
    exportCaptions(projectId, format = 'srt', script = 'native') {
      return call('POST', `engine/projects/${encodeURIComponent(projectId)}/export-captions`, { json: Shared.exportBody(format, script), text: true })
    },

    /**
     * Upload bytes (Uint8Array) with the resumable flow, create a project, optionally start captions.
     * Returns {projectId, uploadId, transcription: {started, error?}}.
     */
    async uploadAndCreate({ bytes, filename, mime, title, startTranscription = false, onProgress }) {
      const size = bytes.byteLength
      const up = await call('POST', 'media-uploads', { json: { filename, size, mime } })
      if (up.id === undefined || !(up.partSize > 0)) throw new VaakyaApiError(0, 'Upload was not created.')
      const total = up.totalParts || 1
      for (let n = 1; n <= total; n += 100) {
        const last = Math.min(total, n + 99)
        let urls = []
        if (up.direct) {
          const batch = []
          for (let i = n; i <= last; i++) batch.push(i)
          urls = (await call('GET', `media-uploads/${up.id}/part-urls?parts=${batch.join(',')}`)).urls || []
        }
        for (let i = n; i <= last; i++) {
          const from = up.partSize * (i - 1)
          const part = bytes.subarray(from, Math.min(size, from + up.partSize))
          if (up.direct) {
            const u = urls.find((x) => x.n === i)
            if (!u) throw new VaakyaApiError(0, `No upload address for part ${i}.`)
            const r = await doFetch(u.url, { method: 'PUT', body: part })
            if (!r.ok) throw new VaakyaApiError(r.status, `Storage refused part ${i} (HTTP ${r.status}).`)
          } else {
            await call('PUT', `media-uploads/${up.id}/parts/${i}`, { body: part, headers: { 'content-type': 'application/octet-stream' } })
          }
          if (onProgress) onProgress(i / total)
        }
      }
      const done = await call('POST', `media-uploads/${up.id}/complete`, { json: {} })
      if (done && done.error) throw new VaakyaApiError(0, `Vaakya could not use this file: ${done.error}`)
      const created = await call('POST', 'projects?depth=0', { json: { title: Shared.safeName(title), upload: up.id } })
      const p = created.doc || created
      const out = { projectId: p.id, uploadId: up.id, transcription: null }
      if (startTranscription) {
        try {
          await call('POST', `engine/projects/${encodeURIComponent(p.id)}/transcribe`, { json: {} })
          out.transcription = { started: true }
        } catch (e) {
          out.transcription = { started: false, error: e.message, upgrade: e.upgrade }
        }
      }
      return out
    },
  }
}

const VaakyaApi = { createClient, VaakyaApiError }
if (typeof module !== 'undefined' && module.exports) module.exports = VaakyaApi
