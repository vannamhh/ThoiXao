//! Hành vi lúc chạy của tầng segment — Story 2.1, AC1 tới AC15.
//!
//! ⚠️ Tệp riêng có chủ ý, đúng khuôn `store_contract.rs`/`project_contract.rs` — một tệp,
//! một mối quan tâm. Phép kiểm **tĩnh trên cây nguồn** sống ở `segment_boundary.rs`.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! BỐN LUẬT CỦA TỆP NÀY — thừa kế nguyên vẹn từ `project_contract.rs`
//! ─────────────────────────────────────────────────────────────────────────────
//! 1. **Mỗi ca một thư mục tạm riêng** (pid + `AtomicU64`). Không thêm `tempfile`.
//! 2. **Drop `Store`/`OpenWork` TRƯỚC khi xoá thư mục** — Windows từ chối xoá tệp đang mở.
//! 3. Không `sleep` dài.
//! 4. Không ca nào treo khi nó trượt.
//!
//! **THÊM 2026-09-16 (Story 6.6b, phản biện)** — `#[path]` nạp [`fixtures_docx`] làm MODULE,
//! cùng khuôn `docx_contract.rs` (xem doc-comment đầu `fixtures_docx.rs`): cách CHIA SẺ mã
//! DUY NHẤT giữa hai binary test độc lập, dùng để dựng một `.docx` THẬT (không dựng tay một
//! `ChapterInput`) cho ca "N = 1 giữ nguyên `DocxSidecar`".
#[path = "fixtures_docx.rs"]
#[allow(dead_code)] // tệp này chỉ dùng `plain()` — sáu fixture còn lại phục vụ `docx_contract.rs`
mod fixtures_docx;

#[path = "segment_contract/chapter_position.rs"]
mod chapter_position;
#[path = "segment_contract/confirm.rs"]
mod confirm;
#[path = "segment_contract/history.rs"]
mod history;
#[path = "segment_contract/import_encoding.rs"]
mod import_encoding;
#[path = "segment_contract/import_files.rs"]
mod import_files;
#[path = "segment_contract/import_pipeline.rs"]
mod import_pipeline;
#[path = "segment_contract/load_and_flush.rs"]
mod load_and_flush;
#[path = "segment_contract/migrations.rs"]
mod migrations;
#[path = "segment_contract/omit_and_paragraph_flags.rs"]
mod omit_and_paragraph_flags;
#[path = "segment_contract/origin.rs"]
mod origin;
#[path = "segment_contract/reading.rs"]
mod reading;
#[path = "segment_contract/regroup.rs"]
mod regroup;
#[path = "segment_contract/splitting.rs"]
mod splitting;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use thoixao_lib::commands::chapter::split_chapter_at_segment;
use thoixao_lib::commands::lifecycle::set_chapter_status;
use thoixao_lib::commands::project::{
    BlockBodyWire, BlockWire, ChapterBlocksPreviewWire, ChapterSplitPreviewEntryWire,
    ChapterSplitPreviewWire, ConfidenceWire, EncodingCandidateWire, ImportEncodingPreview,
    NormalizedPreviewWire, PendingImportSourceState, ReviewCauseWire, cancel_import_preview,
    cleanup_and_chapters_preview_for, confirm_import_with_encoding, create_work,
    create_work_from_text, preview_import_encoding, stash_pending_import_source_for,
};
use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_OTHER;
use thoixao_lib::commands::segment::{
    ReadingFrontierKind, SEGMENT_STATUS_CONFIRMED, SegmentTargetEdit, SplitOutcome,
    confirm_segment, flush_segment_targets, list_reading_marks, mark_reading_segment,
    merge_segments, read_open_chapter_segments, read_reading_run, read_segment_history,
    restore_segment_version, save_chapter_position, save_segment_targets, set_segment_omitted,
    split_chapter_into_segments, split_segment, unconfirm_edited_segments,
};
use thoixao_lib::core::i18n::MessageKey;
use thoixao_lib::core::library::meta::WorkMeta;
use thoixao_lib::core::segment::chapterpattern::ChapterPattern;
use thoixao_lib::core::segment::import::{ImportError, import_file, import_files};
use thoixao_lib::core::segment::normalize;
use thoixao_lib::core::segment::pipeline::{
    ChapterInput, PIPELINE_ORDER, PipelineInput, PipelineShape, Step, run_import,
    run_import_with_order,
};
use thoixao_lib::core::segment::split::{
    EN_ABBREVIATIONS, LANG_CHINESE, SplitSegment, split_source_text,
};
use thoixao_lib::core::store::{
    GLOBAL_MIGRATIONS, Migration, PINNED_ENTRY_DDL, PROJECT_MIGRATIONS, Store, StoreSpec,
    Transaction,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

/// Một thư mục tạm **của riêng ca này**. Xem luật 1 ở doc-comment đầu tệp.
fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-segment-{}-{}-{}",
        std::process::id(),
        tag,
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("tao {}: {e}", dir.display()));
    dir
}

fn cleanup(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

/// Chỉ phần văn bản, cho các ca không nói gì về cờ kết đoạn.
fn texts(segments: &[SplitSegment]) -> Vec<&str> {
    segments.iter().map(|s| s.text.as_str()).collect()
}

/// Chỉ phần cờ, cho các ca nói về cờ.
fn flags(segments: &[SplitSegment]) -> Vec<bool> {
    segments.iter().map(|s| s.is_paragraph_end).collect()
}

/// **Mười** cột thật của `segment` hôm nay, đọc lại bằng SQL để khẳng định AC14.
///
/// ⚠️ Đọc bằng SQL **thô** chứ không qua `read_open_chapter_segments`, và đó là điều kiện
/// để phép kiểm có nghĩa: lệnh đọc của sản phẩm chỉ trả **sáu** trường, nên nó **không thấy**
/// `created_at`/`updated_at`/`chapter_id` — đúng ba cột mà AC14 nói phải y nguyên hoặc phải
/// đổi. Một phép kiểm đi qua lệnh đọc là một phép kiểm mù với ba cột nó phải canh.
///
/// 🔵 **CẬP NHẬT 2026-08-14 (Story 2.5, AC8 · Task 4.1): chín cột → MƯỜI.** Bước di trú 7
/// thêm `status`, và một phép kiểm *"tám cột kia y nguyên"* đọc chín cột sẽ **bỏ sót đúng
/// cột mới** — tức nó vẫn xanh trong khi `save_segment_targets` bơm `status` vào câu `UPDATE`
/// của nó và phá AD-31 hàng 1.
/// 🔴 Đây là **nâng phép kiểm cho nó nói thật về lược đồ mới**, không phải nới nó cho hết đỏ:
/// mỗi cột thêm vào đây là một cột nữa mà cổng AC8 canh, không phải một cột nữa nó bỏ qua.
///
/// 🔵 **CẬP NHẬT 2026-08-15 (Story 2.5c, AC7): mười cột → MƯỜI MỘT** — bước di trú 8 thêm
/// `is_omitted`. Cùng lý do nguyên văn ở trên, và lần này lưới đã làm đúng việc của nó:
/// `the_raw_column_reader_sees_every_column_...` ngay dưới đỏ **ngay lượt biên dịch đầu
/// tiên** sau khi bước 8 vào, chứ không để cột mới trôi qua trong im lặng.
///
/// 🔵 **CẬP NHẬT 2026-08-16 (Story 2.5d, AC5): mười một cột → MƯỜI HAI** — bước di trú 9
/// thêm `is_target_paragraph_end`. Lưới lại làm đúng việc của nó, **lượt thứ hai liên
/// tiếp**: ca ngay dưới đỏ ngay lượt chạy đầu sau khi bước 9 vào.
/// ⚠️ Và cột này là cột **đáng canh nhất từ trước tới nay** ở đây: `save_segment_targets`
/// chạy mỗi lượt flush, còn cờ đích chỉ đổi bằng một thao tác **rời rạc** của người dùng.
/// Một câu `UPDATE` của flush lỡ chạm vào nó sẽ **hoàn tác quyết định ngắt đoạn** của người
/// dùng mỗi hai giây, và không một lỗi nào được ném.
///
/// 🔵 **CẬP NHẬT 2026-08-16 (Story 2.7, AC6): mười hai cột → MƯỜI BA** — bước di trú 11 thêm
/// `translation_origin`. Lưới lại làm đúng việc của nó, **lượt thứ ba liên tiếp**.
/// ⚠️ Và ở đây nó canh một mệnh đề **mới**, không chỉ lặp lại mệnh đề cũ: AC6 nói xuất xứ ghi
/// *"cùng lúc với chuyển tiếp sang đã xác nhận, **không ở chỗ nào khác**"*. Một câu `UPDATE`
/// của `save_segment_targets` lỡ chạm vào cột này sẽ khai *tôi dịch* cho một câu người dùng
/// chưa ký — và hậu quả **không** dừng ở màn hình: Epic 7 ghi cặp TM theo nhãn đó, `RagInjector`
/// xếp nó lên đầu, và không lần ngược được. Đây đúng nghĩa vế phủ định của AC6, và cổng AC8
/// (`a_flush_touches_exactly_...`) là chỗ nó được canh.
/// 🔴 **MỘT TUPLE STRUCT, KHÔNG một tuple trần — và đó là một trần THẬT của ngôn ngữ, không
/// một lượt đổi cho đẹp.** Story 2.7, 2026-08-16.
///
/// Cột thứ **mười ba** làm bản cũ *(một `type` alias cho tuple trần)* **không biên dịch được
/// nữa**: `std` chỉ `impl` `PartialEq`/`Debug` cho tuple **tới 12 phần tử**, nên mọi
/// `assert_eq!` trên `Vec<SegmentRow>` chết cùng lúc với `E0369` + `E0277`. Đây là một **trần
/// cứng**, không một lượt thiếu `derive` — không cách nào nới nó từ phía kho.
///
/// ⚠️ **Đường sai rẻ ở đây là gộp hai cột vào một tuple lồng cho đủ 12** — nó biên dịch, và
/// nó làm chính cổng `the_raw_column_reader_sees_every_column_...` ngay dưới **đếm sai số
/// cột**. Tức lượt né trần sẽ tắt đúng cái lưới tồn tại để bắt cột mới. Một tuple **struct**
/// giữ nguyên `.0` … `.12` ở mọi chỗ gọi *(không một chỗ dùng nào phải sửa)*, nhận `derive`
/// ở **mọi** arity, và giữ phép đếm cột trung thực.
///
/// 🔵 **CẬP NHẬT 2026-09-09 (Story 6.13, AD-42): mười ba cột → MƯỜI BỐN** — bước di trú 21
/// thêm `role`. Cùng lý do nguyên văn đã ghi ba lần ở trên: một cột mới PHẢI vào bộ đọc thô
/// CÙNG LƯỢT, nếu không cổng `a_flush_touches_exactly_...` mù với đúng cột đó và vẫn xanh —
/// dù `role` không nằm trong đường flush, ĐÂY VẪN là bộ đọc THÔ duy nhất kho có cho bảng này,
/// và một cột nó không thấy là một cột không ai đối chứng được ở tầng SQL.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SegmentRow(
    i64,
    i64,
    i64,
    String,
    i64,
    Option<String>,
    String,
    String,
    String,
    String,
    i64,
    i64,
    String,
    Option<String>,
    String,
    String,
);

fn read_all_segment_rows(open: &thoixao_lib::commands::project::OpenWork) -> Vec<SegmentRow> {
    open.store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, chapter_id, ord, source_text, is_paragraph_end, retired_at, \
                 created_at, updated_at, target_text, status, is_omitted, \
                 is_target_paragraph_end, translation_origin, role, baseline_target_text, \
                 baseline_translation_origin \
                 FROM segment ORDER BY ord",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(SegmentRow(
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                    r.get(9)?,
                    r.get(10)?,
                    r.get(11)?,
                    r.get(12)?,
                    r.get(13)?,
                    r.get(14)?,
                    r.get(15)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc lai muoi bon cot that bai")
}

fn edit(id: i64, text: &str) -> SegmentTargetEdit {
    SegmentTargetEdit {
        id,
        target_text: text.to_owned(),
    }
}

/// Đọc `(status, số hàng segment_version)` của một segment — thứ mọi ca dưới đây so.
fn read_state(open: &thoixao_lib::commands::project::OpenWork, id: i64) -> (String, i64) {
    open.store
        .read(move |conn| {
            let status: String =
                conn.query_row("SELECT status FROM segment WHERE id = ?1", [id], |r| {
                    r.get(0)
                })?;
            let versions: i64 = conn.query_row(
                "SELECT COUNT(*) FROM segment_version WHERE segment_id = ?1",
                [id],
                |r| r.get(0),
            )?;
            Ok((status, versions))
        })
        .expect("doc trang thai segment that bai")
}

/// Dựng một segment đã ký `texts.len()` lượt, trả `(segment_id, chapter_id)`.
///
/// Đi qua **đúng đường của sản phẩm**: hạ → ghi → ký. Xem doc-comment của
/// `unconfirm_edited_segments` — vỏ `wire::save_segment_targets` gọi hàm hạ **trước**, và
/// thứ tự đó là một quyết định về mất mát dữ liệu, không một chi tiết.
fn sign_repeatedly(
    opened: &thoixao_lib::commands::project::OpenWork,
    texts: &[&str],
) -> (i64, i64) {
    let rows = read_all_segment_rows(opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    for text in texts {
        unconfirm_edited_segments(Some(opened), chapter_id, &[edit(id, text)])
            .expect("ha trang thai that bai");
        save_segment_targets(Some(opened), chapter_id, &[edit(id, text)]).expect("lo ghi that bai");
        confirm_segment(Some(opened), id).expect("xac nhan that bai");
    }
    (id, chapter_id)
}
