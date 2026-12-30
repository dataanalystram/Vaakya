'use client'
import { useRouter } from 'next/navigation'
import { useEffect } from 'react'

/**
 * Payload live preview (server-rendered): tell the admin we are ready, then refresh the RSC payload whenever the
 * admin reports a document event (autosave / save). Equivalent to @payloadcms/live-preview-react's RefreshRouteOnSave.
 */
export function LivePreviewListener({ serverURL }: { serverURL: string }) {
  const router = useRouter()
  useEffect(() => {
    const target = window.opener || (window.parent !== window ? window.parent : null)
    target?.postMessage({ type: 'payload-live-preview', ready: true }, serverURL)
    let t: ReturnType<typeof setTimeout> | undefined
    const onMessage = (e: MessageEvent) => {
      if (e.origin !== serverURL) return
      if (e.data?.type === 'payload-document-event' || e.data?.type === 'payload-live-preview') {
        clearTimeout(t)
        t = setTimeout(() => router.refresh(), 250)
      }
    }
    window.addEventListener('message', onMessage)
    return () => window.removeEventListener('message', onMessage)
  }, [router, serverURL])
  return (
    <a className="preview-badge" href={`/exit-preview`}>
      Preview mode — exit
    </a>
  )
}
