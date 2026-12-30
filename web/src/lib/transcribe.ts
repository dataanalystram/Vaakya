import path from 'node:path'
import type { Payload } from 'payload'
import { debitJob, minutesLeft, poolLeft } from './minutes'
import { PREMIUM_MULTIPLIER, PREMIUM_PROVIDER, premiumProvider } from './premium'
import { userAsrProvider, userProviders } from './byok/route'
import { EngineClient } from './engine'
import { byokProviderFor, routingOf } from './routing'

/** Thrown when the user has no minutes left (UI: "You're out of minutes"). */
export class InsufficientMinutes extends Error {}

function mediaFile(payload: Payload, filename: string) {
  const dir = process.env.MEDIA_DIR || 'media'
  return path.isAbsolute(dir) ? path.join(dir, filename) : path.resolve(process.cwd(), dir, filename)
}

/** Upload the project's media to the engine and queue a job. */
/** Scribe reply fetched in the user's browser with a key that never reaches us (lib/device-key.ts). */
export type DeviceTranscript = { provider: 'elevenlabs'; raw: { words: unknown[]; language_code?: string; text?: string } }

/** Light shape check before the engine sees it; the engine validates the words again. */
export function checkDeviceTranscript(v: unknown): DeviceTranscript {
  const d = v as DeviceTranscript | null
  if (!d || d.provider !== 'elevenlabs' || !d.raw || !Array.isArray(d.raw.words) || d.raw.words.length === 0)
    throw new Error('device transcript: expected {provider: "elevenlabs", raw: {words: [...]}}')
  if (d.raw.words.length > 200_000) throw new Error('device transcript: too many words')
  // keep only what captions need, so nothing else from the client is stored
  const words = d.raw.words.map((w) => {
    const x = w as Record<string, unknown>
    return { text: String(x.text ?? ''), start: Number(x.start), end: Number(x.end), type: String(x.type ?? 'word'), ...(typeof x.logprob === 'number' ? { logprob: x.logprob } : {}) }
  })
  return { provider: 'elevenlabs', raw: { words, language_code: typeof d.raw.language_code === 'string' ? d.raw.language_code.slice(0, 8) : undefined } }
}

export async function startTranscription(payload: Payload, projectId: string | number, engine = new EngineClient(), device?: DeviceTranscript, quality: 'standard' | 'best' = 'standard') {
  const project = await payload.findByID({ collection: 'projects', id: projectId, depth: 1, overrideAccess: true })
  const media = project.media as { filename?: string } | null
  const upload = project.upload as { enginePath?: string; status?: string } | null
  const audio = project.audioUpload as { enginePath?: string; status?: string } | null
  const ownerId = typeof project.owner === 'object' ? (project.owner as { id: string | number }).id : project.owner
  // Own key (BYOK): their provider, their cost; our pool minutes untouched, fair-use meter instead.
  // Language & AI switcher: the user's per-language choice decides which own key transcribes.
  const routing = await routingOf(payload, ownerId)
  const routed = byokProviderFor(routing, (project.language as string) || null, 'transcribe')
  // A device transcript already used the user's own key in their browser: no server key needed.
  const own = !device && (project.useOwnKey || routed) ? await userAsrProvider({ payload }, ownerId, routed) : null
  if (!device && (project.useOwnKey || routed) && !own) throw new Error('No working transcription key saved. Add one under “Use your own AI”.')
  // all saved keys go along so routing can send transliterate / translate to a different provider
  // than transcription (engine JobRequest.providers; matched by name/kind)
  const providers = await userProviders({ payload }, ownerId)
  const byok = Boolean(own || device)
  // Best accuracy (hosted ElevenLabs key) only when the user is not on their own key; costs PREMIUM_MULTIPLIER× minutes
  const premium = !byok && quality === 'best' ? premiumProvider() : null
  const left = byok ? await poolLeft(payload, ownerId, 'byok') : await minutesLeft(payload, ownerId)
  if (left.seconds <= 0) throw new InsufficientMinutes(byok ? 'own-key fair-use limit reached this month' : 'no minutes left')
  const quotaSecs = premium ? Math.floor(left.seconds / PREMIUM_MULTIPLIER) : left.seconds
  if (quotaSecs <= 0) throw new InsufficientMinutes('not enough minutes for best accuracy')

  let mediaPath = project.engineMediaPath as string | null
  if (!mediaPath && audio?.enginePath && audio.status === 'complete') mediaPath = audio.enginePath
  if (!mediaPath && upload?.enginePath && upload.status === 'complete') mediaPath = upload.enginePath
  if (!mediaPath) {
    if (!media?.filename) throw new Error('project has no media')
    mediaPath = await engine.uploadFile(mediaFile(payload, media.filename))
  }
  const job = await engine.createJob({
    account: String(ownerId),
    media_path: mediaPath,
    language: project.language || null,
    script: (project.script as 'native' | 'roman' | 'both') || 'native',
    trim: project.autoTrim ? {} : null,
    // one shared pool: captions and trim of the same job are charged once (lib/minutes.ts debitJob)
    quota: { caption_seconds: quotaSecs, trim_seconds: quotaSecs, translit_seconds: quotaSecs },
    idempotency_key: `project:${projectId}:${project.updatedAt}${device ? ':device' : premium ? ':premium' : ''}`,
    routing, // engine RoutingProfile (vaakya-providers routing.rs); ignored by engines that predate it
    providers,
    ...(own ? { provider: { kind: own.provider, base_url: own.baseUrl, api_key: own.key, model: own.model } } : premium ? { provider: premium } : {}),
    ...(device ? { device_transcript: device } : {}),
  } as never)
  await payload.update({
    collection: 'projects',
    id: projectId,
    data: { status: 'queued', engineJobId: job.id, engineMediaPath: mediaPath, error: null, asrProvider: device ? 'device:elevenlabs' : own ? own.provider : premium ? PREMIUM_PROVIDER : 'vaakya' },
    overrideAccess: true,
  })
  return job.id
}

/** Pull the engine job state into the project; debit usage exactly once. */
export async function syncProject(payload: Payload, projectId: string | number, engine = new EngineClient()) {
  const project = await payload.findByID({ collection: 'projects', id: projectId, depth: 0, overrideAccess: true })
  if (!project.engineJobId || project.status === 'done') return project
  const job = await engine.getJob(project.engineJobId)
  const ownerId = project.owner as string | number
  if (job.status === 'done' && job.result) {
    const prem = project.asrProvider === PREMIUM_PROVIDER
    const usage = prem ? job.result.usage.map((u) => ({ ...u, billed_seconds: u.billed_seconds * PREMIUM_MULTIPLIER })) : job.result.usage
    await debitJob(payload, ownerId, usage, project.asrProvider && project.asrProvider !== 'vaakya' && !prem ? 'byok' : 'minutes')
    return payload.update({
      collection: 'projects',
      id: projectId,
      overrideAccess: true,
      data: {
        status: 'done',
        transcript: job.result.transcript,
        captions: { native: job.result.cues, roman: job.result.cues_roman ?? null, warnings: job.result.warnings },
        trimPlan: job.result.trim ?? null,
        srt: job.result.srt_roman || job.result.srt,
        words: job.result.transcript.words as never,
        durationSec: job.result.transcript.duration,
      },
    })
  }
  if (job.status === 'failed') {
    return payload.update({
      collection: 'projects',
      id: projectId,
      overrideAccess: true,
      data: { status: 'failed', error: `${job.error_code}: ${job.error}` },
    })
  }
  return payload.update({
    collection: 'projects',
    id: projectId,
    overrideAccess: true,
    data: { status: job.status === 'running' ? 'processing' : 'queued' },
  })
}
