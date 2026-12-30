import type { Metadata } from 'next'
import { notFound } from 'next/navigation'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { JsonLd } from '@/components/site/JsonLd'
import { getBySlug, getSiteChrome, list } from '@/components/site/lib/data'
import { breadcrumbs } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { siteOrigin } from '@/components/site/lib/url'
import { PostList } from '../../PostList'

export const revalidate = 3600
export async function generateStaticParams() {
  return []
}
type Props = { params: Promise<{ slug: string }> }

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const c = await getBySlug('categories', (await params).slug, 0)
  if (!c) return {}
  return buildMetadata(await getSiteChrome(), { title: `${c.title} — Blog`, description: c.description || `Posts about ${c.title}.`, path: `/blog/category/${c.slug}` })
}

export default async function Category({ params }: Props) {
  const c = await getBySlug('categories', (await params).slug, 0)
  if (!c) notFound()
  const posts = await list('posts', { where: { categories: { in: [c.id] } }, sort: '-publishedAt' })
  const { settings } = await getSiteChrome()
  const trail = [{ name: 'Home', path: '/' }, { name: 'Blog', path: '/blog' }, { name: c.title, path: `/blog/category/${c.slug}` }]
  return (
    <>
      <Breadcrumbs trail={trail} />
      <section className="section section--tight">
        <div className="wrap">
          <div className="shead">
            <p className="eyebrow">Category</p>
            <h1 className="shead__title">{c.title}</h1>
            {c.description ? <p className="shead__intro">{c.description}</p> : null}
          </div>
          <PostList posts={posts} />
        </div>
      </section>
      <JsonLd data={breadcrumbs(siteOrigin(settings), trail)} />
    </>
  )
}
