import type { Metadata } from 'next'
import Link from 'next/link'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { JsonLd } from '@/components/site/JsonLd'
import { getSiteChrome, list } from '@/components/site/lib/data'
import { breadcrumbs } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { siteOrigin } from '@/components/site/lib/url'
import { PostList } from './PostList'

export const revalidate = 3600

export async function generateMetadata(): Promise<Metadata> {
  return buildMetadata(await getSiteChrome(), { title: 'Blog', description: 'Notes on captions, Indian languages, editing short video and how Vaakya is built.', path: '/blog' })
}

export default async function Blog() {
  const [posts, cats, { settings }] = await Promise.all([list('posts', { sort: '-publishedAt', limit: 50 }), list('categories', { sort: 'title', depth: 0 }), getSiteChrome()])
  const trail = [{ name: 'Home', path: '/' }, { name: 'Blog', path: '/blog' }]
  return (
    <>
      <Breadcrumbs trail={trail} />
      <section className="section section--tight">
        <div className="wrap">
          <div className="shead">
            <p className="eyebrow">Blog</p>
            <h1 className="shead__title">Notes from the edit bay</h1>
            <p className="shead__intro">Captions, Indian languages, short video, and how we build Vaakya.</p>
          </div>
          {cats.length ? (
            <ul className="chips" aria-label="Categories">
              {cats.map((c) => (
                <li key={c.id}>
                  <Link href={`/blog/category/${c.slug}`} prefetch={false}>
                    {c.title}
                  </Link>
                </li>
              ))}
            </ul>
          ) : null}
          <PostList posts={posts} />
        </div>
      </section>
      <JsonLd data={breadcrumbs(siteOrigin(settings), trail)} />
    </>
  )
}
