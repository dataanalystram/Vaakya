/**
 * Built-in background music: "Vaakya Originals", synthesised by scripts/make_music.py and released
 * under CC0-1.0 (assets/music/LICENSE.txt). Preview files are served from /music/*; renders use the
 * engine copy at <engine media root>/library/music/* (scripts/dev_engine_media.sh copies them).
 */
import lib from './music-library.json'

export const MUSIC_LIBRARY = (lib as { id: string; title: string; mood: string; bpm: number; duration: number; file: string; licence: string; author: string }[]).map((t) => ({
  ...t,
  previewUrl: `/music/${t.file}`,
  enginePath: `library/music/${t.file}`,
}))
