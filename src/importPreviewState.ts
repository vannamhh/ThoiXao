/**
 * State của lớp phủ **Xem trước lượt nhập — bảng mã** (Story 6.3, FR126, AD-39 bước 1).
 *
 * ─────────────────────────────────────────────────────────────────────────────
 * 🔴 KHUÔN `glossaryImportState.ts` — vé `sequence`, export qua `readonly()`, một hàm
 * `reset*()` nuốt TOÀN BỘ state cấp module (`check:panel-refs` Kiểm A).
 * ─────────────────────────────────────────────────────────────────────────────
 * Ba tầng theo thứ tự nhân quả (bảng mã → ranh giới nội dung → luật làm sạch).
 *
 * 🔵 **SỬA 2026-09-05 (Story 6.5) — "chỉ tầng 1 có thân" đã HẾT ĐÚNG.** Tầng 3 (luật làm
 * sạch) nay có thân thật ([`importPreviewSelectedCleanup`] + bốn hành động CRUD luật ngay
 * dưới).
 *
 * 🔴 **Chọn một ứng viên khác KHÔNG gọi lại Rust** — `preview.candidates` đã mang bản dựng
 * thật của MỖI ứng viên (`core::segment::encoding::render_candidates` giải mã CẢ NĂM trên
 * CÙNG một cửa sổ bằng chứng, một lượt, lúc mở màn xem trước). Đổi
 * `selectedEncoding` chỉ đổi ô nào đang hiện — đây CHÍNH LÀ "chuỗi chạy lại từ bước một,
 * trong bộ nhớ, thấy kết quả ngay" (§Always spec 6.3): bước giải mã (bước 1) đã chạy cho cả
 * năm ứng viên; bảng mã THẬT SỰ chỉ chốt lại một lần nữa, chạy TRỌN bảy bước, ở
 * `confirmImportPreview()`.
 *
 * 🔴 **Huỷ xoá SẠCH nguồn đang chờ** — vòng rà 1 (defect #5): bản lỗi trước không xoá gì,
 * nên huỷ rồi xác nhận vẫn ghi được. `cancelImportPreview()` gọi thẳng
 * [`resetImportPreview`] — sau khi huỷ, `preview.value === null` chặn
 * [`confirmImportPreview`] ở NGAY DÒNG ĐẦU, trước khi có một lời gọi IPC nào — "huỷ rồi xác
 * nhận ⇒ 0 Tác phẩm được tạo" đúng ở TẦNG GIAO DIỆN, không cần một vỏ Rust riêng cho "huỷ"
 * (Rust chỉ có BA vỏ: hai xem trước + một xác nhận — xem doc-comment
 * `commands::project::cancel_import_preview`).
 */
import { computed, readonly, ref, watch } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import {
  cancelImageDownload,
  cancelImportGlossaryEstimate,
  cleanupAddRule,
  cleanupDeleteRule,
  cleanupEditRule,
  cleanupSetEnabled,
  confirmImportWithEncoding,
  estimateImportGlossary,
  previewChapterDetail,
  previewImportEncodingFromFile,
  previewImportEncodingFromText,
  rebuildUrlImportPreview,
  reloadUrlImportItem,
  removeUrlImportItem,
  setChapterOriginOverride,
  startUrlImport,
  tier2BlockConfirmRange,
  tier2BlockSetKept,
  URL_IMPORT_IMAGE_PROGRESS_EVENT,
  URL_IMPORT_PAGE_PROGRESS_EVENT,
} from './config/project'
import type {
  ChapterOriginEditFields,
  ChapterOriginWire,
  ChapterPatternInput,
  ChapterPatternKindWire,
  ChapterSplitPreviewWire,
  CleanupPreviewWire,
  CleanupRuleKindWire,
  CleanupRuleTierWire,
  CreatedWork,
  EncodingCandidateWire,
  FileImportBatchResult,
  FileImportBatchWire,
  FileImportItemWire,
  ImportEncodingPreview,
  ImportEncodingPreviewResult,
  ImportProgressEvent,
  NormalizedPreviewWire,
  ChapterBlocksPreviewWire,
  UrlImportItemWire,
} from './config/project'
import { cancelContextReference } from './config/glossaryContextReference'
import { quickTranslationLookupMany, translateQuickBlocks } from './config/quickBatch'
import type { QuickBatchOutcomeWire, QuickBlockEventWire } from './config/quickBatch'
import { beginQuickRun, endQuickRun, quickPurgeCount, quickRunBusyFor, quickRunCurrent } from './quickTranslateRun'
import { quickAiAutoEnabled, quickAiConfigRevision } from './quickAiConfigState'
import { aiTranslateActivity, aiTranslateActivityError } from './config/aiTranslateActivity'
import { QUICK_AUTO_WAIT_MS } from './glossaryQueueState'
import type { AiTranslateUsageWire } from './config/aitranslate'
import type { IpcError } from './i18n'
import { importFileName } from './importFormat'
import type { DocxCarry } from './importPreview/docxCarry'

/**
 * Vị từ *"…HasLoaded"* — BỐN trạng thái, cùng khuôn `GlossaryImportStatus`:
 * - `'unknown'` — chưa mở lần nào, hoặc một lượt mở đang BAY;
 * - `'ipc_unavailable'` — cầu IPC vắng (chạy ngoài Tauri) — KHÔNG một lỗi;
 * - `'error'` — lượt đọc/dò trượt THẬT;
 * - `'loaded'` — đã có một `preview`.
 */
export type ImportPreviewStatus = 'unknown' | 'ipc_unavailable' | 'error' | 'loaded'

const overlayOpen = ref(false)
const status = ref<ImportPreviewStatus>('unknown')
const loadError = ref<IpcError | null>(null)
const preview = ref<ImportEncodingPreview | null>(null)
/** Ứng viên đang CHỌN trong dải — `null` khi chưa có `preview` nào. */
const selectedEncoding = ref<string | null>(null)
const confirming = ref(false)
const confirmError = ref<IpcError | null>(null)
/** Chặn bấm chồng — cùng lý do `importOpening` của `glossaryImportState.ts`. */
const opening = ref(false)

/** Tiến độ pha TẢI TRANG (một lần mỗi link, `wire::start_url_import`) của lượt mở đang bay —
 * `null` khi không có lượt nào đang tải trang. */
const urlImportPageProgress = ref<ImportProgressEvent | null>(null)
/** Tiến độ pha TẢI ẢNH (một lần mỗi ảnh, chạy trong lượt xác nhận) — `null` khi không có lượt
 * xác nhận nào đang tải ảnh. */
const urlImportImageProgress = ref<ImportProgressEvent | null>(null)
/** `true` từ lúc người dùng bấm huỷ tải ảnh tới lúc lượt xác nhận đang bay kết thúc — cho nút
 * huỷ tự khoá lại (một lượt huỷ là đủ, bấm thêm không đổi gì). */
const imageDownloadCancelling = ref(false)

/**
 * Lắng nghe một sự kiện tiến độ Tauri trong lúc `run` đang bay, tháo listener khi xong dù
 * thành hay bại. Ngoài Tauri (`npm run dev` trong trình duyệt thường), `listen` ném ngay lúc
 * `import()` — bỏ qua tiến độ, KHÔNG chặn `run` (cùng khuôn mọi adapter IPC khác trong kho:
 * chạy ngoài Tauri không phải một lỗi để mà ném).
 */
async function withImportProgressListener<T>(
  eventName: string,
  onProgress: (event: ImportProgressEvent) => void,
  run: () => Promise<T>,
): Promise<T> {
  // 🔴 `run()` gọi NGAY, KHÔNG chờ lắng nghe xong trước — cùng bất biến "lời gọi IPC đầu
  // tiên đồng bộ" mà `reloadImportPreviewAfterRuleChange` đã theo (xem doc-comment tại đó).
  // Đợi `listen()` (một round-trip IPC riêng) trước khi gọi `run()` từng làm lượt gọi IPC
  // thật sự bị trễ một/nhiều tick vi-mô — vô hại trên đường thật, nhưng phá đối chứng
  // `mockImplementationOnce` đồng bộ của `tests/frontend/**`. Hai lượt chạy SONG SONG.
  const runPromise = run()
  let unlisten: (() => void) | null = null
  try {
    const { listen } = await import('@tauri-apps/api/event')
    unlisten = await listen<ImportProgressEvent>(eventName, (e) => onProgress(e.payload))
  } catch (err) {
    console.info(`[import] không lắng nghe được \`${eventName}\` — chạy ngoài Tauri? ${String(err)}`)
  }
  try {
    return await runPromise
  } finally {
    unlisten?.()
  }
}

/** Ba tham số nộp gần nhất — lượt xác nhận cần lại chúng, và chúng KHÔNG có mặt trong
 * `ImportEncodingPreview` (Rust không lặp lại dữ liệu người dùng vừa gõ, AD-21). */
const pendingName = ref('')
const pendingSourceLang = ref('')
const pendingSourceLangAuto = ref(false)
const SOURCE_LANG_UNDETECTABLE_CODE = 'import.source_lang_undetectable'
let undetectableLangError: IpcError | null = null

function adoptPreviewSourceLang(p: { source_lang: string; source_lang_auto: boolean }): void {
  if (!p.source_lang_auto && pendingSourceLang.value !== 'auto') return
  pendingSourceLang.value = p.source_lang
  pendingSourceLangAuto.value = p.source_lang_auto
}

/** Lỗi "không nhận ra ngôn ngữ nguồn" của lượt mở gần nhất (lớp phủ không mở); đọc một lần. */
export function takeImportPreviewUndetectableLangError(): IpcError | null {
  const err = undetectableLangError
  undetectableLangError = null
  return err
}
const pendingGenre = ref('')

/**
 * Nhánh đã mở lượt xem trước ĐANG HIỆN — `libraryImport.ts::finishImportSubmission` đọc ô
 * này để biết xoá `pastedText` hay danh sách tệp sau một lượt xác nhận THÀNH CÔNG.
 *
 * 🔴 **SỐNG Ở ĐÂY, không ở `libraryImport.ts`** (sửa 2026-09-04, phản biện Ice) — bản đầu
 * đặt ô này trong `libraryImport.ts` làm module đó cần một MIỄN TRỪ `check:panel-refs` (file
 * đó không có, và không NÊN có, một hàm `reset*()` — state của nó là dữ liệu FORM, không
 * phải state theo Tác phẩm). Ô này thật ra là state của LƯỢT XEM TRƯỚC (đặt khi mở, đọc khi
 * đóng), nên nó thuộc VỀ module này — [`resetImportPreview`] đã có sẵn quét qua nó, không
 * cần miễn trừ nào cả.
 *
 * 🔴 **VÀ đặt nó ở đây sửa luôn một lỗi thật** mà bản đặt-ở-`libraryImport.ts` mắc phải: bản
 * đó xoá ô này VÔ ĐIỀU KIỆN ở cuối `finishImportSubmission` (cả nhánh thành công LẪN nhánh
 * trượt) — một lượt xác nhận TRƯỢT (chọn nhầm bảng mã, dải vẫn mở để chọn lại) xoá mất "đã
 * nộp từ đâu" TRƯỚC khi người dùng kịp xác nhận LẠI cho đúng, nên lượt xác nhận LẦN HAI
 * (thành công) không còn biết xoá ô nào. Ô này không bị đụng tới khi TRƯỢT — chỉ
 * [`resetImportPreview`] (huỷ, hoặc mở một lượt xem trước MỚI) mới đổi nó.
 */
// 🔵 SỬA 2026-09-06 (Story 6.7) — biến thể thứ BA, `'urls'`. Danh sách URL là một nhánh "đã
// mở lượt xem trước" mới, khác `'text'`/`'file'` ở chỗ nguồn KHÔNG sống trong
// `pendingText`/`pendingPaths` — nó sống ở `urlImportItems` (mỗi mục giữ trạng thái RIÊNG,
// không phải MỘT chuỗi/đường dẫn duy nhất).
const lastSubmittedFrom = ref<'text' | 'file' | 'urls' | null>(null)

/**
 * **THÊM (Story 6.5)** — bản sao của nguồn ĐANG XEM TRƯỚC, giữ Ở ĐÂY (không chỉ ở
 * `PendingImportSourceState` phía Rust): một lượt thêm/sửa/xoá/bật-tắt luật làm sạch phải
 * dựng lại xem trước (§Always spec 6.5 — "bật/tắt và mọi lượt soạn là một lượt ghi THẬT
 * rồi dựng lại xem trước"), và điều đó cần gọi lại ĐÚNG `previewImportEncodingFrom{Text,File}`
 * với ĐÚNG văn bản/đường dẫn ban đầu — JS không đọc lại được từ `PendingImportSourceState`
 * (kho đó chỉ sống phía Rust). Đúng MỘT trong hai ô có giá trị tại một thời điểm, khớp
 * `lastSubmittedFrom`.
 */
const pendingText = ref<string | null>(null)
/** 🔵 **SỬA 2026-09-15 (Story 6.6b) — `string | null` → `string[]`.** N tệp là MỘT lượt nhập
 * đang chờ (§Always spec 6.6b), nên một danh sách (kể cả N = 1) thay cho một chuỗi trần —
 * mảng rỗng ⇔ chưa mở lượt tệp nào, cùng khuôn `urlImportItems`. */
const pendingPaths = ref<string[]>([])

/**
 * **THÊM (Story 6.7b, FR122 nửa hai)** — đích của phiên nhập ĐANG MỞ: `null` ⇒ Tác phẩm MỚI
 * (hành vi hôm nay, không đổi), `work_id` ⇒ thêm Chương vào cuối một Tác phẩm sẵn có. Đặt
 * ĐÚNG MỘT LẦN ở lượt MỞ (`openImportPreviewFromText`/`…FromFile`/`…FromUrls`, tham số
 * `destinationWorkId` do `libraryImport.ts` cấp — đó là nơi radio "Tác phẩm mới/đã có" sống,
 * §Decisions spec 6.7b: "không screen nào cho đổi đích giữa phiên").
 *
 * 🔴 **Phải được gửi lại NGUYÊN VẸN ở MỌI lượt tải lại xem trước** (`runImportPreviewReload`/
 * `runFileImportPreviewReload`/`removeImportPreviewFileItem`) — Rust
 * (`stash_pending_import_source_for`) ghi đè TOÀN BỘ đích mỗi lượt gọi
 * `preview_import_encoding_from_text`/`_from_file`, không hợp nhất; bỏ sót tham số này ở một
 * lượt tải lại (ví dụ do bật/tắt một luật làm sạch) sẽ ÂM THẦM đưa đích của phiên về Tác
 * phẩm mới ngay ở lượt tải lại KẾ TIẾP.
 */
const pendingDestinationWorkId = ref<string | null>(null)

/**
 * **THÊM (Story 6.7)** — ô THỨ BA, song song với `pendingText`/`pendingPaths` — danh sách
 * mục-theo-link của lượt nhập URL đang mở. Mỗi mục mang vị trí (INDEX trong mảng), URL, và
 * kết quả (`ok`/`error`) — khác `pendingText`/`pendingPaths` (một GIÁ TRỊ trần), đây là N giá
 * trị SONG SONG với hình dạng `PipelineShape::Chapters` phía Rust.
 *
 * 🔴 **Đây là dữ liệu ĐÃ TẢI, không phải `pastedUrls`** (ô đó sống ở `libraryImport.ts`, chỉ
 * là NỘI DUNG Ô DÁN — hai con số *"N link · sẽ tạo N Chương"* tính từ nó, 0 IPC). `urlImportItems`
 * chỉ có giá trị SAU khi người dùng đã bấm nút tải (`openImportPreviewFromUrls` đã chạy).
 */
const urlImportItems = ref<UrlImportItemWire[]>([])
/** **THÊM (Story 6.6b)** — danh sách mục-theo-tệp của lượt nhập N tệp đang mở, song song với
 * `pendingPaths` — cùng khuôn `urlImportItems`, nhưng KHÔNG một state Rust thứ hai đứng sau
 * nó (§Design Notes spec 6.6b "Vì sao không state thứ hai cho mục tệp": một tệp đọc lại
 * được, nên đây là dữ liệu DẪN XUẤT ở mỗi lượt gọi `previewImportEncodingFromFile`, không
 * phải một kho sống giữa hai lượt gọi phía Rust). */
const fileImportItems = ref<FileImportItemWire[]>([])
/** Cờ "đang gửi" của tải-lại/bỏ MỘT mục — TÁCH khỏi `opening` (mở CẢ lượt) và bốn cờ CRUD
 * luật làm sạch (ngữ nghĩa khác hẳn: đây là thao tác trên MỘT MỤC trong danh sách URL). */
const urlImportBusy = ref(false)
/** Lỗi hạ tầng của lượt tải-lại/bỏ một mục (ví dụ cầu IPC vắng giữa chừng) — KHÁC lỗi CỦA
 * TỪNG MỤC (đã nằm trong `item.error`, hiển thị inline trên hàng của chính nó). */
const urlImportError = ref<IpcError | null>(null)
/** **THÊM (Story 6.6b)** — cờ "đang gửi" của lượt BỎ một tệp khỏi danh sách đang mở, cùng
 * khuôn `urlImportBusy`. Tách khỏi mọi cờ CRUD/`opening` khác cùng lý do `urlImportBusy` đã
 * tách. */
const fileImportBusy = ref(false)
/** Lỗi hạ tầng của lượt bỏ một tệp gần nhất — cùng khuôn `urlImportError`. */
const fileImportError = ref<IpcError | null>(null)
/** 🔵 **THÊM Story 6.8 (NFR19)** — số domain PHÂN BIỆT trong nhật ký của CẢ PHIÊN CHẠY, đọc
 * thẳng từ `UrlImportBatchWire.domain_log_domain_count` của lượt tải/tải-lại/bỏ GẦN NHẤT
 * (xem doc-comment [`applyUrlImportBatch`]). Chân màn hiện dòng *"Đã gọi N domain · xem"*
 * khi và CHỈ KHI số này lớn hơn 0 — 0 nghĩa là chưa gọi mạng lần nào (I/O Matrix spec 6.8:
 * "Dán N link, chưa bấm ⇒ 0 lời gọi mạng ⇒ chân màn không có dòng domain nào"). */
const domainLogDomainCount = ref(0)
/** Số link TRÙNG đã bị gộp ở lượt `startUrlImport` MỞ lượt xem trước đang hiện — `0` trước
 * lượt mở, và KHÔNG đổi bởi tải-lại/bỏ-một-mục/tier2 (chúng trả `0`, xem doc-comment
 * `UrlImportBatchWire.duplicate_urls_dropped`) — cố ý GIỮ con số của lượt mở cho hết phiên. */
const urlImportDuplicatesDropped = ref(0)

/** Lỗi của lượt CRUD luật làm sạch gần nhất (thêm/sửa/xoá/bật-tắt) — TÁCH khỏi
 * `confirmError` (lỗi của lượt XÁC NHẬN toàn bộ Tác phẩm, ngữ nghĩa khác hẳn). */
const cleanupActionError = ref<IpcError | null>(null)

/**
 * **THÊM (vòng rà 2026-09-06)** — BỐN cờ "đang gửi" RIÊNG, một cho mỗi hành động CRUD luật
 * làm sạch. Trước lượt này, cả bốn hàm mượn `confirming` (cờ của hành động XÁC NHẬN TOÀN BỘ
 * Tác phẩm, ngữ nghĩa khác hẳn) làm lớp chặn DUY NHẤT — `confirming` không bao giờ `true`
 * trong lúc một lượt CRUD đang bay, nên nhấn hai lần liền một nút (Thêm/Lưu/Xoá/tick) gửi
 * HAI lượt IPC chồng nhau, không cổng nào chặn. Khuôn `GlossaryQuickAdd.vue::quickAddSaving`
 * (một cờ khoá nguyên khối `<fieldset>`), nhân bốn vì bốn hành động độc lập nhau.
 */
const cleanupAdding = ref(false)
const cleanupSavingEdit = ref(false)
const cleanupDeleting = ref(false)
const cleanupToggling = ref(false)

/**
 * **THÊM (vòng rà 2026-09-06)** — khoá `${tier}:${id}` của luật đang CHỜ XÁC NHẬN xoá, hoặc
 * `null`. Khuôn `glossaryManageState.ts::deletePendingKey`/`manageDeletePending`: xoá một
 * luật là một nhịp KHÔNG HOÀN TÁC ĐƯỢC (mất một luật người dùng tự soạn, không phải một lượt
 * bật/tắt có thể bấm lại) — nhịp MỘT chỉ đổi khoá này (0 lời gọi IPC), nhịp HAI (bấm lại ĐÚNG
 * luật đó) mới ghi thật. Chọn "xoá"/"sửa" một luật KHÁC, hay một lượt tải lại thành công, làm
 * khoá này tan (xem `deleteImportPreviewCleanupRule`/`onStartEditCleanupRule`).
 */
const cleanupDeletePendingKey = ref<string | null>(null)

/**
 * **THÊM (Story 6.9)** — trạng thái điều hướng bàn phím tầng 2 (ranh giới bóc), sống Ở ĐÂY
 * (không trong `.vue`, cùng lý do mọi state khác của lớp phủ này) vì nó phải sống sót qua
 * lượt xem trước dựng lại (`Space`/`[`/`]` gọi IPC rồi Rust trả về một `preview` MỚI, index
 * đang chọn không được nhảy về 0 chỉ vì mảng khối vừa được thay bằng một mảng CÙNG NỘI DUNG).
 *
 * `blockFocusedIndex` — chỉ số khối ĐANG CHỌN trong `importPreviewSelectedBlocks.value.blocks`
 * (J/K di chuyển). `blockRangeStart` — mốc `[` (chỉ số khối tại thời điểm bấm), `null` khi
 * chưa đặt. `blockRangeMissingStartNotice` — I/O Matrix spec 6.9 "`]` trước `[` ⇒ kêu, không
 * ném": `confirmImportPreviewBlockRange` bật cờ này thay vì gọi Rust khi chưa có mốc đầu.
 */
const blockFocusedIndex = ref(0)
const blockRangeStart = ref<number | null>(null)
const bandHeaderFocused = ref(false)
const bandOpenIndices = ref<ReadonlySet<number>>(new Set())
const lingeringDroppedIndex = ref<number | null>(null)
const blockRangeMissingStartNotice = ref(false)
/** Cờ "đang gửi" của `Space` — TÁCH khỏi `blockRangeConfirming` (thao tác khác hẳn, cùng lý
 * do bốn cờ CRUD luật làm sạch tách nhau). */
const blockToggling = ref(false)
/** Cờ "đang gửi" của `]`. */
const blockRangeConfirming = ref(false)
/** Lỗi hạ tầng của lượt `Space`/`]` gần nhất (state Tauri chưa quản lý, …) — KHÁC lỗi CỦA
 * TỪNG MỤC URL (`urlImportError`) và lỗi xác nhận toàn bộ Tác phẩm (`confirmError`). */
const blockActionError = ref<IpcError | null>(null)
/** Đếm lượt bấm `R` — `ImportPreviewOverlay.vue` watch số này để cuộn/đặt tiêu điểm sang
 * tầng 3 (§Spec Change Log spec 6.9: "R nhảy sang tầng 3", không khớp luật theo khối). Một số
 * tăng dần (không phải boolean) để hai lượt bấm `R` LIÊN TIẾP (tầng 3 đã có tiêu điểm từ lượt
 * trước) vẫn kích hoạt lại `watch` — Vue không bắn `watch` khi giá trị mới trùng giá trị cũ. */
const jumpToCleanupRulesSignal = ref(0)

/**
 * **THÊM (Story 6.10a)** — con trỏ *Chương đang chọn*, 0-based, index vào
 * `importPreviewSelectedChapters.value.chapters`. `⌥←`/`⌥→` dời con trỏ; Chương 0 đọc THẲNG
 * từ `candidate.cleanup`/`.blocks` (đã có sẵn EAGER, 0 lời gọi IPC) — bốn ô dưới đây chỉ có
 * ý nghĩa khi con trỏ KHÁC 0 (chi tiết LAZY, xem [`loadImportPreviewChapterDetail`]).
 */
const chapterCursor = ref(0)
/** Chi tiết tầng 3 (làm sạch) của Chương con trỏ đang trỏ tới — `null` khi con trỏ ở Chương 0
 * hoặc lượt dựng lazy đang bay/vừa trượt. */
const chapterDetailCleanup = ref<CleanupPreviewWire | null>(null)
/** Chi tiết tầng 2 (khối) của Chương con trỏ đang trỏ tới — cùng điều kiện `chapterDetailCleanup`. */
const chapterDetailBlocks = ref<ChapterBlocksPreviewWire | null>(null)
/**
 * `true` ⇔ một lượt CRUD luật làm sạch hoặc sửa mẫu phân tách đã chạy trong khi lớp phủ này
 * mở trên đường URL — từ đó, Chương 0 KHÔNG còn đọc thẳng `candidate.cleanup`/`.blocks`
 * (EAGER, dựng lúc tải danh sách, nên có thể đã CŨ hơn luật hiện hành) mà đi qua CÙNG đường
 * lazy `preview_chapter_detail` như Chương k > 0 — xem [`loadImportPreviewChapterDetail`]/
 * [`reloadUrlImportChapterOnScreen`]. Ở NGUYÊN `true` cho hết phiên xem trước hiện tại; một
 * lượt mở mới đặt lại `false`.
 */
const urlChapterDetailEagerStale = ref(false)
/** Cờ "đang gửi" của lệnh IPC lazy `preview_chapter_detail` — chặn hai lượt dời con trỏ chồng
 * lệnh (khuôn `event.repeat` guard ở tầng `.vue` cộng lớp phòng thủ THỨ HAI ở đây). */
const chapterDetailLoading = ref(false)
/** Lỗi RIÊNG của lượt dựng chi tiết Chương gần nhất — TÁCH khỏi mọi lỗi khác, cùng lý do
 * `blockActionError` tách khỏi `urlImportError`/`confirmError`. */
const chapterDetailError = ref<IpcError | null>(null)

/**
 * **THÊM (Story 6.15, FR128/AD-43)** — draft xuất xứ NGƯỜI DÙNG đã gõ, theo CHỈ SỐ Chương
 * (khoá là `importPreviewChapterCursor` tại lúc gõ). Sống Ở PHÍA CLIENT, ĐỘC LẬP với
 * `preview.value` (đã dựng EAGER cho cả năm ứng viên bảng mã TRƯỚC lượt gõ) — đây là điều
 * kiện để chữ đã gõ "sống qua lượt đổi con trỏ và lượt đổi bảng mã" (§Tasks spec 6.15):
 * `preview.value` không được TÍNH LẠI khi người dùng gõ (chỉ Rust-side
 * `ChapterOriginOverridesState` mới được cập nhật, để `confirm_import_with_encoding` đọc lúc
 * xác nhận — xem `commitImportPreviewChapterOrigin`), nên đọc thẳng `preview.value` sẽ hiện
 * lại giá trị MÁY cũ mỗi khi đổi ứng viên. `Record`, không `Map` — Vue theo dõi thay đổi
 * THUỘC TÍNH của object thường qua Proxy; gán `{ ...cũ, [i]: edit }` (không mutate tại chỗ)
 * giữ đúng khuôn "một hàm reset* quét sạch state cấp module" (`check:panel-refs`).
 */
// 🔴 `| undefined` KHÔNG thừa: bản ghi này THƯA — chỉ Chương nào người dùng đã gõ mới có
// khoá. Không có nó, kiểu khai rằng MỌI chỉ số đều tra ra một draft, nên phép kiểm
// `draft !== undefined` ở `importPreviewCurrentChapterOrigin` thành "hai kiểu không giao nhau"
// và `check:lint` đỏ — đúng chỗ phải sửa là KIỂU cho nó nói thật, không phải bỏ phép kiểm
// (nó có thật lúc chạy) và không phải một `eslint-disable`. Tiền lệ: `commands/keys.ts:285`.
const chapterOriginDrafts = ref<Record<number, ChapterOriginEditFields | undefined>>({})
/** Lỗi RIÊNG của lượt ghi override xuất xứ gần nhất — cùng lý do `chapterDetailError`. */
const chapterOriginError = ref<IpcError | null>(null)

/**
 * **THÊM (Story 6.10)** — bộ lọc "cần xem" (`⌥W`), state HIỂN THỊ THUẦN — 0 lời gọi IPC (Rust
 * đã cấp sẵn `needs_review`/`review_causes` cho MỌI Chương). `true` ⇒ tầng 4 co về Chương
 * `needs_review === true`, danh sách mục URL co về mục hỏng — cùng thao tác, hai danh sách
 * (§Design Notes spec 6.10: "Hai danh sách, một thao tác").
 */
const chapterFilterActive = ref(false)

const docxSource = ref(false)
const docxSwitchBusy = ref(false)
const docxSwitchError = ref<IpcError | null>(null)

/**
 * **THÊM (Story 6.6)** — mẫu phân tách Chương ĐANG GÕ, tham số MỖI LƯỢT NHẬP (§Always spec
 * 6.6: KHÔNG một cơ chế "nhớ mẫu" nào — Ice chốt 2026-09-05 mặc định KHÔNG nhớ giữa hai lượt
 * nhập, xem §Ask First của spec). Chuỗi rỗng ⇒ không mẫu (no-op, N = 1) — xem
 * [`chapterPatternWire`].
 */
const chapterPatternText = ref('')
const chapterPatternKind = ref<ChapterPatternKindWire>('literal')

/** Cờ "đang gửi" của lượt tải lại xem trước SAU MỘT LẦN SỬA MẪU — TÁCH khỏi
 * `cleanupAdding`/`cleanupSavingEdit`/… (bốn cờ của bốn hành động luật làm sạch, ngữ nghĩa
 * khác hẳn: sửa MẪU không phải một lượt GHI luật). */
const chapterPatternSending = ref(false)

/**
 * Lỗi RIÊNG của lượt sửa mẫu gần nhất — TÁCH khỏi `loadError` (lỗi của lượt MỞ màn xem
 * trước). §I/O Matrix spec 6.6, hàng "Regex không biên dịch được": *"xem trước GIỮ kết quả
 * CŨ, hiện thông báo"* — nếu dùng chung `loadError`/`status`, một mẫu hỏng sẽ lật `status`
 * sang `'error'` và `.vue` đổi hẳn nhánh render, NUỐT MẤT dải/khối vừa hiện thay vì giữ
 * nguyên nó. Xem [`reloadImportPreviewAfterChapterPatternChange`].
 */
const chapterPatternError = ref<IpcError | null>(null)

/**
 * Mã lỗi IPC của MỘT mẫu phân tách Chương không biên dịch được
 * (`core::segment::import::ImportError::InvalidChapterPattern`, khoá hiển thị
 * `err.import.invalid_chapter_pattern`) — dùng để RẼ NHÁNH lỗi này ra khỏi mọi lỗi tải lại
 * KHÁC. **SỬA (vòng rà đối kháng 3, mục 2)**: [`runImportPreviewReload`] gửi lại
 * [`chapterPatternWire`] HIỆN HÀNH ở MỌI lượt gọi — kể cả một lượt CRUD luật làm sạch
 * ([`reloadImportPreviewAfterRuleChange`]) hoàn toàn không đụng tới ô mẫu. Một mẫu hỏng còn
 * đứng nguyên trong ô rồi một hành động KHÁC (bật/tắt một luật) kích hoạt tải lại sẽ nhận lại
 * ĐÚNG lỗi này lần nữa — nếu nhánh xử lý lỗi ở đó không tách riêng, nó lật `status` sang
 * `'error'` vô điều kiện và xoá sạch dải bảng mã/danh sách luật/danh sách Chương đang hiện,
 * dù nguyên nhân chỉ là ô mẫu, không phải luật vừa đổi. Xử lý PHẢI giống hệt
 * [`reloadImportPreviewAfterChapterPatternChange`]: đi vào [`chapterPatternError`], GIỮ
 * NGUYÊN `status`/`preview`.
 */
const CHAPTER_PATTERN_INVALID_CODE = 'import.invalid_chapter_pattern'

/** Buộc dải năm ứng viên MỞ dù tin cậy cao/tự khai — `E` (`EXPERIENCE.md:182`, "mở bộ chọn
 * bảng mã"). Rust LUÔN tính đủ năm bản dựng khi có byte để dò (`ImportEncodingPreview::candidates`),
 * nên buộc mở không đòi một lượt gọi Rust thứ hai — chỉ đổi cờ HIỂN THỊ ở đây. */
const stripForcedOpen = ref(false)

/** Số thứ tự lượt mở — chặn một lượt CŨ ghi đè state của một lượt MỚI hơn, cùng khuôn mọi
 * state Glossary khác. */
let sequence = 0

export const importPreviewIsOpen: DeepReadonly<Ref<boolean>> = readonly(overlayOpen)
export const importPreviewIsDocx: DeepReadonly<Ref<boolean>> = readonly(docxSource)
export const importPreviewDocxSwitchBusy: DeepReadonly<Ref<boolean>> = readonly(docxSwitchBusy)
export const importPreviewDocxSwitchError: DeepReadonly<Ref<IpcError | null>> = readonly(docxSwitchError)
export const importPreviewOpening: DeepReadonly<Ref<boolean>> = readonly(opening)
export const importPreviewPageProgress: DeepReadonly<Ref<ImportProgressEvent | null>> = readonly(urlImportPageProgress)
export const importPreviewImageProgress: DeepReadonly<Ref<ImportProgressEvent | null>> =
  readonly(urlImportImageProgress)
export const importPreviewImageDownloadCancelling: DeepReadonly<Ref<boolean>> = readonly(imageDownloadCancelling)
export const importPreviewStatus: DeepReadonly<Ref<ImportPreviewStatus>> = readonly(status)
export const importPreviewLoadError: DeepReadonly<Ref<IpcError | null>> = readonly(loadError)
export const importPreview: DeepReadonly<Ref<ImportEncodingPreview | null>> = readonly(preview)
export const importPreviewSelectedEncoding: DeepReadonly<Ref<string | null>> = readonly(selectedEncoding)
export const importPreviewConfirming: DeepReadonly<Ref<boolean>> = readonly(confirming)
export const importPreviewConfirmError: DeepReadonly<Ref<IpcError | null>> = readonly(confirmError)
export const importPreviewStripForcedOpen: DeepReadonly<Ref<boolean>> = readonly(stripForcedOpen)
/** Nhánh đã mở lượt xem trước đang hiện — đọc bởi `libraryImport.ts::finishImportSubmission`
 * (xem doc-comment [`lastSubmittedFrom`] cho lý do ô này sống ở đây). */
export const importPreviewLastSubmittedFrom: DeepReadonly<Ref<'text' | 'file' | 'urls' | null>> =
  readonly(lastSubmittedFrom)
/** **THÊM (Story 6.7b)** — đích ĐÃ CHỐT của phiên đang mở, để `ImportPreviewOverlay.vue`
 * hiện một dòng ĐỌC (Decision 2: "adopted... shown read-only") — không một điều khiển đổi
 * đích nào đọc/ghi ô này (xem doc-comment [`pendingDestinationWorkId`] cho lý do). */
export const importPreviewDestinationWorkId: DeepReadonly<Ref<string | null>> = readonly(pendingDestinationWorkId)
/** **THÊM (Story 6.7b)** — tên/ngôn ngữ nguồn/thể loại ĐÃ CHỐT của phiên đang mở, cùng lý do
 * `importPreviewDestinationWorkId` ngay trên: `libraryImport.ts` đã tính đúng ba giá trị này
 * TRƯỚC khi mở màn xem trước (giá trị gõ tay khi đích = Tác phẩm mới, giá trị của ĐÍCH khi
 * đích = một Tác phẩm sẵn có, §Never: không đổi tên/thể loại/ngôn ngữ của đích) — lớp phủ chỉ
 * ĐỌC LẠI ba ô này, không tính lại. */
export const importPreviewPendingName: DeepReadonly<Ref<string>> = readonly(pendingName)
export const importPreviewPendingSourceLang: DeepReadonly<Ref<string>> = readonly(pendingSourceLang)
export const importPreviewSourceLangAuto: DeepReadonly<Ref<boolean>> = readonly(pendingSourceLangAuto)
export const importPreviewPendingGenre: DeepReadonly<Ref<string>> = readonly(pendingGenre)
export const importPreviewCleanupActionError: DeepReadonly<Ref<IpcError | null>> =
  readonly(cleanupActionError)
export const importPreviewCleanupAdding: DeepReadonly<Ref<boolean>> = readonly(cleanupAdding)
export const importPreviewCleanupSavingEdit: DeepReadonly<Ref<boolean>> = readonly(cleanupSavingEdit)
export const importPreviewCleanupDeleting: DeepReadonly<Ref<boolean>> = readonly(cleanupDeleting)
export const importPreviewCleanupToggling: DeepReadonly<Ref<boolean>> = readonly(cleanupToggling)
/** Khoá `${tier}:${id}` của luật đang CHỜ XÁC NHẬN xoá — `.vue` so bằng chuỗi để biết HÀNG
 * nào đang hiện trạng thái "bấm lại để xoá thật" (xem doc-comment `cleanupDeletePendingKey`). */
export const importPreviewCleanupDeletePendingKey: DeepReadonly<Ref<string | null>> =
  readonly(cleanupDeletePendingKey)
export const importPreviewBlockFocusedIndex: DeepReadonly<Ref<number>> = readonly(blockFocusedIndex)
export const importPreviewBlockRangeStart: DeepReadonly<Ref<number | null>> = readonly(blockRangeStart)
export const importPreviewBandHeaderFocused: DeepReadonly<Ref<boolean>> = readonly(bandHeaderFocused)
export const importPreviewBlockRangeMissingStartNotice: DeepReadonly<Ref<boolean>> =
  readonly(blockRangeMissingStartNotice)
export const importPreviewBlockToggling: DeepReadonly<Ref<boolean>> = readonly(blockToggling)
export const importPreviewBlockRangeConfirming: DeepReadonly<Ref<boolean>> = readonly(blockRangeConfirming)
export const importPreviewBlockActionError: DeepReadonly<Ref<IpcError | null>> = readonly(blockActionError)
export const importPreviewJumpToCleanupRulesSignal: DeepReadonly<Ref<number>> =
  readonly(jumpToCleanupRulesSignal)
/** Con trỏ *Chương đang chọn* — Story 6.10a. 0-based. */
export const importPreviewChapterCursor: DeepReadonly<Ref<number>> = readonly(chapterCursor)
/** `true` ⇔ đang bay một lượt dựng lại chi tiết Chương (`⌥←`/`⌥→` vừa bấm). */
export const importPreviewChapterDetailLoading: DeepReadonly<Ref<boolean>> =
  readonly(chapterDetailLoading)
/** Lỗi RIÊNG của lượt dựng chi tiết Chương gần nhất. */
export const importPreviewChapterDetailError: DeepReadonly<Ref<IpcError | null>> =
  readonly(chapterDetailError)
/** Bộ lọc "cần xem" (`⌥W`) đang bật hay không — Story 6.10. */
export const importPreviewChapterFilterActive: DeepReadonly<Ref<boolean>> = readonly(chapterFilterActive)
/** Lỗi RIÊNG của lượt ghi override xuất xứ gần nhất — Story 6.15. */
export const importPreviewChapterOriginError: DeepReadonly<Ref<IpcError | null>> =
  readonly(chapterOriginError)
export const importPreviewChapterPatternText: DeepReadonly<Ref<string>> = readonly(chapterPatternText)
export const importPreviewChapterPatternKind: DeepReadonly<Ref<ChapterPatternKindWire>> =
  readonly(chapterPatternKind)
export const importPreviewChapterPatternSending: DeepReadonly<Ref<boolean>> =
  readonly(chapterPatternSending)
export const importPreviewChapterPatternError: DeepReadonly<Ref<IpcError | null>> =
  readonly(chapterPatternError)
/** Danh sách mục-theo-link của lượt nhập URL đang mở — rỗng khi `lastSubmittedFrom !==
 * 'urls'`. Xem doc-comment [`urlImportItems`]. */
export const importPreviewUrlItems: DeepReadonly<Ref<UrlImportItemWire[]>> = readonly(urlImportItems)
/** **THÊM (Story 6.6b)** — danh sách mục-theo-tệp của lượt nhập N tệp đang mở — rỗng khi
 * `lastSubmittedFrom !== 'file'`. Xem doc-comment [`fileImportItems`]. */
export const importPreviewFileItems: DeepReadonly<Ref<FileImportItemWire[]>> = readonly(fileImportItems)
/** `true` ⇔ đang bay một lượt BỎ một tệp khỏi danh sách đang mở — Story 6.6b. */
export const importPreviewFileImportBusy: DeepReadonly<Ref<boolean>> = readonly(fileImportBusy)
/** Lỗi hạ tầng của lượt bỏ một tệp gần nhất — Story 6.6b. */
export const importPreviewFileImportError: DeepReadonly<Ref<IpcError | null>> = readonly(fileImportError)
/** 🔵 **THÊM Story 6.8 (NFR19)** — số domain PHÂN BIỆT trong nhật ký của CẢ PHIÊN CHẠY, tại
 * thời điểm lượt tải/tải-lại/bỏ GẦN NHẤT trả lời. `0` ⇔ chưa gọi mạng lần nào TRONG lượt
 * xem trước này (không nhất thiết `0` của cả phiên — một Tác phẩm trước đó có thể đã gọi
 * mạng, và số này chỉ được LÀM MỚI khi chính lớp phủ URL đang mở gọi một trong ba lệnh).
 * `ImportPreviewOverlay.vue` chỉ hiện dòng tóm tắt khi số này `> 0`. */
export const importPreviewDomainLogDomainCount: DeepReadonly<Ref<number>> = readonly(domainLogDomainCount)
export const importPreviewUrlDuplicatesDropped: DeepReadonly<Ref<number>> = readonly(urlImportDuplicatesDropped)
export const importPreviewUrlImportBusy: DeepReadonly<Ref<boolean>> = readonly(urlImportBusy)
export const importPreviewUrlImportError: DeepReadonly<Ref<IpcError | null>> = readonly(urlImportError)
/** `true` ⇔ còn ít nhất một mục hỏng trong danh sách URL — điều kiện KHOÁ nút xác nhận
 * (§Always spec 6.7). Tính CỤC BỘ từ `urlImportItems` — Rust đã tự khoá THẬT qua
 * `PendingImportSourceState` (một lượt `confirmImportWithEncoding` khi còn mục hỏng luôn trả
 * `import.no_pending_source`); computed này CHỈ để tầng hiển thị disable nút SỚM, không phải
 * nguồn sự thật duy nhất. */
export const importPreviewUrlListHasBrokenItem = computed<boolean>(() => {
  if (lastSubmittedFrom.value !== 'urls') return false
  return urlImportItems.value.length === 0 || urlImportItems.value.some((it) => !it.ok)
})

/**
 * **THÊM (Story 6.10a)** — vị từ GHI cho nút xác nhận, TÁCH khỏi `importPreview !== null`
 * (vị từ XEM). Trước story này hai vị từ trùng nhau TRÊN ĐƯỜNG URL (`encoding_preview` phía
 * Rust là `null` chính xác khi còn mục hỏng), nên `importPreview === null` từng là một cách
 * ĐỌC ĐÚNG (dù gián tiếp) của "còn mục hỏng". Story 6.10a đổi vị từ XEM (`chapters_shape_for_view`,
 * bỏ qua mục hỏng để vẫn dựng được xem trước cho các mục OK) — `importPreview` nay khác `null`
 * NGAY CẢ KHI còn mục hỏng, nên đọc nó để khoá nút là ĐÚNG lỗi mà §Always story 6.10a cấm
 * ("trộn vị từ XEM với vị từ GHI"). Đường URL đọc thẳng [`importPreviewUrlListHasBrokenItem`]
 * (đã có sẵn từ Story 6.7, tính CỤC BỘ trên `urlImportItems[].ok` — không đọc `preview`);
 * đường dán tay không có khái niệm "mục hỏng", giữ nguyên `preview !== null`.
 *
 * 🔵 **THÊM (Story 6.6b)** — đường TỆP KHÔNG cần một nhánh riêng như `'urls'`. §Decisions
 * spec 6.6b đặt `encoding_preview: null` làm điều kiện ĐỦ để khoá xác nhận, và
 * [`applyFileImportBatch`]/[`openImportPreviewFromFile`] đã ánh xạ điều đó thẳng vào
 * `preview.value = null` — nhánh mặc định `preview.value !== null` NGAY DƯỚI vì thế đã đúng
 * cho `'file'` mà không cần đọc `fileImportItems` riêng, khác hẳn `'urls'`.
 */
export const importPreviewCanConfirm = computed<boolean>(() => {
  if (pendingDestinationWorkId.value === null && pendingName.value.trim() === '') return false
  if (lastSubmittedFrom.value === 'urls') return !importPreviewUrlListHasBrokenItem.value
  return preview.value !== null
})

export const importPreviewSplitPatternApplies = computed<boolean>(() => {
  const chapters = importPreviewSelectedChapters.value
  return chapters !== null && !chapters.already_chaptered
})

export const importPreviewTotalChars = computed<number | null>(() => {
  const chapters = importPreviewSelectedChapters.value
  if (chapters === null) return null
  return chapters.chapters.reduce((sum, entry) => sum + entry.length, 0)
})

export function setImportPreviewPendingName(name: string): void {
  if (pendingDestinationWorkId.value !== null) return
  pendingName.value = name
}

export function setImportPreviewPendingGenre(genre: string): void {
  if (pendingDestinationWorkId.value !== null) return
  pendingGenre.value = genre
}

function fillBlankNameFromFirstChapterTitle(): void {
  if (pendingDestinationWorkId.value !== null || pendingName.value.trim() !== '') return
  const title = importPreviewSelectedChapters.value?.chapters[0]?.title?.trim() ?? ''
  if (title !== '') pendingName.value = title
}

export type GlossaryEstimateState =
  | { kind: 'idle' }
  | { kind: 'running' }
  | { kind: 'estimated'; count: number }
  | { kind: 'unavailable' }

const glossaryEstimate = ref<GlossaryEstimateState>({ kind: 'idle' })
export const importPreviewGlossaryEstimate: DeepReadonly<Ref<GlossaryEstimateState>> = readonly(glossaryEstimate)

const GLOSSARY_ESTIMATE_DEBOUNCE_MS = 300
let glossaryEstimateToken = 0
let glossaryEstimateTimer: ReturnType<typeof setTimeout> | null = null

function stopGlossaryEstimate(): void {
  glossaryEstimateToken += 1
  if (glossaryEstimateTimer !== null) {
    clearTimeout(glossaryEstimateTimer)
    glossaryEstimateTimer = null
  }
  if (glossaryEstimate.value.kind === 'running') void cancelImportGlossaryEstimate()
  glossaryEstimate.value = { kind: 'idle' }
}

async function runGlossaryEstimate(token: number, encoding: string): Promise<void> {
  const result = await estimateImportGlossary(pendingSourceLang.value, encoding, chapterPatternWire())
  if (token !== glossaryEstimateToken) return
  const estimate = result.estimate
  glossaryEstimate.value =
    estimate !== null && estimate.outcome === 'estimated' && estimate.count !== null
      ? { kind: 'estimated', count: estimate.count }
      : { kind: 'unavailable' }
}

function scheduleGlossaryEstimate(): void {
  stopGlossaryEstimate()
  const encoding = selectedEncoding.value
  if (!overlayOpen.value || status.value !== 'loaded' || preview.value === null || encoding === null) return
  if (confirming.value) return
  if (pendingSourceLang.value === 'auto') return
  const token = glossaryEstimateToken
  glossaryEstimate.value = { kind: 'running' }
  glossaryEstimateTimer = setTimeout(() => {
    glossaryEstimateTimer = null
    void runGlossaryEstimate(token, encoding)
  }, GLOSSARY_ESTIMATE_DEBOUNCE_MS)
}

watch([overlayOpen, status, preview, selectedEncoding, confirming], scheduleGlossaryEstimate)

/** Names of the files behind a `'file'` source, in the order they were submitted. */
export const importPreviewSourceFileNames = computed<string[]>(() => {
  if (lastSubmittedFrom.value !== 'file') return []
  return pendingPaths.value.map(importFileName)
})

/** Total size of a `'file'` source; `null` when any file's size is unknown. */
export const importPreviewSourceFileBytes = computed<number | null>(() => {
  if (lastSubmittedFrom.value !== 'file' || fileImportItems.value.length === 0) return null
  let total = 0
  for (const item of fileImportItems.value) {
    if (item.byte_len === null) return null
    total += item.byte_len
  }
  return total
})

/** UTF-8 size of a pasted-text source; `null` for every other source. */
export const importPreviewSourceTextBytes = computed<number | null>(() => {
  if (lastSubmittedFrom.value !== 'text' || pendingText.value === null) return null
  return new TextEncoder().encode(pendingText.value).length
})

/** Dải năm ô mở khi và chỉ khi tin cậy THẤP **hoặc** người dùng đã buộc mở bằng `E` — một
 * điều kiện, một chỗ. Rust luôn cấp đủ dữ liệu (`ImportEncodingPreview::candidates`); đây
 * CHỈ là quyết định HIỂN THỊ. */
export const importPreviewStripIsOpen = computed<boolean>(() => {
  const p = preview.value
  if (p === null || p.candidates.length === 0) return false
  return p.confidence === 'low' || stripForcedOpen.value
})

const openPickerSignal = ref(0)
export const importPreviewOpenPickerSignal: DeepReadonly<Ref<number>> = readonly(openPickerSignal)

export function setImportPreviewStripForcedOpen(open: boolean): void {
  if (open && (preview.value === null || preview.value.candidates.length === 0)) return
  stripForcedOpen.value = open
}

/** Handler of `import.preview.open_picker`; the signal asks the overlay to move focus into the row. */
export function openImportPreviewCandidatePicker(): void {
  if (preview.value === null || preview.value.candidates.length === 0) return
  setImportPreviewStripForcedOpen(true)
  openPickerSignal.value += 1
}

/** Ứng viên ĐANG CHỌN — dùng bởi tầng 1 để hiện chip trạng thái + nổi bật đúng ô trong dải. */
export const importPreviewSelectedCandidate = computed<EncodingCandidateWire | null>(() => {
  const p = preview.value
  const id = selectedEncoding.value
  if (p === null || id === null) return null
  return p.candidates.find((c) => c.encoding === id) ?? null
})

/**
 * Bản dựng ĐÃ CHUẨN HOÁ hiện hành, cộng hai số đếm — dùng bởi tầng MỚI (Story 6.4,
 * FR124/FR125). Hai nguồn, ĐÚNG một trong hai đang có mặt tại một thời điểm:
 * - Có ứng viên đang chọn ⇒ đọc `candidate.normalized` (`null` khi ứng viên đó "không ra
 *   chữ", đồng bộ `candidate.preview === null`).
 * - KHÔNG ứng viên nào (đường DÁN VĂN BẢN TAY, `candidates` rỗng) ⇒ đọc
 *   `preview.self_declared_normalized` — vá vòng rà 1, mục 1: cơ chế theo-ứng-viên không
 *   phủ được đường này, và không có nhánh này thì luật gộp dòng chạy mà người dùng không
 *   thấy gì (§Spec Change Log, Vòng rà 1).
 *
 * 🔴 **Đổi ứng viên đổi computed này NGAY, 0 lời gọi IPC** — cùng lý lẽ
 * [`importPreviewSelectedCandidate`]: Rust đã dựng sẵn bản chuẩn hoá của CẢ NĂM ứng viên
 * VÀ của nhánh tự khai trên dây (`§Always` spec 6.4), computed này chỉ ĐỌC lại từ
 * `preview.value` đang có, không gọi gì thêm.
 */
export const importPreviewSelectedNormalized = computed<NormalizedPreviewWire | null>(() => {
  const p = preview.value
  if (p === null) return null
  const candidate = importPreviewSelectedCandidate.value
  if (candidate !== null) return candidate.normalized
  return p.self_declared_normalized
})

/**
 * Khối làm sạch (tầng 3) hiện hành — Story 6.5. CÙNG khuôn
 * [`importPreviewSelectedNormalized`]: đọc `candidate.cleanup` khi có ứng viên đang chọn,
 * rơi về `preview.self_declared_cleanup` khi không (đường dán văn bản tay, 0 ứng viên).
 *
 * 🔴 **Đổi ứng viên đổi computed này NGAY, 0 lời gọi IPC** — Rust đã dựng sẵn khối làm sạch
 * của CẢ NĂM ứng viên VÀ của nhánh tự khai trên dây, computed này chỉ ĐỌC lại.
 *
 * 🔵 **SỬA (Story 6.10a) — con trỏ Chương KHÁC 0 đọc từ chi tiết LAZY, không còn LUÔN Chương
 * 0.** `candidate.cleanup`/`self_declared_cleanup` (Rust dựng EAGER) là chi tiết của ĐÚNG
 * Chương 0 (§Design Notes: "tóm tắt eager, chi tiết lazy") — con trỏ dời sang Chương k > 0
 * đọc [`chapterDetailCleanup`] (dựng qua lệnh IPC lazy `preview_chapter_detail` khi con trỏ
 * dời, xem [`loadImportPreviewChapterDetail`]), `null` trong lúc đang bay/vừa trượt.
 */
export const importPreviewSelectedCleanup = computed<CleanupPreviewWire | null>(() => {
  if (chapterCursor.value !== 0 || urlChapterDetailEagerStale.value) return chapterDetailCleanup.value
  const p = preview.value
  if (p === null) return null
  const candidate = importPreviewSelectedCandidate.value
  if (candidate !== null) return candidate.cleanup
  return p.self_declared_cleanup
})

/**
 * Khối tách Chương (tầng 4) hiện hành — Story 6.6. CÙNG khuôn
 * [`importPreviewSelectedCleanup`]: đọc `candidate.chapters` khi có ứng viên đang chọn, rơi
 * về `preview.self_declared_chapters` khi không.
 *
 * 🔴 **Đổi ứng viên đổi computed này NGAY, 0 lời gọi IPC** — Rust đã dựng sẵn khối tách
 * Chương của CẢ NĂM ứng viên VÀ của nhánh tự khai trên dây, computed này chỉ ĐỌC lại.
 */
export const importPreviewSelectedChapters = computed<ChapterSplitPreviewWire | null>(() => {
  const p = preview.value
  if (p === null) return null
  const candidate = importPreviewSelectedCandidate.value
  if (candidate !== null) return candidate.chapters
  return p.self_declared_chapters
})

/** Bốn trường "chưa chạm" — dùng khi CHƯA có Chương nào (con trỏ ngoài phạm vi) và làm giá
 * trị mặc định trong [`resolveOriginField`]. */
const UNTOUCHED_ORIGIN: ChapterOriginWire = {
  author: null,
  site_name: null,
  url: null,
  published_at: null,
  author_confirmed: false,
  site_name_confirmed: false,
  url_confirmed: false,
  published_at_confirmed: false,
}

/**
 * MỘT trường xuất xứ hiệu lực: `touched` (từ draft, `undefined`/`null` ⇔ chưa chạm) LUÔN
 * thắng khi có mặt; ngược lại rơi về giá trị MÁY của ứng viên bảng mã ĐANG chọn.
 *
 * ⚠️ `str::trim()`, KHÔNG `=== ''` trần — khớp ĐÚNG luật ghi xuống đĩa
 * (`core/webimport/chapter_origin.rs::chapter_origin_trim_or_none`/`commands/chapter.rs::update_chapter_origin`):
 * một ô chỉ toàn khoảng trắng cũng ghi `NULL`. Lệch quy tắc ở đây làm màn xem trước hiện một ô
 * "có chữ" trong khi đĩa sẽ ghi `NULL` — hai nơi nói hai điều khác nhau về CÙNG một giá trị.
 */
function resolveOriginField(
  touched: string | null | undefined,
  machineValue: string | null,
  machineConfirmed: boolean,
): { value: string | null; confirmed: boolean } {
  if (touched === undefined || touched === null) return { value: machineValue, confirmed: machineConfirmed }
  return { value: touched.trim() === '' ? null : touched, confirmed: true }
}

/**
 * Effective origin (FR128/AD-43) for the current chapter, field by field: a field the client
 * draft has touched (`chapterOriginDrafts`, non-null) wins immediately, no IPC wait; an
 * untouched field falls back to the currently selected encoding candidate's machine value —
 * so switching candidates still updates an untouched field correctly (site_name can decode
 * differently per candidate), even though another field of the same chapter was overridden.
 */
export const importPreviewCurrentChapterOrigin = computed<ChapterOriginWire>(() => {
  const draft = chapterOriginDrafts.value[chapterCursor.value]
  const entry = importPreviewSelectedChapters.value?.chapters[chapterCursor.value]
  const machine = entry?.chapter_origin ?? UNTOUCHED_ORIGIN

  const author = resolveOriginField(draft?.author, machine.author, machine.author_confirmed)
  const siteName = resolveOriginField(draft?.siteName, machine.site_name, machine.site_name_confirmed)
  const url = resolveOriginField(draft?.url, machine.url, machine.url_confirmed)
  const publishedAt = resolveOriginField(draft?.publishedAt, machine.published_at, machine.published_at_confirmed)

  return {
    author: author.value,
    site_name: siteName.value,
    url: url.value,
    published_at: publishedAt.value,
    author_confirmed: author.confirmed,
    site_name_confirmed: siteName.confirmed,
    url_confirmed: url.confirmed,
    published_at_confirmed: publishedAt.confirmed,
  }
})

/**
 * Ghi một lượt sửa tay xuất xứ cho Chương con trỏ ĐANG CHỌN — gộp trường VỪA CHẠM
 * ([`ChapterOrigin.vue`]'s `@commit` chỉ mang MỘT trường non-null mỗi lượt) vào draft CLIENT
 * đã tích luỹ của Chương này, cập nhật draft NGAY (để `importPreviewCurrentChapterOrigin`
 * phản ánh chữ vừa gõ tức thời, 0 chờ IPC), rồi đồng bộ BẢN GỘP xuống
 * `ChapterOriginOverridesState` (Rust, REPLACE toàn bộ ở chỉ số này mỗi lượt gọi) để
 * `confirm_import_with_encoding` đọc được LÚC XÁC NHẬN. Lỗi ghi Rust không xoá draft CLIENT —
 * người dùng vẫn thấy đúng chữ họ gõ; họ chỉ mất đường LƯU XUỐNG ĐĨA nếu lỗi đó còn treo lúc
 * xác nhận (`confirmError` sẽ nói).
 */
export async function commitImportPreviewChapterOrigin(edit: ChapterOriginEditFields): Promise<void> {
  const index = chapterCursor.value
  const previous = chapterOriginDrafts.value[index]
  const merged: ChapterOriginEditFields = {
    author: edit.author ?? previous?.author ?? null,
    siteName: edit.siteName ?? previous?.siteName ?? null,
    url: edit.url ?? previous?.url ?? null,
    publishedAt: edit.publishedAt ?? previous?.publishedAt ?? null,
  }
  chapterOriginDrafts.value = { ...chapterOriginDrafts.value, [index]: merged }
  chapterOriginError.value = null

  const { error } = await setChapterOriginOverride(index, merged)
  if (error !== null) {
    chapterOriginError.value = error
  }
}

/**
 * Khối tầng 2 (ranh giới bóc) hiện hành — Story 6.9. KHÁC ba computed theo-ứng-viên ở trên:
 * KHÔNG rơi về một trường `self_declared_*` — tầng 2 chỉ có nghĩa trên đường URL
 * (`extract_main_content` chỉ `true` ở đó, §Always spec 6.7/6.9), và đường đó LUÔN có ứng
 * viên (byte HTML thật luôn đi qua dò bảng mã) — nhánh tự khai (`candidate === null`, dán văn
 * bản tay) không có khái niệm "khối" để mà rơi về.
 *
 * 🔵 **SỬA (Story 6.10a)** — cùng lý do [`importPreviewSelectedCleanup`]: con trỏ Chương khác
 * 0 đọc từ [`chapterDetailBlocks`] (chi tiết LAZY), không còn LUÔN của Chương 0.
 */
export const importPreviewSelectedBlocks = computed<ChapterBlocksPreviewWire | null>(() => {
  if (chapterCursor.value !== 0 || urlChapterDetailEagerStale.value) return chapterDetailBlocks.value
  const candidate = importPreviewSelectedCandidate.value
  return candidate !== null ? candidate.blocks : null
})

// Band indices are per-Chapter block indices, so an open band must not carry to another Chapter.
watch(chapterCursor, () => {
  bandOpenIndices.value = new Set()
  lingeringDroppedIndex.value = null
})

// 🔴 Giữ `blockFocusedIndex` LUÔN trong phạm vi hợp lệ — dải khối có thể đổi ĐỘ DÀI dưới
// chân nó (đổi ứng viên bảng mã, hoặc một lượt `Space`/`]` dựng lại xem trước với cấu trúc
// khối có thể khác — Quyết định #2 §Spec Change Log spec 6.9 chấp nhận rủi ro hẹp này). Một
// chỉ số vượt quá mảng mới sẽ làm `blocks[blockFocusedIndex.value]` đọc ra `undefined` và mọi
// phép so `kept`/`confirmed` đọc trên nó vỡ IM LẶNG — đúng lớp lỗi AGENTS.md gọi tên là trung
// tâm của dự án.
watch(importPreviewSelectedBlocks, (blocks) => {
  const length = blocks?.blocks.length ?? 0
  if (length === 0) {
    blockFocusedIndex.value = 0
    blockRangeStart.value = null
    return
  }
  if (blockFocusedIndex.value >= length) {
    blockFocusedIndex.value = length - 1
  }
  if (blockRangeStart.value !== null && blockRangeStart.value >= length) {
    blockRangeStart.value = null
  }
})

/** A page block's reference translation, kept by its text, never by its position. */
export type ImportPreviewBlockTranslation =
  | { kind: 'running'; text: string }
  | { kind: 'done'; text: string; model: string }
  | { kind: 'missing' }
  | { kind: 'failed'; error: IpcError | null }

export type ImportPreviewQuickBatchNote = 'none' | 'not_configured' | 'store_unavailable' | 'busy'

const blockTranslations = ref<Partial<Record<string, ImportPreviewBlockTranslation>>>({})
const visibleBlockIndices = ref<number[]>([])
const quickBatchRun = ref<{
  runId: number
  keys: string[]
  previous: Record<string, ImportPreviewBlockTranslation>
  sent: string[] | null
  trigger: 'auto' | 'manual'
} | null>(null)
const quickBatchNote = ref<ImportPreviewQuickBatchNote>('none')
const quickBatchUsage = ref<{ usage: AiTranslateUsageWire | null; model: string } | null>(null)
let quickLookedUp = new Set<string>()
let quickEpoch = 0
let quickAutoTimer: ReturnType<typeof setTimeout> | null = null
let quickAutoFailed = new Set<string>()
const quickAutoPausedByRust = ref(false)

export const importPreviewBlockTranslations: DeepReadonly<Ref<Partial<Record<string, ImportPreviewBlockTranslation>>>> =
  readonly(blockTranslations)
export const importPreviewQuickBatchRunning = computed<boolean>(() => quickBatchRun.value !== null)
export const importPreviewQuickBatchNote: DeepReadonly<Ref<ImportPreviewQuickBatchNote>> = readonly(quickBatchNote)
export const importPreviewQuickBatchUsage: DeepReadonly<
  Ref<{ usage: AiTranslateUsageWire | null; model: string } | null>
> = readonly(quickBatchUsage)
export const importPreviewQuickBatchBusyElsewhere = quickRunBusyFor('import_preview')
export const importPreviewQuickAutoPaused = computed<boolean>(
  () =>
    quickAiAutoEnabled.value &&
    (quickAutoPausedByRust.value ||
      (aiTranslateActivityError.value === null && (aiTranslateActivity.value?.active_count ?? 0) > 0)),
)

export const importPreviewQuickBatchPendingCount = computed<number>(() => {
  const run = quickBatchRun.value
  if (run === null) return 0
  return (run.sent ?? run.keys).filter((key) => {
    const entry = blockTranslations.value[key]
    return entry === undefined || entry.kind === 'running'
  }).length
})

export function quickBlockKey(text: string): string {
  return text.normalize('NFC').trim()
}

function translatableKeyAt(index: number): string | null {
  const block = importPreviewSelectedBlocks.value?.blocks[index]
  if (block === undefined || block.body.kind === 'image') return null
  const key = quickBlockKey(block.body.text)
  return key === '' ? null : key
}

export function importPreviewBlockTranslationAt(index: number): ImportPreviewBlockTranslation | null {
  const key = translatableKeyAt(index)
  return key === null ? null : (blockTranslations.value[key] ?? null)
}

const visibleBlockKeys = computed<string[]>(() => {
  const keys: string[] = []
  for (const index of visibleBlockIndices.value) {
    const key = translatableKeyAt(index)
    if (key !== null && !keys.includes(key)) keys.push(key)
  }
  return keys
})

/** Reported by the overlay: the indices of the blocks on screen, any order. */
export function setImportPreviewVisibleBlocks(indices: readonly number[]): void {
  const next = [...new Set(indices)].sort((a, b) => a - b)
  const current = visibleBlockIndices.value
  if (next.length === current.length && next.every((value, i) => value === current[i])) return
  visibleBlockIndices.value = next
}

async function lookupVisibleBlocks(): Promise<void> {
  if (!overlayOpen.value) return
  const keys = visibleBlockKeys.value.filter((key) => !quickLookedUp.has(key))
  if (keys.length === 0) return
  const epoch = quickEpoch
  for (const key of keys) quickLookedUp.add(key)
  const result = await quickTranslationLookupMany(keys)
  if (epoch !== quickEpoch) return
  const hits = result.value
  if (hits === null) {
    for (const key of keys) quickLookedUp.delete(key)
    return
  }
  hits.forEach((hit, i) => {
    const key = keys[i]
    if (hit.state === 'store_unavailable') {
      quickLookedUp.delete(key)
      quickBatchNote.value = 'store_unavailable'
    } else if (hit.state === 'hit' && blockTranslations.value[key]?.kind !== 'running') {
      blockTranslations.value[key] = { kind: 'done', text: hit.text, model: hit.model }
    }
  })
}

watch(visibleBlockKeys, () => void lookupVisibleBlocks())

function settleRunningBlocks(keys: readonly string[], to: ImportPreviewBlockTranslation | null): void {
  for (const key of keys) {
    if (blockTranslations.value[key]?.kind !== 'running') continue
    if (to === null) delete blockTranslations.value[key]
    else blockTranslations.value[key] = to
  }
}

function settleQuickBatch(keys: readonly string[], outcome: QuickBatchOutcomeWire): void {
  switch (outcome.state) {
    case 'auto_off':
      settleRunningBlocks(keys, null)
      return
    case 'paused':
      settleRunningBlocks(keys, null)
      if ((aiTranslateActivity.value?.active_count ?? 0) > 0) quickAutoPausedByRust.value = true
      else scheduleQuickAuto()
      return
    case 'not_configured':
    case 'store_unavailable':
    case 'busy':
      quickBatchNote.value = outcome.state
      settleRunningBlocks(keys, null)
      return
    case 'cancelled':
      settleRunningBlocks(keys, null)
      return
    case 'done':
      for (const missing of outcome.missing) {
        const key = keys.at(missing.index)
        if (key !== undefined && blockTranslations.value[key]?.kind !== 'done') {
          blockTranslations.value[key] = { kind: 'missing' }
        }
      }
      settleRunningBlocks(keys, { kind: 'missing' })
      if (outcome.model !== null) quickBatchUsage.value = { usage: outcome.usage, model: outcome.model }
  }
}

function restorePreviousTranslations(previous: Record<string, ImportPreviewBlockTranslation>): void {
  for (const [key, entry] of Object.entries(previous)) {
    if (blockTranslations.value[key]?.kind !== 'done') blockTranslations.value[key] = entry
  }
}

function clearQuickAutoTimer(): void {
  if (quickAutoTimer !== null) clearTimeout(quickAutoTimer)
  quickAutoTimer = null
}

function quickAutoMayRun(): boolean {
  const activity = aiTranslateActivity.value
  return (
    overlayOpen.value &&
    lastSubmittedFrom.value === 'urls' &&
    quickAiAutoEnabled.value &&
    quickBatchRun.value === null &&
    !importPreviewQuickBatchBusyElsewhere.value &&
    activity !== null &&
    aiTranslateActivityError.value === null &&
    activity.active_count === 0
  )
}

function quickAutoKeys(): string[] {
  return visibleBlockKeys.value.filter((key) => blockTranslations.value[key] === undefined && !quickAutoFailed.has(key))
}

function scheduleQuickAuto(): void {
  clearQuickAutoTimer()
  if (!quickAutoMayRun() || quickAutoKeys().length === 0) return
  quickAutoTimer = setTimeout(() => {
    quickAutoTimer = null
    if (!quickAutoMayRun()) return
    const keys = quickAutoKeys()
    if (keys.length > 0) void runQuickBatch(keys, false, 'auto')
  }, QUICK_AUTO_WAIT_MS)
}

async function runQuickBatch(
  requested: readonly string[],
  retranslate = false,
  trigger: 'auto' | 'manual' = 'manual',
): Promise<void> {
  if (!overlayOpen.value || lastSubmittedFrom.value !== 'urls' || quickBatchRun.value !== null) return
  if (importPreviewQuickBatchBusyElsewhere.value) return
  if (trigger === 'auto' && !quickAutoMayRun()) return
  const keys = requested.filter((key) => {
    const entry = blockTranslations.value[key]
    if (retranslate) return entry?.kind === 'done'
    if (trigger === 'auto') return entry === undefined && !quickAutoFailed.has(key)
    return entry === undefined || entry.kind === 'missing' || entry.kind === 'failed'
  })
  if (keys.length === 0) return

  const previous: Record<string, ImportPreviewBlockTranslation> = {}
  if (retranslate) for (const key of keys) previous[key] = blockTranslations.value[key]!
  const epoch = quickEpoch
  const runId = beginQuickRun('import_preview')
  quickBatchRun.value = { runId, keys, previous, sent: null, trigger }
  quickBatchNote.value = 'none'
  quickBatchUsage.value = null
  for (const key of keys) delete blockTranslations.value[key]

  const isLive = (): boolean => epoch === quickEpoch && quickBatchRun.value?.runId === runId
  const onEvent = (event: QuickBlockEventWire): void => {
    if (!isLive()) return
    if (event.kind === 'started') {
      const sent = event.indices.map((index) => keys.at(index)).filter((key) => key !== undefined)
      if (quickBatchRun.value !== null) quickBatchRun.value.sent = sent
      for (const index of event.indices) {
        const key = keys.at(index)
        if (key !== undefined && blockTranslations.value[key] === undefined) {
          blockTranslations.value[key] = { kind: 'running', text: '' }
        }
      }
      return
    }
    const key = keys.at(event.index)
    if (key === undefined) return
    const entry = blockTranslations.value[key]
    if (event.kind === 'token') {
      if (entry === undefined || entry.kind === 'running') {
        blockTranslations.value[key] = { kind: 'running', text: (entry?.kind === 'running' ? entry.text : '') + event.text }
      }
      return
    }
    if (entry?.kind === 'done') return
    quickAutoFailed.delete(key)
    blockTranslations.value[key] = { kind: 'done', text: event.text, model: event.model }
  }

  const result = await translateQuickBlocks(keys, runId, onEvent, retranslate, trigger)
  if (!isLive()) return
  const sent = quickBatchRun.value.sent ?? []
  quickBatchRun.value = null
  endQuickRun(runId)
  if (result.value === null) {
    settleRunningBlocks(keys, { kind: 'failed', error: result.error })
    for (const key of sent) if (blockTranslations.value[key] === undefined) blockTranslations.value[key] = { kind: 'failed', error: result.error }
  } else {
    settleQuickBatch(keys, result.value)
  }
  const outcome = result.value
  const unreturned = outcome?.state === 'done' && outcome.deferred === 0
  for (const key of keys) {
    const kind = blockTranslations.value[key]?.kind
    if (kind === 'missing' || kind === 'failed' || (unreturned && kind === undefined)) quickAutoFailed.add(key)
  }
  restorePreviousTranslations(previous)
  if (outcome?.state === 'done' && (outcome.deferred === 0 || keys.some((key) => blockTranslations.value[key]?.kind === 'done'))) {
    scheduleQuickAuto()
  }
}

/** Translates the blocks on screen that the store does not hold yet. Reference only. */
export function translateImportPreviewVisibleBlocks(): Promise<void> {
  return runQuickBatch(visibleBlockKeys.value)
}

/** Translates the focused block alone, for the `Dịch thử` of a block whose result is missing. */
export function translateImportPreviewFocusedBlock(): Promise<void> {
  const key = translatableKeyAt(blockFocusedIndex.value)
  return key === null ? Promise.resolve() : runQuickBatch([key])
}

/** Replaces the stored translation of the focused block (`Dịch lại`); costs one call. */
export function retranslateImportPreviewFocusedBlock(): Promise<void> {
  const key = translatableKeyAt(blockFocusedIndex.value)
  return key === null ? Promise.resolve() : runQuickBatch([key], true)
}

/** Stops the running batch; blocks already closed stay on screen and in the store. */
export function cancelImportPreviewQuickBatch(): void {
  clearQuickAutoTimer()
  const run = quickBatchRun.value
  if (run === null) return
  quickBatchRun.value = null
  endQuickRun(run.runId)
  settleRunningBlocks(run.keys, null)
  restorePreviousTranslations(run.previous)
  void cancelContextReference(run.runId)
}

watch(visibleBlockKeys, scheduleQuickAuto)

watch(
  [quickAiAutoEnabled, quickAiConfigRevision],
  () => {
    clearQuickAutoTimer()
    if (quickBatchRun.value?.trigger === 'auto') cancelImportPreviewQuickBatch()
    quickAutoPausedByRust.value = false
    scheduleQuickAuto()
  },
  { flush: 'sync' },
)

watch(
  [() => aiTranslateActivity.value?.active_count, aiTranslateActivityError],
  () => {
    quickAutoPausedByRust.value = false
    scheduleQuickAuto()
  },
  { flush: 'sync' },
)

watch(quickRunCurrent, (now, before) => {
  if (now === null && before?.surface === 'glossary_queue') scheduleQuickAuto()
})

watch(chapterCursor, () => {
  cancelImportPreviewQuickBatch()
  visibleBlockIndices.value = []
})

watch(quickPurgeCount, () => {
  cancelImportPreviewQuickBatch()
  quickEpoch += 1
  quickLookedUp = new Set()
  blockTranslations.value = {}
  quickBatchNote.value = 'none'
  quickBatchUsage.value = null
  void lookupVisibleBlocks()
  scheduleQuickAuto()
})

function resetImportPreviewQuickBatch(): void {
  cancelImportPreviewQuickBatch()
  quickAutoTimer = null
  quickAutoFailed = new Set()
  quickAutoPausedByRust.value = false
  quickBatchRun.value = null
  quickEpoch += 1
  quickLookedUp = new Set()
  blockTranslations.value = {}
  visibleBlockIndices.value = []
  quickBatchNote.value = 'none'
  quickBatchUsage.value = null
}

export type ImportPreviewBlockRow =
  | { kind: 'block'; index: number }
  | { kind: 'band'; start: number; end: number; open: boolean }

/** Every run of consecutive dropped blocks (even a single block) becomes one band row; an
 * open band is followed by its block rows. `end` is inclusive. */
export function groupImportPreviewBlockRows(
  blocks: ReadonlyArray<{ readonly kept: boolean }>,
  openIndices: ReadonlySet<number>,
  lingeringIndex: number | null = null,
): ImportPreviewBlockRow[] {
  const rows: ImportPreviewBlockRow[] = []
  let i = 0
  while (i < blocks.length) {
    if (blocks[i].kept || i === lingeringIndex) {
      rows.push({ kind: 'block', index: i })
      i += 1
      continue
    }
    let end = i
    while (end + 1 < blocks.length && !blocks[end + 1].kept && end + 1 !== lingeringIndex) end += 1
    const open = openIndices.has(i)
    rows.push({ kind: 'band', start: i, end, open })
    if (open) {
      for (let k = i; k <= end; k += 1) rows.push({ kind: 'block', index: k })
    }
    i = end + 1
  }
  return rows
}

/** Position of the focused row. A collapsed band owns every index inside it; an open band's
 * header is focused only when `headerFocused`. -1 when nothing matches. */
export function focusedImportPreviewBlockRowPosition(
  rows: readonly ImportPreviewBlockRow[],
  focusedIndex: number,
  headerFocused: boolean,
): number {
  const band = rows.findIndex(
    (row) =>
      row.kind === 'band' &&
      (row.open ? headerFocused && focusedIndex === row.start : focusedIndex >= row.start && focusedIndex <= row.end),
  )
  if (band >= 0) return band
  return rows.findIndex((row) => row.kind === 'block' && row.index === focusedIndex)
}

export const importPreviewBlockRows = computed<ImportPreviewBlockRow[]>(() => {
  const blocks = importPreviewSelectedBlocks.value?.blocks
  if (blocks === undefined) return []
  const lingering =
    lingeringDroppedIndex.value === blockFocusedIndex.value && !bandHeaderFocused.value
      ? lingeringDroppedIndex.value
      : null
  return groupImportPreviewBlockRows(blocks, bandOpenIndices.value, lingering)
})

/** The band row holding the cursor, or `null` when the cursor is on a block. */
export const importPreviewFocusedBand = computed<{ start: number; end: number; open: boolean } | null>(() => {
  const rows = importPreviewBlockRows.value
  const pos = focusedImportPreviewBlockRowPosition(rows, blockFocusedIndex.value, bandHeaderFocused.value)
  const row = pos >= 0 ? rows[pos] : undefined
  return row !== undefined && row.kind === 'band' ? row : null
})

function stepImportPreviewBlockRow(delta: 1 | -1): void {
  const rows = importPreviewBlockRows.value
  if (rows.length === 0) return
  const pos = focusedImportPreviewBlockRowPosition(rows, blockFocusedIndex.value, bandHeaderFocused.value)
  const target = rows[Math.min(Math.max(pos + delta, 0), rows.length - 1)]
  lingeringDroppedIndex.value = null
  if (target.kind === 'band') {
    blockFocusedIndex.value = target.start
    bandHeaderFocused.value = true
  } else {
    blockFocusedIndex.value = target.index
    bandHeaderFocused.value = false
  }
  blockActionError.value = null
}

function toggleImportPreviewBand(band: { start: number; end: number; open: boolean }): void {
  const next = new Set(bandOpenIndices.value)
  for (let k = band.start; k <= band.end; k += 1) {
    if (band.open) next.delete(k)
    else next.add(k)
  }
  bandOpenIndices.value = next
  lingeringDroppedIndex.value = null
  blockFocusedIndex.value = band.start
  bandHeaderFocused.value = true
  blockActionError.value = null
}

type PreviewCall = () => ReturnType<typeof previewImportEncodingFromText>

// 🔵 SỬA 2026-09-15 (Story 6.6b) — `from: 'text' | 'file'` hẹp lại còn `'text'`. Nhánh TỆP
// (`openImportPreviewFromFile`) nay tự thân, KHÔNG còn gọi hàm này (cùng lý do nhánh `'urls'`
// đã tự thân từ Story 6.7 — xem doc-comment ở đó) vì `previewImportEncodingFromFile` trả một
// hình dạng KHÁC `PreviewCall` giả định.
async function openWith(
  call: PreviewCall,
  from: 'text',
  name: string,
  sourceLang: string,
  genre: string,
  destinationWorkId: string | null,
): Promise<void> {
  if (opening.value) return

  opening.value = true
  sequence += 1
  const mySequence = sequence

  // Chốt NGAY LÚC MỞ — libraryImport.ts::finishImportSubmission đọc lại sau lượt xác nhận,
  // dù mất mấy vòng trượt-rồi-thử-lại ở giữa (xem doc-comment `lastSubmittedFrom`).
  lastSubmittedFrom.value = from
  pendingName.value = name
  pendingSourceLang.value = sourceLang
  pendingSourceLangAuto.value = false
  pendingGenre.value = genre
  // **THÊM (Story 6.7b)** — chốt CÙNG LÚC với ba ô trên, cùng khuôn: `libraryImport.ts` đã
  // tính đúng `name`/`sourceLang`/`genre`/`destinationWorkId` (giá trị gõ tay HOẶC giá trị
  // của đích, tuỳ radio đang chọn) TRƯỚC khi hàm này chạy — xem doc-comment
  // [`pendingDestinationWorkId`].
  pendingDestinationWorkId.value = destinationWorkId
  confirming.value = false
  confirmError.value = null
  cleanupActionError.value = null
  cleanupAdding.value = false
  cleanupSavingEdit.value = false
  cleanupDeleting.value = false
  cleanupToggling.value = false
  cleanupDeletePendingKey.value = null
  stripForcedOpen.value = false
  // §Ask First spec 6.6: KHÔNG nhớ mẫu phân tách giữa hai lượt nhập — mỗi lượt MỞ mới bắt
  // đầu từ rỗng, kể cả khi lượt trước đó vừa dùng một mẫu.
  chapterPatternText.value = ''
  chapterPatternKind.value = 'literal'
  chapterPatternSending.value = false
  chapterPatternError.value = null
  pendingChapterPatternEdit = null
  blockFocusedIndex.value = 0
  blockRangeStart.value = null
  bandHeaderFocused.value = false
  bandOpenIndices.value = new Set()
  lingeringDroppedIndex.value = null
  blockRangeMissingStartNotice.value = false
  blockToggling.value = false
  blockRangeConfirming.value = false
  blockActionError.value = null
  jumpToCleanupRulesSignal.value = 0
  openPickerSignal.value = 0
  chapterCursor.value = 0
  chapterFilterActive.value = false
  chapterDetailCleanup.value = null
  chapterDetailBlocks.value = null
  chapterDetailLoading.value = false
  chapterDetailError.value = null
  urlChapterDetailEagerStale.value = false
  // Story 6.15 — đường tệp/dán tay KHÔNG BAO GIỜ bóc xuất xứ (`extract_main_content ==
  // false`), nên dọn draft ở đây chỉ là VÒNG ĐỜI nhất quán (cùng lý do `chapterPatternText`
  // ngay trên) — không mất chữ có nghĩa nào.
  chapterOriginDrafts.value = {}
  chapterOriginError.value = null

  const result = await call()
  if (mySequence !== sequence) return // Một lượt mở/huỷ MỚI đã vượt mặt lượt này.
  opening.value = false
  if (result.error?.code === SOURCE_LANG_UNDETECTABLE_CODE) {
    resetImportPreview()
    undetectableLangError = result.error
    return
  }
  overlayOpen.value = true

  if (result.error !== null) {
    status.value = 'error'
    loadError.value = result.error
    preview.value = null
    selectedEncoding.value = null
    return
  }
  if (result.preview === null) {
    status.value = 'ipc_unavailable'
    loadError.value = null
    preview.value = null
    selectedEncoding.value = null
    return
  }

  adoptPreviewSourceLang(result.preview)
  preview.value = result.preview
  selectedEncoding.value = result.preview.selected_encoding
  status.value = 'loaded'
  loadError.value = null
}

/** Mở màn xem trước — nhánh DÁN VĂN BẢN. Gọi từ `submitActiveImportTab`.
 *
 * 🔴 THÊM 2026-09-16 (Story 6.7b) — tham số `destinationWorkId`: `libraryImport.ts` đã phân
 * giải đích (radio + picker "Tác phẩm đã có") TRƯỚC lượt gọi này — xem doc-comment
 * [`pendingDestinationWorkId`]. */
export async function openImportPreviewFromText(
  name: string,
  sourceLang: string,
  genre: string,
  text: string,
  destinationWorkId: string | null,
): Promise<void> {
  pendingText.value = text
  pendingPaths.value = []
  await openWith(
    () => previewImportEncodingFromText(text, sourceLang, null, destinationWorkId),
    'text',
    name,
    sourceLang,
    genre,
    destinationWorkId,
  )
}

/**
 * Mở màn xem trước — nhánh TỆP (Story 6.3; mở rộng N tệp Story 6.6b, FR14). `paths` mang MỌI
 * đường dẫn đã dán/thả, theo ĐÚNG thứ tự — kể cả khi chỉ có một tệp (§Always spec 6.6b: "one
 * shape to reason about").
 *
 * ⚠️ **KHÔNG tái dùng `openWith`** — cùng lý do [`openImportPreviewFromUrls`] không tái dùng
 * được nó: `previewImportEncodingFromFile` nay trả [`FileImportBatchResult`] (`items` CỘNG
 * một `encoding_preview` CÓ THỂ `null` khi còn mục hỏng), không còn một `ImportEncodingPreviewResult`
 * trần mà `openWith` giả định.
 *
 * 🔴 THÊM 2026-09-16 (Story 6.7b) — tham số `destinationWorkId`, cùng lý do doc-comment
 * [`openImportPreviewFromText`].
 */
export async function openImportPreviewFromFile(
  name: string,
  sourceLang: string,
  genre: string,
  paths: string[],
  destinationWorkId: string | null,
): Promise<void> {
  await openFileImportPreview(name, sourceLang, genre, paths, destinationWorkId, false, null, () =>
    previewImportEncodingFromFile(paths, sourceLang, null, destinationWorkId),
  )
}

/**
 * Opens the text preview of a lone `.docx` from the batch `preview_docx_import` or
 * `switch_docx_import_shape` already answered with; calls no preview wire and leaves Rust's
 * pending source alone.
 */
export async function openImportPreviewFromDocxBatch(
  name: string,
  sourceLang: string,
  genre: string,
  path: string,
  destinationWorkId: string | null,
  batch: FileImportBatchWire,
  chapterPattern: ChapterPatternInput | null,
): Promise<void> {
  await openFileImportPreview(name, sourceLang, genre, [path], destinationWorkId, true, chapterPattern, () =>
    Promise.resolve({ batch, error: null }),
  )
}

async function openFileImportPreview(
  name: string,
  sourceLang: string,
  genre: string,
  paths: string[],
  destinationWorkId: string | null,
  fromDocx: boolean,
  carriedChapterPattern: ChapterPatternInput | null,
  call: () => Promise<FileImportBatchResult>,
): Promise<void> {
  if (opening.value) return

  opening.value = true
  sequence += 1
  const mySequence = sequence

  lastSubmittedFrom.value = 'file'
  pendingName.value = name
  pendingSourceLang.value = sourceLang
  pendingSourceLangAuto.value = false
  pendingGenre.value = genre
  pendingDestinationWorkId.value = destinationWorkId
  pendingText.value = null
  pendingPaths.value = paths
  docxSource.value = fromDocx
  docxSwitchBusy.value = false
  docxSwitchError.value = null
  confirming.value = false
  confirmError.value = null
  cleanupActionError.value = null
  cleanupAdding.value = false
  cleanupSavingEdit.value = false
  cleanupDeleting.value = false
  cleanupToggling.value = false
  cleanupDeletePendingKey.value = null
  stripForcedOpen.value = false
  chapterPatternText.value = carriedChapterPattern?.pattern ?? ''
  chapterPatternKind.value = carriedChapterPattern?.kind ?? 'literal'
  chapterPatternSending.value = false
  chapterPatternError.value = null
  pendingChapterPatternEdit = null
  fileImportItems.value = []
  fileImportBusy.value = false
  fileImportError.value = null
  urlImportItems.value = []
  domainLogDomainCount.value = 0
  urlImportDuplicatesDropped.value = 0
  urlImportBusy.value = false
  urlImportError.value = null
  blockFocusedIndex.value = 0
  blockRangeStart.value = null
  bandHeaderFocused.value = false
  bandOpenIndices.value = new Set()
  lingeringDroppedIndex.value = null
  blockRangeMissingStartNotice.value = false
  blockToggling.value = false
  blockRangeConfirming.value = false
  blockActionError.value = null
  jumpToCleanupRulesSignal.value = 0
  openPickerSignal.value = 0
  chapterCursor.value = 0
  chapterFilterActive.value = false
  chapterDetailCleanup.value = null
  chapterDetailBlocks.value = null
  chapterDetailLoading.value = false
  chapterDetailError.value = null
  urlChapterDetailEagerStale.value = false
  chapterOriginDrafts.value = {}
  chapterOriginError.value = null

  const result = await call()
  if (mySequence !== sequence) return // một lượt mở/huỷ MỚI đã vượt mặt lượt này

  opening.value = false
  if (result.error?.code === SOURCE_LANG_UNDETECTABLE_CODE) {
    resetImportPreview()
    undetectableLangError = result.error
    return
  }
  overlayOpen.value = true

  if (result.error !== null) {
    status.value = 'error'
    loadError.value = result.error
    preview.value = null
    selectedEncoding.value = null
    return
  }
  if (result.batch === null) {
    status.value = 'ipc_unavailable'
    loadError.value = null
    preview.value = null
    selectedEncoding.value = null
    return
  }

  fileImportItems.value = result.batch.items
  // §Decisions spec 6.6b — `encoding_preview: null` là điều kiện ĐỦ để khoá xác nhận; lớp phủ
  // VẪN mở để người dùng thấy danh sách mục và sửa (bỏ tệp hỏng rồi xem lại) — cùng thái độ
  // mà đường URL đã theo cho ca "còn mục hỏng".
  if (result.batch.encoding_preview === null) {
    preview.value = null
    selectedEncoding.value = null
  } else {
    adoptPreviewSourceLang(result.batch.encoding_preview)
    preview.value = result.batch.encoding_preview
    selectedEncoding.value = result.batch.encoding_preview.selected_encoding
  }
  status.value = 'loaded'
  loadError.value = null
}

/**
 * Mở màn xem trước — nhánh DANH SÁCH URL (Story 6.7, FR122). Gọi từ `submitActiveImportTab`, SAU khi `urls` đã được lọc dòng rỗng ở `libraryImport.ts` (hai con
 * số hiển thị TRƯỚC khi bấm nút tính từ CHÍNH phép lọc đó — tính lại ở đây không đổi kết
 * quả, chỉ là cùng một phép lọc chạy hai lần).
 *
 * ⚠️ **KHÔNG tái dùng `openWith`** — hàm đó giả định một `PreviewCall` trả về
 * `ImportEncodingPreviewResult` (một `preview` trần); URL trả về `UrlImportBatchResult`
 * (`items` CỘNG một `encoding_preview` CÓ THỂ `null` khi còn mục hỏng). Thân hàm dưới đây lặp
 * lại phần khởi tạo của `openWith` một cách có chủ ý — xem doc-comment `UrlImportBatchWire`
 * ở `config/project.ts` cho lý do hai hình dạng không gộp được vào MỘT hàm chung mà không
 * làm `openWith` mất khả năng đọc.
 *
 * 🔴 THÊM 2026-09-16 (Story 6.7b) — tham số `destinationWorkId`. Đây là LẦN DUY NHẤT phiên
 * URL đặt được đích: không lệnh Rust nào cho phép đổi đích của một phiên URL đã tải (xem
 * doc-comment [`startUrlImport`] ở `config/project.ts`) — `libraryImport.ts` phải phân giải
 * đích TRƯỚC khi gọi hàm này.
 */
export async function openImportPreviewFromUrls(
  name: string,
  sourceLang: string,
  genre: string,
  urls: string[],
  destinationWorkId: string | null,
): Promise<void> {
  if (opening.value) return

  opening.value = true
  sequence += 1
  const mySequence = sequence

  lastSubmittedFrom.value = 'urls'
  pendingName.value = name
  pendingSourceLang.value = sourceLang
  pendingSourceLangAuto.value = false
  pendingGenre.value = genre
  pendingDestinationWorkId.value = destinationWorkId
  pendingText.value = null
  pendingPaths.value = []
  confirming.value = false
  confirmError.value = null
  cleanupActionError.value = null
  cleanupAdding.value = false
  cleanupSavingEdit.value = false
  cleanupDeleting.value = false
  cleanupToggling.value = false
  cleanupDeletePendingKey.value = null
  stripForcedOpen.value = false
  chapterPatternText.value = ''
  chapterPatternKind.value = 'literal'
  chapterPatternSending.value = false
  chapterPatternError.value = null
  pendingChapterPatternEdit = null
  fileImportItems.value = []
  fileImportBusy.value = false
  fileImportError.value = null
  urlImportItems.value = []
  domainLogDomainCount.value = 0
  urlImportDuplicatesDropped.value = 0
  urlImportBusy.value = false
  urlImportError.value = null
  blockFocusedIndex.value = 0
  blockRangeStart.value = null
  bandHeaderFocused.value = false
  bandOpenIndices.value = new Set()
  lingeringDroppedIndex.value = null
  blockRangeMissingStartNotice.value = false
  blockToggling.value = false
  blockRangeConfirming.value = false
  blockActionError.value = null
  jumpToCleanupRulesSignal.value = 0
  openPickerSignal.value = 0
  chapterCursor.value = 0
  chapterFilterActive.value = false
  chapterDetailCleanup.value = null
  chapterDetailBlocks.value = null
  chapterDetailLoading.value = false
  chapterDetailError.value = null
  urlChapterDetailEagerStale.value = false
  // Story 6.15 — danh sách URL HOÀN TOÀN MỚI, cùng lý do `Tier2BlockOverridesState` reset ở
  // `start_url_import` phía Rust (chỉ số Chương cũ không còn khớp gì với danh sách mới).
  chapterOriginDrafts.value = {}
  chapterOriginError.value = null
  urlImportPageProgress.value = null

  const result = await withImportProgressListener(
    URL_IMPORT_PAGE_PROGRESS_EVENT,
    (e) => {
      urlImportPageProgress.value = e
    },
    () => startUrlImport(urls, sourceLang, destinationWorkId),
  )
  urlImportPageProgress.value = null
  if (mySequence !== sequence) return // một lượt mở/huỷ MỚI đã vượt mặt lượt này

  opening.value = false
  if (result.error?.code === SOURCE_LANG_UNDETECTABLE_CODE) {
    resetImportPreview()
    undetectableLangError = result.error
    return
  }
  overlayOpen.value = true

  if (result.error !== null) {
    status.value = 'error'
    loadError.value = result.error
    preview.value = null
    selectedEncoding.value = null
    return
  }
  if (result.batch === null) {
    status.value = 'ipc_unavailable'
    loadError.value = null
    preview.value = null
    selectedEncoding.value = null
    return
  }

  urlImportItems.value = result.batch.items
  domainLogDomainCount.value = result.batch.domain_log_domain_count
  urlImportDuplicatesDropped.value = result.batch.duplicate_urls_dropped
  // 🔵 SỬA 2026-09-08 (Story 6.10a) — `encoding_preview === null` KHÔNG còn ⇔ "còn mục hỏng".
  // Vị từ XEM phía Rust (`chapters_shape_for_view`) nay bỏ qua mục hỏng để vẫn dựng được xem
  // trước từ các mục OK còn lại — `null` chỉ còn đúng khi KHÔNG mục OK nào (danh sách rỗng,
  // hoặc MỌI mục đều hỏng). KHÔNG có gì để hiện ở tầng 1-4 trong ca đó, nhưng lớp phủ VẪN mở
  // để người dùng thấy danh sách mục và sửa (bỏ/tải lại). Nút xác nhận khoá hay không đọc
  // [`importPreviewCanConfirm`] RIÊNG (vị từ GHI), không đọc trường này.
  if (result.batch.encoding_preview === null) {
    preview.value = null
    selectedEncoding.value = null
  } else {
    adoptPreviewSourceLang(result.batch.encoding_preview)
    preview.value = result.batch.encoding_preview
    selectedEncoding.value = result.batch.encoding_preview.selected_encoding
    fillBlankNameFromFirstChapterTitle()
  }
  status.value = 'loaded'
  loadError.value = null
}

/** Cập nhật state SAU một lượt tải-lại/bỏ-một-mục — dùng chung bởi
 * [`reloadImportPreviewUrlItem`]/[`removeImportPreviewUrlItem`]/[`toggleImportPreviewBlockKept`]/
 * [`confirmImportPreviewBlockRange`]. Cố giữ nguyên ứng viên đang chọn nếu nó vẫn còn trong dải
 * mới, cùng khuôn [`reloadImportPreviewAfterRuleChange`].
 *
 * 🔴 **SỬA 2026-09-07 (vòng rà bước 4, mục 11) — dọn `blockRangeMissingStartNotice`.** MỌI
 * lượt tới đây dựng lại `UrlImportBatchWire` TƯƠI (tải lại/bỏ một mục, hoặc chính lượt
 * `Space`/`]` vừa thành công) — cấu trúc khối tầng 2 có thể đã đổi (mục 0 bị tải lại/bỏ),
 * làm một cảnh báo "`]` trước `[`" còn treo từ TRƯỚC lượt này hết còn đúng ngữ cảnh (mốc `[`
 * cũ, nếu còn, đã bị chính `watch(importPreviewSelectedBlocks, ...)` xét lại rồi). Không dọn
 * ở đây thì cảnh báo cũ có thể đứng treo VĨNH VIỄN qua một thao tác không liên quan gì tới
 * `]`. `blockActionError` KHÔNG dọn ở đây — hai chỗ gọi tầng 2 ([`toggleImportPreviewBlockKept`]/
 * [`confirmImportPreviewBlockRange`]) tự dọn nó NGAY TRƯỚC khi gọi hàm này (đường thành
 * công), giữ nguyên đường LỖI (hàm này không được gọi khi `result.error !== null`).
 */
function applyUrlImportBatch(batch: NonNullable<Awaited<ReturnType<typeof startUrlImport>>['batch']>): void {
  const keepEncoding = selectedEncoding.value
  urlImportItems.value = batch.items
  domainLogDomainCount.value = batch.domain_log_domain_count
  blockRangeMissingStartNotice.value = false
  if (batch.encoding_preview === null) {
    preview.value = null
    selectedEncoding.value = null
    // THÊM (Story 6.10a) — 0 Chương hợp lệ để mà xem, kẹp con trỏ về 0 + dọn chi tiết lazy.
    syncChapterCursorAfterBatchChange()
    return
  }
  adoptPreviewSourceLang(batch.encoding_preview)
  preview.value = batch.encoding_preview
  selectedEncoding.value = batch.encoding_preview.candidates.some((c) => c.encoding === keepEncoding)
    ? keepEncoding
    : batch.encoding_preview.selected_encoding
  fillBlankNameFromFirstChapterTitle()
  // THÊM (Story 6.10a) — số Chương có thể đã đổi dưới chân con trỏ (tải lại/bỏ một mục URL).
  syncChapterCursorAfterBatchChange()
}

/** Tải lại ĐÚNG MỘT mục hỏng ở vị trí `index` — I/O Matrix spec 6.7: "đúng 1 lời gọi mạng".
 * No-op khi chưa mở lượt URL nào, hoặc một lượt khác đang bay. */
export async function reloadImportPreviewUrlItem(index: number): Promise<void> {
  if (confirming.value || urlImportBusy.value || lastSubmittedFrom.value !== 'urls') return
  urlImportBusy.value = true
  try {
    const result = await reloadUrlImportItem(index, pendingSourceLang.value)
    if (result.error !== null) {
      urlImportError.value = result.error
      return
    }
    if (result.batch === null) return
    urlImportError.value = null
    applyUrlImportBatch(result.batch)
    // Story 6.15 — cùng lý do `reset_chapter_origin_overrides` phía Rust ở
    // `wire::reload_url_import_item`: nội dung (và có thể cả xuất xứ) của mục vừa tải lại có
    // thể đã đổi — dọn TOÀN BỘ draft thay vì cố dịch chuyển từng chỉ số.
    chapterOriginDrafts.value = {}
  } finally {
    urlImportBusy.value = false
  }
}

/** Bỏ một mục ở vị trí `index` — I/O Matrix spec 6.7: "N−1 link · N−1 Chương, hai số cùng
 * giảm". **0 lời gọi mạng.** */
export async function removeImportPreviewUrlItem(index: number): Promise<void> {
  if (confirming.value || urlImportBusy.value || lastSubmittedFrom.value !== 'urls') return
  urlImportBusy.value = true
  try {
    const result = await removeUrlImportItem(index, pendingSourceLang.value)
    if (result.error !== null) {
      urlImportError.value = result.error
      return
    }
    if (result.batch === null) return
    urlImportError.value = null
    applyUrlImportBatch(result.batch)
    // Story 6.15 — bỏ một mục dời chỉ số của mọi mục đứng sau nó; cùng lý do
    // `reload_url_import_item` ngay trên.
    chapterOriginDrafts.value = {}
  } finally {
    urlImportBusy.value = false
  }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Story 6.9 — sửa ranh giới bóc bằng bàn phím (FR123). Sáu handler của sáu command
// `import.preview.block_*`/`import.preview.jump_to_cleanup_rules` (`src/commands/index.ts`),
// gọi từ handler DOM cục bộ trên scrim của `ImportPreviewOverlay.vue` — KHÔNG một hợp âm
// toàn cục (đo `keys.ts:510-513`, xem doc-comment `commands/index.ts::CommandDeps`).
// ═══════════════════════════════════════════════════════════════════════════════

/** `J`/xuống — không vòng lặp qua đầu (chạm cuối dải thì dừng, không "quay lại 0" gây mất
 * phương hướng). No-op khi tầng 2 rỗng.
 *
 * 🔴 **SỬA 2026-09-07 (vòng rà bước 4, mục 11) — dọn `blockActionError`.** Một lỗi ghi
 * (`Space`/`]` trượt) treo trên khối K đứng yên vô thời hạn nếu người dùng chỉ ĐIỀU HƯỚNG
 * sang khối khác mà không thử ghi lại — dọn ở đây để một lượt di chuyển đọc lại được coi là
 * "đã thấy lỗi, đang xem khối khác", cùng tinh thần dọn `blockActionError` trên MỌI đường
 * thành công khác trong tệp này. */
export function nextImportPreviewBlock(): void {
  stepImportPreviewBlockRow(1)
}

export function setImportPreviewBlockFocus(index: number): void {
  const length = importPreviewSelectedBlocks.value?.blocks.length ?? 0
  if (index < 0 || index >= length) return
  if (index !== blockFocusedIndex.value) lingeringDroppedIndex.value = null
  blockFocusedIndex.value = index
  bandHeaderFocused.value = false
  blockActionError.value = null
}

/** Mouse press on a band header: focus it without changing the open state. */
export function setImportPreviewBandFocus(start: number): void {
  const length = importPreviewSelectedBlocks.value?.blocks.length ?? 0
  if (start < 0 || start >= length) return
  lingeringDroppedIndex.value = null
  blockFocusedIndex.value = start
  bandHeaderFocused.value = true
  blockActionError.value = null
}

/** `K`/lên — cùng khuôn [`nextImportPreviewBlock`], dừng ở hàng đầu. */
export function prevImportPreviewBlock(): void {
  stepImportPreviewBlockRow(-1)
}

/**
 * `Space` — đảo trạng thái giữ/loại của khối ĐANG CHỌN. Đây LÀ một lượt ghi THẬT (§Always
 * spec 6.9: trạng thái phải đi xuống Rust) — chặn khi một lượt khác đang bay, cùng khuôn bốn
 * cờ CRUD luật làm sạch ([`toggleImportPreviewCleanupRule`]).
 */
export async function toggleImportPreviewBlockKept(): Promise<void> {
  if (confirming.value || blockToggling.value) return
  const band = importPreviewFocusedBand.value
  if (band !== null) {
    toggleImportPreviewBand(band)
    return
  }
  const blocks = importPreviewSelectedBlocks.value?.blocks
  // 🔵 SỬA (dọn nợ lint phát hiện khi làm Story 6.10a, KHÔNG liên quan tới con trỏ Chương) —
  // `tsconfig.json` không bật `noUncheckedIndexedAccess`, nên `blocks[i]` được TypeScript
  // gõ THẲNG là `BlockWire` (không `| undefined`) — một phép so `current === undefined` sau
  // đó là "logic không bao giờ đúng" THẬT theo kiểu tĩnh (`@typescript-eslint/no-unnecessary-condition`
  // đúng khi báo lỗi), dù Ý ĐỊNH chạy (chặn `blockFocusedIndex` ngoài phạm vi) vẫn hợp lệ. So
  // trực tiếp với `blocks.length` diễn đạt ĐÚNG ý định đó bằng một kiểu THẬT SỰ đúng.
  if (blocks === undefined || blockFocusedIndex.value < 0 || blockFocusedIndex.value >= blocks.length) {
    return
  }
  const toggledIndex = blockFocusedIndex.value
  const current = blocks[toggledIndex]

  blockToggling.value = true
  try {
    const result = await tier2BlockSetKept(
      blockFocusedIndex.value,
      !current.kept,
      pendingSourceLang.value,
      chapterCursor.value,
    )
    if (result.error !== null) {
      blockActionError.value = result.error
      return
    }
    if (result.batch === null) return
    blockActionError.value = null
    lingeringDroppedIndex.value = current.kept ? toggledIndex : null
    applyUrlImportBatch(result.batch)
  } finally {
    blockToggling.value = false
  }
}

/** `[` — đặt mốc ĐẦU vùng giữ tại khối đang chọn. KHÔNG gọi Rust (chỉ một mốc CỤC BỘ chờ
 * `]`) — cùng lý do [`selectImportPreviewCandidate`] không gọi Rust. */
export function markImportPreviewBlockRangeStart(): void {
  const length = importPreviewSelectedBlocks.value?.blocks.length ?? 0
  if (length === 0) return
  blockRangeStart.value = blockFocusedIndex.value
  blockRangeMissingStartNotice.value = false
}

/**
 * `]` — đặt dải `[blockRangeStart, blockFocusedIndex]` thành giữ, mọi khối NGOÀI dải thành
 * loại, MỘT LƯỢT (I/O Matrix spec 6.9). Chưa có mốc `[` ⇒ **kêu, không ném**
 * ([`blockRangeMissingStartNotice`] bật, 0 lời gọi IPC) — đúng I/O Matrix "`]` trước `[`".
 */
export async function confirmImportPreviewBlockRange(): Promise<void> {
  if (confirming.value || blockRangeConfirming.value) return
  const length = importPreviewSelectedBlocks.value?.blocks.length ?? 0
  if (length === 0) return
  if (blockRangeStart.value === null) {
    blockRangeMissingStartNotice.value = true
    return
  }

  blockRangeConfirming.value = true
  try {
    const result = await tier2BlockConfirmRange(
      blockRangeStart.value,
      blockFocusedIndex.value,
      length,
      pendingSourceLang.value,
      chapterCursor.value,
    )
    if (result.error !== null) {
      blockActionError.value = result.error
      return
    }
    if (result.batch === null) return
    blockActionError.value = null
    blockRangeStart.value = null
    applyUrlImportBatch(result.batch)
  } finally {
    blockRangeConfirming.value = false
  }
}

/** `R` — nhảy sang tầng 3 (§Spec Change Log spec 6.9: KHÔNG khớp luật theo khối, một điều
 * hướng thật). `ImportPreviewOverlay.vue` watch [`importPreviewJumpToCleanupRulesSignal`] để
 * cuộn/đặt tiêu điểm — state module không cầm DOM. */
export function jumpImportPreviewToCleanupRules(): void {
  jumpToCleanupRulesSignal.value += 1
}

/**
 * Chọn một ứng viên khác trong dải — KHÔNG gọi Rust (xem doc-comment đầu tệp). `dispatch`
 * không nhận tham số (§Design Notes spec 6.3), nên đây là handler `@click`/`@keydown` của
 * mỗi ô, KHÔNG một command `dispatch('<id>')` — cùng khuôn `onDecisionChange` của
 * `GlossaryImportOverlay.vue`.
 */
export function selectImportPreviewCandidate(encoding: string): void {
  // 🔴 SỬA (vòng rà đối kháng 2, mục 11) — đổi lựa chọn TRONG LÚC một lượt
  // `confirmImportPreview()` đang bay không đổi kết quả IPC đã gửi (tham số đã chốt trước
  // `await`), nhưng làm ô "đang chọn" trên màn hình không còn khớp với bảng mã THẬT SỰ đang
  // được Rust xác nhận — người dùng thấy mình vừa đổi ý trong lúc hệ thống vẫn ghi bằng lựa
  // chọn CŨ. Chặn ở tầng state (không chỉ `:disabled` trên `<input>`, lớp phòng thủ thị
  // giác) để đúng dù đường vào là gì.
  if (confirming.value) return
  if (preview.value === null) return
  if (!preview.value.candidates.some((c) => c.encoding === encoding)) return
  selectedEncoding.value = encoding
  // 🔴 SỬA 2026-09-07 (vòng rà bước 4, mục 11) — mỗi ứng viên mang MỘT dãy khối RIÊNG (cùng
  // Chương, khác bảng mã dựng chữ) — một cảnh báo/lỗi tầng 2 đứng từ ứng viên CŨ không còn
  // gắn với dữ liệu người dùng đang nhìn thấy sau khi đổi ô.
  blockRangeMissingStartNotice.value = false
  blockActionError.value = null
  // Ứng viên MỚI có thể không đủ Chương để so (`any_signal_participated === false`) — bộ lọc
  // "cần xem" đang bật không còn gì đúng đắn để lọc theo, tắt nó thay vì để trang trơ ra.
  if (chapterFilterActive.value && importPreviewSelectedChapters.value?.any_signal_participated !== true) {
    chapterFilterActive.value = false
  }
  // 🔴 THÊM (Story 6.10a) — con trỏ Chương GIỮ NGUYÊN qua một lượt đổi ứng viên (AC spec
  // 6.10a: "hiện Chương k, không nhảy về Chương 0"); chi tiết của Chương k > 0 phải dựng LẠI
  // với bảng mã MỚI — Chương 0 không cần (đọc thẳng `candidate.cleanup`/`.blocks` mới, đã đủ).
  if (chapterCursor.value !== 0) void loadImportPreviewChapterDetail(chapterCursor.value)
}

/**
 * Token của lượt gọi [`loadImportPreviewChapterDetail`] GẦN NHẤT — **THÊM (vòng rà đối
 * kháng bước 4, P3)**. TÁCH khỏi `sequence` (ô đó mang nghĩa "phiên xem trước": mở/huỷ/xác
 * nhận) vì hai lượt gọi chi tiết CHO CÙNG index (đổi ứng viên bảng mã hai lần liên tiếp, hoặc
 * một lượt `syncChapterCursorAfterBatchChange` xen vào giữa một lượt đổi ứng viên) không đổi
 * `sequence` — bản trước so `chapterCursor.value !== index`, thứ KHÔNG phân biệt được hai
 * lượt gọi cùng index, nên lượt trả về SAU CÙNG thắng bất kể nó cũ hơn.
 */
let chapterDetailRequestToken = 0

/**
 * Dựng lại chi tiết tầng 2/3 cho Chương thứ `index` — **Story 6.10a**, chỗ gọi sản phẩm là
 * [`moveImportPreviewChapterCursor`]/[`selectImportPreviewCandidate`] (đổi ứng viên khi con
 * trỏ khác 0)/[`syncChapterCursorAfterBatchChange`]. Chương 0 đọc THẲNG từ `candidate.cleanup`/
 * `.blocks` (đã có sẵn EAGER) — hàm này chỉ DỌN hai ô override, KHÔNG gọi Rust.
 *
 * 🔴 **CHỈ hoạt động trên đường URL** (`lastSubmittedFrom === 'urls'`) — lệnh
 * `preview_chapter_detail` phía Rust đọc `UrlImportItemsState`, không có nhánh cho đường
 * tệp/dán tay (`Blob` + `chapter_pattern`, có thể N > 1 Chương nhưng chi tiết Chương k > 0
 * CHƯA dựng ở story này — nợ MỚI, ghi ở `deferred-work.md`, không phải một sơ suất im lặng).
 *
 * 🔴 **SỬA (vòng rà đối kháng bước 4, P2) — lỗi/trạng thái CŨ phải DỌN chi tiết đang hiện.**
 * Bản trước `return` trên cả hai nhánh `result.error !== null`/`result.detail === null` mà
 * không đụng `chapterDetailCleanup`/`chapterDetailBlocks` — nhưng con trỏ đã dời sang `index`
 * TRƯỚC lượt gọi này, nên tầng 2/3 tiếp tục hiện chi tiết của Chương CŨ dưới nhãn "Chương
 * `index`" (kèm một dòng lỗi, nếu có). Rỗng CÓ LÝ DO, không phải nội dung sai — cùng nguyên
 * tắc mà nửa Rust (`display_window_for_chapter`/`chapter_detail_for_index`) đã theo (trả
 * `None` thay vì đoán).
 *
 * 🔵 **SỬA (vòng rà đối kháng bước 4, P4) — gửi `chapterPattern: null`, không còn
 * `chapterPatternWire()`.** Đường eager (`url_import_encoding_preview`, `project.rs`) truyền
 * `chapter_pattern: None` CỨNG cho MỌI ứng viên trên đường URL — `PipelineShape::Chapters`
 * luôn `already_chaptered = true` nên `Step::SplitChapters` bỏ qua tham số này VÔ ĐIỀU KIỆN
 * (`pipeline.rs::split_chapters_step`, nhánh `already_chaptered` return sớm). Gửi
 * `chapterPatternWire()` ở đây tạo ra hai đầu vào KHÁC NHAU cho Chương 0 (eager, `None`) và
 * Chương k (lazy, mẫu ĐANG GÕ) trên GIẤY — vô hại HÔM NAY vì tham số bị bỏ qua như nhau ở cả
 * hai, nhưng là đúng lớp sai lệch mà story này tồn tại để chặn nếu `split_chapters_step` đổi
 * hành vi sau này. Khớp NGUYÊN VĂN đường eager: `null`.
 */
async function loadImportPreviewChapterDetail(index: number): Promise<void> {
  chapterDetailRequestToken += 1
  const myToken = chapterDetailRequestToken
  chapterDetailError.value = null
  if (index === 0 && !urlChapterDetailEagerStale.value) {
    chapterDetailCleanup.value = null
    chapterDetailBlocks.value = null
    return
  }
  if (lastSubmittedFrom.value !== 'urls') return // giới hạn thật, xem doc-comment hàm này
  const encoding = selectedEncoding.value
  if (encoding === null) return

  const mySequence = sequence
  chapterDetailLoading.value = true
  try {
    const result = await previewChapterDetail(index, encoding, pendingSourceLang.value, null)
    // Một lượt mở/huỷ MỚI (sequence đổi) hoặc một lượt dựng chi tiết KHÁC (kể cả cho CÙNG
    // index — token đổi bất kể `chapterCursor` có đổi hay không) đã vượt mặt lượt này — kết
    // quả trễ không còn khớp bất kỳ thứ gì đang hiện.
    if (mySequence !== sequence || myToken !== chapterDetailRequestToken) return
    if (result.error !== null) {
      // P2 — dọn chi tiết ĐANG HIỆN (của Chương/ứng viên CŨ): rỗng có lý do, không phải nội
      // dung sai gắn nhãn Chương mới.
      chapterDetailCleanup.value = null
      chapterDetailBlocks.value = null
      chapterDetailError.value = result.error
      return
    }
    if (result.detail === null) {
      // P2 — cùng lý do trên: trạng thái CŨ (N vừa đổi dưới chân) — không đoán, không giữ lại
      // chi tiết của một Chương/ứng viên khác dưới nhãn "Chương index".
      chapterDetailCleanup.value = null
      chapterDetailBlocks.value = null
      return
    }
    chapterDetailCleanup.value = result.detail.cleanup
    chapterDetailBlocks.value = result.detail.blocks
  } finally {
    if (myToken === chapterDetailRequestToken) chapterDetailLoading.value = false
  }
}

/**
 * Trên đường URL, làm chi tiết Chương ĐANG HIỆN mới lại sau một lượt CRUD luật làm sạch hoặc
 * sửa mẫu phân tách — kể cả Chương 0 (đặt [`urlChapterDetailEagerStale`], rồi tái dùng CHÍNH
 * [`loadImportPreviewChapterDetail`] mà `⌥←`/`⌥→` đã dùng cho Chương k > 0). Mẫu phân tách
 * không có tác dụng thật trên đường này (xem doc-comment [`loadImportPreviewChapterDetail`]
 * về `chapter_pattern: null`), nhưng luật làm sạch thì có — gọi lại vẫn đúng cho cả hai chỗ
 * gọi mà không cần phân biệt.
 */
async function reloadUrlImportChapterOnScreen(): Promise<void> {
  if (!urlChapterDetailEagerStale.value) {
    chapterDetailBlocks.value = importPreviewSelectedBlocks.value
    chapterDetailCleanup.value = importPreviewSelectedCleanup.value
  }
  urlChapterDetailEagerStale.value = true
  await loadImportPreviewChapterDetail(chapterCursor.value)
}

/**
 * Dời con trỏ Chương — `direction` `+1` (`⌥→`) hoặc `-1` (`⌥←`). **Dừng ở hai đầu, KHÔNG cuộn
 * vòng** (§Never spec 6.10a) — không kêu, không lời gọi IPC. No-op khi lớp phủ đã đóng hoặc
 * một lượt dựng chi tiết KHÁC đang bay (chặn chồng lệnh — lớp phòng thủ THỨ HAI, cạnh guard
 * `event.repeat` ở tầng `.vue`).
 *
 * 🔴 **No-op ngoài đường URL, kể cả khi N > 1** (đường tệp/dán tay + mẫu phân tách CÓ THỂ
 * tách ra N > 1 Chương — tầng 4 vẫn hiện tóm tắt đủ N). Chi tiết Chương k > 0 của hình dạng
 * đó CHƯA dựng ở story này ([`loadImportPreviewChapterDetail`] chỉ gọi Rust trên đường URL) —
 * dời con trỏ ở đây sẽ làm tầng 2/3 hiện RỖNG thay vì Chương 0 đã biết, một hồi quy TỆ HƠN
 * "chưa dựng". An toàn duy nhất: giữ con trỏ đứng yên ở 0, cùng tinh thần I/O Matrix spec
 * 6.10a hàng "N = 1 — con trỏ tồn tại nhưng không đi đâu được", tổng quát hoá cho MỌI N trên
 * đường này. Nợ MỚI (mở rộng chi tiết lazy sang đường tệp/dán tay), ghi ở `deferred-work.md`.
 */
function moveImportPreviewChapterCursor(direction: 1 | -1): void {
  if (!overlayOpen.value) return
  if (lastSubmittedFrom.value !== 'urls') return
  if (chapterDetailLoading.value) return
  const chapters = importPreviewSelectedChapters.value
  if (chapters === null || chapters.chapter_count === 0) return
  const next = chapterCursor.value + direction
  if (next < 0 || next >= chapters.chapter_count) return
  chapterCursor.value = next
  void loadImportPreviewChapterDetail(next)
}

/** `⌥→` — handler của `import.preview.chapter_next`. */
export function nextImportPreviewChapter(): void {
  moveImportPreviewChapterCursor(1)
}

/** `⌥←` — handler của `import.preview.chapter_prev`. */
export function prevImportPreviewChapter(): void {
  moveImportPreviewChapterCursor(-1)
}

/**
 * `⌥W` — handler của `import.preview.chapter_filter_toggle` (Story 6.10). Bật/tắt bộ lọc
 * "cần xem" — state HIỂN THỊ THUẦN, 0 lời gọi IPC (Rust đã cấp sẵn `needs_review` cho MỌI
 * Chương lúc tải xem trước). No-op khi lớp phủ đã đóng (I/O Matrix: "Không thao tác nào của
 * màn nhập xảy ra").
 *
 * TẮT một bộ lọc đang bật LUÔN được phép. BẬT bị chặn khi `needs_review_count === 0` (I/O
 * Matrix: "Bộ lọc không bật... Không kêu, không ném") — tầng hiển thị (`ImportPreviewOverlay.vue`)
 * tự nói ra *"không có Chương nào cần xem"* bằng cách ĐỌC LẠI đúng con số này, không qua một
 * cờ lỗi riêng.
 *
 * 🔴 **SỬA (vòng rà đối kháng bước 4, 2026-09-08) — BẬT cũng bị chặn khi `!any_signal_participated`.**
 * `needs_review_count > 0` KHÔNG đủ để BẬT an toàn: link hỏng CỘNG vào con số đó bất kể hàng
 * rào có tồn tại hay không (§Always spec 6.10 — "kể cả vế link hỏng"). Ca thật: dán 4 link,
 * 1 hỏng ⇒ 3 Chương thật, dưới bốn giá trị đo được ⇒ KHÔNG hàng rào nào tồn tại
 * (`any_signal_participated === false`) ⇒ 0 Chương `needs_review`, nhưng `needs_review_count
 * === 1` (từ link hỏng) khiến điều kiện CŨ cho BẬT. Bật xong: tầng 4 RỖNG HẲN (không Chương
 * nào `needs_review`) VÀ chip biến mất luôn (`ImportPreviewOverlay.vue` thay cả khối bằng dòng
 * "chưa đủ Chương để so" khi `!any_signal_participated`) — người dùng mất trạng thái, mất lối
 * tắt. Điều kiện chặn BẬT giờ đọc CẢ hai cờ Rust đã cấp sẵn, cùng khuôn no-op đã có (không
 * kêu, không ném).
 */
export function toggleImportPreviewChapterFilter(): void {
  if (!overlayOpen.value) return
  if (chapterFilterActive.value) {
    chapterFilterActive.value = false
    return
  }
  const chapters = importPreviewSelectedChapters.value
  if (chapters === null || chapters.needs_review_count === 0 || !chapters.any_signal_participated) return
  chapterFilterActive.value = true
  // Chương đang chọn (con trỏ) vừa bị lọc khỏi DOM (nó SẠCH) — dời con trỏ tới Chương CẦN XEM
  // đầu tiên (I/O Matrix: "Con trỏ dời tới Chương cần xem đầu tiên"). `loadImportPreviewChapterDetail`
  // tự no-op ngoài đường URL (xem doc-comment của nó) — gọi vô điều kiện ở đây an toàn.
  //
  // 🔴 `tsconfig.json` không bật `noUncheckedIndexedAccess` — so trực tiếp `chapterCursor`
  // với `.length` (đúng khuôn `toggleImportPreviewBlockKept`) thay vì đọc `[index]` rồi so
  // `undefined` (kiểu tĩnh coi phép so đó luôn sai).
  const currentIsClean =
    chapterCursor.value >= 0 &&
    chapterCursor.value < chapters.chapters.length &&
    !chapters.chapters[chapterCursor.value].needs_review
  if (currentIsClean) {
    const firstNeedsReview = chapters.chapters.findIndex((c) => c.needs_review)
    if (firstNeedsReview !== -1) {
      chapterCursor.value = firstNeedsReview
      void loadImportPreviewChapterDetail(firstNeedsReview)
    }
  }
}

/**
 * Giữ con trỏ Chương trong phạm vi hợp lệ SAU một lượt dựng lại xem trước đường URL HOẶC
 * đường TỆP (tải lại/bỏ một mục, đặt/gỡ override tầng 2, hoặc — Story 6.6b — bất kỳ lượt dựng
 * lại nào của [`applyFileImportBatch`]) — số Chương có thể đổi dưới chân con trỏ. Chỉ số
 * VƯỢT QUÁ bị KẸP về Chương CUỐI (danh sách rỗng ⇒ về 0) — luôn dựng lại chi tiết cho vị trí
 * cuối cùng, kể cả khi vị trí không đổi (dữ liệu bảng mã/khối phía dưới có thể đã đổi).
 *
 * 🔵 **SỬA 2026-09-15 (Story 6.6b) — đổi tên từ `syncChapterCursorAfterUrlBatch`.** Hàm này tự
 * nó luôn thuần đọc [`importPreviewSelectedChapters`] (không có gì "chỉ URL" trong thân nó) —
 * tên cũ chỉ phản ánh chỗ gọi ĐẦU TIÊN của nó, và đường TỆP nay cần đúng cơ chế này.
 */
function syncChapterCursorAfterBatchChange(): void {
  const chapters = importPreviewSelectedChapters.value
  const count = chapters?.chapter_count ?? 0
  if (count === 0) {
    chapterCursor.value = 0
    chapterDetailCleanup.value = null
    chapterDetailBlocks.value = null
    chapterDetailError.value = null
    return
  }
  if (chapterCursor.value >= count) chapterCursor.value = count - 1
  void loadImportPreviewChapterDetail(chapterCursor.value)
}

/** Mẫu phân tách Chương hiện hành, dạng dây — chuỗi rỗng (hoặc CHỈ khoảng trắng) ⇒ `null`
 * (không mẫu, no-op, N = 1). Chỗ gọi DUY NHẤT khi cần gửi tham số `chapterPattern` cho một
 * trong ba lệnh IPC.
 *
 * 🔴 **SỬA (vòng rà đối kháng 3, mục 5) — gác bằng `.trim()`, không `.length` trần.** Bản
 * trước chỉ kiểm `length === 0`, nên một ô CHỈ CÓ khoảng trắng bị gửi đi như một mẫu literal
 * THẬT (một mẫu vô nghĩa với người dùng, nhưng vẫn hợp lệ ở tầng dây) — lệch với chính hai ô
 * luật làm sạch (`onAddCleanupRule`/`onSaveEditCleanupRule` ở `.vue`), vốn gác bằng
 * `.trim() === ''`. Giá trị GỬI ĐI vẫn NGUYÊN VĂN (`chapterPatternText.value`, không trim) —
 * `.trim()` chỉ dùng để XÉT rỗng, cùng quy ước hai ô luật làm sạch (khoảng trắng ĐẦU/CUỐI một
 * mẫu literal thật có thể có nghĩa, ví dụ `"Chuong "`). */
function chapterPatternWire(): ChapterPatternInput | null {
  if (chapterPatternText.value.trim().length === 0) return null
  return { pattern: chapterPatternText.value, kind: chapterPatternKind.value }
}

/**
 * Lõi DÙNG CHUNG của mọi lượt "tải lại xem trước bằng ĐÚNG nguồn đang treo", nhánh DÁN VĂN
 * BẢN — **THÊM (Story 6.5, mở rộng Story 6.6)**. Gửi lại `chapterPatternWire()` HIỆN HÀNH ở
 * MỌI lượt gọi (dù do một lượt CRUD luật làm sạch hay một lượt sửa mẫu kích hoạt) — hai tầng
 * không trôi khỏi nhau: sửa luật không được âm thầm làm rớt mẫu đang gõ, và ngược lại. `null`
 * khi chưa mở lượt xem trước nào, hoặc khi nguồn đang mở KHÔNG phải văn bản dán tay (không có
 * gì để tải lại theo đường này).
 *
 * 🔵 **SỬA 2026-09-15 (Story 6.6b) — hết còn xử lý nhánh `'file'`.** `previewImportEncodingFromFile`
 * nay trả [`FileImportBatchResult`] (`items[]` cộng một `encoding_preview` CÓ THỂ `null`) —
 * một hình dạng KHÁC `ImportEncodingPreviewResult` trần mà hàm này giả định, cùng lý do nhánh
 * `'urls'` đã tách riêng từ Story 6.7. [`runFileImportPreviewReload`] ngay dưới là đường dành
 * cho `'file'`, hai chỗ gọi ([`reloadImportPreviewAfterRuleChange`]/
 * [`reloadImportPreviewAfterChapterPatternChange`]) thử đường đó TRƯỚC.
 */
async function runImportPreviewReload(): Promise<{ result: ImportEncodingPreviewResult; mySequence: number } | null> {
  const from = lastSubmittedFrom.value
  if (from === null) return null // chưa mở lượt xem trước nào — không có gì để tải lại

  // 🔴 **THÊM (Story 6.7)** — nhánh URL KHÔNG có một lệnh "tải lại xem trước, giữ nguyên byte
  // đã tải" (thân hàm dưới đây chỉ biết `previewImportEncodingFromText` — hàm nhận lại
  // NGUYÊN VĂN dán tay; URL không có "nguyên văn" kiểu đó, N link đã tải sống trong
  // `UrlImportItemsState` phía Rust). Một lượt CRUD luật làm sạch hay sửa mẫu phân tách trong
  // lúc xem một lượt URL vì thế KHÔNG dựng lại xem trước — GIỚI HẠN THẬT, ghi ra thay vì giả
  // vờ nó hoạt động: người dùng sửa luật làm sạch trong khi màn URL đang mở sẽ không thấy khối
  // làm sạch cập nhật cho tới lượt xác nhận thật (luật vẫn được NẠP LẠI đúng lúc xác nhận,
  // `confirm_import_with_encoding` luôn đọc luật NGAY LÚC XÁC NHẬN — chỉ riêng BẢN XEM TRƯỚC
  // không tự làm mới).
  if (from === 'urls' || from === 'file') return null

  sequence += 1
  const mySequence = sequence
  const pattern = chapterPatternWire()

  const result = await previewImportEncodingFromText(
    pendingText.value ?? '',
    pendingSourceLang.value,
    pattern,
    // **THÊM (Story 6.7b)** — gửi lại NGUYÊN VẸN, xem doc-comment [`pendingDestinationWorkId`]:
    // bỏ sót tham số này ở một lượt tải lại làm Rust âm thầm đưa đích về Tác phẩm mới.
    pendingDestinationWorkId.value,
  )
  return { result, mySequence }
}

/**
 * Lõi DÙNG CHUNG của mọi lượt "tải lại xem trước bằng ĐÚNG nguồn đang treo", nhánh TỆP —
 * **THÊM (Story 6.6b)**. Cùng khuôn [`runImportPreviewReload`] (bump `sequence` MỘT LẦN, gửi
 * lại `chapterPatternWire()` hiện hành), khác Ở HÌNH DẠNG TRẢ VỀ — `previewImportEncodingFromFile`
 * trả một [`FileImportBatchResult`], không một `ImportEncodingPreviewResult` trần, nên chỗ gọi
 * cần đọc CẢ `items[]` (để cập nhật [`fileImportItems`]) lẫn `encoding_preview`. `null` khi
 * `lastSubmittedFrom !== 'file'` — không có gì để tải lại theo đường này.
 */
async function runFileImportPreviewReload(): Promise<
  { batch: FileImportBatchWire | null; error: IpcError | null; mySequence: number } | null
> {
  if (lastSubmittedFrom.value !== 'file') return null

  sequence += 1
  const mySequence = sequence
  const pattern = chapterPatternWire()
  const result = await previewImportEncodingFromFile(
    pendingPaths.value,
    pendingSourceLang.value,
    pattern,
    // **THÊM (Story 6.7b)** — cùng lý do dòng tương ứng ở `runImportPreviewReload`.
    pendingDestinationWorkId.value,
  )
  return { batch: result.batch, error: result.error, mySequence }
}

/**
 * Áp dụng một [`FileImportBatchWire`] MỚI dựng (từ [`openImportPreviewFromFile`] hoặc
 * [`runFileImportPreviewReload`]) vào state — cùng khuôn [`applyUrlImportBatch`]. Cố giữ
 * nguyên ứng viên đang chọn nếu nó vẫn còn trong dải mới; `encoding_preview === null` (còn
 * mục hỏng) KHÔNG lật `status` sang lỗi — lớp phủ vẫn `'loaded'`, chỉ `preview`/`selectedEncoding`
 * về `null` (§Decisions spec 6.6b: điều kiện ĐỦ để khoá xác nhận, không phải một trạng thái
 * lỗi hạ tầng).
 */
function applyFileImportBatch(batch: FileImportBatchWire): void {
  const keepEncoding = selectedEncoding.value
  fileImportItems.value = batch.items
  blockRangeMissingStartNotice.value = false
  if (batch.encoding_preview === null) {
    preview.value = null
    selectedEncoding.value = null
    syncChapterCursorAfterBatchChange()
    status.value = 'loaded'
    loadError.value = null
    return
  }
  adoptPreviewSourceLang(batch.encoding_preview)
  preview.value = batch.encoding_preview
  selectedEncoding.value = batch.encoding_preview.candidates.some((c) => c.encoding === keepEncoding)
    ? keepEncoding
    : batch.encoding_preview.selected_encoding
  syncChapterCursorAfterBatchChange()
  status.value = 'loaded'
  loadError.value = null
}

/**
 * Bỏ MỘT tệp ở vị trí `index` khỏi danh sách đang mở — **THÊM (Story 6.6b)**.
 *
 * 🔴 **Không một lệnh Rust riêng — khác [`removeImportPreviewUrlItem`].** §Decisions spec
 * 6.6b: *"Removal needs no new command: drop the path from paths and call the same preview
 * wire again, because a file can be re-read"* — đường URL cần một lệnh riêng
 * (`remove_url_import_item`) vì byte HTML đã tải KHÔNG được phép tải lại (cấm re-fetch); một
 * tệp cục bộ thì luôn đọc lại được, nên hàm này chỉ đơn giản gọi LẠI
 * [`previewImportEncodingFromFile`] (cùng lệnh IPC, cùng `preview_import_encoding_from_file`)
 * với `pendingPaths` đã bỏ ĐÚNG một đường dẫn.
 */
export async function removeImportPreviewFileItem(index: number): Promise<void> {
  if (confirming.value || fileImportBusy.value || lastSubmittedFrom.value !== 'file') return
  const current = pendingPaths.value
  if (index < 0 || index >= current.length) return
  const next = [...current.slice(0, index), ...current.slice(index + 1)]

  fileImportBusy.value = true
  sequence += 1
  const mySequence = sequence
  try {
    const result = await previewImportEncodingFromFile(
      next,
      pendingSourceLang.value,
      chapterPatternWire(),
      // **THÊM (Story 6.7b)** — cùng lý do `runFileImportPreviewReload`.
      pendingDestinationWorkId.value,
    )
    if (mySequence !== sequence) return // một lượt mở/huỷ/tải lại MỚI đã vượt mặt lượt này
    // 🔴 SỬA 2026-09-16 (phản biện) — `pendingPaths.value = next` KHÔNG còn đứng TRƯỚC hai
    // nhánh lỗi ngay dưới. Đứng trước đó làm `pendingPaths` (nguồn mà lượt gọi KẾ TIẾP —
    // xác nhận, hoặc một lượt bỏ khác — đọc) ngắn hơn NGAY LẬP TỨC dù `fileImportItems`/
    // `preview` vẫn còn hiện batch CŨ (lượt gọi vừa trượt không viết gì vào hai ref đó): bỏ
    // tệp CUỐI CÙNG gửi `paths = []` ⇒ `import_files` trả `EmptyFileList` ⇒ `preview.value`
    // vẫn khác `null` (còn nguyên batch cũ) ⇒ xác nhận ghi ĐÚNG tệp người dùng vừa bỏ; một
    // lượt bỏ THỨ HAI cũng đọc sai chỉ số vì `pendingPaths`/`fileImportItems` đã lệch nhau.
    // Chỉ gán khi lượt gọi THÀNH CÔNG THẬT SỰ (dưới `result.batch === null` một dòng) — đúng
    // lúc `fileImportItems`/`preview` cũng đổi CÙNG LÚC qua `applyFileImportBatch`.
    if (result.error !== null) {
      fileImportError.value = result.error
      return
    }
    if (result.batch === null) return
    pendingPaths.value = next
    fileImportError.value = null
    applyFileImportBatch(result.batch)
    // Story 6.15 — bỏ một mục dời chỉ số của mọi mục đứng sau nó; cùng lý do
    // `removeImportPreviewUrlItem` ngay trên dọn draft xuất xứ.
    chapterOriginDrafts.value = {}
  } finally {
    fileImportBusy.value = false
  }
}

/**
 * Dựng lại xem trước SAU MỘT LƯỢT CRUD LUẬT LÀM SẠCH — chỗ gọi sản phẩm DUY NHẤT là bốn hàm
 * CRUD luật ngay dưới. Khác `openWith`: KHÔNG đổi
 * `lastSubmittedFrom`/`pendingName`/`pendingSourceLang`/`pendingGenre` (đây là một lượt TẢI
 * LẠI, không phải một lượt MỞ mới), và cố giữ nguyên ứng viên đang chọn nếu nó vẫn còn trong
 * dải mới.
 */
async function reloadImportPreviewAfterRuleChange(): Promise<void> {
  // Một lượt tải lại (dù do THÊM/SỬA/BẬT-TẮT nào gọi tới) làm tan mọi "chờ xác nhận xoá" còn
  // đứng trên MỘT hàng khác — danh sách sắp được dựng lại từ đầu, một khoá cũ trỏ vào một
  // luật có thể đã đổi hình dạng không nên tiếp tục hiện "bấm lại để xoá thật".
  cleanupDeletePendingKey.value = null

  if (lastSubmittedFrom.value === 'urls') {
    await reloadUrlImportChapterOnScreen()
    return
  }

  // **THÊM (Story 6.6b)** — thử đường TỆP trước, cùng thứ tự mà
  // [`reloadImportPreviewAfterChapterPatternChange`] theo.
  //
  // 🔴 **Gác BẰNG MỘT PHÉP KIỂM ĐỒNG BỘ, không bằng `await runFileImportPreviewReload()` rồi
  // đọc `null`.** `await` LUÔN nhường ít nhất một tick vi-mô cho bộ đệm sự kiện — kể cả khi
  // await một `Promise` ĐÃ GIẢI QUYẾT SẴN (`runFileImportPreviewReload` trả `null` ngay lập
  // tức cho `lastSubmittedFrom !== 'file'`, nhưng đó VẪN là một `async function`, và `await`
  // trên nó vẫn tốn một tick). Với nhánh `'text'`, tick thừa đó chen VÀO GIỮA lúc
  // `setImportPreviewChapterPattern`/CRUD luật gọi hàm này và lúc [`runImportPreviewReload`]
  // thật sự GỌI `previewImportEncodingFromText(...)` — phá đúng bất biến mà
  // `importPreviewChapters.test.ts::"một @change thứ hai đến trong lúc lượt đầu còn bay ĐƯỢC
  // XẾP HÀNG"` khoá: lời gọi IPC đầu tiên phải xảy ra ĐỒNG BỘ (cùng vi-tác vụ) với lượt gọi
  // hàm cấp cao, để một `expect(...).toHaveBeenCalledTimes(1)` ngay sau đó, KHÔNG `await`,
  // vẫn thấy đúng. `lastSubmittedFrom.value === 'file'` là một phép đọc THUẦN, 0 tick.
  if (lastSubmittedFrom.value === 'file') {
    const fileOutcome = await runFileImportPreviewReload()
    if (fileOutcome === null) return // vô hại — chỉ chạm khi `lastSubmittedFrom` đổi GIỮA hai dòng, bất khả trong JS đơn luồng
    if (fileOutcome.mySequence !== sequence) return
    if (fileOutcome.error !== null) {
      if (fileOutcome.error.code === CHAPTER_PATTERN_INVALID_CODE) {
        chapterPatternError.value = fileOutcome.error
        return
      }
      status.value = 'error'
      loadError.value = fileOutcome.error
      return
    }
    chapterPatternError.value = null
    if (fileOutcome.batch === null) {
      status.value = 'ipc_unavailable'
      loadError.value = null
      return
    }
    applyFileImportBatch(fileOutcome.batch)
    return
  }

  const keepEncoding = selectedEncoding.value
  const outcome = await runImportPreviewReload()
  if (outcome === null) return
  const { result, mySequence } = outcome
  if (mySequence !== sequence) return // một lượt mở/huỷ/tải lại MỚI đã vượt mặt lượt này

  if (result.error !== null) {
    if (result.error.code === CHAPTER_PATTERN_INVALID_CODE) {
      // 🔴 SỬA (vòng rà đối kháng 3, mục 2) — xem doc-comment [`CHAPTER_PATTERN_INVALID_CODE`].
      // Lỗi này là CỦA Ô MẪU, không phải của luật làm sạch vừa đổi — không được lật
      // `status`/`preview` vì một nguyên nhân KHÁC tầng.
      chapterPatternError.value = result.error
      return
    }
    status.value = 'error'
    loadError.value = result.error
    return
  }
  // Một lượt tải lại THÀNH CÔNG (dù mẫu phân tách hiện hành có hay không) chứng minh mẫu
  // ĐANG GỬI biên dịch được — một `chapterPatternError` cũ (nếu còn từ một lượt sửa mẫu
  // trước) đã hết hiệu lực, cùng logic thành công của [`reloadImportPreviewAfterChapterPatternChange`].
  chapterPatternError.value = null
  if (result.preview === null) {
    status.value = 'ipc_unavailable'
    loadError.value = null
    return
  }

  preview.value = result.preview
  selectedEncoding.value = result.preview.candidates.some((c) => c.encoding === keepEncoding)
    ? keepEncoding
    : result.preview.selected_encoding
  status.value = 'loaded'
  loadError.value = null
}

/**
 * Dựng lại xem trước SAU MỘT LƯỢT SỬA MẪU PHÂN TÁCH — **THÊM (Story 6.6)**, chỗ gọi sản
 * phẩm DUY NHẤT là [`setImportPreviewChapterPattern`] ngay dưới. Tái dùng ĐÚNG đường
 * [`runImportPreviewReload`] mà luật làm sạch đã dùng (§Design Notes spec 6.6: *"'Cập nhật
 * ngay' ĐÃ có cơ chế, đừng dựng cái thứ hai"*) — chỉ khác Ở CÁCH XỬ LÝ LỖI: một mẫu regex
 * không biên dịch được phải GIỮ NGUYÊN kết quả CŨ (§I/O Matrix spec 6.6), nên nhánh lỗi ở
 * đây KHÔNG đụng `status`/`loadError`/`preview` — chỉ báo lỗi RIÊNG qua `chapterPatternError`.
 */
async function reloadImportPreviewAfterChapterPatternChange(): Promise<void> {
  if (lastSubmittedFrom.value === 'urls') {
    await reloadUrlImportChapterOnScreen()
    return
  }

  // **THÊM (Story 6.6b)** — cùng thứ tự thử đường TỆP trước, cùng gác ĐỒNG BỘ (không phải
  // `await runFileImportPreviewReload()` rồi đọc `null`) mà [`reloadImportPreviewAfterRuleChange`]
  // theo — xem doc-comment CHI TIẾT ở đó cho lý do một tick vi-mô thừa phá vỡ đối chứng
  // "lời gọi IPC đầu tiên đồng bộ" của `importPreviewChapters.test.ts`.
  if (lastSubmittedFrom.value === 'file') {
    const fileOutcome = await runFileImportPreviewReload()
    if (fileOutcome === null) return
    if (fileOutcome.mySequence !== sequence) return
    if (fileOutcome.error !== null) {
      // 🔴 KHÔNG đụng `status`/`loadError`/`preview` — xem doc-comment hàm này.
      chapterPatternError.value = fileOutcome.error
      return
    }
    chapterPatternError.value = null
    if (fileOutcome.batch === null) {
      status.value = 'ipc_unavailable'
      loadError.value = null
      return
    }
    applyFileImportBatch(fileOutcome.batch)
    return
  }

  const keepEncoding = selectedEncoding.value
  const outcome = await runImportPreviewReload()
  if (outcome === null) return
  const { result, mySequence } = outcome
  if (mySequence !== sequence) return

  if (result.error !== null) {
    // 🔴 KHÔNG đụng `status`/`loadError`/`preview` — xem doc-comment hàm này.
    chapterPatternError.value = result.error
    return
  }
  chapterPatternError.value = null
  if (result.preview === null) {
    status.value = 'ipc_unavailable'
    loadError.value = null
    return
  }

  preview.value = result.preview
  selectedEncoding.value = result.preview.candidates.some((c) => c.encoding === keepEncoding)
    ? keepEncoding
    : result.preview.selected_encoding
  status.value = 'loaded'
  loadError.value = null
}

/** Lượt gõ CUỐI CÙNG đến trong khi một lượt sửa mẫu KHÁC còn đang bay — **THÊM (vòng rà đối
 * kháng 3, mục 4)**. `null` khi không có gì đang chờ. Chỉ giữ lượt CUỐI: một lượt trung gian
 * (nếu có ba lượt @change dồn lại trong lúc lượt đầu bay) bị GHI ĐÈ có chủ ý — chỉ giá trị
 * SAU CÙNG có ý nghĩa gửi lên Rust, cùng khuôn "vé `sequence`" mà module này dùng khắp nơi để
 * bỏ qua kết quả CŨ hơn. */
let pendingChapterPatternEdit: { text: string; kind: ChapterPatternKindWire } | null = null

/**
 * Sửa mẫu phân tách Chương — lệnh `import.preview.set_chapter_pattern` (`@change` của ô
 * nhập/chọn kind, KHÔNG `@click`, AD-34). Đúng MỘT vòng IPC khi giá trị THẬT SỰ đổi — một
 * lượt `@change` không đổi gì (ví dụ blur không sửa gì) không gọi Rust lần nào.
 *
 * 🔴 **SỬA (vòng rà đối kháng 3, mục 4) — một lượt `@change` đến trong lúc lượt trước còn bay
 * KHÔNG còn bị nuốt im lặng.** Bản trước `return` sớm khi `chapterPatternSending`, không ghi
 * gì lại — ô nhập và trạng thái đã cam kết (`chapterPatternText`) trôi khỏi nhau vĩnh viễn
 * nếu lượt đó không bao giờ được gõ lại. Từ bản này, một lượt đến trong lúc đang bay được XẾP
 * HÀNG vào [`pendingChapterPatternEdit`] (đè lượt cũ nếu có) và tự chạy lại NGAY sau khi lượt
 * đang bay xong (`finally` bên dưới) — không cần một `@change` khác kích hoạt.
 */
export async function setImportPreviewChapterPattern(
  text: string,
  kind: ChapterPatternKindWire,
): Promise<void> {
  if (confirming.value) return
  if (chapterPatternSending.value) {
    pendingChapterPatternEdit = { text, kind }
    return
  }

  const changed = text !== chapterPatternText.value || kind !== chapterPatternKind.value
  chapterPatternText.value = text
  chapterPatternKind.value = kind
  if (changed) {
    chapterPatternSending.value = true
    try {
      await reloadImportPreviewAfterChapterPatternChange()
    } finally {
      chapterPatternSending.value = false
    }
  }

  // Một lượt gõ MỚI đã xếp hàng trong lúc lượt này (nếu `changed`) còn bay — chạy nó NGAY,
  // đúng MỘT lượt đệ quy mỗi lần (một lượt thứ ba xếp chồng trong lúc lượt NÀY chạy sẽ được
  // xử lý bởi CHÍNH lượt đệ quy này, không phải ở đây).
  if (pendingChapterPatternEdit !== null) {
    const next = pendingChapterPatternEdit
    pendingChapterPatternEdit = null
    await setImportPreviewChapterPattern(next.text, next.kind)
  }
}

/**
 * Bốn hành động CRUD luật làm sạch — mỗi hành động là một lượt GHI THẬT (§Always spec 6.5)
 * rồi dựng lại xem trước qua [`reloadImportPreviewAfterRuleChange`]. Chặn trong lúc
 * `confirming` (cùng lý do [`selectImportPreviewCandidate`]) — không sửa luật trong khi một
 * lượt xác nhận đang bay — **cộng** cờ "đang gửi" RIÊNG của CHÍNH hành động đó (vòng rà
 * 2026-09-06: bốn cờ tách biệt, không còn mượn `confirming` làm lớp chặn tái vào DUY NHẤT —
 * xem doc-comment [`cleanupAdding`]).
 */
export async function addImportPreviewCleanupRule(
  tier: CleanupRuleTierWire,
  pattern: string,
  kind: CleanupRuleKindWire,
): Promise<void> {
  if (confirming.value || cleanupAdding.value) return
  cleanupAdding.value = true
  try {
    const result = await cleanupAddRule(tier, pattern, kind)
    cleanupActionError.value = result.error
    if (result.error === null) await reloadImportPreviewAfterRuleChange()
  } finally {
    cleanupAdding.value = false
  }
}

export async function editImportPreviewCleanupRule(
  tier: CleanupRuleTierWire,
  id: number,
  pattern: string,
  kind: CleanupRuleKindWire,
): Promise<void> {
  if (confirming.value || cleanupSavingEdit.value) return
  cleanupSavingEdit.value = true
  try {
    const result = await cleanupEditRule(tier, id, pattern, kind)
    cleanupActionError.value = result.error
    if (result.error === null) await reloadImportPreviewAfterRuleChange()
  } finally {
    cleanupSavingEdit.value = false
  }
}

function cleanupRuleKey(tier: CleanupRuleTierWire, id: number): string {
  return `${tier}:${id}`
}

/**
 * Xoá luật `(tier, id)` — **HAI NHỊP** (vòng rà 2026-09-06, khuôn
 * `glossaryManageState.ts::deleteGlossaryManageEntry`): xoá một luật người dùng tự soạn
 * KHÔNG HOÀN TÁC ĐƯỢC, nên nhịp MỘT (khoá `(tier, id)` chưa khớp
 * [`cleanupDeletePendingKey`]) chỉ đổi trạng thái sang "chờ xác nhận" — **0** lời gọi IPC.
 * Nhịp HAI (gọi LẠI với ĐÚNG `(tier, id)` đó) mới ghi thật. Gọi với một `(tier, id)` KHÁC ở
 * nhịp một của luật đó (đổi ý, chọn xoá hàng khác) làm khoá cũ tan — cùng hành vi
 * `deletePendingKey` (một ref, không phải một tập).
 */
export async function deleteImportPreviewCleanupRule(tier: CleanupRuleTierWire, id: number): Promise<void> {
  if (confirming.value || cleanupDeleting.value) return
  const key = cleanupRuleKey(tier, id)
  if (cleanupDeletePendingKey.value !== key) {
    // Nhịp MỘT — chỉ đổi trạng thái, KHÔNG một lượt IPC nào (§Always spec 6.5 áp dụng cho
    // GHI thật; đây chưa phải một lượt ghi).
    cleanupDeletePendingKey.value = key
    cleanupActionError.value = null
    return
  }

  // Nhịp HAI — xác nhận: ghi thật. Tan khoá TRƯỚC khi gọi IPC (cùng lý do
  // `deleteGlossaryManageEntry`: một lượt tải lại/lỗi giữa chừng không được để lại một khoá
  // "chờ xác nhận" mồ côi trỏ vào một luật ĐÃ xoá hoặc đã đổi hình dạng).
  cleanupDeletePendingKey.value = null
  cleanupDeleting.value = true
  try {
    const result = await cleanupDeleteRule(tier, id)
    cleanupActionError.value = result.error
    if (result.error === null) await reloadImportPreviewAfterRuleChange()
  } finally {
    cleanupDeleting.value = false
  }
}

/** Tan trạng thái "chờ xác nhận xoá" mà KHÔNG xoá gì — gọi khi bắt đầu sửa một luật (đổi ý
 * sang một hành động khác trên cùng danh sách). */
export function cancelImportPreviewCleanupDeletePending(): void {
  cleanupDeletePendingKey.value = null
}

export async function toggleImportPreviewCleanupRule(
  tier: CleanupRuleTierWire,
  id: number,
  enabled: boolean,
): Promise<void> {
  if (confirming.value || cleanupToggling.value) return
  cleanupToggling.value = true
  try {
    const result = await cleanupSetEnabled(tier, id, enabled)
    cleanupActionError.value = result.error
    if (result.error === null) await reloadImportPreviewAfterRuleChange()
  } finally {
    cleanupToggling.value = false
  }
}

/**
 * Xác nhận — lệnh `import.preview.confirm`. Thành công ⇒ đóng lớp phủ (Tác phẩm đã ghi).
 * Trượt ⇒ hiện lỗi, lớp phủ Ở LẠI MỞ, ô đang chờ phía Rust GIỮ NGUYÊN — chọn ứng viên khác
 * rồi xác nhận lại không đòi đọc nguồn lần hai (`commands::project::confirm_import_with_encoding`).
 *
 * 🔴 **SỬA (vòng rà đối kháng 3, mục 3) — chặn khi `chapterPatternSending` còn bay.** Tham số
 * gửi đi ([`chapterPatternWire`]) đọc TRỰC TIẾP `chapterPatternText`/`chapterPatternKind` —
 * cùng ô mà một lượt tải lại mẫu ĐANG BAY có thể đang đọc ĐỂ GỬI một giá trị KHÁC. Không chặn
 * ở đây, `create_work` có thể ghi bằng một mẫu MỚI HƠN mẫu của chính bản xem trước đang hiện
 * trên màn hình — phá thẳng AC "xem trước và xác nhận trùng nhau từng byte". Cùng lý do
 * `confirming` đã chặn bốn hành động CRUD luật làm sạch phía trên.
 *
 * 🔵 **SỬA (Story 6.10a) — gác bằng [`importPreviewCanConfirm`] (vị từ GHI), KHÔNG còn
 * `preview.value === null` trần.** Xem doc-comment computed đó: trên đường URL, `preview`
 * nay có thể khác `null` dù còn mục hỏng (vị từ XEM đã đổi) — gác bằng nó ở đây sẽ cho một
 * lượt xác nhận ĐI QUA tầng state trong khi Rust vẫn từ chối (`no_pending_source`, đúng
 * nhưng TRỄ một vòng IPC), và trên màn hình nút xác nhận phải đọc ĐÚNG cùng vị từ này.
 */
export async function confirmImportPreview(): Promise<{ created: CreatedWork | null; error: IpcError | null }> {
  if (
    confirming.value ||
    chapterPatternSending.value ||
    !importPreviewCanConfirm.value ||
    selectedEncoding.value === null ||
    // 🔴 SỬA 2026-09-16 (phản biện) — `removeImportPreviewFileItem` đã chặn CHÍNH NÓ khi
    // `confirming` (chiều "xác nhận rồi mới bỏ" đã đóng), nhưng chiều NGƯỢC LẠI hở: một lượt
    // xác nhận bấm ĐÚNG lúc một lượt bỏ tệp đang bay đọc một Ô ĐANG CHỜ mà chính lượt bỏ đó
    // sắp CẤT ĐÈ hoặc DỌN (tuỳ thành/bại) — cùng lớp cửa đua mà `importPreviewUrlImportBusy`
    // đã đóng cho đường URL (xem P5, `ImportPreviewOverlay.vue`), chỉ khác chưa có cho đường
    // TỆP.
    fileImportBusy.value
  ) {
    return { created: null, error: null }
  }

  confirming.value = true
  confirmError.value = null
  imageDownloadCancelling.value = false
  urlImportImageProgress.value = null
  const mySequence = sequence
  const encoding = selectedEncoding.value

  const result = await withImportProgressListener(
    URL_IMPORT_IMAGE_PROGRESS_EVENT,
    (e) => {
      urlImportImageProgress.value = e
    },
    () =>
      confirmImportWithEncoding(pendingName.value, pendingSourceLang.value, pendingGenre.value, encoding, chapterPatternWire()),
  )
  urlImportImageProgress.value = null
  imageDownloadCancelling.value = false
  if (mySequence !== sequence) return { created: null, error: null }

  confirming.value = false
  if (result.error !== null) {
    confirmError.value = result.error
    return { created: null, error: result.error }
  }

  // 🔴 SỬA (vòng rà đối kháng 2, mục 8) — bản trước CHỈ đóng lớp phủ (`overlayOpen = false`)
  // ở nhánh thành công, để nguyên `preview`/`selectedEncoding`/`pendingName`/… — state BẨN
  // của lượt VỪA XONG sống tiếp trong bộ nhớ module cho tới lượt `openWith()` KẾ TIẾP (thứ
  // ghi đè `preview.value` mới). Giữa hai thời điểm đó, bất kỳ code nào đọc
  // `importPreview`/`importPreviewSelectedCandidate` (kể cả để debug, kể cả một computed
  // khác lỡ không canh `importPreviewIsOpen`) thấy dữ liệu của Tác phẩm VỪA TẠO dù lớp phủ
  // đã đóng. Dọn ngay tại đây — GIỮ NGUYÊN `lastSubmittedFrom` (đọc SAU bởi
  // `libraryImport.ts::finishImportSubmission`, xem doc-comment của ô đó) và không đụng
  // `sequence` (đã khớp `mySequence`, không cần một số hiệu mới).
  overlayOpen.value = false
  status.value = 'unknown'
  loadError.value = null
  preview.value = null
  selectedEncoding.value = null
  confirmError.value = null
  pendingName.value = ''
  pendingSourceLang.value = ''
  pendingSourceLangAuto.value = false
  pendingGenre.value = ''
  stripForcedOpen.value = false
  pendingText.value = null
  pendingPaths.value = []
  cleanupActionError.value = null
  cleanupAdding.value = false
  cleanupSavingEdit.value = false
  cleanupDeleting.value = false
  cleanupToggling.value = false
  cleanupDeletePendingKey.value = null
  chapterPatternText.value = ''
  chapterPatternKind.value = 'literal'
  chapterPatternSending.value = false
  chapterPatternError.value = null
  pendingChapterPatternEdit = null
  fileImportItems.value = []
  fileImportBusy.value = false
  fileImportError.value = null
  urlImportItems.value = []
  domainLogDomainCount.value = 0
  urlImportDuplicatesDropped.value = 0
  urlImportBusy.value = false
  urlImportError.value = null
  // Story 6.15 — cùng kỷ luật "reset CHỈ SAU KHI Ok" mà `ChapterOriginOverridesState` phía
  // Rust đã theo (`wire::confirm_import_with_encoding`): draft CLIENT sống qua mọi lượt
  // trượt (thử lại một ứng viên khác không mất chữ đã gõ), chỉ dọn khi đã ghi THÀNH CÔNG.
  chapterOriginDrafts.value = {}
  chapterOriginError.value = null
  return { created: result.created, error: null }
}

/**
 * Huỷ pha tải ảnh của lượt xác nhận ĐANG BAY — Chương và ảnh ĐÃ tải giữ nguyên, chỉ ảnh CÒN
 * LẠI trong hàng đợi bị bỏ (`wire::cancel_image_download`, bơm `ImageDownloadGeneration`).
 * No-op khi không có lượt xác nhận nào đang bay, hoặc đã bấm huỷ rồi.
 */
export function cancelImportPreviewImageDownload(): void {
  if (!confirming.value || imageDownloadCancelling.value) return
  imageDownloadCancelling.value = true
  void cancelImageDownload()
}

/**
 * Huỷ — lệnh `import.preview.cancel`. **0** lượt gọi Rust: đóng lớp phủ và xoá TOÀN BỘ
 * state (bao gồm `preview`/`selectedEncoding`, nguồn đang chờ ở tầng giao diện) qua
 * [`resetImportPreview`] — điều kiện DUY NHẤT để hàng ma trận I/O "huỷ rồi xác nhận ⇒ 0 Tác
 * phẩm được tạo" đúng (xem doc-comment đầu tệp).
 *
 * 🔴 **NO-OP TRONG LÚC `confirming` (vòng rà đối kháng 2, mục 4) — Tác phẩm MỒ CÔI.** Trước
 * bản vá: huỷ TRONG LÚC một lượt `confirmImportPreview()` đang bay bump `sequence`, nên khi
 * lượt Rust đó về, `mySequence !== sequence` làm nó trả `{created: null, error: null}` — vô
 * hình với `main.ts` (không `finishImportSubmission` nào chạy, panel không reset). NHƯNG
 * phía Rust đã chạy XONG `create_work` + `reindex_library` + `replace_open_work` TRƯỚC đó:
 * `.atproj` nằm trên đĩa thật, `OpenWorkState` đã trỏ vào nó, và giao diện không biết gì —
 * panel vẫn phục vụ Tác phẩm CŨ trong khi Rust đã âm thầm mở một Tác phẩm MỚI.
 *
 * Chặn Ở ĐÂY (hàm mà CẢ HAI đường bấm — nút đóng lẫn `Esc` — cùng đi qua) đóng cửa sổ đua
 * TRIỆT ĐỂ, không phụ thuộc `:disabled`/guard ở tầng `.vue` (những thứ có thể sai lệch khỏi
 * lúc CHÍNH XÁC async đang bay). `ImportPreviewOverlay.vue` disable nút VÀ chặn `Esc` bằng
 * `importPreviewConfirming` như một chỉ báo thị giác — lớp phòng thủ THỨ HAI, không phải lớp
 * duy nhất.
 */
export function cancelImportPreview(): void {
  if (confirming.value) return
  resetImportPreview()
}

/** Re-runs the preview with a manual language; reverts the label if the rebuild fails. */
export async function setImportPreviewSourceLang(lang: 'zh' | 'en'): Promise<void> {
  if (confirming.value || opening.value || preview.value === null) return
  if (pendingDestinationWorkId.value !== null) return
  if (pendingSourceLang.value === lang && !pendingSourceLangAuto.value) return
  const previousLang = pendingSourceLang.value
  const previousAuto = pendingSourceLangAuto.value
  pendingSourceLang.value = lang
  pendingSourceLangAuto.value = false

  if (lastSubmittedFrom.value === 'urls') {
    sequence += 1
    const mySequence = sequence
    urlImportBusy.value = true
    try {
      const result = await rebuildUrlImportPreview(lang)
      if (mySequence !== sequence) return
      if (result.error !== null || result.batch === null) {
        pendingSourceLang.value = previousLang
        pendingSourceLangAuto.value = previousAuto
        if (result.error !== null) urlImportError.value = result.error
        return
      }
      urlImportError.value = null
      applyUrlImportBatch(result.batch)
    } finally {
      urlImportBusy.value = false
    }
    return
  }
  const before = preview.value
  await reloadImportPreviewAfterRuleChange()
  if (preview.value === before) {
    pendingSourceLang.value = previousLang
    pendingSourceLangAuto.value = previousAuto
  }
}

/**
 * Vứt toàn bộ state của lớp phủ — `check:panel-refs` đòi mọi ô nhớ cấp module có một đường
 * `reset*()`. Chỗ gọi sản phẩm DUY NHẤT là [`cancelImportPreview`] — cùng khuôn
 * `resetGlossaryImport` (một hàm nuốt-mọi-thứ dùng lại được cho cả "huỷ" lẫn dọn dẹp module
 * khi cần).
 */
export function resetImportPreview(): void {
  resetImportPreviewQuickBatch()
  sequence += 1
  undetectableLangError = null
  glossaryEstimateToken += 1
  if (glossaryEstimateTimer !== null) clearTimeout(glossaryEstimateTimer)
  glossaryEstimateTimer = null
  if (glossaryEstimate.value.kind === 'running') void cancelImportGlossaryEstimate()
  glossaryEstimate.value = { kind: 'idle' }
  // P3 (vòng rà đối kháng bước 4) — vô hiệu hoá mọi lượt gọi `loadImportPreviewChapterDetail`
  // ĐANG BAY, cùng lý do `sequence += 1` ngay trên (một lượt huỷ/mở MỚI làm mọi kết quả trễ
  // hết còn khớp bất kỳ thứ gì đang hiện).
  chapterDetailRequestToken += 1
  overlayOpen.value = false
  status.value = 'unknown'
  loadError.value = null
  preview.value = null
  selectedEncoding.value = null
  confirming.value = false
  confirmError.value = null
  opening.value = false
  urlImportPageProgress.value = null
  urlImportImageProgress.value = null
  imageDownloadCancelling.value = false
  pendingName.value = ''
  pendingSourceLang.value = ''
  pendingSourceLangAuto.value = false
  pendingGenre.value = ''
  // **THÊM (Story 6.7b)** — 48ᵗʰ ô, cùng khuôn ba ô trên: quét bằng `resetImportPreview()`
  // như `check:panel-refs` đòi cho mọi ô nhớ cấp module mới.
  pendingDestinationWorkId.value = null
  stripForcedOpen.value = false
  lastSubmittedFrom.value = null
  pendingText.value = null
  pendingPaths.value = []
  cleanupActionError.value = null
  cleanupAdding.value = false
  cleanupSavingEdit.value = false
  cleanupDeleting.value = false
  cleanupToggling.value = false
  cleanupDeletePendingKey.value = null
  chapterPatternText.value = ''
  chapterPatternKind.value = 'literal'
  chapterPatternSending.value = false
  chapterPatternError.value = null
  pendingChapterPatternEdit = null
  fileImportItems.value = []
  fileImportBusy.value = false
  fileImportError.value = null
  urlImportItems.value = []
  domainLogDomainCount.value = 0
  urlImportDuplicatesDropped.value = 0
  urlImportBusy.value = false
  urlImportError.value = null
  blockFocusedIndex.value = 0
  blockRangeStart.value = null
  bandHeaderFocused.value = false
  bandOpenIndices.value = new Set()
  lingeringDroppedIndex.value = null
  blockRangeMissingStartNotice.value = false
  blockToggling.value = false
  blockRangeConfirming.value = false
  blockActionError.value = null
  jumpToCleanupRulesSignal.value = 0
  openPickerSignal.value = 0
  chapterCursor.value = 0
  chapterFilterActive.value = false
  chapterDetailCleanup.value = null
  chapterDetailBlocks.value = null
  chapterDetailLoading.value = false
  chapterDetailError.value = null
  urlChapterDetailEagerStale.value = false
  chapterOriginDrafts.value = {}
  chapterOriginError.value = null
  docxSource.value = false
  docxSwitchBusy.value = false
  docxSwitchError.value = null
}

export function importPreviewDocxCarry(): DocxCarry | null {
  if (!docxSource.value || pendingPaths.value.length !== 1) return null
  return {
    name: pendingName.value,
    sourceLang: pendingSourceLang.value,
    genre: pendingGenre.value,
    destinationWorkId: pendingDestinationWorkId.value,
    path: pendingPaths.value[0],
    chapterPattern: chapterPatternWire(),
  }
}

export function setImportPreviewDocxSwitch(busy: boolean, error: IpcError | null): void {
  docxSwitchBusy.value = busy
  docxSwitchError.value = error
}
