import Link from 'next/link'
import { SiteImage } from '@/components/site/SiteImage'
import type { Doc } from '@/components/site/lib/data'
import { formatDate, iso } from '@/components/site/lib/url'

export function PostList({ posts }: { posts: Doc[] }) {
  if (!posts.length) return <p className="empty">No posts yet.</p>
  return (
    <ul className="posts">
      {posts.map((p) => (
        <li key={p.id} className="post-card">
          {p.heroImage ? <SiteImage media={p.heroImage} sizes="(min-width: 900px) 33vw, 100vw" className="post-card__img" /> : null}
          <p className="post-card__meta">
            <time dateTime={iso(p.publishedAt)}>{formatDate(p.publishedAt)}</time>
            {p.categories?.length ? <span> · {p.categories.map((c: Doc) => c.title).join(', ')}</span> : null}
          </p>
          <h2 className="post-card__title">
            <Link href={`/blog/${p.slug}`} prefetch={false}>
              {p.title}
            </Link>
          </h2>
          <p>{p.excerpt}</p>
        </li>
      ))}
    </ul>
  )
}
