import type { Metadata } from 'next'
import Link from 'next/link'
import { notFound } from 'next/navigation'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { JsonLd } from '@/components/site/JsonLd'
import { RichText } from '@/components/site/RichText'
import { SiteImage } from '@/components/site/SiteImage'
import { findRedirect, getBySlug, getSiteChrome, type Doc } from '@/components/site/lib/data'
import { article, breadcrumbs } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { formatDate, iso, siteOrigin } from '@/components/site/lib/url'
import { permanentRedirect } from 'next/navigation'

export const revalidate = 3600
export async function generateStaticParams() {
  return []
}
type Props = { params: Promise<{ slug: string }> }

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const post = await getBySlug('posts', (await params).slug)
  if (!post) return {}
  return buildMetadata(await getSiteChrome(), { title: post.title, description: post.excerpt, path: `/blog/${post.slug}`, meta: post.meta, image: post.heroImage, type: 'article', publishedTime: post.publishedAt })
}

export default async function Post({ params }: Props) {
  const slug = (await params).slug
  const post = await getBySlug('posts', slug)
  if (!post) {
    const r = await findRedirect(`/blog/${slug}`)
    if (r) permanentRedirect(r.to)
    notFound()
  }
  const { settings } = await getSiteChrome()
  const origin = siteOrigin(settings)
  const path = `/blog/${post.slug}`
  const trail = [{ name: 'Home', path: '/' }, { name: 'Blog', path: '/blog' }, { name: post.title, path }]
  const authors: Doc[] = (post.authors ?? []).filter((a: unknown) => a && typeof a === 'object')
  return (
    <article className="doc">
      <Breadcrumbs trail={trail} />
      <header className="wrap wrap--narrow doc__head">
        <p className="eyebrow">
          <time dateTime={iso(post.publishedAt)}>{formatDate(post.publishedAt)}</time>
          {post.categories?.length
            ? post.categories.map((c: Doc) => (
                <span key={c.id}>
                  {' · '}
                  <Link href={`/blog/category/${c.slug}`} prefetch={false}>
                    {c.title}
                  </Link>
                </span>
              ))
            : null}
        </p>
        <h1 className="shead__title">{post.title}</h1>
        <p className="shead__intro">{post.excerpt}</p>
        {authors.length ? <p className="doc__byline">By {authors.map((a) => a.name).join(', ')}</p> : null}
      </header>
      {post.heroImage ? (
        <figure className="wrap media media--wide">
          <SiteImage media={post.heroImage} priority />
        </figure>
      ) : null}
      <div className="wrap wrap--narrow doc__body">
        <RichText data={post.content} />
        <p className="doc__back">
          <Link href="/blog" prefetch={false}>
            ← All posts
          </Link>
        </p>
      </div>
      <JsonLd data={[article(settings, post, path), breadcrumbs(origin, trail)]} />
    </article>
  )
}
