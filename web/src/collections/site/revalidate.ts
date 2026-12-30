import type { CollectionAfterChangeHook, CollectionAfterDeleteHook, GlobalAfterChangeHook } from 'payload'
import { sitePath } from './locales'

/**
 * ISR on publish: when a site document is published (or unpublished/deleted) the affected paths are revalidated.
 * Outside a Next.js runtime (seed script, int tests) next/cache throws — that is expected and ignored.
 */
export async function revalidate(paths: string[], everything = false) {
  try {
    const { revalidatePath } = await import('next/cache')
    if (everything) revalidatePath('/', 'layout')
    for (const p of new Set(paths)) revalidatePath(p)
    revalidatePath('/sitemap.xml')
  } catch {
    /* not inside Next (seed / tests) */
  }
}

type PathFn = (doc: Record<string, unknown>) => string[]

export const revalidateCollection = (toPaths: PathFn): { afterChange: CollectionAfterChangeHook; afterDelete: CollectionAfterDeleteHook } => ({
  afterChange: async ({ doc, previousDoc, req }) => {
    if (req.context?.disableRevalidate) return doc
    const publishedNow = doc._status === undefined || doc._status === 'published'
    const wasPublished = previousDoc?._status === 'published'
    if (publishedNow || wasPublished) await revalidate([...toPaths(doc), ...(previousDoc ? toPaths(previousDoc) : [])])
    return doc
  },
  afterDelete: async ({ doc, req }) => {
    if (!req.context?.disableRevalidate) await revalidate(toPaths(doc))
    return doc
  },
})

export const revalidateGlobal: GlobalAfterChangeHook = async ({ doc, req }) => {
  if (!req.context?.disableRevalidate) await revalidate([], true)
  return doc
}

export const pagePaths: PathFn = (d) => [sitePath(String(d.slug ?? ''), String(d.locale ?? 'en'))]
