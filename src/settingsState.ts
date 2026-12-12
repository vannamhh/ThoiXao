/**
 * State of the Settings overlay (NFR19, AD-41). The nav lists only sections that have a body,
 * in the mockup order (`mockups/settings.html:145-154`); `privacy` has no slot in the mockup
 * and goes last. A section is added here, in its mockup slot, when it gets a body.
 *
 * The Glossary scan threshold and the Shortcuts screen live in this frame as sections; their
 * state stays in `glossarySettingsState.ts` and `config/shortcutsState.ts`.
 *
 * The domain-log table follows the `AttributionOverlay.vue`/`dictSourcesState.ts` shape: load
 * error before empty, literal i18n keys from the mapping functions, `aura-allow-text` for
 * external data (the domain a user pasted).
 */
import { computed, readonly, ref } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import { aiConfigViewTier, clearAllAiConfigOverrides, flushAiConfigDrafts, loadAiConfigSection, resetAiConfigViewTier } from './aiConfigState'
import { flushQuickAiConfigDrafts, loadQuickAiConfigSection, resetQuickAiConfig, showQuickAiModelList } from './quickAiConfigState'
import { chordFromEvent, conflictFor, detectIsMac } from './commands'
import type { ChordEvent } from './commands'
import { listDomainLog } from './config/project'
import type { DomainLogEntryWire, DomainLogOutcomeWire } from './config/project'
import type { IpcError } from './i18n'

export type SettingsSection =
  | 'ai_and_model'
  | 'prompt'
  | 'genre'
  | 'glossary'
  | 'tm'
  | 'export'
  | 'shortcuts'
  | 'layout'
  | 'reading'
  | 'data'
  | 'update'
  | 'privacy'

export const SETTINGS_SECTIONS: readonly SettingsSection[] = [
  'ai_and_model',
  'prompt',
  'genre',
  'glossary',
  'tm',
  'export',
  'shortcuts',
  'layout',
  'reading',
  'data',
  'update',
  'privacy',
]

/** Sections with a Work tier of their own (the scope bar is live); every other body is Global only. */
export function settingsSectionHasWorkTier(section: SettingsSection): boolean {
  return section === 'ai_and_model'
}

/** Sections whose scope bar is drawn locked on Global with the reason (the rest manage their tier inside). */
export function settingsSectionLocksScope(section: SettingsSection): boolean {
  return section === 'shortcuts' || section === 'layout' || section === 'reading' || section === 'data' || section === 'update'
}

/** Khoá i18n của TÊN mục nav — literal, cùng khuôn `cleanupTierLabelKey`. */
export function settingsSectionLabelKey(section: SettingsSection): string {
  switch (section) {
    case 'ai_and_model':
      return 'settings.nav.ai_and_model'
    case 'prompt':
      return 'settings.nav.prompt'
    case 'genre':
      return 'settings.nav.genre'
    case 'glossary':
      return 'settings.nav.glossary'
    case 'tm':
      return 'settings.nav.tm'
    case 'export':
      return 'settings.nav.export'
    case 'shortcuts':
      return 'settings.nav.shortcuts'
    case 'layout':
      return 'settings.nav.layout'
    case 'reading':
      return 'settings.nav.reading'
    case 'data':
      return 'settings.nav.data'
    case 'update':
      return 'settings.nav.update'
    case 'privacy':
      return 'settings.nav.privacy'
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Nhật ký domain (AD-41, NFR19) — Quyền riêng tư
// ═════════════════════════════════════════════════════════════════════════════════

/** Một hàng ĐÃ GỘP theo `(domain, kind, tier)` — bảng HIỆN gộp (§Always spec 6.8), kho
 * (`domain_log.rs`) vẫn giữ THÔ. Gộp ở TẦNG TRÌNH BÀY để một lượt gộp sai không bao giờ làm
 * mất một bản ghi thô phía dưới nó. */
export type DomainLogGroupedRow = {
  domain: string
  kind: DomainLogEntryWire['kind']
  tier: DomainLogEntryWire['tier']
  /** 🔵 THÊM 2026-09-09 (Story 6.11, mục A vòng rà đối kháng 3 lớp) — nay MỘT PHẦN của khoá gộp
   * (xem doc-comment dưới): hai lượt gọi cùng `(domain, kind, tier)` nhưng khác `outcome` (một
   * lượt tải xong, một lượt bị `TooLarge` cắt) phải ra HAI hàng — gộp chung sẽ gán một
   * "kết quả" SAI cho một phần bản ghi trong nhóm. */
  outcome: DomainLogEntryWire['outcome']
  count: number
  /** Mili-giây epoch của lượt gọi ĐẦU TIÊN trong nhóm — dòng "Thời điểm" của mockup. */
  firstAtEpochMs: number
}

/**
 * Gộp `entries` THEO ĐÚNG khoá `(domain, kind, tier, outcome)` — cùng domain nhưng khác
 * `kind`/`tier` (ví dụ: một lượt bị TỪ CHỐI rồi một lượt sau đó cùng domain lại ĐƯỢC PHÉP, thực
 * tế không xảy ra trên đường sản phẩm hôm nay nhưng khả dĩ trên đường test) ra HAI hàng riêng —
 * gộp chúng làm một sẽ làm bảng khai một "vì sao được phép" không khớp thực tế của một phần
 * bản ghi.
 *
 * 🔵 SỬA 2026-09-09 (Story 6.11, mục A vòng rà đối kháng 3 lớp) — `outcome` gia nhập khoá gộp
 * cùng lý do hệt `tier`: một domain ẢNH được phép (`tier2`) có thể vừa tải THÀNH CÔNG ở một
 * lượt vừa bị `TooLarge` cắt ở lượt khác — gộp chung một hàng thì cột "Kết quả" chỉ nói
 * đúng cho MỘT lượt trong khi con số đếm khai cả hai. **Hàm thuần, xuất được, test được.**

 *
 * ⚠️ **QUYẾT ĐỊNH CHƯA CÓ ICE KÝ, GHI RÕ ĐỂ KHÔNG AI ĐỌC NHẦM LÀ ĐÃ CHỐT (vòng rà đối kháng
 * 2, mục E3).** `outcome` gia nhập khoá gộp làm HÌNH DẠNG BẢNG đổi hẳn so với mockup
 * `web-import.html:423` (một hàng mỗi domain): một domain hôm nay có thể nở ra tới CHÍN hàng
 * (tám `outcome` khả dĩ cộng `null`), mỗi hàng một mốc "Thời điểm" riêng. Đây là lựa chọn của
 * lượt thi công này để đóng đúng ô "Error Handling" thứ hai của I/O Matrix spec 6.11 (một
 * domain ĐÃ được phép còn có thể vừa thành công vừa trượt) — chưa phải một mockup đã duyệt.
 * Nếu hình dạng CHÍN-hàng này không phải điều Ice muốn, phương án khác: gộp CHỈ theo
 * `(domain, kind, tier)` như cũ, và hiển thị outcome PHỔ BIẾN NHẤT hoặc một danh sách outcome
 * trong CÙNG một hàng (ô "Kết quả gọi" mang nhiều dòng) thay vì tách hàng.
 */
export function groupDomainLogEntries(entries: readonly DomainLogEntryWire[]): DomainLogGroupedRow[] {
  const rows = new Map<string, DomainLogGroupedRow>()
  for (const entry of entries) {
    const key = `${entry.domain}\u0000${entry.kind}\u0000${entry.tier}\u0000${entry.outcome ?? 'null'}`
    const existing = rows.get(key)
    if (existing === undefined) {
      rows.set(key, {
        domain: entry.domain,
        kind: entry.kind,
        tier: entry.tier,
        outcome: entry.outcome,
        count: 1,
        firstAtEpochMs: entry.at_epoch_ms,
      })
      continue
    }
    existing.count += 1
    if (entry.at_epoch_ms < existing.firstAtEpochMs) existing.firstAtEpochMs = entry.at_epoch_ms
  }
  return [...rows.values()].sort((a, b) => a.firstAtEpochMs - b.firstAtEpochMs)
}

/** Khoá i18n của nhãn TẦNG (cột "Tầng" mockup, thật ra là `ResourceKind`: Tài liệu/Ảnh) —
 * literal, cùng khuôn `cleanupTierLabelKey`. UX-DR42: "hai tầng allowlist phân biệt bằng
 * nhãn chữ, không bằng màu". */
export function domainLogKindLabelKey(kind: DomainLogEntryWire['kind']): string {
  switch (kind) {
    case 'page':
      return 'settings.privacy.kind_page'
    case 'image':
      return 'settings.privacy.kind_image'
    case 'price_table':
      return 'settings.privacy.kind_price_table'
  }
}

/** Khoá i18n của cột "Vì sao được phép" (hoặc vì sao TỪ CHỐI khi `tier === 'denied'`) —
 * literal. UX-DR42: "mỗi hàng ghi vì sao được phép". */
export function domainLogReasonKey(tier: DomainLogEntryWire['tier'], kind?: DomainLogEntryWire['kind']): string {
  if (kind === 'price_table') return 'settings.privacy.reason_price_table'
  switch (tier) {
    case 'tier1':
      return 'settings.privacy.reason_tier1'
    case 'tier2':
      return 'settings.privacy.reason_tier2'
    case 'denied':
      return 'settings.privacy.reason_denied'
  }
}

/** Khoá i18n của cột "Kết quả" cho một chặng ĐÃ ĐƯỢC PHÉP — `null` (chặng bị TỪ CHỐI, 0 kết
 * nối) trả khoá riêng cho "không áp dụng", KHÔNG dùng chuỗi rỗng (đường vòng qua i18n). 🔵
 * THÊM 2026-09-09 (Story 6.11, mục A vòng rà đối kháng 3 lớp) — `tier`/`allowed` một mình
 * không phân biệt được một chặng ĐÃ CHO PHÉP rồi tải xong với một chặng ĐÃ CHO PHÉP rồi
 * trượt mạng/MIME/quá cỡ; đây là hàm ánh xạ LITERAL, cùng khuôn `domainLogReasonKey`. */
export function domainLogOutcomeLabelKey(outcome: DomainLogOutcomeWire | null): string {
  if (outcome === null) return 'settings.privacy.outcome_not_applicable'
  switch (outcome) {
    case 'fetched':
      return 'settings.privacy.outcome_fetched'
    case 'redirected':
      return 'settings.privacy.outcome_redirected'
    case 'http_status':
      return 'settings.privacy.outcome_http_status'
    case 'timeout':
      return 'settings.privacy.outcome_timeout'
    case 'connect_failed':
      return 'settings.privacy.outcome_connect_failed'
    case 'too_large':
      return 'settings.privacy.outcome_too_large'
    case 'mime_rejected':
      return 'settings.privacy.outcome_mime_rejected'
    case 'other':
      return 'settings.privacy.outcome_other'
  }
}

const overlayOpen = ref(false)
const activeSection = ref<SettingsSection>('privacy')
const domainLogEntries = ref<DomainLogEntryWire[]>([])
const domainLogError = ref<IpcError | null>(null)
const domainLogLoading = ref(false)
/** Số thứ tự lượt đọc — chỉ lượt MỚI NHẤT được quyền ghi kết quả (cùng khuôn `toggleSequence`
 * của `dictSourcesState.ts`: một lượt đọc CŨ về SAU một lượt MỚI không được ghi đè nó). */
let sequence = 0

export const settingsOverlayIsOpen: DeepReadonly<Ref<boolean>> = readonly(overlayOpen)
export const settingsActiveSection: DeepReadonly<Ref<SettingsSection>> = readonly(activeSection)
/** Lỗi gần nhất Rust trả lời khi đọc nhật ký — ĐỨNG TRƯỚC nhánh rỗng ở tầng hiển thị (khuôn
 * `AttributionOverlay.vue`: "lỗi tải đứng trước rỗng"). */
export const settingsDomainLogError: DeepReadonly<Ref<IpcError | null>> = readonly(domainLogError)
export const settingsDomainLogLoading: DeepReadonly<Ref<boolean>> = readonly(domainLogLoading)
/** Hàng ĐÃ GỘP, sắp theo lượt gọi ĐẦU TIÊN — bảng đọc trực tiếp computed này, không tự gộp
 * trong `<template>`. */
export const settingsDomainLogRows = computed<DomainLogGroupedRow[]>(() => groupDomainLogEntries(domainLogEntries.value))
/** Nhật ký hoàn toàn RỖNG (0 bản ghi thô, không phải 0 hàng SAU gộp — hai con số luôn bằng
 * nhau vì gộp không bao giờ sinh thêm bản ghi, nhưng đọc thẳng độ dài mảng THÔ nói đúng ý
 * hơn "0 hàng" khi tầng hiển thị đổi cách gộp sau này). */
export const settingsDomainLogIsEmpty = computed<boolean>(() => domainLogEntries.value.length === 0)

/** Đọc lại nhật ký domain — gọi mỗi lần mục `privacy` trở thành mục ĐANG CHỌN (mở lớp phủ
 * thẳng vào Quyền riêng tư, hoặc bấm sang nó từ một mục khác). Nhật ký sống theo phiên chạy
 * Rust (§Always spec 6.8) — không có gì để mà cache lâu dài ở đây, một lượt đọc lại mỗi lần
 * vào mục là đúng và rẻ (mảng nhỏ, xem phép đo `domain_log.rs`). */
async function loadDomainLog(): Promise<void> {
  const mine = ++sequence
  domainLogLoading.value = true
  const result = await listDomainLog()
  if (mine !== sequence) return // một lượt mở/đóng/chuyển mục MỚI đã vượt mặt lượt này
  domainLogLoading.value = false
  if (result.error !== null) {
    domainLogError.value = result.error
    return
  }
  domainLogError.value = null
  if (result.entries !== null) domainLogEntries.value = result.entries
}

/** Đọc lại mục AI và mô hình — `aiConfigState.ts::loadAiConfigSection` tự tính tầng ghi từ
 * `work_tier_available` của chính lượt `ai_config_get` nó gọi (§Tầng đích ở đầu
 * `aiConfigState.ts`); tệp này không còn truyền vào một tín hiệu chế độ UI nào (trước đây là
 * `currentMode !== 'library'` — một proxy KHÔNG tương đương `OpenWorkState`, xem doc-comment
 * kia). */
function loadAiConfig(): void {
  resetAiConfigViewTier()
  void loadAiConfigSection()
  void loadQuickAiConfigSection()
  void showQuickAiModelList()
}

function loadSection(section: SettingsSection): void {
  if (section === 'privacy') void loadDomainLog()
  if (section === 'ai_and_model') loadAiConfig()
}

/** Handler of `settings.ai_config.clear_all_overrides`: acts only while the AI section shows the Work tier. */
export function clearAiOverridesFromSettings(): void {
  if (!overlayOpen.value || activeSection.value !== 'ai_and_model' || aiConfigViewTier.value !== 'work') return
  void clearAllAiConfigOverrides()
}

export function openSettingsToAiConfig(): void {
  openSettingsToSection('ai_and_model')
}

function isSettingsOwnedCommand(id: string): boolean {
  return id === 'settings.ai_config.clear_all_overrides' || id === 'settings.ai_config.open'
}

/**
 * While Settings is open the keymap is blocked as a whole; the two AI-configuration commands are
 * the only chords that still run, except inside the shortcut search box where a chord is a lookup.
 */
export function settingsOwnsChord(event: ChordEvent): boolean {
  const target = event.target
  if (target instanceof HTMLElement && target.hasAttribute('data-shortcut-search')) return false
  const chord = chordFromEvent(event, { isMac: detectIsMac() })
  if (chord === null) return false
  const holder = conflictFor(chord, '')
  return holder !== null && isSettingsOwnedCommand(holder.heldBy)
}

/** Handler thật của `settings.open` — mở lớp phủ vào mục ĐANG CHỌN gần nhất (mặc định
 * `privacy`). */
export function openSettings(): void {
  overlayOpen.value = true
  loadSection(activeSection.value)
}

/** Opens the overlay on `section`, whichever section was last selected. Handler of
 * `settings.privacy.open`, `glossary.settings.open` and `shortcuts.open`. */
export function openSettingsToSection(section: SettingsSection): void {
  overlayOpen.value = true
  if (activeSection.value === 'ai_and_model' && section !== 'ai_and_model') flushQuickAiConfigDrafts()
  activeSection.value = section
  loadSection(section)
}

/** Handler thật của `settings.privacy.open` — mở lớp phủ THẲNG vào Quyền riêng tư, bất kể
 * mục nào đang chọn trước đó. Nút "xem" ở chân màn xem trước URL (`ImportPreviewOverlay.vue`,
 * §Always spec 6.8) dispatch command này. */
export function openSettingsToPrivacy(): void {
  openSettingsToSection('privacy')
}

/** Chuyển mục nav ĐANG CHỌN — gọi từ `@submit` của một hàng `<nav>` (không một command riêng
 * cho MỖI mục, cùng lý lẽ `lookup.toggle_source` của Story 1.19: danh sách mục là TĨNH
 * biết trước lúc dựng màn phím tắt, không cần một command sinh động cho mỗi mục). */
export function selectSettingsSection(section: SettingsSection): void {
  if (activeSection.value === 'ai_and_model' && section !== 'ai_and_model') flushQuickAiConfigDrafts()
  activeSection.value = section
  loadSection(section)
}

/** Đóng lớp phủ — KHÔNG dọn nhật ký đã tải (mở lại không cần tải lại NGAY, cùng khuôn
 * `closeGlossaryManage`). */
export function closeSettings(): void {
  flushAiConfigDrafts()
  flushQuickAiConfigDrafts()
  overlayOpen.value = false
}

/**
 * Vứt toàn bộ state của lớp phủ — `check:panel-refs` đòi mọi ô nhớ cấp module có một đường
 * `reset*()` của CHÍNH tệp này. 🔵 Cùng khuôn `resetDictSources()` (`dictSourcesState.ts`):
 * chưa có chỗ gọi SẢN PHẨM nào hôm nay (lớp phủ này không theo Tác phẩm — đổi/đóng một Tác
 * phẩm không có lý do gì để đụng vào Cài đặt hay nhật ký domain của CẢ phiên chạy) — hàm này
 * tồn tại làm chỗ cắm sẵn cho một lượt dựng lại phiên trong tương lai.
 */
export function resetSettings(): void {
  resetQuickAiConfig()
  sequence += 1
  overlayOpen.value = false
  activeSection.value = 'privacy'
  domainLogEntries.value = []
  domainLogError.value = null
  domainLogLoading.value = false
}
