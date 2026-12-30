'use client'
/**
 * Settings → API keys: personal keys for the Vaakya MCP server (Claude Desktop / Code) and scripts.
 * Real endpoints only: GET /api/keys (list), POST /api/keys {name} (create; full key returned ONCE),
 * DELETE /api/keys/:id (revoke). Free plan keys are read-only (deploy/plan_limits.json mcp_access).
 */
import React, { useCallback, useEffect, useState } from 'react'
import { api } from './api'
import { I, useAction, useMe, useToast } from './kit'

type Key = { id: number | string; name: string; prefix: string; createdAt: string; lastUsedAt: string | null }

const when = (s: string | null) => (s ? new Date(s).toLocaleDateString('en-IN', { day: 'numeric', month: 'short', year: 'numeric' }) : 'never')

export function ApiKeys() {
  const { me } = useMe()
  const toast = useToast()
  const { busy, run } = useAction()
  const [keys, setKeys] = useState<Key[] | null>(null)
  const [err, setErr] = useState<string | null>(null)
  const [name, setName] = useState('Claude')
  const [fresh, setFresh] = useState<{ key: string; name: string } | null>(null)
  const [confirm, setConfirm] = useState<Key['id'] | null>(null)
  const readOnly = (me?.user?.plan.slug ?? 'free') === 'free'

  const load = useCallback(() => api<{ keys: Key[] }>('keys').then((r) => (setKeys(r.keys), setErr(null))).catch((e) => (setKeys([]), setErr((e as Error).message))), [])
  useEffect(() => {
    load()
  }, [load])

  const appUrl = typeof window === 'undefined' ? '' : window.location.origin
  const snippet = fresh
    ? JSON.stringify({ mcpServers: { vaakya: { command: '/path/to/vaakya-mcp', args: ['stdio'], env: { VAAKYA_API_URL: appUrl, VAAKYA_API_KEY: fresh.key } } } }, null, 2)
    : ''

  const copy = async (text: string, what: string) => {
    try {
      await navigator.clipboard.writeText(text)
      toast(`${what} copied`, 'success')
    } catch {
      toast('Copy failed — select the text and copy it yourself', 'error')
    }
  }

  return (
    <div className="col" style={{ gap: 12 }}>
      <p className="muted" style={{ margin: 0 }}>
        Connect Claude or another MCP app to your projects. Each key is shown once; we keep only a fingerprint.
        {readOnly ? ' On the Free plan keys can read projects and captions but not change or export anything.' : ''}
      </p>

      <form
        className="row wrap"
        onSubmit={(e) => {
          e.preventDefault()
          run('create', async () => {
            const r = await api<{ key: string }>('keys', { method: 'POST', body: { name: name.trim() || 'My key' } })
            setFresh({ key: r.key, name: name.trim() || 'My key' })
            setConfirm(null)
            await load()
          })
        }}
      >
        <label className="sr-only" htmlFor="apikey-name">
          Key name
        </label>
        <input id="apikey-name" className="input grow" style={{ minWidth: 160 }} value={name} maxLength={60} placeholder="Key name, e.g. Claude" onChange={(e) => setName(e.target.value)} data-testid="apikey-name" />
        <button className="btn sm primary" type="submit" disabled={busy !== null} data-testid="apikey-create">
          <I.plus width={14} height={14} /> Create key
        </button>
      </form>

      {fresh && (
        <div className="card col" style={{ gap: 8, borderColor: 'var(--turmeric)' }} data-testid="apikey-fresh" role="status">
          <strong>Copy “{fresh.name}” now — you won't see it again.</strong>
          <div className="row" style={{ gap: 8 }}>
            <code className="grow" style={{ overflowWrap: 'anywhere', fontFamily: 'var(--mono)', fontSize: 13 }} data-testid="apikey-value">
              {fresh.key}
            </code>
            <button className="btn sm" type="button" onClick={() => copy(fresh.key, 'Key')} data-testid="apikey-copy">
              Copy
            </button>
          </div>
          <details>
            <summary className="muted" style={{ cursor: 'pointer' }}>
              Claude Desktop config
            </summary>
            <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere', fontFamily: 'var(--mono)', fontSize: 12, margin: '8px 0' }}>{snippet}</pre>
            <button className="btn sm" type="button" onClick={() => copy(snippet, 'Config')}>
              Copy config
            </button>
          </details>
          <button className="btn sm ghost" type="button" style={{ alignSelf: 'flex-start' }} onClick={() => setFresh(null)}>
            I've saved it
          </button>
        </div>
      )}

      {err && <p className="muted" role="alert">{err}</p>}
      {keys === null ? (
        <p className="muted">Loading keys…</p>
      ) : keys.length === 0 ? (
        <p className="muted" data-testid="apikey-empty">
          No keys yet.
        </p>
      ) : (
        <ul className="col" style={{ gap: 8, listStyle: 'none', padding: 0, margin: 0 }} data-testid="apikey-list">
          {keys.map((k) => (
            <li key={k.id} className="row wrap" style={{ gap: 10, padding: '10px 12px', border: '1px solid var(--line)', borderRadius: 10 }} data-testid="apikey-row">
              <div className="col" style={{ gap: 2, minWidth: 0, flex: '1 1 220px' }}>
                <strong style={{ overflowWrap: 'anywhere' }}>{k.name}</strong>
                <span className="muted" style={{ fontSize: 12 }}>
                  <code style={{ fontFamily: 'var(--mono)' }}>vk_{k.prefix}_…</code> · created {when(k.createdAt)} · last used {when(k.lastUsedAt)}
                </span>
              </div>
              {confirm === k.id ? (
                <span className="row" style={{ gap: 6 }}>
                  <button className="btn sm danger" disabled={busy !== null} onClick={() => run('revoke', async () => { await api(`keys/${k.id}`, { method: 'DELETE' }); setConfirm(null); await load() }, 'Key revoked')} data-testid="apikey-revoke-confirm">
                    Revoke now
                  </button>
                  <button className="btn sm ghost" onClick={() => setConfirm(null)}>
                    Cancel
                  </button>
                </span>
              ) : (
                <button className="btn sm" onClick={() => setConfirm(k.id)} data-testid="apikey-revoke" aria-label={`Revoke ${k.name}`}>
                  <I.trash width={14} height={14} /> Revoke
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
