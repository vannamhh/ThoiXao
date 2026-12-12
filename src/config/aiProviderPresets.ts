/** Recommended `model` values must equal `recommended_model` in `src-tauri/src/core/ai/models.rs`. */
export const AI_PROVIDERS = [
  'anthropic',
  'openai',
  'gemini',
  'openrouter',
  'mistral',
  'xai',
  'ollama',
  'lmstudio',
  'custom',
] as const
export type AiProvider = (typeof AI_PROVIDERS)[number]

export type AiProviderPreset = {
  endpoint: string
  model: string
  temperature: string
  maxTokens: string
  keyPlaceholder: string
}

/**
 * Picking a provider writes `provider` plus each non-empty value here; an empty value is never written.
 * `temperature` / `maxTokens` hold a number or `default` (the field is then not sent to the provider).
 */
export const AI_PROVIDER_PRESETS: Record<AiProvider, AiProviderPreset> = {
  anthropic: {
    endpoint: 'https://api.anthropic.com/v1',
    model: 'claude-sonnet-5-5',
    temperature: 'default',
    maxTokens: '8192',
    keyPlaceholder: 'sk-ant-…',
  },
  openai: {
    endpoint: 'https://api.openai.com/v1',
    model: 'gpt-6.1-sol',
    temperature: 'default',
    maxTokens: 'default',
    keyPlaceholder: 'sk-…',
  },
  gemini: {
    endpoint: 'https://generativelanguage.googleapis.com/v1beta/openai',
    model: 'gemini-3.8-flash',
    temperature: 'default',
    maxTokens: 'default',
    keyPlaceholder: 'AIza…',
  },
  openrouter: {
    endpoint: 'https://openrouter.ai/api/v1',
    model: '',
    temperature: 'default',
    maxTokens: 'default',
    keyPlaceholder: 'sk-or-…',
  },
  mistral: {
    endpoint: 'https://api.mistral.ai/v1',
    model: 'mistral-large-latest',
    temperature: '0.2',
    maxTokens: 'default',
    keyPlaceholder: '',
  },
  xai: {
    endpoint: 'https://api.x.ai/v1',
    model: 'grok-4.7',
    temperature: 'default',
    maxTokens: 'default',
    keyPlaceholder: 'xai-…',
  },
  ollama: {
    endpoint: 'http://localhost:11434/v1',
    model: '',
    temperature: '0.2',
    maxTokens: 'default',
    keyPlaceholder: '',
  },
  lmstudio: {
    endpoint: 'http://localhost:1234/v1',
    model: '',
    temperature: '0.2',
    maxTokens: 'default',
    keyPlaceholder: '',
  },
  custom: { endpoint: '', model: '', temperature: '', maxTokens: '', keyPlaceholder: '' },
}
