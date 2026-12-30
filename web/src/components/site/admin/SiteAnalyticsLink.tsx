import Link from 'next/link'

export function SiteAnalyticsLink() {
  return (
    <Link href="/admin/site-analytics" className="nav__link" style={{ display: 'block', padding: '4px 0' }}>
      Site analytics
    </Link>
  )
}
