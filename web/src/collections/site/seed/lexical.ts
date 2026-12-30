/**
 * Tiny Markdown-subset → Lexical JSON converter for seed content.
 * Supports: ## / ### headings, paragraphs, "- " and "1. " lists, **bold**, *italic*, [text](url).
 */
type Node = Record<string, unknown>

function inline(text: string): Node[] {
  const out: Node[] = []
  const re = /(\*\*[^*]+\*\*|\*[^*]+\*|\[[^\]]+\]\([^)]+\))/g
  let last = 0
  for (const m of text.matchAll(re)) {
    if (m.index! > last) out.push(t(text.slice(last, m.index)))
    const tok = m[0]
    if (tok.startsWith('**')) out.push(t(tok.slice(2, -2), 1))
    else if (tok.startsWith('[')) {
      const [, label, url] = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(tok)!
      out.push({ type: 'link', version: 3, format: '', indent: 0, direction: 'ltr', fields: { linkType: 'custom', url, newTab: /^https?:/.test(url) }, children: [t(label)] })
    } else out.push(t(tok.slice(1, -1), 2))
    last = m.index! + tok.length
  }
  if (last < text.length) out.push(t(text.slice(last)))
  return out
}
const t = (text: string, format = 0): Node => ({ type: 'text', text, format, detail: 0, mode: 'normal', style: '', version: 1 })
const block = (type: string, children: Node[], extra: Node = {}): Node => ({ type, format: '', indent: 0, version: 1, direction: 'ltr', children, ...extra })

export function md(src: string) {
  const children: Node[] = []
  const lines = src.trim().split('\n')
  let i = 0
  while (i < lines.length) {
    const line = lines[i].trim()
    if (!line) {
      i++
      continue
    }
    const h = /^(#{2,4})\s+(.*)$/.exec(line)
    if (h) {
      children.push(block('heading', inline(h[2]), { tag: `h${h[1].length}` }))
      i++
      continue
    }
    const isBullet = (l: string) => /^- /.test(l.trim())
    const isNum = (l: string) => /^\d+\. /.test(l.trim())
    if (isBullet(line) || isNum(line)) {
      const numbered = isNum(line)
      const items: Node[] = []
      let v = 1
      while (i < lines.length && (numbered ? isNum(lines[i]) : isBullet(lines[i]))) {
        const text = lines[i].trim().replace(/^(- |\d+\. )/, '')
        items.push(block('listitem', inline(text), { value: v++ }))
        i++
      }
      children.push(block('list', items, { listType: numbered ? 'number' : 'bullet', start: 1, tag: numbered ? 'ol' : 'ul' }))
      continue
    }
    const para: string[] = []
    while (i < lines.length && lines[i].trim() && !/^(#{2,4}\s|- |\d+\. )/.test(lines[i].trim())) para.push(lines[i++].trim())
    children.push(block('paragraph', inline(para.join(' ')), { textFormat: 0, textStyle: '' }))
  }
  return { root: { type: 'root', format: '', indent: 0, version: 1, direction: 'ltr', children } }
}
