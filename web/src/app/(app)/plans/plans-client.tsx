'use client'
import React, { useEffect, useState } from 'react'
import { api } from '../_ui/api'
import { RequireAuth, Shell, TourHost, useMe } from '../_ui/kit'

const inr = (paise?: number | null) => (paise ? `₹${(paise / 100).toLocaleString('en-IN')}` : '₹0')

function Plans() {
  const { me } = useMe()
  const [plans, setPlans] = useState<any[] | null>(null)
  const [err, setErr] = useState<string | null>(null)
  useEffect(() => {
    api('plans?limit=50&sort=sort').then((r) => setPlans((r.plans ?? r.docs ?? []).filter((p: any) => p.active !== false))).catch((e) => setErr((e as Error).message))
  }, [])
  const cur = me?.user?.plan.slug
  const main = (plans ?? []).filter((p) => p.kind !== 'addon' && p.kind !== 'topup')
  const extras = (plans ?? []).filter((p) => p.kind === 'addon' || p.kind === 'topup')
  return (
    <Shell title="Plans">
      <div className="page">
        <h1>Minutes, made simple.</h1>
        <p className="muted" style={{ marginTop: 0 }}>One allowance covers captions and Auto Trim. Your own AI keys never use it.</p>
        {err && <p className="err">{err}</p>}
        {!plans && !err && <p className="muted">Loading plans…</p>}
        <div className="grid c4" style={{ marginTop: 18 }} data-testid="plan-grid" data-tour="plans">
          {main.map((p) => (
            <div key={p.id} className="card col" style={{ gap: 8, borderColor: p.slug === cur ? 'var(--turmeric)' : undefined }}>
              <div className="row">
                <b className="grow" style={{ fontSize: 18 }}>{p.name}</b>
                {p.slug === cur && <span className="chip on">Current</span>}
              </div>
              <div className="vk-serif" style={{ fontSize: 34 }}>{inr(p.priceInrPaise)}</div>
              <span className="faint" style={{ fontSize: 13 }}>{p.kind === 'sub' || p.kind === 'subscription' ? 'per month' : p.kind === 'pass' ? `${p.periodDays ?? 7}-day pass` : 'free'}</span>
              <span>{p.minutes} min · {p.storageGb} GB · up to {p.maxHeight >= 2160 ? '4K' : `${p.maxHeight}p`}</span>
              <button className="btn sm" disabled title="Checkout opens when payments go live (test mode is in the API only)" data-testid="choose-plan">
                {p.slug === cur ? 'Your plan' : 'Choose'}
              </button>
            </div>
          ))}
        </div>
        {extras.length > 0 && (
          <div className="grid c2" style={{ marginTop: 18 }}>
            {extras.map((p) => (
              <div key={p.id} className="card row">
                <div className="grow">
                  <b>{p.name}</b>
                  <div className="faint" style={{ fontSize: 13 }}>{p.kind === 'topup' ? 'Never expires' : 'Needs a subscription'}</div>
                </div>
                <b>{inr(p.priceInrPaise)}</b>
                <button className="btn sm" disabled title="Checkout opens when payments go live">Buy</button>
              </div>
            ))}
          </div>
        )}
      </div>
    </Shell>
  )
}

export default function PlansClient() {
  return (
    <RequireAuth>
      <TourHost steps={[{ sel: '[data-tour="plans"]', title: 'Plans', body: 'Every plan shares one minute allowance for captions and Auto Trim.' }]}>
        <Plans />
      </TourHost>
    </RequireAuth>
  )
}
