const LOCALE = 'vi-VN'

export function formatNumber(value: number, maximumFractionDigits?: number): string {
  return value.toLocaleString(LOCALE, { maximumFractionDigits })
}

export function formatDateTime(value: Date): string {
  return value.toLocaleString(LOCALE)
}
