'use client'
import React, { useEffect, useState } from 'react'
import { deviceKeyInfo, removeDeviceKey, saveDeviceKey, testDeviceKey } from '@/lib/device-key'
import { useAction } from './kit'

/** ElevenLabs key kept in this browser only (see lib/device-key.ts). */
export function DeviceKeyCard() {
  const [info, setInfo] = useState<{ masked: string; savedAt: string } | null>(null)
  const [key, setKey] = useState('')
  const [state, setState] = useState<'' | 'ok' | string>('')
  const { busy, run } = useAction()
  const load = () => deviceKeyInfo('elevenlabs').then(setInfo).catch(() => setInfo(null))
  useEffect(() => {
    void load()
  }, [])
  const test = async () => {
    try {
      await testDeviceKey('elevenlabs')
      setState('ok')
    } catch (e) {
      setState((e as Error).message)
    }
  }
  return (
    <div className="card" data-testid="device-key-elevenlabs">
      <div className="row wrap">
        <strong style={{ fontSize: 16 }}>ElevenLabs Scribe, key on this device</strong>
        <span className="badge free">Recommended</span>
        <div className="spacer" />
        {info && <span className={`chip ${state === 'ok' ? 'jade' : state ? 'warn' : ''}`}>{state === 'ok' ? 'Working' : state ? 'Not working' : 'Saved on this device'}</span>}
      </div>
      <p className="muted" style={{ margin: '6px 0 12px' }}>
        Your key stays in this browser, encrypted. Your browser sends the audio straight to ElevenLabs, so Vaakya never sees the key. You pay ElevenLabs directly: $0.20 per hour of audio, with a free monthly allowance.
      </p>
      {info && (
        <div className="row wrap" style={{ marginBottom: 10, fontSize: 13 }}>
          <span className="vk-mono">{info.masked}</span>
          {state && state !== 'ok' && <span className="err">{state}</span>}
        </div>
      )}
      {!info ? (
        <div className="col">
          <ol style={{ margin: 0, paddingLeft: 20 }} className="muted">
            <li>Sign in to ElevenLabs.</li>
            <li>Open Developers, then API Keys, then Create API key. Allow Speech to Text.</li>
            <li>Paste it below. It is saved in this browser only.</li>
          </ol>
          <a href="https://elevenlabs.io/app/developers/api-keys" target="_blank" rel="noopener noreferrer" className="btn sm" style={{ alignSelf: 'flex-start' }}>
            Get your key ↗
          </a>
          <div className="field">
            <label htmlFor="device-key-input">Paste your key</label>
            <input id="device-key-input" className="input vk-mono" type="password" autoComplete="off" value={key} onChange={(e) => setKey(e.target.value)} placeholder="Paste here" data-testid="device-key-input" />
          </div>
          <button
            className="btn primary sm"
            style={{ alignSelf: 'flex-start' }}
            disabled={busy !== null || !key}
            data-testid="device-key-save"
            onClick={() =>
              run(
                'save',
                async () => {
                  await saveDeviceKey('elevenlabs', key)
                  setKey('')
                  await load()
                  await test()
                },
                'Saved on this device',
              )
            }
          >
            Save on this device &amp; test
          </button>
        </div>
      ) : (
        <div className="row wrap">
          <button className="btn sm" disabled={busy !== null} onClick={() => run('test', test)} data-testid="device-key-test">
            {busy === 'test' ? 'Testing…' : 'Test key'}
          </button>
          <button
            className="btn sm danger"
            disabled={busy !== null}
            data-testid="device-key-remove"
            onClick={() =>
              run(
                'del',
                async () => {
                  await removeDeviceKey('elevenlabs')
                  setState('')
                  await load()
                },
                'Removed from this device',
              )
            }
          >
            Remove
          </button>
        </div>
      )}
    </div>
  )
}
