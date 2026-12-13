import { keyRecordLabel } from './keyProviderLabel'

const KEYLESS: readonly string[] = ['ollama', 'lmstudio']

function endpointHost(endpoint: string): string | null {
  try {
    const host = new URL(endpoint.trim()).hostname.toLowerCase()
    return host === '' ? null : host
  } catch {
    return null
  }
}

/** Mirrors `key_provider_record` in `core/aiconfig/store.rs`. */
export function keyProviderRecord(provider: string, endpoint: string): string {
  const id = provider.trim().toLowerCase()
  if (id === 'custom') {
    const host = endpointHost(endpoint)
    if (host !== null) return `custom|${host}`
  }
  return id
}

export type KeyStatus = { key: string; params: Record<string, string> }

/** Resolves the key-status line: the plain configured/not-configured/unknown lines, or the mismatch/unknown-provider line. */
export function keyStatusLine(
  keyConfigured: boolean | null,
  keyProvider: string | null | undefined,
  provider: string,
  endpoint: string,
  resolveLabel: (key: string) => string,
): KeyStatus {
  const plain = keyConfigured === true ? 'settings.ai_config.key_status_configured'
    : keyConfigured === false ? 'settings.ai_config.key_status_not_configured'
      : 'settings.ai_config.key_status_unknown'
  const id = provider.trim().toLowerCase()
  if (keyConfigured !== true || id === '' || KEYLESS.includes(id)) return { key: plain, params: {} }
  const wantedLabel = keyRecordLabel(keyProviderRecord(provider, endpoint), resolveLabel)
  if (keyProvider === null || keyProvider === undefined || keyProvider === '') {
    return { key: 'settings.ai_config.key_status_provider_unknown', params: { provider: wantedLabel } }
  }
  if (keyProvider === keyProviderRecord(provider, endpoint)) return { key: plain, params: {} }
  const storedLabel = keyRecordLabel(keyProvider, resolveLabel)
  return { key: 'settings.ai_config.key_status_mismatch', params: { key_provider: storedLabel, provider: wantedLabel } }
}
