import type { CollectionConfig } from 'payload'
import { AiProviders } from './AiProviders'
import { Changelog } from './Changelog'
import { LanguagePages } from './LanguagePages'
import { LegalPages } from './LegalPages'
import { Pages } from './Pages'
import { Authors, Categories, Posts } from './Posts'
import { Redirects } from './Redirects'
import { SiteEvents } from './SiteEvents'
import { SiteMedia } from './SiteMedia'

/** Every marketing-site collection (registered in payload.config.ts with one spread). */
export const siteCollections: CollectionConfig[] = [Pages, Posts, Categories, Authors, Changelog, LegalPages, LanguagePages, AiProviders, Redirects, SiteMedia, SiteEvents]
