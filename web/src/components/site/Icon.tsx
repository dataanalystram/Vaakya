/** Hand-drawn-feeling line icons (24px grid, 1.6 stroke). Decorative: aria-hidden. */
const P: Record<string, string> = {
  captions: 'M3 6.5h18v11H3zM6.5 11h4M12.5 11h5M6.5 14h7M15.5 14h2',
  script: 'M4 7h9M8.5 7v3.5c0 2.5-1.8 4.5-4.5 5M6 12c1.8 2.4 4.4 4 8 4.5M15 17l3-8 3 8M16 14.5h4',
  trim: 'M6 4a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5zM6 15a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5zM8 8l12 9M8 16l12-9',
  styles: 'M4 18c4-1 5-4 5-7a3 3 0 0 1 6 0c0 3 1 6 5 7M7 6h10',
  fonts: 'M4 19 9.5 5h1L16 19M6.3 14h7.4M17 19v-6.5a2.5 2.5 0 0 1 5 0V19M17 15.5h5',
  export: 'M12 3v11M7.5 9.5 12 14l4.5-4.5M4 15v4.5h16V15',
  devices: 'M3 5h13v9H3zM7 18h5M16 9h5v11h-5zM18 17.5h1',
  privacy: 'M12 3 4.5 6v5.5c0 4.6 3.2 8 7.5 9.5 4.3-1.5 7.5-4.9 7.5-9.5V6zM9 12l2 2 4-4',
  speed: 'M4 15a8 8 0 1 1 16 0M12 15l4.5-5M3 19h18',
  timeline: 'M3 6h18M3 12h18M3 18h18M7 4v4M14 10v4M10 16v4',
  music: 'M9 17V5l11-2v12M9 17a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 15a3 3 0 1 1-6 0 3 3 0 0 1 6 0z',
  key: 'M14.5 9.5a5 5 0 1 0-4.1 4.9L12 16h2v2h2v2h4v-3.5l-5.6-5.6c.1-.4.1-.9.1-1.4zM7.5 8.5h.01',
  cloud: 'M7 18h10a4 4 0 0 0 .7-7.9A6 6 0 0 0 6.2 9.3 4.4 4.4 0 0 0 7 18z',
  help: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.3a2.6 2.6 0 0 1 5 .9c0 1.8-2.5 2.2-2.5 3.8M12 17h.01',
  mcp: 'M5 12h4M15 12h4M9 8h6v8H9zM12 4v4M12 16v4',
  search: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4',
  languages: 'M3 5h8M7 3v2M5 5c0 3.5 2.5 6.5 6 7.5M9 5c-.5 3-2.5 6-6 7.5M13 21l4.5-11L22 21M14.5 17.5h6',
  check: 'M5 12.5 10 17 19 7',
  cross: 'M6 6l12 12M18 6 6 18',
  arrow: 'M5 12h13M13 6l6 6-6 6',
  menu: 'M4 7h16M4 12h16M4 17h10',
  close: 'M6 6l12 12M18 6 6 18',
  external: 'M14 4h6v6M20 4l-9 9M18 14v6H4V6h6',
}

export function Icon({ name, size = 24, className }: { name: string; size?: number; className?: string }) {
  const d = P[name] ?? P.captions
  return (
    <svg className={className} width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.6} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" focusable="false">
      <path d={d} />
    </svg>
  )
}
