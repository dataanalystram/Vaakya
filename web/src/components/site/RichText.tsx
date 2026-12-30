import { RichText as LexicalRichText } from '@payloadcms/richtext-lexical/react'

/* eslint-disable @typescript-eslint/no-explicit-any */
export function RichText({ data, className }: { data: any; className?: string }) {
  if (!data?.root) return null
  return (
    <div className={['prose', className].filter(Boolean).join(' ')}>
      <LexicalRichText data={data} />
    </div>
  )
}
