'use client'
import Link from 'next/link'
import { useEffect, useState } from 'react'
import { Icon } from './Icon'

type A = { enabled?: boolean; message?: string; link?: { label?: string; href?: string; trackAs?: string }; dismissible?: boolean; campaignId?: string; endsAt?: string }

export function Announcement({ data }: { data: A }) {
  const key = 'vk-ann-' + (data.campaignId || 'default')
  const [hidden, setHidden] = useState(false)
  useEffect(() => {
    try {
      if (localStorage.getItem(key)) setHidden(true)
    } catch {
      /* storage blocked */
    }
  }, [key])
  if (!data?.enabled || !data.message || hidden) return null
  if (data.endsAt && new Date(data.endsAt).getTime() < Date.now()) return null
  return (
    <div className="announce" role="region" aria-label="Announcement">
      <p className="wrap announce__inner">
        <span>{data.message}</span>
        {data.link?.href && data.link.label ? (
          <Link href={data.link.href} data-track={data.link.trackAs || 'announcement'} prefetch={false}>
            {data.link.label}
          </Link>
        ) : null}
        {data.dismissible !== false ? (
          <button
            type="button"
            className="announce__close"
            onClick={() => {
              setHidden(true)
              try {
                localStorage.setItem(key, '1')
              } catch {
                /* ignore */
              }
            }}
          >
            <Icon name="close" size={16} />
            <span className="sr-only">Dismiss announcement</span>
          </button>
        ) : null}
      </p>
    </div>
  )
}
