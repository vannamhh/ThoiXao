/**
 * Adapter IPC phía webview cho "Thêm nhanh thuật ngữ" — Story 3.3, FR48.
 *
 * Adapter thứ **BẢY** của `src/config/*.ts` (`project-context.md:184-187` viết "sáu tệp" —
 * hết đúng từ story này, xem mục 🔵 ở đó). Cùng khuôn `./pinned.ts`: một lời gọi `invoke`,
 * một `try/catch`, không quy tắc nghiệp vụ nào ở đây — quy tắc sống ở Rust
 * (`commands/glossary.rs`).
 *
 * ⚠️ **`invoke()` gửi tham số ở dạng camelCase**, Rust nhận `snake_case` — `sourceTerm` chứ
 * không `source_term`. Trường TRẢ VỀ giữ nguyên `snake_case` (`source_term`, `term_origin`)
 * — hai chiều khác nhau, xem `src/AGENTS.md`.
 */
import { invoke } from '@tauri-apps/api/core'
import { readonly, ref } from 'vue'
import type { IpcError } from '../i18n'

/** Bốn phân loại (FR46) — khớp NGUYÊN VĂN `Category::as_str()` phía Rust. */
export type GlossaryCategory = 'person' | 'place' | 'domain_term' | 'other'

/** Hai tầng (AD-18) — khớp NGUYÊN VĂN `GlossaryTier::as_str()` phía Rust. */
export type GlossaryTierWire = 'global' | 'work'

/**
 * Hình dạng `QuickAddTerm` phía Rust — **`snake_case`, đúng như trên dây**.
 *
 * ⚠️ `commands/glossary.rs::QuickAddTerm` cố ý KHÔNG đặt
 * `#[serde(rename_all = "camelCase")]` — cùng luật với `PinnedEntry`/`OpenChapter`. Đổi một
 * tên ở đây mà không đổi ở kia cho ra `undefined` mà TypeScript không hề biết.
 */
export type GlossaryQuickAddEntry = {
  /** `"global"` hoặc `"work"` — tầng đang GHIM cho chế độ SỬA (§Design Notes của spec). */
  tier: GlossaryTierWire
  /** `glossary_entry.id` — chỉ có nghĩa CÙNG VỚI `tier` ở trên (`id` không duy nhất xuyên
   * `Store`). */
  id: number
  source_term: string
  /** `null` == *chờ chốt*. Lượt tra KHÔNG lọc `is_confirmed` — một mục chờ chốt vẫn trả về. */
  translation: string | null
  note: string
  category: GlossaryCategory
  term_origin: string
  created_at: string
}

/**
 * Hình dạng `QuickAddLookup` phía Rust — **`snake_case`, đúng như trên dây**. Phong bì, KHÔNG
 * một `Option<GlossaryQuickAddEntry>` trần: `work_tier_available` đi cùng để dải hiện được
 * lý do tầng Tác phẩm chưa dùng được MÀ KHÔNG cần một vòng IPC riêng — xem doc-comment của
 * `commands/glossary.rs::QuickAddLookup`.
 */
type QuickAddLookupWire = {
  work_tier_available: boolean
  entry: GlossaryQuickAddEntry | null
  variant_term: string | null
}

/**
 * Ba trạng thái, cùng khuôn `PinnedResult`: phân biệt *"chưa nạp/ngoài Tauri"* (`found:
 * 'unknown'`) với *"đã tra, không tìm thấy"* (`found: 'none'`) — kết quả tra là MỘT mục hoặc
 * KHÔNG có mục nào (không phải một danh sách), nên hình dạng "không tìm thấy" và "chưa nạp"
 * phải phân biệt được RÕ hơn `null` chồng `null`.
 *
 * ⚠️ `found: 'unknown'` là trạng thái *"chưa tra được gì cả"* (chưa gọi/đang bay/ngoài Tauri
 * mà không có `error`); `found: 'none'` là *"đã tra, không có trong Glossary"* (chế độ
 * THÊM); `found: 'entry'` mang `entry` (chế độ SỬA). Đây là vế cấu trúc của "…HasLoaded" mà
 * spec đòi — một `null` trần không tự nói vì sao nó `null`.
 *
 * `workTierAvailable` có mặt ở **cả hai** ca đã tra (`'none'`/`'entry'`) — nó không phụ
 * thuộc việc có tìm thấy mục hay không, chỉ phụ thuộc có Tác phẩm nào đang mở hay không.
 */
export type GlossaryLookupResult =
  | { found: 'unknown'; error: IpcError | null }
  | { found: 'none'; workTierAvailable: boolean; variantTerm: string | null }
  | { found: 'entry'; entry: GlossaryQuickAddEntry; workTierAvailable: boolean }

/**
 * 🔴 Type guard LÚC CHẠY cho `GlossaryQuickAddEntry` (mục LỒNG bên trong `QuickAddLookupWire`)
 * — cụm D vá (vòng rà Epic 3, 2026-08-26). Trước bản vá này, `lookupGlossaryTerm` là đường
 * DUY NHẤT trong bảy adapter của tệp KHÔNG kiểm hình dạng một object lồng trước khi dùng nó
 * — `wire.entry` đi thẳng vào `GlossaryLookupResult` mà không ai hỏi nó có đúng hình dạng
 * `GlossaryQuickAddEntry` hay không. Cùng khuôn `isGlossaryEntry`/`isGlossaryMark`: dữ liệu
 * qua IPC là một LỜI KHAI, không một bảo đảm của trình biên dịch.
 */
function isGlossaryQuickAddEntry(value: unknown): value is GlossaryQuickAddEntry {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<GlossaryQuickAddEntry>
  return (
    (v.tier === 'global' || v.tier === 'work') &&
    typeof v.id === 'number' &&
    Number.isInteger(v.id) &&
    typeof v.source_term === 'string' &&
    (v.translation === null || typeof v.translation === 'string') &&
    typeof v.note === 'string' &&
    (v.category === 'person' || v.category === 'place' || v.category === 'domain_term' || v.category === 'other') &&
    typeof v.term_origin === 'string' &&
    typeof v.created_at === 'string'
  )
}

/**
 * 🔴 Type guard LÚC CHẠY cho `QuickAddLookupWire` — phong bì, kiểm CẢ trường phẳng
 * (`work_tier_available`) LẪN mục lồng (`entry`, qua [`isGlossaryQuickAddEntry`]).
 */
function isQuickAddLookupWire(value: unknown): value is QuickAddLookupWire {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<QuickAddLookupWire>
  return (
    typeof v.work_tier_available === 'boolean' &&
    (v.entry === null || isGlossaryQuickAddEntry(v.entry)) &&
    (v.variant_term === null || typeof v.variant_term === 'string')
  )
}

function isIpcError(value: unknown): value is IpcError {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<IpcError>
  return (
    typeof v.code === 'string' &&
    typeof v.message_key === 'string' &&
    typeof v.retryable === 'boolean' &&
    typeof v.params === 'object' &&
    // ⚠️ Hình dạng `IpcError` là một LỜI KHAI về dữ liệu đã qua dây IPC, không một bảo đảm
    //    của trình biên dịch — cùng chú thích `./pinned.ts`.
    // eslint-disable-next-line @typescript-eslint/no-unnecessary-condition -- xem chú thích ngay trên
    v.params !== null
  )
}

/** Tên command trên dây. Khớp `src-tauri/src/commands/glossary.rs` (module `wire`). */
const CMD_LOOKUP = 'glossary_lookup_term'
const CMD_ADD = 'glossary_add_term'
const CMD_UPDATE = 'glossary_update_term'

function hasIpcBridge(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** Lỗi hồi phòng khi Rust trượt bằng một thứ không phải `IpcError`. */
const UNKNOWN_IPC_ERROR: IpcError = {
  code: 'ipc.unknown',
  message_key: 'err.unknown',
  params: {},
  retryable: false,
}

/**
 * Tra một `source_term` qua hai tầng. **Không bao giờ ném.**
 *
 * 🔴 Adapter này KHÔNG lọc `is_confirmed` — nó chỉ chuyển tiếp nguyên hình dạng Rust trả về.
 * Vế "chờ chốt vẫn mở SỬA" của spec là hành vi của `resolve_term_for_quick_add`
 * (`core/glossary/store.rs`), không phải một điều gì frontend phải tự làm lại.
 */
export async function lookupGlossaryTerm(sourceTerm: string): Promise<GlossaryLookupResult> {
  try {
    const wire = await invoke<unknown>(CMD_LOOKUP, { sourceTerm })
    if (!isQuickAddLookupWire(wire)) {
      console.error(`[glossary] \`${CMD_LOOKUP}\` tra ve mot hinh dang khong dung QuickAddLookupWire`)
      return { found: 'unknown', error: UNKNOWN_IPC_ERROR }
    }
    return wire.entry === null
      ? { found: 'none', workTierAvailable: wire.work_tier_available, variantTerm: wire.variant_term }
      : { found: 'entry', entry: wire.entry, workTierAvailable: wire.work_tier_available }
  } catch (err) {
    if (isIpcError(err)) return { found: 'unknown', error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_LOOKUP}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { found: 'unknown', error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_LOOKUP}\` — chạy ngoài Tauri? ${String(err)}`)
    return { found: 'unknown', error: null }
  }
}

/** Kết quả một lượt ghi (thêm hoặc sửa) — ba trạng thái, cùng khuôn mọi adapter khác. */
export type GlossaryWriteResult<T> = { value: T | null; error: IpcError | null }

const writeCount = ref(0)
/** Bumped by every wrapper in this file that writes the Glossary, before its `invoke`. */
export const glossaryWriteCount = readonly(writeCount)

function bumpGlossaryWriteCount(): void {
  writeCount.value += 1
}

/**
 * Thêm một mục **nhập tay** mới ở tầng `tier`. **Không bao giờ ném.** Trả về `id` mục vừa
 * tạo khi thành công.
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function addGlossaryTerm(
  tier: GlossaryTierWire,
  sourceTerm: string,
  translation: string | null,
  note: string,
  category: GlossaryCategory,
): Promise<GlossaryWriteResult<number>> {
  try {
    bumpGlossaryWriteCount()
    const id = await invoke<unknown>(CMD_ADD, {
      tier,
      sourceTerm,
      translation,
      note,
      category,
    })
    // 🔴 THÊM (cụm D vá) — `id` trần đi tiếp vào state sẽ thành KHOÁ TRA CỨU cho mọi lượt
    // sửa/xoá về sau (§Tasks). Một số thực (`12.5`) hay một chuỗi (`"12"`) không ai kiểm sẽ
    // đi thẳng vào đó mà không một cổng nào bắt được.
    if (typeof id !== 'number' || !Number.isInteger(id)) {
      console.error(`[glossary] \`${CMD_ADD}\` tra ve mot id khong phai so nguyen: ${String(id)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }
    return { value: id, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_ADD}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_ADD}\` — chạy ngoài Tauri? ${String(err)}`)
    return { value: null, error: null }
  }
}

/**
 * Sửa `translation`/`note`/`category` của mục `(tier, id)`. **Không bao giờ ném.**
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function updateGlossaryTerm(
  tier: GlossaryTierWire,
  id: number,
  translation: string | null,
  note: string,
  category: GlossaryCategory,
): Promise<GlossaryWriteResult<true>> {
  try {
    bumpGlossaryWriteCount()
    await invoke(CMD_UPDATE, { tier, id, translation, note, category })
    return { value: true, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_UPDATE}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_UPDATE}\` — chạy ngoài Tauri? ${String(err)}`)
    return { value: null, error: null }
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 3.4b — adapter THỨ TƯ: dấu khớp thuật ngữ cho TOÀN VĂN một Chương (FR50/FR51)
// ═════════════════════════════════════════════════════════════════════════════════

/**
 * Hình dạng `GlossaryMarkWire` phía Rust — **`snake_case`, đúng như trên dây**.
 *
 * ⚠️ `commands/glossary.rs::GlossaryMarkWire` cố ý KHÔNG đặt
 * `#[serde(rename_all = "camelCase")]` — cùng luật với mọi struct qua biên IPC (`is_confirmed`,
 * không `isConfirmed`).
 *
 * 🔴 **`start`/`end` là ĐIỂM MÃ, không byte, không UTF-16** — Rust đã quy đổi byte → điểm mã
 * một lần, một chỗ (`core/glossary/store.rs`). Frontend KHÔNG quy đổi lại — xem
 * `3-4b-…md` §Design Notes "Ba đơn vị đo".
 *
 * 🔵 **SỬA 2026-08-22 (Story 3.6) — NAY MANG `id`/`source_term`, mệnh đề "cố ý KHÔNG mang"
 * hết đúng.** Bản trước (Story 3.4b) đúng cho PHẠM VI của nó: bốn trường cũ đủ để VẼ dấu,
 * không đủ để correlate hai dấu về cùng một mục (`deferred-work.md §*Deferred from: 3-1-mo-hinh-glossary-hai-tang-va-vong-doi-ba-trang-thai (vòng rà soát #2, 2026-08-19)*`, mục "Story
 * 3.4b"). Story 3.6 mở đúng đường đó: dải mọc chốt lần đầu gặp cần biết CHÍNH XÁC `id` +
 * `source_term` (khoá ghi thật — có thể KHÁC bề mặt đã khớp trên màn hình khi nhánh tiếng
 * Anh khớp theo hình thái) để gọi `confirmPendingGlossaryTranslation(...)`.
 *
 * 🔵 **THÊM 2026-08-24 (Story 3.7, FR113) — `han_viet_suggestion` + `han_viet_status`.** Đề
 * xuất bản dịch bằng âm Hán Việt cho thuật ngữ chữ Hán chờ chốt — xem
 * `commands/glossary.rs::GlossaryMarkWire` phía Rust cho năm giá trị đóng của
 * `han_viet_status`.
 */
export type GlossaryMark = {
  start: number
  end: number
  tier: GlossaryTierWire
  /** `false` == mục *chờ chốt* — dấu vẫn phải vẽ, chỉ khác KIỂU (gạch chân, không opacity). */
  is_confirmed: boolean
  /** `null` khi và chỉ khi `is_confirmed === false`. */
  translation: string | null
  /** `glossary_entry.id` — cùng `tier` ở trên đủ để chốt mục này mà không cần tra lại. */
  id: number
  /** Khoá ghi thật — có thể KHÁC `text.slice(start, end)` (nhánh tiếng Anh khớp hình thái). */
  source_term: string
  /** Chuỗi đề xuất âm Hán Việt, hoặc `null` cho bốn trong năm trạng thái — xem
   * `han_viet_status`. */
  han_viet_suggestion: string | null
  /** Một trong NĂM chuỗi đóng: `"ok"` · `"not_chinese"` · `"no_reading"` ·
   * `"dict_unavailable"` · `"not_requested"` (mục ĐÃ CHỐT — `0` lượt tra Hán Việt). */
  han_viet_status: HanVietSuggestionStatus
  /** `null` for a manual/imported entry, or one predating this column — display as "—",
   * never as `0`. */
  occurrence_count: number | null
  /** `manual` | `import_scan` | `review_harvest` | `file_import`; always present on the wire. */
  term_origin: string
  category: GlossaryCategory
}

/** Năm trạng thái đóng của `han_viet_status` — khớp NGUYÊN VĂN
 * `HanVietSuggestion::as_status_str()` phía Rust (`core/glossary/han_viet_suggestion.rs`). */
export type HanVietSuggestionStatus =
  | 'ok'
  | 'not_chinese'
  | 'no_reading'
  | 'dict_unavailable'
  | 'not_requested'

const HAN_VIET_SUGGESTION_STATUSES: readonly HanVietSuggestionStatus[] = [
  'ok',
  'not_chinese',
  'no_reading',
  'dict_unavailable',
  'not_requested',
]

function isHanVietSuggestionStatus(value: unknown): value is HanVietSuggestionStatus {
  return (
    typeof value === 'string' &&
    (HAN_VIET_SUGGESTION_STATUSES as readonly string[]).includes(value)
  )
}

/**
 * 🔴 **SIẾT 2026-08-21 (rà ba lớp, P6 + P10)** — bản đầu chỉ hỏi `typeof`, không hỏi GIÁ TRỊ.
 * `IpcError`/`GlossaryMark` là một LỜI KHAI về dữ liệu đã qua dây, không một bảo đảm của trình
 * biên dịch (`src/AGENTS.md`); một Rust build hỏng hoặc một lượt đổi lược đồ không đồng bộ có
 * thể gửi `NaN`/số âm/phân số cho `start`/`end`, hoặc phá đúng bất biến mà
 * `commands/glossary.rs::GlossaryMarkWire` doc-comment khai (`translation` chỉ `null` KHI VÀ
 * CHỈ KHI `is_confirmed === false`). Type guard là chỗ DUY NHẤT biết — bỏ qua ở đây thì một
 * mark hỏng đi thẳng lên `StatusBar` thành *"Bản dịch: "* RỖNG, đúng lớp *"rỗng im lặng"* mà
 * kho cấm.
 */
function isGlossaryMark(value: unknown): value is GlossaryMark {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<GlossaryMark>
  return (
    typeof v.start === 'number' &&
    Number.isInteger(v.start) &&
    v.start >= 0 &&
    typeof v.end === 'number' &&
    Number.isInteger(v.end) &&
    // 🔴 `>` nghiêm ngặt, không `>=`: một span rỗng (`start === end`) không phủ ký tự nào —
    // `find_terms`/`marks_for_source_text` phía Rust không sinh được ca đó (mọi thuật ngữ
    // rỗng bị chặn TRƯỚC khi vào lượt khớp), nên nó chỉ có thể là dữ liệu hỏng.
    v.end > v.start &&
    (v.tier === 'global' || v.tier === 'work') &&
    typeof v.is_confirmed === 'boolean' &&
    // 🔴 Bất biến CHÉO trường — đây là vế P6: `is_confirmed` và `translation` phải KHỚP nhau,
    // không chỉ đúng KIỂU từng trường riêng lẻ.
    (v.is_confirmed ? typeof v.translation === 'string' : v.translation === null) &&
    typeof v.id === 'number' &&
    Number.isInteger(v.id) &&
    typeof v.source_term === 'string' &&
    // 🔴 THÊM 2026-08-24 (Story 3.7) — bất biến CHÉO trường, cùng doctrine `is_confirmed`/
    // `translation` ngay trên: `han_viet_suggestion` là chuỗi CHỈ KHI `han_viet_status ===
    // 'ok'`, `null` cho bốn trạng thái còn lại (`commands/glossary.rs::HanVietSuggestion::
    // suggestion_text`).
    isHanVietSuggestionStatus(v.han_viet_status) &&
    (v.han_viet_status === 'ok'
      ? typeof v.han_viet_suggestion === 'string'
      : v.han_viet_suggestion === null) &&
    (v.occurrence_count === null ||
      (typeof v.occurrence_count === 'number' &&
        Number.isInteger(v.occurrence_count) &&
        v.occurrence_count >= 0)) &&
    typeof v.term_origin === 'string' &&
    isGlossaryCategory(v.category)
  )
}

/**
 * 🔴 **Type guard LÚC CHẠY cho cả MẢNG** — Rust có thể trả `null` cho `translation` của một
 * mục chờ chốt, và đây là chỗ DUY NHẤT biết hình dạng đó còn hợp lệ hay không (`src/AGENTS.md`
 * §"Luôn kiểm kiểu LÚC CHẠY cho dữ liệu qua dây").
 */
function isGlossaryMarkArray(value: unknown): value is GlossaryMark[] {
  return Array.isArray(value) && value.every(isGlossaryMark)
}

function isGlossaryCategory(value: unknown): value is GlossaryCategory {
  return value === 'person' || value === 'place' || value === 'domain_term' || value === 'other'
}

/** Ba trạng thái, cùng khuôn [`GlossaryWriteResult`]. */
export type GlossaryMarksResult = { marks: GlossaryMark[] | null; error: IpcError | null }

/** Tên command trên dây. Khớp `src-tauri/src/commands/glossary.rs` (module `wire`). */
const CMD_MARKS_FOR_CHAPTER = 'glossary_marks_for_chapter'

/**
 * Tìm mọi dấu khớp thuật ngữ trong `text`. **Không bao giờ ném.**
 *
 * 🔴 **Đúng MỘT lượt mỗi lần mở Chương, cộng một lượt làm mới sau gộp/tách và sau thêm nhanh
 * 3.3 — KHÔNG một lượt nào trên đường gõ** (Ice ký 2026-08-21, `3-4b-…md` §Intent). Chỗ gọi
 * (`src/panels/glossaryMarksState.ts`) chịu trách nhiệm giữ kỷ luật đó; adapter này không tự
 * giới hạn được tần suất gọi của nó.
 *
 * ⚠️ `text` phải là văn bản đã NỐI theo đúng phép cộng dồn mà `glossaryMarksMap.ts` dùng để
 * chia mark tuyệt đối về từng segment (`segment.source_text` nối bằng `\n`) — KHÔNG phải
 * `chapter.source_text` thô, thứ không cho một phép cộng dồn nghịch được (xem Design Notes
 * của story: `push_segment` `trim()` mỗi câu và bỏ câu rỗng).
 *
 * ⚠️ Tham số `invoke` viết camelCase — `sourceLang`, không `source_lang`.
 */
export async function glossaryMarksForChapter(text: string, sourceLang: string): Promise<GlossaryMarksResult> {
  try {
    const wire = await invoke<unknown>(CMD_MARKS_FOR_CHAPTER, { text, sourceLang })
    if (!isGlossaryMarkArray(wire)) {
      console.error(
        `[glossary] \`${CMD_MARKS_FOR_CHAPTER}\` tra ve mot hinh dang khong dung GlossaryMark[]`,
      )
      return { marks: null, error: UNKNOWN_IPC_ERROR }
    }
    return { marks: wire, error: null }
  } catch (err) {
    if (isIpcError(err)) return { marks: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_MARKS_FOR_CHAPTER}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { marks: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_MARKS_FOR_CHAPTER}\` — chạy ngoài Tauri? ${String(err)}`)
    return { marks: null, error: null }
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 3.5 — adapter THỨ NĂM: bảng chờ ứng viên, vỏ CHỈ-ĐỌC
// ═════════════════════════════════════════════════════════════════════════════════

/**
 * Hình dạng một hàng `glossary_candidate` phía Rust — **`snake_case`, đúng như trên dây**.
 *
 * ⚠️ `commands/glossary.rs::GlossaryCandidateWire` cố ý KHÔNG đặt
 * `#[serde(rename_all = "camelCase")]` — cùng luật với mọi struct qua biên IPC.
 */
export type GlossaryCandidate = {
  id: number
  source_term: string
  candidate_origin: string
  /** `null` == chờ duyệt — vị từ DUY NHẤT của `GlossaryCandidate::is_pending` phía Rust. */
  resolution: string | null
  created_at: string
  occurrence_count: number
  /** `null` cho hàng KHÔNG tới từ một lượt quét (nhập tay trước Story 3.5, hoặc thu hoạch
   * từ bản review — Epic 8, chưa gán `context_example`). */
  context_example: string | null
  /** 🔵 THÊM 2026-08-24 (Story 3.7, FR113) — đề xuất âm Hán Việt cho `source_term`, hình
   * dạng KHỚP `GlossaryMark` (cùng cặp trường, cùng năm chuỗi trạng thái). */
  han_viet_suggestion: string | null
  han_viet_status: HanVietSuggestionStatus
  /** Count of distinct Chapters where `source_term` occurs. Never `null` — unlike
   * `occurrence_count`, `0` is a real answer here. */
  chapter_span_count: number
  /** The four review-harvest fields are all `null` unless `candidate_origin === 'review_harvest'`. */
  replaced_translation: string | null
  proposed_translation: string | null
  changed_count: number | null
  seen_count: number | null
}

function isNullableString(value: unknown): value is string | null {
  return value === null || typeof value === 'string'
}

function isNullableCount(value: unknown): value is number | null {
  return value === null || (typeof value === 'number' && Number.isInteger(value) && value >= 0)
}

function isGlossaryCandidate(value: unknown): value is GlossaryCandidate {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<GlossaryCandidate>
  return (
    typeof v.id === 'number' &&
    Number.isInteger(v.id) &&
    typeof v.source_term === 'string' &&
    typeof v.candidate_origin === 'string' &&
    (v.resolution === null || typeof v.resolution === 'string') &&
    typeof v.created_at === 'string' &&
    typeof v.occurrence_count === 'number' &&
    Number.isInteger(v.occurrence_count) &&
    (v.context_example === null || typeof v.context_example === 'string') &&
    isHanVietSuggestionStatus(v.han_viet_status) &&
    (v.han_viet_status === 'ok'
      ? typeof v.han_viet_suggestion === 'string'
      : v.han_viet_suggestion === null) &&
    typeof v.chapter_span_count === 'number' &&
    Number.isInteger(v.chapter_span_count) &&
    v.chapter_span_count >= 0 &&
    isNullableString(v.replaced_translation) &&
    isNullableString(v.proposed_translation) &&
    isNullableCount(v.changed_count) &&
    isNullableCount(v.seen_count)
  )
}

/**
 * 🔴 **Type guard LÚC CHẠY cho cả MẢNG** — cùng lý do `isGlossaryMarkArray`: dữ liệu qua
 * IPC là một LỜI KHAI, không một bảo đảm của trình biên dịch.
 */
function isGlossaryCandidateArray(value: unknown): value is GlossaryCandidate[] {
  return Array.isArray(value) && value.every(isGlossaryCandidate)
}

/** Ba trạng thái, cùng khuôn [`GlossaryMarksResult`]. */
export type GlossaryPendingCandidatesResult = {
  candidates: GlossaryCandidate[] | null
  error: IpcError | null
}

/** Tên command trên dây. Khớp `src-tauri/src/commands/glossary.rs` (module `wire`). */
const CMD_PENDING_CANDIDATES = 'glossary_pending_candidates'

/**
 * Mọi ứng viên **chờ duyệt** của Tác phẩm đang mở. **Không bao giờ ném.**
 *
 * ⚠️ **Vỏ CHỈ-ĐỌC** — Story 3.5 không dựng component nào duyệt bảng chờ (Story 3.8). Bề
 * mặt này tồn tại để lượt quét khi nhập nghiệm thu được BẰNG MẮT (`§Intent` của story).
 */
export async function pendingGlossaryCandidates(): Promise<GlossaryPendingCandidatesResult> {
  try {
    const wire = await invoke<unknown>(CMD_PENDING_CANDIDATES)
    if (!isGlossaryCandidateArray(wire)) {
      console.error(
        `[glossary] \`${CMD_PENDING_CANDIDATES}\` tra ve mot hinh dang khong dung GlossaryCandidate[]`,
      )
      return { candidates: null, error: UNKNOWN_IPC_ERROR }
    }
    return { candidates: wire, error: null }
  } catch (err) {
    if (isIpcError(err)) return { candidates: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_PENDING_CANDIDATES}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { candidates: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(
      `[glossary] không gọi được \`${CMD_PENDING_CANDIDATES}\` — chạy ngoài Tauri? ${String(err)}`,
    )
    return { candidates: null, error: null }
  }
}

const CMD_IMPORT_SCAN_UNFINISHED = 'glossary_import_scan_unfinished'

/** Whether an import scan of the open Work was cut short. `null` when unknown. **Never throws.** */
export async function glossaryImportScanUnfinished(): Promise<GlossaryWriteResult<boolean>> {
  try {
    const wire = await invoke<unknown>(CMD_IMPORT_SCAN_UNFINISHED)
    if (typeof wire !== 'boolean') {
      console.error(`[glossary] \`${CMD_IMPORT_SCAN_UNFINISHED}\` did not return a boolean`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }
    return { value: wire, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }
    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_IMPORT_SCAN_UNFINISHED}\` failed: ${String(err)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }
    console.info(`[glossary] \`${CMD_IMPORT_SCAN_UNFINISHED}\` unavailable outside Tauri: ${String(err)}`)
    return { value: null, error: null }
  }
}

const CMD_RESCAN_CANDIDATES = 'glossary_rescan_import_candidates'

export type GlossaryRescanOutcome = 'completed' | 'dictionary_inconclusive' | 'cancelled'

export type GlossaryRescan = { inserted: number; removed: number; outcome: GlossaryRescanOutcome }

function isGlossaryRescan(value: unknown): value is GlossaryRescan {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Record<string, unknown>
  return (
    typeof v.inserted === 'number' &&
    typeof v.removed === 'number' &&
    (v.outcome === 'completed' || v.outcome === 'dictionary_inconclusive' || v.outcome === 'cancelled')
  )
}

/**
 * Rescans every Chapter of the open Work and replaces the undecided import-scan candidates.
 * **Never throws.**
 */
export async function rescanGlossaryCandidates(): Promise<GlossaryWriteResult<GlossaryRescan>> {
  try {
    const wire = await invoke<unknown>(CMD_RESCAN_CANDIDATES)
    if (!isGlossaryRescan(wire)) {
      console.error(`[glossary] \`${CMD_RESCAN_CANDIDATES}\` tra ve mot hinh dang khong dung GlossaryRescan`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }
    return { value: wire, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_RESCAN_CANDIDATES}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_RESCAN_CANDIDATES}\` — chạy ngoài Tauri? ${String(err)}`)
    return { value: null, error: null }
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 3.6 — adapter THỨ SÁU và THỨ BẢY: chốt trạng thái chờ chốt (FR114) + nhận ứng viên
// ═════════════════════════════════════════════════════════════════════════════════

/** Tên command trên dây. Khớp `src-tauri/src/commands/glossary.rs` (module `wire`). */
const CMD_CONFIRM_PENDING_TRANSLATION = 'glossary_confirm_pending_translation'
const CMD_APPROVE_CANDIDATE = 'glossary_approve_candidate'
const CMD_UNCONFIRM_TRANSLATION = 'glossary_unconfirm_translation'

/** `pendingConfirmedAt` is `null` when the row was already confirmed (the write became an edit). */
export type GlossaryConfirmed = { pendingConfirmedAt: string | null }

/**
 * Returns a row confirmed through the strip to pending (FR147, AD-54). The expected values
 * are what the confirm wrote; Rust decides whether the row still allows it. **Never throws.**
 */
export async function unconfirmGlossaryTranslation(
  tier: GlossaryTierWire,
  id: number,
  expectedTranslation: string,
  expectedPendingConfirmedAt: string,
): Promise<GlossaryWriteResult<true>> {
  try {
    bumpGlossaryWriteCount()
    await invoke(CMD_UNCONFIRM_TRANSLATION, {
      tier,
      id,
      expectedTranslation,
      expectedPendingConfirmedAt,
    })
    return { value: true, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_UNCONFIRM_TRANSLATION}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(
      `[glossary] không gọi được \`${CMD_UNCONFIRM_TRANSLATION}\` — chạy ngoài Tauri? ${String(err)}`,
    )
    return { value: null, error: null }
  }
}

/**
 * Chốt bản dịch cho mục `(tier, id)` — dải mọc "chờ chốt lần đầu gặp" (Story 3.6, FR114).
 * **Không bao giờ ném.**
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function confirmPendingGlossaryTranslation(
  tier: GlossaryTierWire,
  id: number,
  translation: string,
): Promise<GlossaryWriteResult<GlossaryConfirmed>> {
  try {
    bumpGlossaryWriteCount()
    const wire: unknown = await invoke(CMD_CONFIRM_PENDING_TRANSLATION, { tier, id, translation })
    if (wire !== null && typeof wire !== 'string') {
      console.error(`[glossary] \`${CMD_CONFIRM_PENDING_TRANSLATION}\` trả về hình dạng lạ: ${String(wire)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }
    return { value: { pendingConfirmedAt: wire }, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_CONFIRM_PENDING_TRANSLATION}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(
      `[glossary] không gọi được \`${CMD_CONFIRM_PENDING_TRANSLATION}\` — chạy ngoài Tauri? ${String(err)}`,
    )
    return { value: null, error: null }
  }
}

const CMD_TM_SUGGESTIONS = 'glossary_tm_suggestions'

export type GlossaryTmSuggestion = { target_text: string; count: number }

export type GlossaryTmSuggestions = { suggestions: GlossaryTmSuggestion[]; hidden_count: number }

function isGlossaryTmSuggestions(value: unknown): value is GlossaryTmSuggestions {
  if (typeof value !== 'object' || value === null) return false
  const w = value as Partial<GlossaryTmSuggestions>
  return (
    typeof w.hidden_count === 'number' &&
    Number.isInteger(w.hidden_count) &&
    w.hidden_count >= 0 &&
    Array.isArray(w.suggestions) &&
    w.suggestions.every((item: unknown) => {
      if (typeof item !== 'object' || item === null) return false
      const v = item as Partial<GlossaryTmSuggestion>
      return (
        typeof v.target_text === 'string' &&
        typeof v.count === 'number' &&
        Number.isInteger(v.count) &&
        v.count > 0
      )
    })
  )
}

/**
 * Translations the TM already holds for a pending term (FR146): pairs whose source equals
 * the term exactly, grouped by target, plus the count hidden by "only my pairs". **Never throws.** An empty list is a real answer.
 */
export async function listGlossaryTmSuggestions(
  sourceTerm: string,
): Promise<GlossaryWriteResult<GlossaryTmSuggestions>> {
  try {
    const wire: unknown = await invoke(CMD_TM_SUGGESTIONS, { sourceTerm })
    if (!isGlossaryTmSuggestions(wire)) {
      console.error(`[glossary] \`${CMD_TM_SUGGESTIONS}\` trả về hình dạng không đúng`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }
    return { value: wire, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_TM_SUGGESTIONS}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_TM_SUGGESTIONS}\` — chạy ngoài Tauri? ${String(err)}`)
    return { value: null, error: null }
  }
}

/**
 * Nhận một ứng viên (`id`) thành một mục Glossary. **Không bao giờ ném.** Trả về `id` của
 * mục Glossary vừa sinh khi thành công.
 *
 * ⚠️ `translation === null` ⇒ mục sinh ra ở trạng thái *chờ chốt* (FR114) — nhận một ứng
 * viên không bắt buộc phải chốt bản dịch ngay. Bảng chờ chỉ tồn tại ở `project.db` — gọi
 * hàm này khi chưa mở Tác phẩm nào trả về lỗi, không `Ok` giả (xem
 * `commands::glossary::glossary_approve_candidate`).
 *
 * 🔵 THÊM 2026-08-22 (rà ba lớp) — bề mặt DUYỆT bảng chờ (chọn một ứng viên, gõ bản dịch/để
 * trống, bấm Nhận) là Story 3.8 — §Never của story 3.6 cấm dựng component đó ở lượt đó.
 * 🔵 **SỬA 2026-08-24 (Story 3.8) — "0 chỗ gọi sản phẩm" HẾT ĐÚNG.** `GlossaryQueueOverlay.vue`
 * (qua `glossaryQueueState.ts::acceptGlossaryQueueCandidate`) nay là chỗ gọi sản phẩm ĐẦU
 * TIÊN của hàm này.
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function approveGlossaryCandidate(
  id: number,
  translation: string | null,
  category: GlossaryCategory,
): Promise<GlossaryWriteResult<number>> {
  try {
    bumpGlossaryWriteCount()
    const newId = await invoke<unknown>(CMD_APPROVE_CANDIDATE, { id, translation, category })
    // 🔴 THÊM (cụm D vá) — cùng lý do `addGlossaryTerm`: một `id` không phải số nguyên đi
    // tiếp vào state sẽ thành khoá tra cứu cho mọi lượt sửa/xoá về sau.
    if (typeof newId !== 'number' || !Number.isInteger(newId)) {
      console.error(`[glossary] \`${CMD_APPROVE_CANDIDATE}\` tra ve mot id khong phai so nguyen: ${String(newId)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }
    return { value: newId, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_APPROVE_CANDIDATE}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(
      `[glossary] không gọi được \`${CMD_APPROVE_CANDIDATE}\` — chạy ngoài Tauri? ${String(err)}`,
    )
    return { value: null, error: null }
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 3.8 — adapter THỨ TÁM: bỏ một ứng viên (FR53/FR55)
// ═════════════════════════════════════════════════════════════════════════════════

/** Tên command trên dây. Khớp `src-tauri/src/commands/glossary.rs` (module `wire`). */
const CMD_REJECT_CANDIDATE = 'glossary_reject_candidate'

/**
 * Bỏ một ứng viên (`id`). **Không bao giờ ném.** Ba trạng thái, cùng khuôn
 * [`approveGlossaryCandidate`]: hàng ứng viên chuyển `resolution = 'rejected'`, **0** mục
 * Glossary nào được sinh ra — khác hẳn Nhận.
 *
 * ⚠️ Bảng chờ chỉ tồn tại ở `project.db` — gọi hàm này khi chưa mở Tác phẩm nào trả về lỗi,
 * không `Ok` giả (xem `commands::glossary::glossary_reject_candidate`).
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function rejectGlossaryCandidate(id: number): Promise<GlossaryWriteResult<true>> {
  try {
    bumpGlossaryWriteCount()
    await invoke(CMD_REJECT_CANDIDATE, { id })
    return { value: true, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_REJECT_CANDIDATE}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(
      `[glossary] không gọi được \`${CMD_REJECT_CANDIDATE}\` — chạy ngoài Tauri? ${String(err)}`,
    )
    return { value: null, error: null }
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 3.9 — adapter THỨ CHÍN/MƯỜI/MƯỜI MỘT: liệt kê cả hai tầng · xoá · đẩy tầng
// ═════════════════════════════════════════════════════════════════════════════════

/**
 * Hình dạng `GlossaryEntryWire` phía Rust — **`snake_case`, đúng như trên dây**.
 *
 * ⚠️ `commands/glossary.rs::GlossaryEntryWire` cố ý KHÔNG đặt
 * `#[serde(rename_all = ...)]` — cùng luật với mọi struct qua biên IPC.
 *
 * Khác [`GlossaryQuickAddEntry`]: mang thêm `is_shadowed` — cờ do RUST tính qua
 * `ScopeResolver::apply_override` (AD-1, AD-18). Frontend KHÔNG được tự suy cờ này từ hai
 * danh sách riêng — chép quy tắc "Tác phẩm thắng" sang TypeScript là dựng nguồn sự thật thứ
 * hai (§Always của spec 3.9).
 */
export type GlossaryEntry = {
  tier: GlossaryTierWire
  id: number
  source_term: string
  /** `null` == *chờ chốt*. */
  translation: string | null
  note: string
  category: GlossaryCategory
  /** Ba giá trị đóng: `"manual"` · `"import_scan"` · `"review_harvest"`. */
  term_origin: string
  created_at: string
  /** `true` ⇔ một mục Work cùng `source_term` đang thắng — hàng này (LUÔN ở tầng `"global"`
   * khi `true`) không được ép vào prompt nhưng vẫn hiện trên màn hình quản lý. */
  is_shadowed: boolean
  /** Same field, same rule as [`GlossaryMark.occurrence_count`]. */
  occurrence_count: number | null
}

function isGlossaryEntry(value: unknown): value is GlossaryEntry {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<GlossaryEntry>
  return (
    (v.tier === 'global' || v.tier === 'work') &&
    typeof v.id === 'number' &&
    Number.isInteger(v.id) &&
    typeof v.source_term === 'string' &&
    (v.translation === null || typeof v.translation === 'string') &&
    typeof v.note === 'string' &&
    (v.category === 'person' || v.category === 'place' || v.category === 'domain_term' || v.category === 'other') &&
    typeof v.term_origin === 'string' &&
    typeof v.created_at === 'string' &&
    typeof v.is_shadowed === 'boolean' &&
    // 🔴 THÊM (cụm D vá) — bất biến CHÉO trường mà chính doc-comment của `GlossaryEntry`
    // (`:608-610`) đã khai: `is_shadowed === true` chỉ có nghĩa cho một hàng LUÔN ở tầng
    // `'global'` (`ScopeResolver::apply_override` chỉ che một mục Global bằng một mục Work
    // cùng `source_term`, không bao giờ ngược lại).
    (!v.is_shadowed || v.tier === 'global') &&
    (v.occurrence_count === null ||
      (typeof v.occurrence_count === 'number' &&
        Number.isInteger(v.occurrence_count) &&
        v.occurrence_count >= 0))
  )
}

/**
 * 🔴 **Type guard LÚC CHẠY cho cả MẢNG** — cùng lý do `isGlossaryMarkArray`/
 * `isGlossaryCandidateArray`: dữ liệu qua IPC là một LỜI KHAI, không một bảo đảm của trình
 * biên dịch.
 */
function isGlossaryEntryArray(value: unknown): value is GlossaryEntry[] {
  return Array.isArray(value) && value.every(isGlossaryEntry)
}

/** Ba trạng thái, cùng khuôn [`GlossaryMarksResult`]/[`GlossaryPendingCandidatesResult`]. */
export type GlossaryListEntriesResult = { entries: GlossaryEntry[] | null; error: IpcError | null }

/** Tên command trên dây. Khớp `src-tauri/src/commands/glossary.rs` (module `wire`). */
const CMD_LIST_ENTRIES = 'glossary_list_entries'
const CMD_COUNT_ENTRIES = 'glossary_count_entries'
const CMD_DELETE_TERM = 'glossary_delete_term'
const CMD_PROMOTE_TERM_TO_GLOBAL = 'glossary_promote_term_to_global'

/**
 * Mọi mục Glossary của **cả hai tầng**. **Không bao giờ ném.**
 *
 * ⚠️ Chưa mở Tác phẩm nào ⇒ chỉ mục tầng Global — Rust không ném lỗi cho ca đó (cùng khuôn
 * `glossaryMarksForChapter`), nên `entries` khác `null` không có nghĩa là "cả hai tầng đều
 * có mặt".
 */
export async function listGlossaryEntries(): Promise<GlossaryListEntriesResult> {
  try {
    const wire = await invoke<unknown>(CMD_LIST_ENTRIES)
    if (!isGlossaryEntryArray(wire)) {
      console.error(`[glossary] \`${CMD_LIST_ENTRIES}\` tra ve mot hinh dang khong dung GlossaryEntry[]`)
      return { entries: null, error: UNKNOWN_IPC_ERROR }
    }
    return { entries: wire, error: null }
  } catch (err) {
    if (isIpcError(err)) return { entries: null, error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_LIST_ENTRIES}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { entries: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_LIST_ENTRIES}\` — chạy ngoài Tauri? ${String(err)}`)
    return { entries: null, error: null }
  }
}

/** Số mục Glossary của cả hai tầng; `null` khi chưa biết (lệnh trượt hoặc không có cầu IPC). Không ném. */
export async function countGlossaryEntries(): Promise<number | null> {
  try {
    const count = await invoke<unknown>(CMD_COUNT_ENTRIES)
    if (typeof count !== 'number' || !Number.isSafeInteger(count) || count < 0) return null
    return count
  } catch {
    return null
  }
}

/**
 * Xoá mục `(tier, id)` — **kể cả một mục ĐÃ CHỐT** (hợp lệ, Ice chốt 2026-08-24). **Không
 * bao giờ ném.**
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function deleteGlossaryTerm(tier: GlossaryTierWire, id: number): Promise<GlossaryWriteResult<true>> {
  try {
    bumpGlossaryWriteCount()
    await invoke(CMD_DELETE_TERM, { tier, id })
    return { value: true, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_DELETE_TERM}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_DELETE_TERM}\` — chạy ngoài Tauri? ${String(err)}`)
    return { value: null, error: null }
  }
}

/**
 * Đẩy mục `id` ở tầng **Tác phẩm** lên tầng **Toàn cục**. **Không bao giờ ném.**
 *
 * ⚠️ **Không tham số `tier`** — chỉ áp dụng cho một hàng `tier === 'work'`. Gọi hàm này cho
 * một hàng `tier === 'global'` là gọi SAI ở tầng UI (§I/O Matrix: "Lệnh không áp dụng") —
 * chỗ gọi phải tự chặn TRƯỚC khi tới đây, không dựa vào Rust để nói "không".
 */
// ═════════════════════════════════════════════════════════════════════════════════
// Story 3.10b — adapter THỨ MƯỜI HAI đến MƯỜI LĂM: hộp thoại chọn tệp nối vào xuất/nhập
// (AD-48). Cả bốn lệnh MỞ HỘP THOẠI TRONG RUST — adapter này không cầm một quyền
// `dialog:*`/`fs:*` nào, chỉ `dispatch()` một command đã đăng ký (§Design Notes của spec).
// ═════════════════════════════════════════════════════════════════════════════════

/** Tên command trên dây. Khớp `src-tauri/src/commands/glossary.rs` (module `wire`). */
const CMD_EXPORT_TIER = 'glossary_export_tier'
const CMD_OPEN_IMPORT_PREVIEW = 'glossary_open_import_preview'
const CMD_CONFIRM_IMPORT = 'glossary_confirm_import'
const CMD_CANCEL_IMPORT = 'glossary_cancel_import'

/**
 * Kết quả một lượt XUẤT. **Không bao giờ ném.**
 *
 * 🔴 **P2 (vòng rà ba lớp 2026-08-25) — BỐN nhánh phân biệt được, không còn gộp "huỷ hộp
 * thoại" với "không có cầu IPC" vào cùng một hình dạng `{ path: null, error: null }`.**
 * Bản trước hai ca đó đọc GIỐNG HỆT nhau ở tầng UI — chạy ngoài Tauri, bấm Xuất CSV không
 * xảy ra gì và không nói gì, đúng lớp "rỗng im lặng" mà `AGENTS.md` gọi là lỗi trung tâm
 * của kho. `outcome: 'cancelled'` (§Always: "Huỷ hộp thoại là `Ok(None)`, không một biến
 * thể lỗi" — im lặng CÓ CHỦ) giờ tách khỏi `outcome: 'ipc_unavailable'` (một trạng thái
 * PHẢI nói ra được ở tầng gọi).
 */
export type GlossaryExportResult =
  | { outcome: 'done'; path: string }
  | { outcome: 'cancelled' }
  | { outcome: 'ipc_unavailable' }
  | { outcome: 'error'; error: IpcError }

/**
 * Mở hộp thoại LƯU rồi xuất tầng `tier` — **không bao giờ ném**.
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function exportGlossaryTier(tier: GlossaryTierWire): Promise<GlossaryExportResult> {
  try {
    const path = await invoke<unknown>(CMD_EXPORT_TIER, { tier })
    if (path === null) return { outcome: 'cancelled' } // ⚠️ `null` LÀ "đã huỷ hộp thoại" — giữ nguyên.
    // 🔴 THÊM (vòng rà thứ hai, #11) — `typeof path !== 'string'` cho một CHUỖI RỖNG đi lọt
    // (`typeof '' === 'string'`), nên `outcome: 'done', path: ''` từng là một hình dạng hợp
    // lệ ⇒ giao diện báo "đã ghi vào " (rỗng sau chữ "vào"). Một đường dẫn KHÔNG THỂ rỗng —
    // từ chối tường minh, cùng khuôn `hasIpcBridge()`/`isIpcError` của tệp: không đoán, không
    // im lặng.
    if (typeof path !== 'string' || path === '') {
      console.error(`[glossary] \`${CMD_EXPORT_TIER}\` tra ve mot duong dan khong hop le: ${JSON.stringify(path)}`)
      return { outcome: 'error', error: UNKNOWN_IPC_ERROR }
    }
    return { outcome: 'done', path }
  } catch (err) {
    if (isIpcError(err)) return { outcome: 'error', error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_EXPORT_TIER}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { outcome: 'error', error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_EXPORT_TIER}\` — chạy ngoài Tauri? ${String(err)}`)
    return { outcome: 'ipc_unavailable' }
  }
}

/** Một hàng *bất đồng* của màn hình xem trước — mang CẢ HAI bản dịch. */
export type GlossaryImportConflict = {
  source_term: string
  existing_translation: string | null
  file_translation: string | null
}

/**
 * Hình dạng `ImportPreviewWire` phía Rust — **`snake_case`, đúng như trên dây**. AD-48
 * §Rule ①: mô hình ĐÃ KIỂM, không một byte nội dung tệp thô nào.
 */
export type GlossaryImportPreview = {
  file_name: string
  tier: GlossaryTierWire
  row_count: number
  recognized_column_count: number
  ignored_columns: string[]
  term_origin_column_present: boolean
  new_count: number
  identical_count: number
  conflicts: GlossaryImportConflict[]
}

function isGlossaryImportConflict(value: unknown): value is GlossaryImportConflict {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<GlossaryImportConflict>
  return (
    typeof v.source_term === 'string' &&
    (v.existing_translation === null || typeof v.existing_translation === 'string') &&
    (v.file_translation === null || typeof v.file_translation === 'string')
  )
}

/**
 * 🔴 Type guard LÚC CHẠY — cùng lý do `isGlossaryMark`/`isGlossaryEntry`: dữ liệu qua IPC
 * là một LỜI KHAI, không một bảo đảm của trình biên dịch.
 */
function isGlossaryImportPreview(value: unknown): value is GlossaryImportPreview {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<GlossaryImportPreview>
  return (
    typeof v.file_name === 'string' &&
    (v.tier === 'global' || v.tier === 'work') &&
    typeof v.row_count === 'number' &&
    Number.isInteger(v.row_count) &&
    typeof v.recognized_column_count === 'number' &&
    Number.isInteger(v.recognized_column_count) &&
    Array.isArray(v.ignored_columns) &&
    v.ignored_columns.every((c) => typeof c === 'string') &&
    typeof v.term_origin_column_present === 'boolean' &&
    typeof v.new_count === 'number' &&
    Number.isInteger(v.new_count) &&
    typeof v.identical_count === 'number' &&
    Number.isInteger(v.identical_count) &&
    Array.isArray(v.conflicts) &&
    v.conflicts.every(isGlossaryImportConflict)
  )
}

/**
 * Kết quả nhịp MỘT. **Không bao giờ ném.**
 *
 * 🔴 **P2 (vòng rà ba lớp 2026-08-25) — cùng bốn nhánh với [`GlossaryExportResult`], cùng
 * lý do.** `outcome: 'cancelled'` (huỷ hộp thoại chọn tệp — im lặng CÓ CHỦ, §Always) tách
 * khỏi `outcome: 'ipc_unavailable'` (không có cầu IPC — PHẢI nói ra). Bản trước gộp cả hai
 * vào `{ preview: null, error: null }`, nên nhánh rẽ bốn ca của
 * `glossaryImportState.ts::openGlossaryImportPreviewOverlay` không bao giờ đọc được
 * `'ipc_unavailable'` — điều kiện `result.error === null` ở đó luôn đúng cho CẢ hai ca.
 */
export type GlossaryImportPreviewResult =
  | { outcome: 'loaded'; preview: GlossaryImportPreview }
  | { outcome: 'cancelled' }
  | { outcome: 'ipc_unavailable' }
  | { outcome: 'error'; error: IpcError }

/**
 * Mở hộp thoại CHỌN rồi đọc/phân tích/phân loại — nhịp MỘT của lượt nhập. **Không bao giờ
 * ném.** Kế hoạch đã phân loại Ở LẠI RUST (`PendingImportState`) — hàm này chỉ nhận về một
 * MÔ HÌNH ĐÃ KIỂM để vẽ màn hình xem trước.
 *
 * ⚠️ Tham số `invoke` viết camelCase — xem doc-comment đầu tệp.
 */
export async function openGlossaryImportPreview(tier: GlossaryTierWire): Promise<GlossaryImportPreviewResult> {
  try {
    const wire = await invoke<unknown>(CMD_OPEN_IMPORT_PREVIEW, { tier })
    if (wire === null) return { outcome: 'cancelled' }
    if (!isGlossaryImportPreview(wire)) {
      console.error(
        `[glossary] \`${CMD_OPEN_IMPORT_PREVIEW}\` tra ve mot hinh dang khong dung GlossaryImportPreview`,
      )
      return { outcome: 'error', error: UNKNOWN_IPC_ERROR }
    }
    return { outcome: 'loaded', preview: wire }
  } catch (err) {
    if (isIpcError(err)) return { outcome: 'error', error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_OPEN_IMPORT_PREVIEW}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { outcome: 'error', error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_OPEN_IMPORT_PREVIEW}\` — chạy ngoài Tauri? ${String(err)}`)
    return { outcome: 'ipc_unavailable' }
  }
}

/** Quyết định của người dùng cho một hàng bất đồng — khớp NGUYÊN VĂN `ConflictDecision::…`
 * (`#[serde(rename = …)]`) phía Rust. */
export type GlossaryConflictDecision = 'keep_mine' | 'take_theirs'

/** Hình dạng `ImportSummaryWire` phía Rust — **`snake_case`, đúng như trên dây**. */
export type GlossaryImportSummary = { inserted: number; updated: number; identical: number }

/**
 * 🔴 Type guard LÚC CHẠY cho `GlossaryImportSummary` — cụm D vá. Ba trường số của nó chảy
 * THẲNG ra câu tóm tắt hiện cho người dùng (`glossary.import.confirm_summary` sau khi ghi,
 * hoặc câu tương đương) — trước bản vá này `confirmGlossaryImport` trả `wire` thẳng, không
 * ai kiểm hình dạng.
 */
function isGlossaryImportSummary(value: unknown): value is GlossaryImportSummary {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<GlossaryImportSummary>
  return (
    typeof v.inserted === 'number' &&
    Number.isInteger(v.inserted) &&
    typeof v.updated === 'number' &&
    Number.isInteger(v.updated) &&
    typeof v.identical === 'number' &&
    Number.isInteger(v.identical)
  )
}

/** Ba trạng thái, cùng khuôn [`GlossaryWriteResult`]. */
export type GlossaryConfirmImportResult = { summary: GlossaryImportSummary | null; error: IpcError | null }

/**
 * Xác nhận lượt nhập — nhịp HAI. **Không bao giờ ném.** `decisions` chỉ cần mang khoá cho
 * những hàng người dùng đổi ý (`take_theirs`) — vắng mặt == giữ của tôi (mặc định).
 *
 * ⚠️ Tham số `invoke` viết camelCase — `decisions` là một object phẳng
 * `{ [source_term]: 'keep_mine' | 'take_theirs' }`, KHÔNG lồng thêm một cấp.
 */
export async function confirmGlossaryImport(
  decisions: Record<string, GlossaryConflictDecision>,
): Promise<GlossaryConfirmImportResult> {
  try {
    bumpGlossaryWriteCount()
    const wire = await invoke<unknown>(CMD_CONFIRM_IMPORT, { decisions })
    if (!isGlossaryImportSummary(wire)) {
      console.error(`[glossary] \`${CMD_CONFIRM_IMPORT}\` tra ve mot hinh dang khong dung GlossaryImportSummary`)
      return { summary: null, error: UNKNOWN_IPC_ERROR }
    }
    return { summary: wire, error: null }
  } catch (err) {
    if (isIpcError(err)) return { summary: null, error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_CONFIRM_IMPORT}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { summary: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_CONFIRM_IMPORT}\` — chạy ngoài Tauri? ${String(err)}`)
    return { summary: null, error: null }
  }
}

/**
 * Huỷ lô đang treo. **Không bao giờ ném.** Vô hại khi không có lô nào — cùng khuôn
 * `closeGlossaryQueue`/`closeGlossaryManage` phía frontend.
 */
export async function cancelGlossaryImport(): Promise<GlossaryWriteResult<true>> {
  try {
    await invoke(CMD_CANCEL_IMPORT)
    return { value: true, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(`[glossary] \`${CMD_CANCEL_IMPORT}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(`[glossary] không gọi được \`${CMD_CANCEL_IMPORT}\` — chạy ngoài Tauri? ${String(err)}`)
    return { value: null, error: null }
  }
}

export async function promoteGlossaryTermToGlobal(id: number): Promise<GlossaryWriteResult<true>> {
  try {
    bumpGlossaryWriteCount()
    await invoke(CMD_PROMOTE_TERM_TO_GLOBAL, { id })
    return { value: true, error: null }
  } catch (err) {
    if (isIpcError(err)) return { value: null, error: err }

    if (hasIpcBridge()) {
      console.error(
        `[glossary] \`${CMD_PROMOTE_TERM_TO_GLOBAL}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`,
      )
      return { value: null, error: UNKNOWN_IPC_ERROR }
    }

    console.info(
      `[glossary] không gọi được \`${CMD_PROMOTE_TERM_TO_GLOBAL}\` — chạy ngoài Tauri? ${String(err)}`,
    )
    return { value: null, error: null }
  }
}
