const KNOWN: readonly string[] = ['anthropic', 'openai', 'gemini', 'openrouter', 'mistral', 'xai', 'ollama', 'lmstudio', 'custom']

export function keyRecordLabel(record: string, resolveLabel: (key: string) => string): string {
  const bar = record.indexOf('|')
  const id = bar < 0 ? record : record.slice(0, bar)
  const label = KNOWN.includes(id) ? resolveLabel(`settings.ai_config.provider_${id}`) : id
  return bar < 0 ? label : `${label} (${record.slice(bar + 1)})`
}
