import Image from 'next/image'
import type { Doc } from './lib/data'

/** Responsive image from a site-media doc. Alt comes from the CMS (required there). */
export function SiteImage({ media, sizes = '(min-width: 1024px) 60vw, 100vw', priority, className }: { media: Doc | null | undefined; sizes?: string; priority?: boolean; className?: string }) {
  if (!media || typeof media !== 'object' || !media.url) return null
  return (
    <Image
      className={className}
      src={media.url}
      alt={media.alt ?? ''}
      width={media.width ?? 1200}
      height={media.height ?? 675}
      sizes={sizes}
      priority={priority}
      unoptimized={process.env.SITE_IMAGES_UNOPTIMIZED === '1'}
    />
  )
}
