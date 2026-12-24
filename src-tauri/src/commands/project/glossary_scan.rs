//! Glossary candidate scan after an import, and the user-triggered rescan of the open Work.
//!
//! It lives under `commands`, not in `core::glossary`: it drives a background thread through
//! `AppHandle` and re-checks `OpenWorkState`, while `core::glossary::scan` stays free of both.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, PoisonError};

use super::{OpenWork, OpenWorkState};
use crate::core::i18n::IpcError;
use crate::core::store::Store;

/// Sự kiện phát SAU một lượt quét khi nhập — Story 3.5. Cặp số `(inserted, skipped)`, KỂ
/// CẢ khi cả hai là 0 (§Boundaries: *"Mọi số đếm báo ra, kể cả 0"* — một Chương rỗng vẫn
/// bắn sự kiện, phân biệt được với *"quét chưa chạy"*).
///
/// ⚠️ `#[serde(rename_all = ...)]` KHÔNG đặt — cùng luật với mọi struct qua biên IPC. Frontend
/// không nghe sự kiện này; bảng chờ hỏi [`open_work_scan_unfinished`] lúc mở.
#[derive(Debug, Clone, serde::Serialize)]
pub struct GlossaryImportScanEvent {
    pub chapter_id: i64,
    pub inserted: i64,
    pub skipped: i64,
    /// `completed`, `dictionary_inconclusive`, or `scan_failed`. A cancelled worker still
    /// emits nothing; `scan_failed` is only for the six genuine infrastructure branches
    /// (segment read, `app_config` read, missing `global.db`, filter/enqueue, write).
    pub outcome: &'static str,
}

/// Tên sự kiện trên dây — khuôn `EXIT_FLUSH_EVENT` (`lib.rs:161`).
pub const GLOSSARY_IMPORT_SCAN_EVENT: &str = "aura://glossary-import-scan-completed";
const IMPORT_SCAN_COMPLETED: &str = "completed";
const IMPORT_SCAN_DICTIONARY_INCONCLUSIVE: &str = "dictionary_inconclusive";
const IMPORT_SCAN_FAILED: &str = "scan_failed";

/// Generation huỷ lượt quét cũ khi một import mới thay Tác phẩm đang mở.
///
/// Clone chỉ clone `Arc`, nên worker và vỏ IPC đọc cùng một bộ đếm. Không `Arc<Store>`:
/// generation chỉ chở một số, còn mọi quyền ghi vẫn được lấy lại từ `OpenWorkState` theo
/// `work_id` ngay trước enqueue.
#[derive(Debug, Clone, Default)]
pub struct ImportScanGeneration(Arc<AtomicU64>);

impl ImportScanGeneration {
    pub(super) fn next(&self) -> u64 {
        self.0.fetch_add(1, Ordering::AcqRel).wrapping_add(1)
    }

    pub(super) fn is_current(&self, generation: u64) -> bool {
        self.0.load(Ordering::Acquire) == generation
    }
}

/// Ánh xạ DUY NHẤT từ kết quả lookup nhiều lớp sang ba trạng thái mà lượt scan hiểu.
/// Worker và unit test cùng gọi hàm này; không test một closure bool chép lại quyết định.
pub(super) fn dictionary_probe_from_grouped(
    grouped: &crate::core::dict::GroupedLookup,
) -> crate::core::glossary::DictionaryProbe {
    if !grouped.skipped.is_empty() {
        crate::core::glossary::DictionaryProbe::Inconclusive
    } else if !grouped.groups.is_empty() || !grouped.hidden_sources.is_empty() {
        crate::core::glossary::DictionaryProbe::Known
    } else if !grouped.truncated_layers.is_empty() {
        // Trần cấp-layer có thể đã cắt mất một hit mà `groups`/`hidden_sources` không còn
        // chứng minh được. Gọi nó là `Missing` sẽ biến dữ liệu bị cắt trang thành ứng viên
        // giả; chỉ một lượt không chạm trần mới được kết luận dứt khoát là thiếu.
        crate::core::glossary::DictionaryProbe::Inconclusive
    } else {
        crate::core::glossary::DictionaryProbe::Missing
    }
}

/// Payload duy nhất cho nhánh từ điển không kết luận. Tách constructor khỏi `emit` để
/// hình dạng dây (outcome và cả hai số 0) được khóa bằng serialization test mà không phải
/// dựng một `AppHandle` giả.
pub(super) fn dictionary_inconclusive_event(chapter_id: i64) -> GlossaryImportScanEvent {
    GlossaryImportScanEvent {
        chapter_id,
        inserted: 0,
        skipped: 0,
        outcome: IMPORT_SCAN_DICTIONARY_INCONCLUSIVE,
    }
}

/// Same shape as [`dictionary_inconclusive_event`]: kept separate from `emit` so the wire
/// shape is testable without an `AppHandle`.
pub(super) fn scan_failed_event(chapter_id: i64) -> GlossaryImportScanEvent {
    GlossaryImportScanEvent {
        chapter_id,
        inserted: 0,
        skipped: 0,
        outcome: IMPORT_SCAN_FAILED,
    }
}

/// The one place all six infrastructure-failure branches of [`spawn_import_scan`] emit
/// `scan_failed`, so they can't drift from each other. Swallows its own emit failure —
/// already on an error path, so a second error here only goes to `stderr`.
fn emit_import_scan_failed<R: tauri::Runtime>(app: &tauri::AppHandle<R>, chapter_id: i64) {
    use tauri::Emitter as _;
    if let Err(err) = app.emit(GLOSSARY_IMPORT_SCAN_EVENT, scan_failed_event(chapter_id)) {
        eprintln!("glossary[import_scan] phat su kien that bai: {err}");
    }
}

/// Pulled out of `spawn_import_scan`'s thread closure so the threshold read and its use in
/// `scan_candidates_controlled` are testable together without a background thread or an
/// `AppHandle`; `config` comes in as a plain parameter instead of `app.try_state`.
pub(super) fn scan_with_configured_threshold(
    config: &crate::core::scope::GlobalConfig,
    segments: &[&str],
    lang: crate::core::matching::MatchLang,
    probe_dictionary: &mut dyn FnMut(&str) -> crate::core::glossary::DictionaryProbe,
    is_cancelled: &mut dyn FnMut() -> bool,
) -> crate::core::glossary::ScanOutcome {
    let threshold = config.glossary_scan_threshold();
    crate::core::glossary::scan_candidates_controlled(
        segments,
        lang,
        threshold,
        crate::core::glossary::COMMON_SURNAMES,
        probe_dictionary,
        is_cancelled,
    )
}

/// Quyết định DUY NHẤT ngay sau thuật toán thuần. Chỉ `Enqueue` mang candidates xuống
/// đường ghi; `DictionaryInconclusive` chỉ cho phép phát outcome chẩn đoán, còn stale/
/// cancelled dừng tuyệt đối — không write và không completed event.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ImportScanNextStep {
    Enqueue(Vec<crate::core::glossary::ScanCandidate>),
    EmitDictionaryInconclusive,
    Stop,
}

pub(super) fn import_scan_next_step(
    outcome: crate::core::glossary::ScanOutcome,
    is_current: bool,
) -> ImportScanNextStep {
    if !is_current {
        return ImportScanNextStep::Stop;
    }
    match outcome {
        crate::core::glossary::ScanOutcome::Completed(candidates) => {
            ImportScanNextStep::Enqueue(candidates)
        }
        crate::core::glossary::ScanOutcome::DictionaryInconclusive => {
            ImportScanNextStep::EmitDictionaryInconclusive
        }
        crate::core::glossary::ScanOutcome::Cancelled => ImportScanNextStep::Stop,
    }
}

/// Import đã commit là sự thật không đảo ngược. Worker scan là hậu xử lý best-effort;
/// seam `spawn` tối thiểu làm lỗi `thread::Builder::spawn` kiểm được mà không tìm cách
/// ép hệ điều hành cạn tài nguyên trong test.
pub(super) fn keep_committed_import_when_scan_spawn_fails<T>(
    committed: T,
    spawn: impl FnOnce() -> std::io::Result<()>,
) -> T {
    if let Err(err) = spawn() {
        eprintln!("glossary[import_scan] tao worker that bai sau khi import da commit: {err}");
    }
    committed
}

/// Đọc `source_text` của mọi segment CÒN SỐNG (`retired_at IS NULL`) của Chương
/// `chapter_id`, theo `ord` — đúng ranh giới câu mà Story 2.1 đã tách LÚC NHẬP (§Boundaries
/// của story: *"không tự đoán lại"*).
pub(super) fn read_chapter_segment_texts(
    store: &Store,
    chapter_id: i64,
) -> Result<Vec<String>, crate::core::store::StoreError> {
    store.read(move |conn: crate::core::store::ReadHandle<'_>| {
        let mut stmt = conn.prepare(
            "SELECT source_text FROM segment WHERE chapter_id = ?1 AND retired_at IS NULL \
             ORDER BY ord, id",
        )?;
        let mut rows = stmt.query([chapter_id])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(row.get::<_, String>(0)?);
        }
        Ok(out)
    })
}

/// **Hàm thuần** — đơn vị QUYẾT ĐỊNH đi tiếp hay dừng, tách khỏi vỏ `AppHandle`/
/// `std::thread` để `tests/**`/`#[cfg(test)]` gọi được TRỰC TIẾP, không cần webview và
/// không cần một luồng nền nào. Đây chính là hàm mà `spawn_import_scan` gọi ở CẢ HAI lần
/// khoá — cùng một quyết định, không hai bản chép tay có thể trôi khỏi nhau.
///
/// Trả `Some(&open.store)` khi và chỉ khi có một Tác phẩm đang mở VÀ nó vẫn là ĐÚNG Tác
/// phẩm đã chốt `work_id` lúc `spawn_import_scan` bắt đầu. `None` ⇒ dừng LẶNG LẼ — đúng
/// I/O Matrix *"Kho đóng giữa lượt quét ⇒ luồng nền kết thúc lặng lẽ, không panic"*, mở
/// rộng cho ca "Tác phẩm đổi" (`OpenWorkState` vẫn `Some` nhưng trỏ một Tác phẩm KHÁC —
/// cùng lớp nguyên nhân: `open`/`work_id` không còn khớp nhau, chỉ khác `open` là `None`
/// hay `Some(sai)`).
pub(super) fn guarded_open_store<'a>(
    open: Option<&'a OpenWork>,
    work_id: &str,
) -> Option<&'a Store> {
    let open = open?;
    if open.meta.work_id != work_id {
        return None;
    }
    Some(&open.store)
}

/// Khoá `OpenWorkState` đúng một vùng ngắn: xác nhận `work_id`, lọc hai tầng và enqueue;
/// vé trả ra ngoài vùng khoá để caller chờ writer mà không chặn lệnh đổi/đóng Tác phẩm.
/// `is_current` được hỏi ngay trước enqueue để generation cũ không xếp một lượt ghi mới.
pub(super) fn filter_and_enqueue_current_import_scan(
    work_state: &OpenWorkState,
    work_id: &str,
    chapter_id: i64,
    global: &Store,
    candidates: &mut Vec<crate::core::glossary::ScanCandidate>,
    is_current: &dyn Fn() -> bool,
) -> Result<
    Option<crate::core::glossary::ImportScanWriteTicket>,
    crate::core::glossary::GlossaryError,
> {
    let guard = work_state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(open) = guard.as_ref() else {
        return Ok(None);
    };
    let Some(store) = guarded_open_store(Some(open), work_id) else {
        return Ok(None);
    };

    let skipped_by_scope = crate::core::glossary::filter_import_scan_candidates_by_scope(
        &open.scope,
        global,
        store,
        candidates,
    )?;
    if !is_current() {
        return Ok(None);
    }
    let ticket = crate::core::glossary::enqueue_import_scan_candidates(
        store,
        Some(chapter_id),
        candidates,
        skipped_by_scope,
    )?;
    Ok(Some(ticket))
}

/// **Hàm thuần** — cùng lý do [`guarded_open_store`]: tách quyết định ra khỏi thân
/// `spawn_import_scan` để `#[cfg(test)]` gọi được trực tiếp.
///
/// 🔴 **VÁ 2026-08-22 (rà ba lớp) — bản trước NUỐT ca `DictLayers` chưa được quản lý.**
/// `layers_state.as_deref().unwrap_or(&empty_layers)` gộp HAI trạng thái khác hẳn nhau vào
/// một nhánh im lặng: ① `DictLayers` đã quản lý nhưng RỖNG (0 lớp từ điển gắn — trạng thái
/// BÌNH THƯỜNG có tên, AD-25, `src-tauri/resources/dict/` rỗng trong git) và ② `DictLayers`
/// CHƯA TỪNG được `app.manage(...)` (lỗi cấu hình `setup()` — không nên xảy ra, nhưng
/// `lib.rs` luôn `app.manage` một tập lớp dù RỖNG, nên `None` ở đây chỉ có nghĩa là bước đó
/// chưa chạy). Trộn hai ca thành một khiến ca ② — thứ đáng báo — không khác gì ca ① — thứ
/// bình thường: `is_known` luôn `false`, bộ lọc "không có trong từ điển nhúng" vô hiệu HOÀN
/// TOÀN, và bảng chờ ngập từ điển mà không một dòng chẩn đoán nào — đúng ca bàn đo bàn giao
/// đã chạy phải (`DictLayers::empty()`, 969 ứng viên). Sửa: tách hai ca ra, cùng khuôn
/// nhánh `Store` thiếu ngay trên (`eprintln!` rồi dừng) — CHỈ ca ② mới `eprintln!`/dừng; ca
/// ① (đã quản lý, rỗng) đi tiếp lặng lẽ, đúng bản chất "trạng thái bình thường" của nó.
///
/// 🔵 **MỞ PHẠM VI 2026-08-26 (cụm F)** — `pub(crate)`, dùng CHUNG cho
/// `commands::glossary::wire::{glossary_marks_for_chapter, glossary_pending_candidates}`
/// (`glossary.rs` ghi *"THÊM 2026-08-24"* và tái lập ĐÚNG anti-pattern này bằng
/// `unwrap_or(&empty_layers)`, hai ngày SAU khi nó bị gọi tên ở đây). Tham số `surface` mới
/// là nguyên nhân duy nhất khiến hàm không còn "thuần một tham số": chẩn đoán phải nêu đúng
/// bề mặt đang gọi (`import_scan` / `marks_for_chapter` / `pending_candidates`), không in
/// cứng `[import_scan]` cho một chỗ gọi khác hẳn.
pub(crate) fn guarded_dict_layers<'a>(
    layers: Option<&'a crate::core::dict::DictLayers>,
    surface: &str,
) -> Option<&'a crate::core::dict::DictLayers> {
    if layers.is_none() {
        eprintln!(
            "glossary[{surface}] DictLayers chua duoc quan ly -- bo qua (chay tiep se lam is_known LUON false, vo hieu hoan toan bo loc tu dien)"
        );
    }
    layers
}

/// Chạy lượt quét Glossary cho TOÀN BỘ `chapter_ids` của Tác phẩm `work_id`, trên một
/// `std::thread` RIÊNG — spawn TỪ `wire::create_work_from_text`/`wire::create_work_from_file`/
/// `wire::confirm_import_with_encoding` (cả nhánh Tác phẩm MỚI lẫn nhánh APPEND), **SAU** khi
/// `replace_open_work` đã đặt `OpenWork` vào state (tức sau khi transaction nhập đã commit —
/// spawn TRƯỚC đó là quét những Chương chưa tồn tại).
///
/// 🔴 **MỘT generation cho CẢ LÔ, không một generation mỗi Chương.** [`ImportScanGeneration`]
/// là một bộ đếm DUY NHẤT toàn ứng dụng: gọi `.next()` một lần nữa sẽ làm generation TRƯỚC ĐÓ
/// hết hiện hành ngay lập tức. Gọi hàm này N lần (một lần mỗi Chương) cho một lượt nhập N
/// Chương sẽ tự huỷ (N-1) lượt quét đầu của CHÍNH lượt nhập đó. Một lời gọi hàm này ⇒ một
/// `.next()` ⇒ một luồng quét nguyên vẹn toàn bộ danh sách.
///
/// `config`/`layers`/`disabled`/`lang` được nạp ĐÚNG MỘT LẦN cho cả lô, không phải mỗi Chương —
/// chúng không đổi giữa chừng một lượt quét, và nạp lại `app_config` từ `global.db` N lần chỉ
/// để đọc cùng một giá trị là chi phí nhân N vô ích.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 KHOÁ `OpenWorkState` HAI LẦN NGẮN MỖI CHƯƠNG, KHÔNG MỘT LẦN DÀI SUỐT CẢ LÔ
/// ─────────────────────────────────────────────────────────────────────────────
/// Giữ khoá mutex của `OpenWorkState` suốt pha quét (có thể tới vài giây trên một Chương lớn,
/// nhân lên qua N Chương) sẽ chặn MỌI lệnh khác cần đọc `OpenWorkState` — kể cả `read_open_chapter`
/// mà frontend gọi ngay sau khi tạo Tác phẩm để mở Chương trong Editor. [`run_one_chapter_import_scan`]
/// khoá ĐÚNG HAI lần MỖI Chương, ngắn: một lần để đọc segment (rồi nhả khoá TRƯỚC khi chạy thuật
/// toán quét, tốn CPU nhất), một lần để ghi lô (rồi nhả ngay) — vòng lặp dưới đây gọi lại nó cho
/// từng `chapter_id`, nên tổng thời gian giữ khoá tại một thời điểm bất kỳ vẫn chỉ là MỘT Chương,
/// không phải cả N. Cả hai lần khoá đều gọi ĐÚNG một hàm quyết định — [`guarded_open_store`] —
/// đối chiếu `work_id` với giá trị đã chốt lúc spawn: Tác phẩm đổi giữa hai lần khoá (một lượt
/// tạo Tác phẩm MỚI trong lúc lượt quét của Tác phẩm CŨ còn đang chạy) làm luồng nền kết thúc
/// LẶNG LẼ, không ghi vào kho SAI Tác phẩm — cùng I/O Matrix *"Kho đóng giữa lượt quét ⇒ kết
/// thúc lặng lẽ, không panic"*, mở rộng cho ca "Tác phẩm đổi". `current()` được hỏi lại ở ĐẦU
/// mỗi vòng lặp Chương — một Tác phẩm đổi/đóng giữa lô dừng các Chương CÒN LẠI ngay, không quét
/// nốt phần dở trên một Tác phẩm đã không còn là Tác phẩm lúc spawn.
///
/// 🔴 **Không `unwrap()`/`expect()` nào trên đường này** — `panic = "abort"` giết cả tiến
/// trình (AGENTS.md), và một luồng nền là chỗ tệ nhất để việc đó xảy ra: không ai đang chờ
/// kết quả của nó để thấy màn hình treo, người dùng chỉ thấy ứng dụng biến mất.
pub(super) fn spawn_import_scan<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    work_id: String,
    chapter_ids: Vec<i64>,
    source_lang: String,
) -> std::io::Result<()> {
    use tauri::Manager as _;

    let Some(generation_state) = app.try_state::<ImportScanGeneration>() else {
        eprintln!("glossary[import_scan] generation state chua duoc quan ly -- bo qua luot quet");
        for &chapter_id in &chapter_ids {
            emit_import_scan_failed(&app, chapter_id);
        }
        return Ok(());
    };
    let generation_state = generation_state.inner().clone();
    let generation = generation_state.next();

    std::thread::Builder::new()
        .name(format!("aura-import-scan-{generation}"))
        .spawn(move || {
            let current = || generation_state.is_current(generation);
            if !current() {
                return;
            }

            let Some(global) = app.try_state::<Store>() else {
                eprintln!("glossary[import_scan] global.db chua duoc quan ly -- bo qua luot quet");
                for &chapter_id in &chapter_ids {
                    emit_import_scan_failed(&app, chapter_id);
                }
                return;
            };
            let config = match crate::core::scope::load_global_config(&global) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("glossary[import_scan] doc app_config that bai: {err}");
                    for &chapter_id in &chapter_ids {
                        emit_import_scan_failed(&app, chapter_id);
                    }
                    return;
                }
            };
            let disabled = config.disabled_source_codes();

            let layers_state = app.try_state::<crate::core::dict::DictLayers>();
            let Some(layers): Option<&crate::core::dict::DictLayers> =
                guarded_dict_layers(layers_state.as_deref(), "import_scan")
            else {
                return;
            };

            let lang = crate::core::glossary::match_lang_for_source_lang(&source_lang);

            for chapter_id in chapter_ids {
                if !current() {
                    return;
                }
                run_one_chapter_import_scan(
                    &app, &work_id, chapter_id, &global, &config, &disabled, layers, lang, &current,
                );
            }
        })
        .map(|_| ())
}

fn probe_term_in_layers(
    layers: &crate::core::dict::DictLayers,
    disabled: &std::collections::BTreeSet<String>,
    term: &str,
) -> crate::core::glossary::DictionaryProbe {
    let result = crate::core::dict::lookup_grouped(
        layers,
        term,
        crate::core::dict::LookupMode::Exact,
        1,
        disabled,
    );
    dictionary_probe_from_grouped(&result)
}

/// Thân của MỘT Chương trong vòng lặp [`spawn_import_scan`] — tách ra để hàm cha chỉ còn việc
/// nạp một lần những gì KHÔNG đổi giữa các Chương (`config`/`disabled`/`layers`/`lang`) rồi lặp.
/// Nhận `&tauri::AppHandle` (không `move` sở hữu) vì được gọi LẶP LẠI trong cùng một luồng.
#[expect(
    clippy::too_many_arguments,
    reason = "each parameter is an independent import option; a parameter struct would only rename the list"
)]
fn run_one_chapter_import_scan<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    work_id: &str,
    chapter_id: i64,
    global: &Store,
    config: &crate::core::scope::GlobalConfig,
    disabled: &std::collections::BTreeSet<String>,
    layers: &crate::core::dict::DictLayers,
    lang: crate::core::matching::MatchLang,
    current: &dyn Fn() -> bool,
) {
    use tauri::{Emitter as _, Manager as _};

    let segments: Vec<String> = {
        let Some(work_state) = app.try_state::<OpenWorkState>() else {
            return;
        };
        let guard = work_state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(store) = guarded_open_store(guard.as_ref(), work_id) else {
            return;
        };
        match read_chapter_segment_texts(store, chapter_id) {
            Ok(rows) => rows,
            Err(err) => {
                eprintln!("glossary[import_scan] doc segment that bai: {err}");
                emit_import_scan_failed(app, chapter_id);
                return;
            }
        }
    };

    let segment_refs: Vec<&str> = segments.iter().map(String::as_str).collect();
    // `skipped` mang CẢ layer hỏng lúc mở lẫn lúc lookup. Một kết quả rỗng kèm
    // `skipped` là KHÔNG KẾT LUẬN, không phải “term không có”.
    let mut probe_dictionary = |term: &str| probe_term_in_layers(layers, disabled, term);
    let mut is_cancelled = || !current();
    let scan_outcome = scan_with_configured_threshold(
        config,
        &segment_refs,
        lang,
        &mut probe_dictionary,
        &mut is_cancelled,
    );

    let mut candidates = match import_scan_next_step(scan_outcome, current()) {
        ImportScanNextStep::Enqueue(candidates) => candidates,
        ImportScanNextStep::Stop => return,
        ImportScanNextStep::EmitDictionaryInconclusive => {
            if let Err(err) = app.emit(
                GLOSSARY_IMPORT_SCAN_EVENT,
                dictionary_inconclusive_event(chapter_id),
            ) {
                eprintln!("glossary[import_scan] phat su kien that bai: {err}");
            }
            return;
        }
    };

    // Chỉ ENQUEUE diễn ra dưới mutex. `ticket.wait()` nằm ngoài khối, nên một
    // writer chậm không giữ `OpenWorkState` qua giao dịch.
    let ticket = {
        let Some(work_state) = app.try_state::<OpenWorkState>() else {
            return;
        };
        match filter_and_enqueue_current_import_scan(
            &work_state,
            work_id,
            chapter_id,
            global,
            &mut candidates,
            current,
        ) {
            Ok(Some(ticket)) => ticket,
            Ok(None) => return,
            Err(err) => {
                eprintln!("glossary[import_scan] loc/xep lo that bai: {err}");
                emit_import_scan_failed(app, chapter_id);
                return;
            }
        }
    };

    let (inserted, skipped) = match ticket.wait() {
        Ok(counts) => counts,
        Err(err) => {
            eprintln!("glossary[import_scan] ghi lo that bai: {err}");
            emit_import_scan_failed(app, chapter_id);
            return;
        }
    };
    if !current() {
        return;
    }

    if let Err(err) = app.emit(
        GLOSSARY_IMPORT_SCAN_EVENT,
        GlossaryImportScanEvent {
            chapter_id,
            inserted,
            skipped,
            outcome: IMPORT_SCAN_COMPLETED,
        },
    ) {
        eprintln!("glossary[import_scan] phat su kien that bai: {err}");
    }
}

/// Result of [`rescan_open_work_glossary`]. `outcome` is `completed`, `dictionary_inconclusive`
/// or `cancelled`; only `completed` writes anything.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct GlossaryRescanResult {
    pub inserted: i64,
    pub removed: i64,
    pub outcome: &'static str,
}

const RESCAN_CANCELLED: &str = "cancelled";

pub(crate) fn rescan_dictionary_inconclusive() -> GlossaryRescanResult {
    rescan_without_writes(IMPORT_SCAN_DICTIONARY_INCONCLUSIVE)
}

fn rescan_without_writes(outcome: &'static str) -> GlossaryRescanResult {
    GlossaryRescanResult {
        inserted: 0,
        removed: 0,
        outcome,
    }
}

/// Scans every Chapter of the open Work with the current rules, then replaces the undecided
/// import-scan candidates with what the scan produced. Nothing is written unless every
/// Chapter scanned to completion, so a failing dictionary layer never empties the queue.
///
/// # Errors
/// No Work open, or a store read/write failure.
pub fn rescan_open_work_glossary(
    work_state: &OpenWorkState,
    global: &Store,
    layers: &crate::core::dict::DictLayers,
    current: &dyn Fn() -> bool,
) -> Result<GlossaryRescanResult, IpcError> {
    let config = crate::core::scope::load_global_config(global).map_err(IpcError::from)?;
    let disabled = config.disabled_source_codes();

    let (work_id, lang, chapter_ids) = {
        let guard = work_state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let open = guard
            .as_ref()
            .ok_or_else(crate::commands::chapter::no_work_open)?;
        let chapter_ids = open.store.read(|conn| {
            let mut stmt = conn.prepare("SELECT id FROM chapter ORDER BY ord, id")?;
            let rows = stmt.query_map([], |row| row.get::<_, i64>(0))?;
            rows.collect::<Result<Vec<i64>, _>>()
        })?;
        (
            open.meta.work_id.clone(),
            crate::core::glossary::match_lang_for_source_lang(&open.meta.source_lang),
            chapter_ids,
        )
    };

    let mut per_chapter: Vec<(i64, Vec<crate::core::glossary::ScanCandidate>)> = Vec::new();
    let mut generated: std::collections::HashSet<String> = std::collections::HashSet::new();
    for chapter_id in chapter_ids {
        if !current() {
            return Ok(rescan_without_writes(RESCAN_CANCELLED));
        }
        let segments = {
            let guard = work_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(store) = guarded_open_store(guard.as_ref(), &work_id) else {
                return Ok(rescan_without_writes(RESCAN_CANCELLED));
            };
            read_chapter_segment_texts(store, chapter_id)?
        };
        let segment_refs: Vec<&str> = segments.iter().map(String::as_str).collect();
        let mut probe = |term: &str| probe_term_in_layers(layers, &disabled, term);
        let mut is_cancelled = || !current();
        match scan_with_configured_threshold(
            &config,
            &segment_refs,
            lang,
            &mut probe,
            &mut is_cancelled,
        ) {
            crate::core::glossary::ScanOutcome::Completed(candidates) => {
                generated.extend(candidates.iter().map(|c| c.source_term.clone()));
                per_chapter.push((chapter_id, candidates));
            }
            crate::core::glossary::ScanOutcome::DictionaryInconclusive => {
                return Ok(rescan_without_writes(IMPORT_SCAN_DICTIONARY_INCONCLUSIVE));
            }
            crate::core::glossary::ScanOutcome::Cancelled => {
                return Ok(rescan_without_writes(RESCAN_CANCELLED));
            }
        }
    }

    let mut inserted = 0i64;
    for (chapter_id, mut candidates) in per_chapter {
        let ticket = filter_and_enqueue_current_import_scan(
            work_state,
            &work_id,
            chapter_id,
            global,
            &mut candidates,
            current,
        )?;
        let Some(ticket) = ticket else {
            return Ok(rescan_without_writes(RESCAN_CANCELLED));
        };
        inserted += ticket.wait()?.0;
    }
    if !current() {
        return Ok(GlossaryRescanResult {
            inserted,
            removed: 0,
            outcome: RESCAN_CANCELLED,
        });
    }

    let removed = {
        let guard = work_state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(store) = guarded_open_store(guard.as_ref(), &work_id) else {
            return Ok(GlossaryRescanResult {
                inserted,
                removed: 0,
                outcome: RESCAN_CANCELLED,
            });
        };
        crate::core::glossary::delete_pending_import_scan_except(store, &generated)?
    };
    Ok(GlossaryRescanResult {
        inserted,
        removed,
        outcome: IMPORT_SCAN_COMPLETED,
    })
}

/// Takes a new scan generation, which supersedes any import scan still running, and rescans.
pub fn rescan_open_work_glossary_superseding(
    generation_state: &ImportScanGeneration,
    work_state: &OpenWorkState,
    global: &Store,
    layers: &crate::core::dict::DictLayers,
) -> Result<GlossaryRescanResult, IpcError> {
    let generation = generation_state.next();
    rescan_open_work_glossary(work_state, global, layers, &|| {
        generation_state.is_current(generation)
    })
}

/// Whether a Chapter of the open Work still waits for its import scan; `false` with no Work open.
///
/// # Errors
/// The read of `project.db` failed.
pub fn open_work_scan_unfinished(work_state: &OpenWorkState) -> Result<bool, IpcError> {
    let guard = work_state.lock().unwrap_or_else(PoisonError::into_inner);
    match guard.as_ref() {
        Some(open) => Ok(crate::core::glossary::has_scan_pending(&open.store)?),
        None => Ok(false),
    }
}
