// Drop-in bridge for the web app (web/): detects the native shell and calls its on-device commands.
// No dependency on @tauri-apps/api — uses the IPC object Tauri injects into pages it is allowed to
// serve (only the production origin, or the configured override, gets these permissions).
//
//   import { native } from "@/lib/vaakya-native";   // copy this file to web/src/lib/
//   if (native.available()) { const path = await native.pickMedia(); ... }

type Internals = {
  invoke: (cmd: string, args?: unknown, options?: { headers?: Record<string, string> }) => Promise<unknown>;
  transformCallback: (cb: (e: { payload: unknown }) => void, once?: boolean) => number;
};

function internals(): Internals | null {
  if (typeof window === "undefined") return null;
  return ((window as unknown as { __TAURI_INTERNALS__?: Internals }).__TAURI_INTERNALS__) ?? null;
}

export type ModelStatus = {
  id: string; file: string; label: string; bytes: number; sha256: string; note: string;
  downloaded: boolean; path: string | null;
};
export type TranscribeOpts = {
  model?: string; language?: string | null; roman?: boolean; translate?: boolean;
  threads?: number; prompt?: string | null; segment?: Record<string, unknown>;
};
export type Word = { text: string; start: number; end: number; [k: string]: unknown };
export type TranscribeResult = {
  model: string;
  transcript: { language: string; words: Word[]; duration: number };
  cues: { start: number; end: number; lines: string[]; first_word: number; last_word: number }[];
  srt: string; vtt: string; elapsed_secs: number;
};

const call = <T>(cmd: string, args?: unknown, headers?: Record<string, string>) => {
  const t = internals();
  if (!t) return Promise.reject(new Error("not running in the native app"));
  return t.invoke(cmd, args ?? {}, headers ? { headers } : undefined) as Promise<T>;
};

export const native = {
  available: () => internals() !== null,
  info: () => call<{ product_name: string; version: string; os: string; arch: string; web_url: string; local_asr: boolean; indic_onnx: boolean }>("app_info"),
  caps: () => call<Record<string, unknown>>("device_caps"),
  offline: () => call<void>("open_offline_shell"),
  pickMedia: () => call<string | null>("pick_media"),
  pickExportPath: (suggestedName?: string, extension = "mp4") =>
    call<string | null>("pick_export_path", { suggestedName, extension }),
  saveText: (path: string, contents: string) => call<void>("save_text", { path, contents }),
  probe: (path: string) => call<Record<string, unknown>>("probe_media", { path }),
  models: () => call<ModelStatus[]>("list_models"),
  downloadModel: (id: string) => call<string>("download_model", { id }),
  cancelDownload: (id: string) => call<boolean>("cancel_download", { id }),
  deleteModel: (id: string) => call<void>("delete_model", { id }),
  transcribeFile: (path: string, opts: TranscribeOpts = {}) =>
    call<TranscribeResult>("transcribe_local", { path, opts }),
  /** 16 kHz mono Float32 PCM (e.g. from an OfflineAudioContext). Works without ffmpeg (iOS/Android). */
  transcribePcm: (pcm: Float32Array, opts: TranscribeOpts = {}) =>
    call<TranscribeResult>("transcribe_pcm", new Uint8Array(pcm.buffer, pcm.byteOffset, pcm.byteLength),
      { "x-vaakya-opts": JSON.stringify(opts) }),
  /** request = engine RenderRequest JSON; token = server-signed plan token (4K/60 on Pro/Studio). */
  exportVideo: (request: Record<string, unknown>, entitlementToken?: string) =>
    call<{ report: Record<string, unknown>; plan: string; limits: { max_height: number; max_fps: number; watermark: boolean }; token_note: string | null }>(
      "export_local", { request, entitlementToken: entitlementToken ?? null }),
  onModelProgress: (cb: (p: { id: string; received: number; total: number; done: boolean }) => void) => {
    const t = internals();
    if (!t) return Promise.reject(new Error("not running in the native app"));
    const handler = t.transformCallback((e) => cb(e.payload as never));
    return t.invoke("plugin:event|listen", { event: "model-progress", target: { kind: "Any" }, handler });
  },
};

/** Decode any browser-playable file to 16 kHz mono PCM in the page (for transcribePcm). */
export async function decodeTo16kMono(file: Blob): Promise<Float32Array> {
  const buf = await file.arrayBuffer();
  const tmp = new AudioContext();
  const decoded = await tmp.decodeAudioData(buf);
  await tmp.close();
  const frames = Math.ceil(decoded.duration * 16000);
  const ctx = new OfflineAudioContext(1, frames, 16000);
  const src = ctx.createBufferSource();
  src.buffer = decoded;
  src.connect(ctx.destination);
  src.start();
  const out = await ctx.startRendering();
  return out.getChannelData(0);
}
