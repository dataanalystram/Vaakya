/** Wordmark: a caption bar (two lines, one "active" word) + the name. */
export function Logo({ name = 'Vaakya' }: { name?: string }) {
  return (
    <span className="logo">
      <svg width="30" height="22" viewBox="0 0 30 22" aria-hidden="true" focusable="false">
        <rect x="1" y="1" width="28" height="20" rx="5" fill="var(--ink)" />
        <rect x="5" y="7" width="8" height="3" rx="1.5" fill="var(--saffron)" />
        <rect x="15" y="7" width="10" height="3" rx="1.5" fill="var(--paper)" />
        <rect x="8" y="12.5" width="14" height="3" rx="1.5" fill="var(--paper)" opacity=".55" />
      </svg>
      <span className="logo__word">{name.toLowerCase()}</span>
    </span>
  )
}
