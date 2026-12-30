import type { Metadata } from 'next'
import { CmsPage, cmsMetadata } from '@/components/site/CmsPage'

export const revalidate = 3600
export const generateMetadata = (): Promise<Metadata> => cmsMetadata('use-your-own-ai', 'en')
export default function Page() {
  return <CmsPage slug="use-your-own-ai" locale="en" path="/use-your-own-ai" />
}
