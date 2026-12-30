import type { Metadata } from 'next'
import { DEFAULT_LOCALE, NON_DEFAULT_LOCALES } from '@/collections/site/locales'
import { CmsPage, cmsMetadata } from '@/components/site/CmsPage'

export const revalidate = 3600
export const dynamicParams = true
export async function generateStaticParams() {
  return [] // rendered on first request, then cached; publishing revalidates the path
}

type Props = { params: Promise<{ slug?: string[] }> }

async function parse(props: Props) {
  const { slug: segments = [] } = await props.params
  const segs = segments.map((s) => decodeURIComponent(s).toLowerCase())
  let locale = DEFAULT_LOCALE as string
  if (segs[0] && NON_DEFAULT_LOCALES.includes(segs[0])) locale = segs.shift() as string
  return { locale, slug: segs.length ? segs.join('/') : 'home', path: '/' + segments.join('/') }
}

export async function generateMetadata(props: Props): Promise<Metadata> {
  const { slug, locale } = await parse(props)
  return cmsMetadata(slug, locale)
}

export default async function SitePage(props: Props) {
  const { slug, locale, path } = await parse(props)
  return <CmsPage slug={slug} locale={locale} path={path} />
}
