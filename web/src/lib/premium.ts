/**
 * "Best accuracy": Vaakya's own ElevenLabs Scribe key on the server (Ram, 30 Dec 2026: "keep a placeholder where we
 * pay that API and it works immediately"). Off until the operator sets VAAKYA_PREMIUM_ELEVENLABS_KEY; then it works
 * with no code change. A premium minute counts as PREMIUM_MULTIPLIER plan minutes (Scribe costs us $0.20 per audio
 * hour, about ₹0.30 a minute; a Creator minute brings in about ₹1.66).
 */
export const PREMIUM_MULTIPLIER = 2
export const PREMIUM_PROVIDER = 'vaakya:premium'

export function premiumKey(): string | null {
  const k = process.env.VAAKYA_PREMIUM_ELEVENLABS_KEY?.trim()
  return k ? k : null
}

export function premiumAvailable() {
  return premiumKey() !== null
}

export class PremiumUnavailable extends Error {
  constructor() {
    super('Best accuracy is not switched on yet. Your video will use Vaakya’s built-in captions instead, or try again later.')
  }
}

/** Engine ProviderSpec for the hosted key (decrypted in memory only, never stored on the project). */
export function premiumProvider() {
  const key = premiumKey()
  if (!key) throw new PremiumUnavailable()
  return { kind: 'elevenlabs', base_url: 'https://api.elevenlabs.io/v1', api_key: key, model: 'scribe_v2' }
}
