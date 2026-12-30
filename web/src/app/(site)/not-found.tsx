import Link from 'next/link'

export default function NotFound() {
  return (
    <section className="section nf">
      <div className="wrap wrap--narrow">
        <p className="eyebrow">404 · caption missing</p>
        <h1 className="shead__title">This page has no subtitles. Or content.</h1>
        <p className="shead__intro">The link may be old, or the page moved. These will get you back on track:</p>
        <ul className="nf__links">
          <li>
            <Link href="/">Home</Link>
          </li>
          <li>
            <Link href="/pricing">Pricing</Link>
          </li>
          <li>
            <Link href="/languages">Languages</Link>
          </li>
          <li>
            <Link href="/blog">Blog</Link>
          </li>
        </ul>
      </div>
    </section>
  )
}
