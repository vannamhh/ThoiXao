//! Cổng HỢP ĐỒNG của Story 6.16 (FR115, AD-39 · AD-37/46 · AD-47 ③) — nhập tài liệu song
//! ngữ hai cột (`.csv`/`.tsv`), trên ĐÚNG đường sản phẩm (`import_bilingual_file` →
//! `stash_pending_import_source_for` → `confirm_bilingual_import` → `create_work`), không một
//! hàm chỉ-test nào bọc ngoài. Mỗi hàng của §I/O & Edge-Case Matrix có mặt ở đây.
//!
//! Bốn đối chứng đỏ mà §Verification đòi (record trong §Implementation Notes của spec):
//! ① gỡ `target_text: &segment.target_text` khỏi `insert_bilingual_segments` — segment mất
//!    bản dịch; ② đổi `LifecycleStatus::InProgress` thành `NotStarted` trên nhánh
//!    `chapter.bilingual_segments.is_some()` của `create_work`; ③ cho phép
//!    `normalize::normalize` chạy trên toàn bộ hàng nối lại (xuyên hàng) thay vì mỗi ô riêng
//!    — phá `a_quoted_cell_with_an_internal_line_break_never_sets_a_flag`; ④ gỡ khối
//!    `if !outcome.bilingual_mismatches.is_empty()` khỏi `create_work` — cho phép ghi khi còn
//!    lệch cặp.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use thoixao_lib::commands::project::{
    BilingualMismatchWire, BilingualRegroupingWire, PendingImportSourceState, ReviewCauseWire,
    cancel_import_preview, confirm_bilingual_import, preview_bilingual_import,
    stash_pending_import_source_for,
};
use thoixao_lib::core::cleanup::{CleanupRule, CleanupRuleKind, CleanupRuleTier};
use thoixao_lib::core::i18n::MessageKey;
use thoixao_lib::core::segment::bilingual::{
    BilingualRegrouping, BilingualRegroupingAction, BilingualUnit,
};
use thoixao_lib::core::segment::chapterpattern::ChapterPattern;
use thoixao_lib::core::segment::import::import_bilingual_file;
use thoixao_lib::core::store::Store;

/// Dựng một [`BilingualRegrouping`] `Cuts` bằng cách ECHO NGUYÊN VẸN ảnh chụp của một mismatch
/// TRÊN DÂY — đúng cách webview làm (không tự đoán lại `source_sentences`/`target_line`).
fn cuts_regrouping(m: &BilingualMismatchWire, cuts: Vec<usize>) -> BilingualRegrouping {
    BilingualRegrouping {
        row_number: m.row_number,
        source_sentences: m.source_sentences.clone(),
        target_line: m.target_line.clone(),
        action: BilingualRegroupingAction::Cuts(cuts),
        untranslated_sources: Vec::new(),
        dropped_targets: Vec::new(),
    }
}

fn marked_regrouping(
    m: &BilingualMismatchWire,
    untranslated_sources: Vec<usize>,
    dropped_targets: Vec<usize>,
) -> BilingualRegrouping {
    BilingualRegrouping {
        untranslated_sources,
        dropped_targets,
        ..cuts_regrouping(m, m.initial_cuts.clone())
    }
}

fn skip_regrouping(m: &BilingualMismatchWire) -> BilingualRegrouping {
    BilingualRegrouping {
        row_number: m.row_number,
        source_sentences: m.source_sentences.clone(),
        target_line: m.target_line.clone(),
        action: BilingualRegroupingAction::Skip,
        untranslated_sources: Vec::new(),
        dropped_targets: Vec::new(),
    }
}

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-bilingual-{}-{}-{}",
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

fn write_file(dir: &Path, name: &str, content: &[u8]) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, content).unwrap_or_else(|e| panic!("ghi {}: {e}", path.display()));
    path
}

fn pending_state() -> PendingImportSourceState {
    Mutex::new(None)
}

/// Số mục con NGAY DƯỚI `documents_root` — `0` nghĩa là 0 byte `.atproj` nào từng ghi xuống
/// (§Boundaries: "0 bytes on disk before confirm").
fn entry_count(dir: &Path) -> usize {
    fs::read_dir(dir).map(|it| it.count()).unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ChapterRow {
    id: i64,
    title: Option<String>,
    status: String,
}

fn read_chapters(store: &Store) -> Vec<ChapterRow> {
    store
        .read(|conn| {
            let mut stmt = conn.prepare("SELECT id, title, status FROM chapter ORDER BY ord")?;
            let rows = stmt.query_map([], |r| {
                Ok(ChapterRow {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    status: r.get(2)?,
                })
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc chapter that bai")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SegmentRow {
    source_text: String,
    target_text: String,
    is_paragraph_end: bool,
    is_target_paragraph_end: bool,
    translation_origin: String,
    status: String,
}

fn read_segments(store: &Store, chapter_id: i64) -> Vec<SegmentRow> {
    store
        .read(move |conn| {
            let mut stmt = conn.prepare(
                "SELECT source_text, target_text, is_paragraph_end, is_target_paragraph_end, \
                 translation_origin, status FROM segment WHERE chapter_id = ?1 \
                 AND retired_at IS NULL ORDER BY ord",
            )?;
            let rows = stmt.query_map([chapter_id], |r| {
                Ok(SegmentRow {
                    source_text: r.get(0)?,
                    target_text: r.get(1)?,
                    is_paragraph_end: r.get::<_, i64>(2)? != 0,
                    is_target_paragraph_end: r.get::<_, i64>(3)? != 0,
                    translation_origin: r.get(4)?,
                    status: r.get(5)?,
                })
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc segment that bai")
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Pattern matches 3 rows" — Preview 3 Chapters; confirm ⇒ 1 Work, 3 Chapters in_progress
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn a_pattern_matching_three_rows_yields_one_work_with_three_in_progress_chapters() {
    let root = temp_dir("three-chapters");
    let csv = "CHUONG MOT,CHAPTER ONE\n\
               Cau chuyen bat dau.,The story begins.\n\
               CHUONG HAI,CHAPTER TWO\n\
               Tiep tuc thoi.,Continuing now.\n\
               CHUONG BA,CHAPTER THREE\n\
               Ket thuc roi.,It ends now.\n";
    let path = write_file(&root, "ba-chuong.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");

    // §I/O Matrix "Pattern matches 3 rows" — vế "Preview 3 Chapters", do TRUOC khi xac nhan.
    let pattern = ChapterPattern::literal("CHUONG");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        Some(&pattern),
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc tep hop le phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    assert_eq!(
        selected.chapter_count, 3,
        "man xem truoc phai hien 3 Chuong nhan ra"
    );
    assert!(selected.mismatches.is_empty());

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    assert_eq!(
        entry_count(&root),
        1,
        "0 byte nao duoc ghi truoc xac nhan (chi tep .csv vua tao)"
    );

    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Ba Chuong",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        Some(ChapterPattern::literal("CHUONG")),
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("xac nhan phai thanh cong");

    let chapters = read_chapters(&opened.store);
    assert_eq!(chapters.len(), 3, "mau khop 3 hang phai cho 3 Chuong");
    assert_eq!(chapters[0].title.as_deref(), Some("CHUONG MOT"));
    assert_eq!(chapters[1].title.as_deref(), Some("CHUONG HAI"));
    assert_eq!(chapters[2].title.as_deref(), Some("CHUONG BA"));
    for c in &chapters {
        assert_eq!(
            c.status, "in_progress",
            "Chuong duong song ngu phai InProgress, khong NotStarted"
        );
    }
    assert!(
        !thoixao_lib::core::glossary::has_scan_pending(&opened.store).expect("scan pending"),
        "duong song ngu khong co luot quet nao, nen khong duoc cho mot luot"
    );

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Equal counts" — 2 segment voi ca hai van ban, bilingual_import, draft
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn equal_sentence_counts_write_both_texts_with_bilingual_origin_and_draft_status() {
    let root = temp_dir("equal-counts");
    let csv = "Cau mot day. Cau hai day.,Cau mot dich. Cau hai dich.\n";
    let path = write_file(&root, "hai-cau.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Hai Cau",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("xac nhan phai thanh cong");

    let chapters = read_chapters(&opened.store);
    assert_eq!(chapters.len(), 1);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(
        segments.len(),
        2,
        "hai cau nguon <-> hai cau dich phai cho DUNG hai segment"
    );
    for s in &segments {
        assert_eq!(s.translation_origin, "bilingual_import");
        assert_eq!(s.status, "draft");
        assert!(
            !s.target_text.is_empty(),
            "segment da cap phai mang target_text that"
        );
    }
    assert_eq!(segments[0].source_text, "Cau mot day.");
    assert_eq!(segments[0].target_text, "Cau mot dich.");
    assert_eq!(segments[1].source_text, "Cau hai day.");
    assert_eq!(segments[1].target_text, "Cau hai dich.");

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Paragraph flags" — AD-37/AD-46: off, off, on trong MOT hang; Chuong's last segment off
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn row_flags_are_off_off_on_within_a_row_and_the_chapters_last_segment_is_always_off() {
    let root = temp_dir("row-flags");
    // Hàng 1 (KHÔNG phải hàng cuối Chương): ba câu mỗi bên -- cờ mong đợi false, false, true.
    // Hàng 2 (hàng CUỐI Chương): một câu mỗi bên -- cờ luôn tắt bất kể vị trí trong hàng.
    let csv = "One. Two. Three.,Mot. Hai. Ba.\nFour.,Bon.\n";
    let path = write_file(&root, "co-doan.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Co Doan",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("xac nhan phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 4, "3 cau hang 1 + 1 cau hang 2 = 4 segment");

    let flags: Vec<bool> = segments.iter().map(|s| s.is_paragraph_end).collect();
    assert_eq!(
        flags,
        vec![false, false, true, false],
        "off, off, on trong hang 1; hang 2 (cuoi Chuong) tat"
    );
    let target_flags: Vec<bool> = segments.iter().map(|s| s.is_target_paragraph_end).collect();
    assert_eq!(
        target_flags, flags,
        "AD-46 -- co dich MIRROR co nguon luc nhap"
    );

    cleanup(&root);
}

/// §Always — "Line breaks inside a cell never set a flag." Một ô bọc nháy kép mang xuống
/// dòng THẬT bên trong (không phải ranh giới hàng — vẫn CÙNG một hàng logic) không được phép
/// tự bật cờ kết đoạn; chỉ VỊ TRÍ HÀNG mới quyết định cờ trên đường này.
#[test]
fn a_quoted_cell_with_an_internal_line_break_never_sets_a_flag() {
    let root = temp_dir("quoted-linebreak");
    let csv = "\"Dong mot.\nDong hai.\",\"Line one.\nLine two.\"\nCau cuoi.,Last sentence.\n";
    let path = write_file(&root, "xuong-dong.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Xuong Dong",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("xac nhan phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    // Hàng 1 tách theo `\n` THẬT bên trong ô (AD-4/AC11 của split_source_text vẫn cắt xuống
    // dòng thành ranh giới CỨNG) ra hai segment -- nhưng đây là NỘI DUNG của MỘT hàng logic
    // duy nhất, không phải hai hàng file khác nhau; cờ của hai segment đó phải là [false,
    // true] theo VỊ TRÍ HÀNG (hàng 1 không phải hàng cuối Chương ⇒ segment CUỐI của hàng bật),
    // KHÔNG phải suy từ chính dấu `\n` nó chứa.
    assert_eq!(
        segments.len(),
        3,
        "2 segment tu hang 1 (co xuong dong trong o) + 1 tu hang 2"
    );
    assert_eq!(
        segments
            .iter()
            .map(|s| s.is_paragraph_end)
            .collect::<Vec<_>>(),
        vec![false, true, false],
        "segment cuoi HANG 1 bat (khong phai hang cuoi Chuong); segment cuoi Chuong (hang 2) tat"
    );

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Mismatched row" / "Blank target cell" — liet ke, confirm bi khoa Ở RUST
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn a_mismatched_row_is_listed_in_preview_and_confirm_is_refused_writing_nothing() {
    let root = temp_dir("mismatch");
    let csv = "Hai cau day. Cau hai nua.,Chi mot cau thoi.\n";
    let path = write_file(&root, "lech.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc tep hop le phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    assert_eq!(
        selected.mismatches.len(),
        1,
        "preview phai liet ke dung MOT hang lech cap"
    );
    assert_eq!(selected.mismatches[0].row_number, 1);
    assert_eq!(selected.mismatches[0].source_sentences.len(), 2);
    assert_eq!(selected.mismatches[0].target_line, "Chi mot cau thoi.");

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let err = confirm_bilingual_import(
        &root,
        &state,
        "Lech Cap",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect_err("con hang lech cap thi xac nhan phai bi tu choi O RUST");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualMismatchedRows);
    assert_eq!(err.params().get("count").map(String::as_str), Some("1"));

    assert_eq!(
        entry_count(&root),
        1,
        "chi con dung tep .csv vua tao -- 0 .atproj nao duoc ghi"
    );
    cleanup(&root);
}

const UNLINKED_CSV: &str = "Mot cau day.,Mot cau dich.\n\
                            Hai cau day. Cau hai nua.,Chi mot cau thoi.\n\
                            Ba cau day. Cau ba nua. Cau ba nua nua.,Hai cau dich. Cau hai nua.\n";

fn confirm_unlinked_fixture(
    tag: &str,
    policy: thoixao_lib::core::segment::bilingual::MismatchedRowPolicy,
    csv: &str,
) -> (
    PathBuf,
    Result<thoixao_lib::commands::project::OpenWork, thoixao_lib::core::i18n::IpcError>,
) {
    let root = temp_dir(tag);
    let path = write_file(&root, "lech.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let result = thoixao_lib::commands::project::confirm_bilingual_import_with_policy(
        &root,
        &state,
        "Chua Noi",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
        policy,
        BilingualUnit::Sentence,
    );
    (root, result)
}

#[test]
fn without_the_flag_mismatched_rows_are_still_refused_and_no_unlinked_mark_exists() {
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let (root, result) = confirm_unlinked_fixture(
        "unlinked-refused",
        MismatchedRowPolicy::Refuse,
        UNLINKED_CSV,
    );
    let err = result.expect_err("khong co co thi hang lech van bi tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualMismatchedRows);
    assert_eq!(err.params().get("count").map(String::as_str), Some("2"));
    assert_eq!(entry_count(&root), 1, "0 .atproj nao duoc ghi");
    cleanup(&root);
}

#[test]
fn the_flag_imports_each_mismatched_row_as_one_whole_unconfirmed_unlinked_segment() {
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let (root, result) = confirm_unlinked_fixture(
        "unlinked-import",
        MismatchedRowPolicy::ImportUnlinked,
        UNLINKED_CSV,
    );
    let opened = result.expect("co co thi hang lech nhap duoc");
    let chapter_id = read_chapters(&opened.store)[0].id;
    let segments = read_segments(&opened.store, chapter_id);
    assert_eq!(segments.len(), 3, "mot hang = mot segment");
    assert_eq!(
        segments[1].source_text, "Hai cau day. Cau hai nua.",
        "nguon tron hang"
    );
    assert_eq!(segments[1].target_text, "Chi mot cau thoi.");
    assert_eq!(segments[2].target_text, "Hai cau dich. Cau hai nua.");
    for row in &segments {
        assert_eq!(row.translation_origin, "bilingual_import");
        assert_eq!(row.status, "draft");
    }

    let unlinked: Vec<(i64, i64)> = opened
        .store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT s.ord, s.id FROM segment_unlinked m JOIN segment s ON s.id = m.segment_id \
                 ORDER BY s.ord",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc segment_unlinked");
    assert_eq!(
        unlinked.iter().map(|(ord, _)| *ord).collect::<Vec<_>>(),
        vec![2, 3]
    );

    let baseline: Vec<(String, String)> = opened
        .store
        .read(|conn| {
            let mut stmt =
                conn.prepare("SELECT target_text, baseline_target_text FROM segment ORDER BY ord")?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc baseline");
    assert!(
        baseline.iter().all(|(t, b)| t == b),
        "baseline = target (AD-47)"
    );

    let rows = thoixao_lib::commands::chapter::list_chapters(Some(&opened)).expect("list_chapters");
    assert_eq!(rows[0].unlinked_count, 2);
    let wire = thoixao_lib::commands::segment::read_open_chapter_segments(Some(&opened))
        .expect("doc segment cua Chuong");
    assert_eq!(
        wire.segments.iter().map(|s| s.unlinked).collect::<Vec<_>>(),
        vec![false, true, true]
    );

    drop(opened);
    cleanup(&root);
}

#[test]
fn confirming_splitting_or_merging_an_unlinked_segment_clears_its_mark_in_the_same_transaction() {
    use thoixao_lib::commands::segment::{confirm_segment, split_segment};
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let (root, result) = confirm_unlinked_fixture(
        "unlinked-clear",
        MismatchedRowPolicy::ImportUnlinked,
        UNLINKED_CSV,
    );
    let opened = result.expect("co co thi hang lech nhap duoc");
    let count = |open: &thoixao_lib::commands::project::OpenWork| -> i64 {
        thoixao_lib::commands::chapter::list_chapters(Some(open)).expect("list")[0].unlinked_count
    };
    let ids = |open: &thoixao_lib::commands::project::OpenWork| -> Vec<i64> {
        thoixao_lib::commands::segment::read_open_chapter_segments(Some(open))
            .expect("doc")
            .segments
            .iter()
            .map(|s| s.id)
            .collect()
    };
    assert_eq!(count(&opened), 2);

    let second = ids(&opened)[1];
    confirm_segment(Some(&opened), second).expect("xac nhan cau chua noi");
    assert_eq!(count(&opened), 1, "xac nhan xoa dau");
    let marks: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_unlinked", [], |r| r.get(0)))
        .expect("dem dau");
    assert_eq!(marks, 1);

    let third = ids(&opened)[2];
    split_segment(Some(&opened), third, vec![9]).expect("tach cau chua noi");
    assert_eq!(count(&opened), 0, "tach xoa dau");
    let marks: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_unlinked", [], |r| r.get(0)))
        .expect("dem dau");
    assert_eq!(marks, 0, "ke ca hang ve huu khong con dau");

    drop(opened);
    cleanup(&root);
}

#[test]
fn merging_two_unlinked_segments_leaves_no_mark_on_the_retired_rows() {
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let (root, result) = confirm_unlinked_fixture(
        "unlinked-merge",
        MismatchedRowPolicy::ImportUnlinked,
        UNLINKED_CSV,
    );
    let opened = result.expect("co co thi hang lech nhap duoc");
    let third = thoixao_lib::commands::segment::read_open_chapter_segments(Some(&opened))
        .expect("doc")
        .segments[2]
        .id;
    thoixao_lib::commands::segment::merge_segments(Some(&opened), third)
        .expect("gop hai cau chua noi");
    let marks: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_unlinked", [], |r| r.get(0)))
        .expect("dem dau");
    assert_eq!(marks, 0);
    drop(opened);
    cleanup(&root);
}

#[test]
fn a_mismatched_row_with_a_blank_source_is_refused_even_with_the_flag() {
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let (root, result) = confirm_unlinked_fixture(
        "unlinked-blank-source",
        MismatchedRowPolicy::ImportUnlinked,
        ",Chi co ban dich.\nMot cau day.,Mot cau dich.\n",
    );
    let err = result.expect_err("nguon rong khong co cau nao de nhap thanh segment");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualMismatchedRows);
    assert_eq!(err.params().get("count").map(String::as_str), Some("1"));
    cleanup(&root);
}

#[test]
fn a_blank_target_cell_is_a_mismatch_of_one_versus_zero() {
    let root = temp_dir("blank-target");
    let csv = "Tieu de day.,\n";
    let path = write_file(&root, "trong.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc tep hop le phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    assert_eq!(selected.mismatches.len(), 1);
    assert_eq!(selected.mismatches[0].source_sentences.len(), 1);
    assert_eq!(selected.mismatches[0].target_line, "");

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Header checkbox on" — hang 1 vang mat khoi segment VA counts; toggle KHONG doc lai dia
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn the_header_checkbox_drops_row_1_and_toggling_rebuilds_without_rereading_the_file() {
    let root = temp_dir("header");
    let csv = "source,target\nChi mot cau thoi.,Chi mot cau dich.\n";
    let path = write_file(&root, "header.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");

    let without_header = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc tep hop le phai thanh cong");
    let with_header = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        true,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc tep hop le phai thanh cong");
    // Cùng `shape` (byte thô không đổi) — chỉ đổi tham số `has_header` giữa hai lượt gọi, 0
    // lượt đọc đĩa thêm (§I/O Matrix: "rebuilds the preview in memory").
    assert_eq!(
        without_header.row_count, 2,
        "khong bo tieu de -- ca hai hang deu la du lieu"
    );
    assert_eq!(
        with_header.row_count, 1,
        "bo tieu de -- chi con dung mot hang du lieu"
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Co Tieu De",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        true,
        Vec::new(),
        None,
    )
    .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 1, "hang tieu de khong duoc di vao segment");
    assert_eq!(segments[0].source_text, "Chi mot cau thoi.");

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Swap columns" — mau chay tren cot con lai; counts rebuild
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn swapping_columns_runs_the_pattern_on_the_newly_chosen_source_column() {
    let root = temp_dir("swap");
    // Cột 0 = vai ĐÍCH (không khớp mẫu), cột 1 = vai NGUỒN sau khi đảo (khớp mẫu "CHUONG").
    let csv = "CHAPTER ONE,CHUONG MOT\nContent here.,Noi dung mot day.\n";
    let path = write_file(&root, "dao-cot.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    // source_column=1, target_column=0 -- vai đã đảo so với mặc định 0/1.
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Dao Cot",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        Some(ChapterPattern::literal("CHUONG")),
        1,
        0,
        false,
        Vec::new(),
        None,
    )
    .expect("xac nhan phai thanh cong");

    let chapters = read_chapters(&opened.store);
    assert_eq!(
        chapters.len(),
        1,
        "mau khop hang dau tien cua cot NGUON MOI (cot 1)"
    );
    assert_eq!(
        chapters[0].title.as_deref(),
        Some("CHUONG MOT"),
        "tieu de doc tu cot NGUON MOI"
    );
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments[0].source_text, "CHUONG MOT");
    assert_eq!(segments[0].target_text, "CHAPTER ONE");

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Encoding change" — re-decoded, re-parsed; vai cot va co tieu de giu nguyen
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn choosing_a_non_utf8_encoding_candidate_re_decodes_and_re_parses_the_same_stashed_bytes() {
    let root = temp_dir("gbk");
    let text = "你好。再见。,Xin chao. Tam biet.\n";
    let (encoded, _, had_errors) = encoding_rs::GBK.encode(text);
    assert!(
        !had_errors,
        "fixture phai ma hoa GBK sach, khong ky tu nao roi ra ngoai GBK"
    );
    let path = write_file(&root, "gbk.csv", &encoded);

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "zh",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc tep GBK hop le phai thanh cong");
    assert!(
        preview.candidates.iter().any(|c| c.encoding == "GBK"),
        "dai nam ung vien phai co GBK (mot trong nam bang ma FR126)"
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "GBK",
        "zh",
        "",
        "GBK",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("xac nhan voi bang ma GBK da chon phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(
        segments.len(),
        2,
        "hai cau tieng Trung (dau kết cau 。) khop hai cau dich"
    );
    assert_eq!(segments[0].source_text, "你好。");
    assert_eq!(segments[1].source_text, "再见。");

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Unterminated quote" — tu choi voi so hang, 0 Work
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn an_unterminated_quoted_field_is_refused_with_its_row_number_and_writes_nothing() {
    let root = temp_dir("unterminated");
    let csv = "Hang mot on,Hang mot dich\n\"Hang hai chua dong,Hang hai dich\n";
    let path = write_file(&root, "ho-ngoac.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    let err = confirm_bilingual_import(
        &root,
        &state,
        "Ho Ngoac",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect_err("mot o mo ngoac kep khong dong phai bi tu choi");
    assert_eq!(
        err.message_key(),
        MessageKey::ImportBilingualUnterminatedQuotedField
    );
    assert_eq!(err.params().get("row").map(String::as_str), Some("2"));
    assert_eq!(
        entry_count(&root),
        1,
        "chi con dung tep vua tao -- 0 .atproj nao duoc ghi"
    );

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Fewer than 2 columns" — tu choi TRUOC khi co gi de xem truoc
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn a_file_with_fewer_than_two_columns_is_refused_before_anything_is_written() {
    let root = temp_dir("one-column");
    let tsv = "ChiMotCot\nHangHai\n";
    let path = write_file(&root, "mot-cot.tsv", tsv.as_bytes());

    let shape = import_bilingual_file(&path)
        .expect("tep hop le phai doc duoc (loi thuoc ve TABLE PARSE, khong phai doc tep)");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    let err = confirm_bilingual_import(
        &root,
        &state,
        "Mot Cot",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect_err("tep chi co 1 cot phai bi tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualTooFewColumns);
    assert_eq!(err.params().get("found").map(String::as_str), Some("1"));
    assert_eq!(entry_count(&root), 1);

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Cancel" — 0 Work; override state cleared
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn cancelling_the_preview_then_confirming_writes_nothing() {
    let root = temp_dir("cancel");
    let csv = "Mot cau thoi.,One sentence only.\n";
    let path = write_file(&root, "huy.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    cancel_import_preview(&state);

    let err = confirm_bilingual_import(
        &root,
        &state,
        "Huy Bo",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect_err("da huy thi xac nhan phai tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportNoPendingSource);
    assert_eq!(
        entry_count(&root),
        1,
        "chi con dung tep vua tao -- 0 .atproj nao duoc ghi"
    );

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Ranh giới đuôi tệp — đường văn xuôi/song ngữ KHÔNG lấn sân nhau
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn the_prose_import_path_still_rejects_csv_and_tsv_extensions() {
    let root = temp_dir("prose-boundary");
    let path = write_file(&root, "khong-phai-van-xuoi.csv", b"a,b\n");
    let err = thoixao_lib::core::segment::import::import_file(&path)
        .expect_err(".csv khong duoc DUONG VAN XUOI nhan -- pham vi story 6.16 la mot duong RIENG");
    assert_eq!(
        err,
        thoixao_lib::core::segment::import::ImportError::UnsupportedFormat {
            format: "csv".to_owned()
        }
    );
    cleanup(&root);
}

/// §I/O Matrix "Prose `.md` — Existing non-bilingual flow — Byte-identical to today". Them o buoc
/// nghiem thu 2026-09-11: truoc ca nay KHONG ca nao nhap mot tep `.md` van xuoi qua
/// `import_file`. Tep co chua mot bang pipe — dung hinh dang ma mot duong song ngu `.md` (da
/// hoan, chu Ice) se doc — van phai di duong van xuoi: `Blob`, Chuong `not_started`, 0 ban dich,
/// 0 xuat xu, chu trong bang nam nguyen o phia NGUON.
#[test]
fn a_prose_md_file_containing_a_pipe_table_still_imports_as_prose_with_no_translation() {
    let root = temp_dir("prose-md");
    let md = "Mot doan van xuoi.\n\n| Cot A | Cot B |\n|---|---|\n| nguon | dich |\n";
    let path = write_file(&root, "van-xuoi.md", md.as_bytes());

    let (shape, sidecar) = thoixao_lib::core::segment::import::import_file(&path)
        .expect(".md van xuoi phai doc duoc tren duong van xuoi");
    assert!(
        matches!(
            shape,
            thoixao_lib::core::segment::pipeline::PipelineShape::Blob(_)
        ),
        ".md van xuoi phai la Blob, khong phai Bilingual"
    );
    assert!(sidecar.is_none());

    let opened = thoixao_lib::commands::project::create_work_from_file(
        &root,
        "Van Xuoi Md",
        "en",
        "",
        &path,
    )
    .expect("tao Tac pham tu .md van xuoi phai thanh cong");
    let chapters = read_chapters(&opened.store);
    assert_eq!(chapters.len(), 1);
    assert_eq!(
        chapters[0].status, "not_started",
        "Chuong van xuoi giu NotStarted -- InProgress chi cho duong song ngu"
    );

    let segments = read_segments(&opened.store, chapters[0].id);
    assert!(!segments.is_empty());
    for s in &segments {
        assert_eq!(
            s.target_text, "",
            "duong van xuoi khong bao gio ghi ban dich luc nhap"
        );
        assert_eq!(
            s.translation_origin, "",
            "duong van xuoi khong bao gio ghi xuat xu luc nhap"
        );
    }
    let source: String = segments
        .iter()
        .map(|s| s.source_text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        source.contains("nguon | dich"),
        "o bang pipe phai nam nguyen o phia NGUON, khong bi tach cot: {source:?}"
    );

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hình dạng dây — cùng khuôn segment_contract.rs::the_import_encoding_preview_wire_shape_keeps_snake_case_field_names
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn the_bilingual_import_encoding_preview_wire_shape_keeps_snake_case_field_names() {
    use thoixao_lib::commands::project::{
        BilingualEncodingCandidateWire, BilingualImportEncodingPreview, BilingualMismatchWire,
        BilingualSourceTableWire,
    };

    let preview = BilingualImportEncodingPreview {
        confidence: thoixao_lib::commands::project::ConfidenceWire::High,
        selected_encoding: "UTF-8".to_owned(),
        candidates: vec![BilingualEncodingCandidateWire {
            label: "UTF-8".to_owned(),
            encoding: "UTF-8".to_owned(),
            preview: Some("a,b".to_owned()),
            row_count: 1,
            chapter_count: 1,
            pair_count: 0,
            skipped_target_sentence_count: 0,
            mismatches: vec![BilingualMismatchWire {
                chapter_index: 0,
                row_number: 1,
                source_sentences: vec!["Hai cau.".to_owned(), "Cau hai nua.".to_owned()],
                target_line: "Chi mot cau.".to_owned(),
                target_sentence_count: 1,
                candidate_positions: vec![4],
                initial_cuts: vec![],
                proposed_cuts: vec![4],
            }],
            rows: vec![thoixao_lib::commands::project::BilingualRowWire {
                chapter_index: 0,
                row_number: 1,
                status: "mismatch",
                pairs: Vec::new(),
            }],
            chapters: None,
        }],
        sample_rows: vec![vec!["a".to_owned(), "b".to_owned()]],
        row_count: 1,
        column_count: 2,
        source_tables: vec![BilingualSourceTableWire {
            index: 0,
            row_count: 1,
            column_count: 2,
            first_row: vec!["a".to_owned(), "b".to_owned()],
        }],
        table_index: Some(0),
        table_choice_required: false,
    };

    let json = serde_json::to_value(&preview).expect("serialize BilingualImportEncodingPreview");
    let object = json.as_object().expect("phai serialize thanh object");
    assert_eq!(
        object.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"confidence".to_owned(),
            &"selected_encoding".to_owned(),
            &"candidates".to_owned(),
            &"sample_rows".to_owned(),
            &"row_count".to_owned(),
            &"column_count".to_owned(),
            &"source_tables".to_owned(),
            &"table_index".to_owned(),
            &"table_choice_required".to_owned(),
        ]),
        "src/config/project.ts::BilingualImportEncodingPreview doc dung tung ten truong nay"
    );

    assert_eq!(
        json["source_tables"][0]
            .as_object()
            .expect("bang nguon phai la object")
            .keys()
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"index".to_owned(),
            &"row_count".to_owned(),
            &"column_count".to_owned(),
            &"first_row".to_owned(),
        ]),
    );

    let candidate_json = &json["candidates"][0];
    let candidate_object = candidate_json
        .as_object()
        .expect("candidate phai serialize thanh object");
    assert_eq!(
        candidate_object
            .keys()
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"label".to_owned(),
            &"encoding".to_owned(),
            &"preview".to_owned(),
            &"row_count".to_owned(),
            &"chapter_count".to_owned(),
            &"pair_count".to_owned(),
            &"skipped_target_sentence_count".to_owned(),
            &"mismatches".to_owned(),
            &"rows".to_owned(),
            &"chapters".to_owned(),
        ]),
        "src/config/project.ts::BilingualEncodingCandidateWire doc dung tung ten truong nay"
    );

    let mismatch_json = &candidate_json["mismatches"][0];
    let mismatch_object = mismatch_json
        .as_object()
        .expect("mismatch phai serialize thanh object");
    assert_eq!(
        mismatch_object
            .keys()
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"chapter_index".to_owned(),
            &"row_number".to_owned(),
            &"source_sentences".to_owned(),
            &"target_line".to_owned(),
            &"target_sentence_count".to_owned(),
            &"candidate_positions".to_owned(),
            &"initial_cuts".to_owned(),
            &"proposed_cuts".to_owned(),
        ]),
        "src/config/project.ts::BilingualMismatchWire doc dung tung ten truong nay"
    );
}

/// 🔴 THÊM (vòng rà đối kháng) — không ca nào của bộ hợp đồng này từng GIẢI MÃ
/// `BilingualRegroupingWire` từ JSON; mọi ca khác dựng nó bằng struct literal Rust, thứ
/// không đi qua serde nên không canh được `#[serde(rename = "cuts"/"skip")]` có khớp đúng
/// hai chuỗi mà `src/config/project.ts::BilingualRegroupingInput.kind` gửi lên hay không.
#[test]
fn bilingual_regrouping_wire_decodes_the_two_kind_strings_the_frontend_sends() {
    let cuts_json = r#"{"row_number":3,"source_sentences":["One.","Two."],"target_line":"Mot hai","kind":"cuts","cuts":[3]}"#;
    let cuts_wire: BilingualRegroupingWire =
        serde_json::from_str(cuts_json).expect("giai ma kind=\"cuts\" phai thanh cong");
    let cuts_core: thoixao_lib::core::segment::bilingual::BilingualRegrouping = cuts_wire.into();
    assert_eq!(cuts_core.row_number, 3);
    assert_eq!(cuts_core.action, BilingualRegroupingAction::Cuts(vec![3]));

    let skip_json =
        r#"{"row_number":4,"source_sentences":[],"target_line":"con day","kind":"skip","cuts":[]}"#;
    let skip_wire: BilingualRegroupingWire =
        serde_json::from_str(skip_json).expect("giai ma kind=\"skip\" phai thanh cong");
    let skip_core: thoixao_lib::core::segment::bilingual::BilingualRegrouping = skip_wire.into();
    assert_eq!(skip_core.row_number, 4);
    assert_eq!(skip_core.action, BilingualRegroupingAction::Skip);
}

/// Trần 100 MB [`MAX_IMPORT_BYTES` phía Rust] — và trần đó phải chặn TRƯỚC KHI đọc, cùng
/// khuôn `project_contract.rs::a_file_past_the_size_ceiling_is_refused_before_a_single_byte_is_written`.
/// 🔴 THÊM (vòng rà đối kháng) — trước ca này, không ca nào của bộ hợp đồng này chạm nhánh
/// `size > MAX_IMPORT_BYTES` của `import_bilingual_file`; xoá guard đó vẫn XANH.
#[test]
fn a_bilingual_file_past_the_size_ceiling_is_refused_before_a_single_byte_is_read() {
    let root = temp_dir("bilingual-too-large");

    // ⚠️ Không ghi 100 MB thật ra đĩa trong một test — dựng một tệp THƯA (sparse): `set_len`
    // khai kích thước mà không cấp phát khối nào.
    let path = root.join("khong-lo.csv");
    let file = fs::File::create(&path).unwrap_or_else(|e| panic!("tao {}: {e}", path.display()));
    file.set_len(100 * 1024 * 1024 + 1)
        .expect("set_len that bai");
    drop(file);

    let err = import_bilingual_file(&path).expect_err("tep vuot tran phai bi tu choi");
    assert!(
        matches!(err, thoixao_lib::core::segment::import::ImportError::TooLarge { size, limit } if size == 100 * 1024 * 1024 + 1 && limit == 100 * 1024 * 1024),
        "ky vong TooLarge voi dung size/limit, nhan: {err:?}"
    );

    cleanup(&root);
}

#[test]
fn the_bilingual_import_path_refuses_prose_extensions_such_as_txt() {
    let root = temp_dir("bilingual-boundary");
    let path = write_file(&root, "khong-phai-song-ngu.txt", b"noi dung van xuoi");
    let err = import_bilingual_file(&path).expect_err(".txt khong duoc DUONG SONG NGU nhan");
    assert_eq!(
        err,
        thoixao_lib::core::segment::import::ImportError::BilingualUnsupportedFormat {
            format: "txt".to_owned()
        }
    );
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// "Fewer than 2 columns" / "Unterminated quote" — TU CHOI O MAN XEM TRUOC, khong chi o xac nhan
// ═════════════════════════════════════════════════════════════════════════════════
//
// 🔵 THEM 2026-09-11 (buoc nghiem thu spec 6.16) — ban dau `preview_bilingual_import` nuot moi
// `Err` cua chuoi bang `.ok()`: man xem truoc hien toan so 0, nut xac nhan BAT, loi chi lo ra
// khi bam xac nhan. Hai ca xac nhan o tren khong do duoc dieu do.

#[test]
fn preview_refuses_a_one_column_file_before_showing_anything() {
    let root = temp_dir("preview-one-column");
    let path = write_file(&root, "mot-cot-xem-truoc.tsv", b"ChiMotCot\nHangHai\n");

    let shape = import_bilingual_file(&path).expect("doc tep khong table-parse, phai thanh cong");
    let err = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect_err("tep mot cot phai bi tu choi NGAY o man xem truoc");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualTooFewColumns);
    assert_eq!(err.params().get("found").map(String::as_str), Some("1"));

    cleanup(&root);
}

#[test]
fn preview_refuses_equal_source_and_target_columns_at_the_wire_boundary() {
    let root = temp_dir("preview-same-column");
    let path = write_file(
        &root,
        "cot-trung-xem-truoc.tsv",
        b"Nguon\tDich\nMot cau.\tCau dich.\n",
    );

    let shape = import_bilingual_file(&path).expect("doc tep khong table-parse, phai thanh cong");
    let err = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        1,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect_err("cot nguon == cot dich phai bi tu choi NGAY tai bien IPC");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualSameColumn);
    assert_eq!(err.params().get("column").map(String::as_str), Some("1"));

    cleanup(&root);
}

#[test]
fn preview_refuses_an_unterminated_quoted_field_with_its_row_number() {
    let root = temp_dir("preview-unterminated");
    let csv = "Hang mot on,Hang mot dich\n\"Hang hai chua dong,Hang hai dich\n";
    let path = write_file(&root, "ho-ngoac-xem-truoc.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("doc tep khong table-parse, phai thanh cong");
    let err = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect_err("o mo ngoac kep khong dong phai bi tu choi NGAY o man xem truoc");
    assert_eq!(
        err.message_key(),
        MessageKey::ImportBilingualUnterminatedQuotedField
    );
    assert_eq!(err.params().get("row").map(String::as_str), Some("2"));

    cleanup(&root);
}

#[test]
fn preview_surfaces_a_non_table_error_on_the_selected_candidate_instead_of_swallowing_it() {
    let root = temp_dir("preview-non-table-error");
    let path = write_file(
        &root,
        "loi-khong-phai-bang.tsv",
        b"Nguon\tDich\nMot cau.\tCau dich.\n",
    );
    let bad_rule = CleanupRule {
        tier: CleanupRuleTier::Global,
        id: 1,
        pattern: "(".to_owned(),
        kind: CleanupRuleKind::Regex,
        enabled: true,
    };

    let shape = import_bilingual_file(&path).expect("doc tep khong table-parse, phai thanh cong");
    let err = preview_bilingual_import(
        &shape,
        "en",
        std::slice::from_ref(&bad_rule),
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect_err("mau lam sach hong tren ung vien DANG CHON phai tro thanh mot Err that");
    assert_eq!(err.code(), "import.invalid_cleanup_pattern");

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// §Always — "Cleanup and normalize run per cell, both columns": luat DA BAT phai toi duoc
// ca xem truoc lan xac nhan, tren CA HAI o
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn an_enabled_cleanup_rule_runs_on_both_cells_in_preview_and_on_disk() {
    let root = temp_dir("cleanup-both-cells");
    let csv = "Mot cau day [QC].,One sentence here [QC].\n";
    let path = write_file(&root, "lam-sach.csv", csv.as_bytes());
    let rule = CleanupRule {
        tier: CleanupRuleTier::Global,
        id: 1,
        pattern: "[QC]".to_owned(),
        kind: CleanupRuleKind::Literal,
        enabled: true,
    };

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        std::slice::from_ref(&rule),
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc tep hop le phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    assert!(
        selected.mismatches.is_empty(),
        "luat lam sach khong duoc lam lech cap hang nay"
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Lam Sach",
        "en",
        "",
        "UTF-8",
        vec![rule],
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("xac nhan phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 1);
    assert!(
        !segments[0].source_text.contains("[QC]"),
        "o NGUON phai qua luat: {:?}",
        segments[0].source_text
    );
    assert!(
        !segments[0].target_text.contains("[QC]"),
        "o DICH phai qua luat: {:?}",
        segments[0].target_text
    );

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.17 (FR116) — quy nhóm câu đích trong từng hàng lệch cặp, trên ĐÚNG đường sản
// phẩm (`preview_bilingual_import` → `confirm_bilingual_import` → `create_work`). Mỗi hàng
// của §I/O & Edge-Case Matrix có mặt ở đây.
// ═════════════════════════════════════════════════════════════════════════════════

/// "Split target" — Source 2, target 1; một chỗ cắt tại ranh giới từ. Row resolved; 2
/// segment, cả hai văn bản, cờ off/on. Cũng khoá "Proposal shown": đề xuất máy không rỗng và
/// TỰ NÓ giải quyết được hàng (không cần người dùng chỉnh tay).
#[test]
fn split_target_resolves_using_the_machine_proposal_and_writes_two_paired_segments() {
    let root = temp_dir("6-17-split");
    let csv = "He left. She smiled.,He left she smiled\n";
    let path = write_file(&root, "tach.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    assert_eq!(selected.mismatches.len(), 1);
    let m = &selected.mismatches[0];
    assert_eq!(
        m.source_sentences,
        vec!["He left.".to_owned(), "She smiled.".to_owned()]
    );
    assert!(
        !m.proposed_cuts.is_empty(),
        "2 vs 1 phai co it nhat mot cho cat de xuat"
    );

    let regrouping = cuts_regrouping(m, m.proposed_cuts.clone());
    let rebuilt = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        std::slice::from_ref(&regrouping),
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc voi quy nhom phai thanh cong");
    let rebuilt_selected = rebuilt
        .candidates
        .iter()
        .find(|c| c.encoding == rebuilt.selected_encoding)
        .unwrap();
    assert!(
        rebuilt_selected.mismatches.is_empty(),
        "de xuat may phai tu giai quyet duoc hang nay"
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Tach",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![regrouping],
        None,
    )
    .expect("xac nhan voi quy nhom hop le phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].source_text, "He left.");
    assert_eq!(segments[1].source_text, "She smiled.");
    assert!(!segments[0].target_text.is_empty());
    assert!(!segments[1].target_text.is_empty());
    assert_eq!(
        segments
            .iter()
            .map(|s| s.is_paragraph_end)
            .collect::<Vec<_>>(),
        vec![false, false],
        "hang DUY NHAT cua Chuong -- ca hai cot deu tat (AD-37 ca cuoi Chuong)"
    );
    for s in &segments {
        assert_eq!(s.translation_origin, "bilingual_import");
        assert_eq!(s.status, "draft");
    }

    cleanup(&root);
}

/// "Join target" — Source 2, target 3; bỏ ranh giới t1/t2. 2 segment; mảnh đích đầu = "t1 t2".
#[test]
fn join_target_removes_a_machine_boundary_and_merges_the_first_two_target_sentences() {
    let root = temp_dir("6-17-join");
    let csv = "One. Two.,Mot. Hai. Ba.\n";
    let path = write_file(&root, "gop.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = &selected.mismatches[0];
    assert_eq!(m.initial_cuts.len(), 2, "3 cau may = 2 ranh gioi may");
    // Giu chi CHO CAT THU HAI -- gop "Mot." + "Hai." thanh manh dau.
    let kept_cut = m.initial_cuts[1];

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let regrouping = cuts_regrouping(m, vec![kept_cut]);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Gop",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![regrouping],
        None,
    )
    .expect("xac nhan voi quy nhom hop le phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].source_text, "One.");
    assert_eq!(segments[0].target_text, "Mot. Hai.");
    assert_eq!(segments[1].source_text, "Two.");
    assert_eq!(segments[1].target_text, "Ba.");

    cleanup(&root);
}

/// "Still unequal" — Source 2, target pieces 3 sau khi sửa (cắt sai số lượng). Row vẫn bị
/// liệt kê; confirm bị từ chối Ở RUST, 0 Work.
#[test]
fn still_unequal_after_a_bad_cut_count_keeps_the_row_listed_and_confirm_refused() {
    let root = temp_dir("6-17-still-unequal");
    let csv = "One. Two.,Mot. Hai. Ba.\n";
    let path = write_file(&root, "van-lech.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = &selected.mismatches[0];

    // 0 cho cat -- van 3 manh may, khong ve dung 2 nhu nguon can.
    let regrouping = cuts_regrouping(m, Vec::new());
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let err = confirm_bilingual_import(
        &root,
        &state,
        "Van Lech",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![regrouping],
        None,
    )
    .expect_err("cat khong dung so manh can phai bi tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualMismatchedRows);
    assert_eq!(entry_count(&root), 1, "0 Work nao duoc ghi");

    cleanup(&root);
}

/// "Bad cut on wire" — 0 / = độ dài / trùng nhau / vượt cuối, không panic; hàng vẫn bị coi là
/// mismatch (không ghi đè oan lên dữ liệu).
#[test]
fn bad_cuts_on_the_wire_never_panic_and_leave_the_row_a_mismatch() {
    let root = temp_dir("6-17-bad-cut");
    let csv = "He left. She smiled.,He left she smiled\n";
    let path = write_file(&root, "cat-hong.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = selected.mismatches[0].clone();

    for bad in [vec![0usize], vec![1000usize], vec![3usize, 3usize]] {
        let regrouping = cuts_regrouping(&m, bad.clone());
        let rebuilt = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            std::slice::from_ref(&regrouping),
            None,
            BilingualUnit::Sentence,
        )
        .unwrap_or_else(|e| {
            panic!("cho cat hong {bad:?} khong duoc lam ca chuoi panic/tu choi: {e:?}")
        });
        let rebuilt_selected = rebuilt
            .candidates
            .iter()
            .find(|c| c.encoding == rebuilt.selected_encoding)
            .unwrap();
        assert_eq!(
            rebuilt_selected.mismatches.len(),
            1,
            "cho cat hong {bad:?} phai giu hang lai trong danh sach"
        );
    }

    cleanup(&root);
}

/// "Stale regrouping" — cuts làm trên cặp cột (nguồn, đích) = (0, 1); đảo cột GIỮA lúc xem
/// trước và lúc xác nhận thay đổi (source_cell, target_cell) của hàng dưới CÙNG `row_number`
/// ⇒ quy nhóm cũ không khớp ảnh chụp nữa, hàng bị liệt kê lại, 0 cắt nào bị áp oan.
#[test]
fn a_stale_regrouping_after_a_column_swap_is_dropped_and_the_row_is_listed_again() {
    let root = temp_dir("6-17-stale");
    let csv = "He left. She smiled.,He left she smiled\n";
    let path = write_file(&root, "cu.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = &selected.mismatches[0];
    let regrouping = cuts_regrouping(m, m.proposed_cuts.clone());

    // Doi vai cot (1, 0) -- CUNG quy nhom (anh chup cua cot 0/1 cu) khong con khop hang thuc su
    // dang doc voi vai cot MOI.
    let rebuilt = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        1,
        0,
        false,
        std::slice::from_ref(&regrouping),
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let rebuilt_selected = rebuilt
        .candidates
        .iter()
        .find(|c| c.encoding == rebuilt.selected_encoding)
        .unwrap();
    assert_eq!(
        rebuilt_selected.mismatches.len(),
        1,
        "anh chup cu khong duoc ap len hang da doi vai cot"
    );

    cleanup(&root);
}

/// "Unaffected regrouping" — quy nhóm của MỘT hàng không bị xoá bởi việc một hàng KHÁC vẫn
/// còn lệch cặp trong CÙNG lượt xác nhận: hàng A cặp được, hàng B (0 câu nguồn) không có quy
/// nhóm vẫn ở lại danh sách, xác nhận vẫn bị khoá cho tới khi CẢ HAI được giải quyết.
#[test]
fn a_regrouping_for_one_row_does_not_disturb_a_second_untouched_mismatched_row() {
    let root = temp_dir("6-17-unaffected");
    let csv = "He left. She smiled.,He left she smiled\n,Con mo cot nguon day\n";
    let path = write_file(&root, "hai-hang.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    assert_eq!(selected.mismatches.len(), 2, "ca hai hang phai lech cap");
    let row_a = selected
        .mismatches
        .iter()
        .find(|m| !m.source_sentences.is_empty())
        .unwrap();
    let row_b = selected
        .mismatches
        .iter()
        .find(|m| m.source_sentences.is_empty())
        .unwrap();

    let regrouping_a = cuts_regrouping(row_a, row_a.proposed_cuts.clone());
    let rebuilt = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        std::slice::from_ref(&regrouping_a),
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let rebuilt_selected = rebuilt
        .candidates
        .iter()
        .find(|c| c.encoding == rebuilt.selected_encoding)
        .unwrap();
    assert_eq!(
        rebuilt_selected.mismatches.len(),
        1,
        "hang A cap duoc, hang B (chua co quy nhom) van con lai"
    );
    assert_eq!(rebuilt_selected.mismatches[0].row_number, row_b.row_number);

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let err = confirm_bilingual_import(
        &root,
        &state,
        "Chua Xong",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![regrouping_a],
        None,
    )
    .expect_err("con hang B chua giai quyet thi xac nhan phai bi khoa");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualMismatchedRows);
    assert_eq!(err.params().get("count").map(String::as_str), Some("1"));

    cleanup(&root);
}

/// "Bulk accept" — 3 hàng có đề xuất, cộng 1 hàng 1-vs-0 (chỉ giải quyết được bằng Skip): MỘT
/// lượt xác nhận với quy nhóm cho CẢ BỐN hàng phải cặp/giải quyết TRỌN, ghi đúng số segment.
#[test]
fn bulk_accept_resolves_three_proposal_rows_and_a_fourth_skip_only_row_in_one_confirm() {
    let root = temp_dir("6-17-bulk-accept");
    let csv = "A1. A2.,a1 a2\nB1. B2.,b1 b2\nC1. C2.,c1 c2\nHeading Day.,\n";
    let path = write_file(&root, "bulk.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    assert_eq!(selected.mismatches.len(), 4);

    let regroupings: Vec<BilingualRegrouping> = selected
        .mismatches
        .iter()
        .map(|m| {
            if m.target_line.is_empty() {
                skip_regrouping(m)
            } else {
                cuts_regrouping(m, m.proposed_cuts.clone())
            }
        })
        .collect();

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Bulk",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        regroupings,
        None,
    )
    .expect("mot lot xac nhan voi quy nhom cho ca bon hang phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    // 2 + 2 + 2 (ba hang cat duoc) + 1 (hang tieu de, bo qua -- 1 segment chua dich).
    assert_eq!(segments.len(), 7);
    let heading = segments
        .iter()
        .find(|s| s.source_text == "Heading Day.")
        .expect("segment tieu de phai co mat");
    assert!(heading.target_text.is_empty());
    assert_eq!(
        heading.translation_origin, "",
        "segment chua dich khong duoc mang origin bilingual_import"
    );

    cleanup(&root);
}

/// "Skip blank target" — Heading row 1-vs-0, skipped: 1 segment chưa dịch, target rỗng,
/// KHÔNG origin `bilingual_import`; hàng resolved.
#[test]
fn skip_on_a_blank_target_writes_one_untranslated_segment_with_no_bilingual_import_origin() {
    let root = temp_dir("6-17-skip-target");
    let csv = "Chuong Mot,\n";
    let path = write_file(&root, "tieu-de.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = &selected.mismatches[0];
    assert_eq!(m.source_sentences, vec!["Chuong Mot".to_owned()]);
    assert_eq!(m.target_line, "");

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Tieu De",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![skip_regrouping(m)],
        None,
    )
    .expect("bo qua mot hang 1-vs-0 phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].source_text, "Chuong Mot");
    assert_eq!(segments[0].target_text, "");
    assert_eq!(segments[0].translation_origin, "");
    assert_eq!(segments[0].status, "draft");

    cleanup(&root);
}

/// "Skip blank source" — 0-vs-2 row, skipped: bản dịch bị bỏ, 0 segment từ hàng này.
#[test]
fn skip_on_a_blank_source_drops_the_translation_and_yields_zero_segments() {
    let root = temp_dir("6-17-skip-source");
    let csv = ",Mot cau. Hai cau.\nCon Hang Nay.,Dich hang nay.\n";
    let path = write_file(&root, "khong-nguon.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    assert_eq!(selected.mismatches.len(), 1);
    let m = &selected.mismatches[0];
    assert!(m.source_sentences.is_empty());
    assert_eq!(m.target_line, "Mot cau. Hai cau.");
    // §I/O Matrix "Skip blank source" — "count shown in preview": Rust phai cap DUNG so cau
    // dich se bi bo, khong suy tu `initial_cuts.len() + 1` (suy do sai o dung ca 0 cau dich).
    assert_eq!(m.target_sentence_count, 2);
    // Chua ai danh dau Skip cho hang nao -- tong tren CA ung vien phai la 0.
    assert_eq!(selected.skipped_target_sentence_count, 0);

    // 🔴 THÊM (vòng rà đối kháng) — ap quy nhom Skip roi goi lai preview (cung mot lot "rebuild"
    // ma webview lam): hang bien MAT khoi `mismatches` (da giai quyet), nhung tong tren
    // `BilingualEncodingCandidateWire` phai SONG SOT dung 2 -- day la con so "se bi bo neu
    // xac nhan ngay bay gio", khac han `target_sentence_count` cua mot hang CON lech cap.
    let rebuilt = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[skip_regrouping(m)],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc voi quy nhom Skip phai thanh cong");
    let rebuilt_selected = rebuilt
        .candidates
        .iter()
        .find(|c| c.encoding == rebuilt.selected_encoding)
        .unwrap();
    assert!(
        rebuilt_selected.mismatches.is_empty(),
        "hang da duoc giai quyet bang Skip"
    );
    assert_eq!(rebuilt_selected.skipped_target_sentence_count, 2);

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Khong Nguon",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![skip_regrouping(m)],
        None,
    )
    .expect("bo qua mot hang 0-vs-n phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    // 0 segment tu hang bi bo qua + 1 segment tu hang con lai.
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].source_text, "Con Hang Nay.");

    cleanup(&root);
}

/// "Skip refused" — 2-vs-1 row, skip bị gửi từ dây: hàng vẫn ở lại chưa giải quyết, 0 gì được
/// ghi, một lỗi TYPED (không phải một hàng lặng lẽ nằm lại).
#[test]
fn skip_on_a_row_with_sentences_on_both_sides_is_refused_with_a_typed_error() {
    let root = temp_dir("6-17-skip-refused");
    let csv = "He left. She smiled.,He left she smiled\n";
    let path = write_file(&root, "khong-duoc-bo-qua.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = &selected.mismatches[0];

    let err = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[skip_regrouping(m)],
        None,
        BilingualUnit::Sentence,
    )
    .expect_err("bo qua mot hang ca hai phia deu co cau phai bi tu choi TYPED");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualSkipNotAllowed);
    assert_eq!(
        err.params().get("row").map(String::as_str),
        Some(m.row_number.to_string()).as_deref()
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let confirm_err = confirm_bilingual_import(
        &root,
        &state,
        "Bi Tu Choi",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![skip_regrouping(m)],
        None,
    )
    .expect_err("cung phai bi tu choi luc xac nhan");
    assert_eq!(
        confirm_err.message_key(),
        MessageKey::ImportBilingualSkipNotAllowed
    );
    assert_eq!(entry_count(&root), 1, "0 Work nao duoc ghi");

    cleanup(&root);
}

/// "Cancel" — quy nhóm chỉ sống trong tham số MỖI LƯỢT gọi (không state phía Rust); huỷ =
/// không gọi `confirm_bilingual_import` nữa, 0 Work ghi xuống, KHÔNG cần một API "clear" riêng
/// (khác state phía webview, xem `bilingualImportPreviewState.ts`). Test này khoá đúng vế
/// RUST: một quy nhóm ĐÃ TÍNH không có tác dụng nếu không đi qua CHÍNH lượt xác nhận.
#[test]
fn a_computed_regrouping_never_writes_unless_the_very_confirm_call_carries_it() {
    let root = temp_dir("6-17-cancel");
    let csv = "He left. She smiled.,He left she smiled\n";
    let path = write_file(&root, "huy.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = &selected.mismatches[0];
    let _regrouping = cuts_regrouping(m, m.proposed_cuts.clone()); // nguoi dung da bam mot cho cat...

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    cancel_import_preview(&state); // ...roi huy truoc khi xac nhan.

    let err = confirm_bilingual_import(
        &root,
        &state,
        "Da Huy",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect_err("huy phai don sach nguon dang cho -- xac nhan sau do phai bi tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportNoPendingSource);
    assert_eq!(
        entry_count(&root),
        1,
        "0 .atproj nao duoc ghi sau mot luot huy -- chi con tep .csv vua tao"
    );

    cleanup(&root);
}

/// "Unaffected regrouping" — §I/O Matrix: quy nhom lam o luot CHUA bat tieu de van con hieu luc
/// sau khi bat "hang 1 la tieu de". Hang bi bo la hang 1; `row_number` cua hang da sua khong doi
/// va hai o cua no cung khong doi, nen anh chup van khop va hang van cap duoc -- ca luc xem truoc
/// lan luc ghi xuong dia.
#[test]
fn a_regrouping_survives_a_header_toggle_that_does_not_touch_its_row() {
    let root = temp_dir("6-17-header-toggle");
    // Hang 1 cap 1-1 (mot cau moi ben) nen chi hang 2 lech cap.
    let csv = "Nguon,Dich\nHe left. She smiled.,He left she smiled\n";
    let path = write_file(&root, "bat-tieu-de.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .unwrap();
    let m = selected
        .mismatches
        .iter()
        .find(|m| m.row_number == 2)
        .expect("hang 2 phai lech cap")
        .clone();
    let regrouping = cuts_regrouping(&m, m.proposed_cuts.clone());

    // BAT tieu de -- hang 1 bi bo TRUOC khi tach Chuong, hang 2 giu nguyen so hang va noi dung.
    let rebuilt = preview_bilingual_import(
        &shape,
        "en",
        &[],
        None,
        0,
        1,
        true,
        std::slice::from_ref(&regrouping),
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let rebuilt_selected = rebuilt
        .candidates
        .iter()
        .find(|c| c.encoding == rebuilt.selected_encoding)
        .unwrap();
    assert!(
        rebuilt_selected.mismatches.is_empty(),
        "bat tieu de khong dung toi hang 2 thi khong duoc lam mat hieu luc quy nhom cua no"
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Bat Tieu De",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        true,
        vec![regrouping],
        None,
    )
    .expect("xac nhan phai thanh cong");

    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(
        segments.len(),
        2,
        "hang tieu de da bi bo, hang 2 cap thanh dung hai segment"
    );
    assert_eq!(segments[0].source_text, "He left.");
    assert_eq!(segments[1].source_text, "She smiled.");

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// AI-4 — hai lượt xác nhận CHỒNG NHAU trên CÙNG một nguồn đang chờ
// ═════════════════════════════════════════════════════════════════════════════════

/// 🔴 **Sinh đôi song ngữ của
/// `segment_contract.rs::two_concurrent_confirms_on_the_same_pending_source_produce_exactly_one_work_not_two`**
/// (vòng rà đối kháng 2, mục 14 — nhánh văn xuôi). Nhánh song ngữ mang ĐÚNG hình dạng ấy —
/// `let mut guard = state.lock()` ở `project.rs:3744`, `shape` clone ra từ dưới khoá,
/// `create_work`, rồi `*guard = None` ở `:3772` — nhưng chưa có ca nào canh nó: thu hẹp khoá
/// lại thành "đọc-clone-rồi-thả, sau đó mới `create_work`" đi qua trọn bộ test.
///
/// **Vì sao ca này ra đời đúng lúc này (AI-4).** Trước AI-4 vỏ IPC
/// `wire::confirm_bilingual_import` là `#[tauri::command]` trần, nên tauri chạy nó trên luồng
/// chính và HAI lời gọi không thể chồng nhau — khoá rộng là một bất biến chưa ai kiểm được
/// thiệt hại. AI-4 lật vỏ đó sang `#[tauri::command(async)]` (thân hàm chạy trên một luồng
/// worker tokio), nên hai lời gọi IPC gần như cùng lúc nay CHẠY SONG SONG THẬT, và khoá rộng
/// trở thành thứ duy nhất chắn giữa chúng.
///
/// Ca này gọi thẳng HÀM THUẦN qua hai luồng thật (`std::thread::scope`), không qua webview:
/// đúng khuôn ca văn xuôi, và nó đo được chính mệnh đề về khoá mà `(async)` vừa đưa vào tầm.
///
/// **Đối chứng đỏ đã chạy (2026-09-15):** thu hẹp khoá trong `confirm_bilingual_import`
/// thành đọc-clone-`drop(guard)`-rồi-`create_work` ⇒ ca này ĐỎ (hai lượt cùng `Ok`); trả
/// khoá về hình dạng cũ ⇒ XANH lại.
#[test]
fn two_concurrent_bilingual_confirms_on_the_same_pending_source_produce_exactly_one_work_not_two() {
    let root = temp_dir("bilingual-confirm-race");
    let csv = "Cau mot day.,Cau mot dich.\n";
    let path = write_file(&root, "race.csv", csv.as_bytes());

    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);

    // 🔵 THEM 2026-09-15 (AI-4, vong ra 3) -- truoc do hai `spawn` chay khong co diem hen, nen
    // ket qua cua ca nay phu thuoc vao lich dinh thoi: neu luong 1 kip xong `create_work` va
    // don o nho TRUOC khi luong 2 doc no, mot cay ĐA HONG van cho dung mot `Ok` + mot
    // `import.no_pending_source` -- chinh hai menh de ca nay assert -- va ca nay XANH.
    //
    // ⚠️ **PHEP DO, khong phai mot suy luan.** Do 2026-09-15 tren macOS cua Ice, cay da hong
    // (khoa `PendingImportSourceState` thu hep thanh doc-clone-`drop`-roi-`create_work`):
    //   CO `Barrier`    : 10/10 luot DO
    //   KHONG `Barrier` : 10/10 luot DO
    // Tuc la o day `Barrier` KHONG bien mot luot xanh gia thanh do -- kich ban xanh gia da
    // KHONG tai lap duoc tren may nay. No van duoc giu lai vi no go su phu thuoc ay bang CAU
    // TRUC: 10/10 tren mot macOS nhan roi khong noi gi ve mot runner Windows dang tai nang,
    // noi hai `spawn` de bi noi tiep hon nhieu. Day la bao hiem CO LY DO, khong phai mot
    // khuyet tat da do -- dung trich no nhu bang chung rang ca nay tung xanh gia.
    let gate = std::sync::Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let h1 = scope.spawn(|| {
            gate.wait();
            confirm_bilingual_import(
                &root,
                &state,
                "Race A",
                "en",
                "",
                "UTF-8",
                Vec::new(),
                None,
                0,
                1,
                false,
                Vec::new(),
                None,
            )
        });
        let h2 = scope.spawn(|| {
            gate.wait();
            confirm_bilingual_import(
                &root,
                &state,
                "Race B",
                "en",
                "",
                "UTF-8",
                Vec::new(),
                None,
                0,
                1,
                false,
                Vec::new(),
                None,
            )
        });
        [
            h1.join().expect("luong 1 panic"),
            h2.join().expect("luong 2 panic"),
        ]
    });

    let successes = results.iter().filter(|r| r.is_ok()).count();
    let failures: Vec<_> = results.iter().filter(|r| r.is_err()).collect();
    assert_eq!(
        successes, 1,
        "ky vong DUNG MOT luot xac nhan song ngu thanh cong tu MOT nguon dang cho -- hai luot \
         cung Ok nghia la khoa `PendingImportSourceState` da bi thu hep, va MOT nguon vua sinh \
         ra HAI Tac pham. Nhan duoc: {results:?}"
    );
    assert_eq!(
        failures.len(),
        1,
        "luot con lai phai bi tu choi (nguon dang cho da bi don): {results:?}"
    );
    for err in &failures {
        let Err(e) = err else { unreachable!() };
        assert_eq!(
            e.code(),
            "import.no_pending_source",
            "luot thua phai bi tu choi vi HET nguon dang cho, khong phai vi mot ly do khac: {e:?}"
        );
    }

    for opened in results.into_iter().flatten() {
        drop(opened.store);
    }
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.16b — bộ lọc "cần xem" cho bản xem trước song ngữ (FR132, tầng 4 TÁI DÙNG qua
// `build_chapter_split_preview_wire`, đúng đường sản phẩm `preview_bilingual_import`).
// review.rs::tests và segment_contract.rs đã canh RIÊNG hai hàng ma trận thuần-toán học
// ("một tín hiệu suy biến" — `a_degenerate_iqr_excludes_only_that_signal`) không lặp lại
// ở đây; `classify` không bị đụng (spec §Boundaries: 0 dòng).
// ═════════════════════════════════════════════════════════════════════════════════

/// I/O Matrix "Table parse fails for a candidate" — một ứng viên (KHÔNG phải ứng viên đang
/// chọn) không ra bảng hợp lệ (`TooFewColumns`) không kéo cả lượt xem trước xuống: `chapters`
/// của ĐÚNG ứng viên đó là `None`, ứng viên đang chọn vẫn có khối tách Chương thật.
///
/// Tệp ASCII thuần: bốn ứng viên byte-đơn-vị (UTF-8/GB18030/GBK/Big5) giải mã GIỐNG HỆT nhau
/// (đúng "phép biểu quyết cùng một chuỗi", `encoding.rs` đầu tệp) nên ứng viên đang chọn (tự
/// đoán UTF-8, tin cậy cao) ra bảng hợp lệ hai cột — nhưng UTF-16LE giải mã CÙNG dải byte ASCII
/// đó ra một chuỗi CJK vô nghĩa (`encoding.rs:25`: `b"abcd"` → `扡摣`, không lỗi, không panic)
/// mà không dấu phẩy ASCII nào còn sống sót qua phép ghép cặp byte — đúng một cột, dưới hai.
#[test]
fn a_table_parse_failure_on_a_non_selected_candidate_leaves_its_chapters_none_others_unaffected() {
    let root = temp_dir("candidate-table-parse-fails");
    let csv = "Cau nguon mot,Cau dich mot\nCau nguon hai,Cau dich hai\n";
    let path = write_file(&root, "ascii-hai-cot.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");

    let preview = preview_bilingual_import(&shape, "en", &[], None, 0, 1, false, &[], None, BilingualUnit::Sentence)
        .expect("mot ung vien hong KHONG duoc keo ca luot xem truoc xuong khi no khong phai ung vien dang chon");

    assert_eq!(
        preview.selected_encoding, "UTF-8",
        "tien de: tep ASCII thuan tu doan UTF-8, tin cay cao"
    );
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    assert!(
        selected.chapters.is_some(),
        "ung vien dang chon van phai co khoi tach Chuong that"
    );

    let utf16 = preview
        .candidates
        .iter()
        .find(|c| c.encoding == "UTF-16LE")
        .expect("dai nam ung vien luon co UTF-16LE");
    assert!(
        utf16.chapters.is_none(),
        "UTF-16LE giai ma ASCII ra chuoi khong con dau phay -- table-parse phai that bai, chapters phai None"
    );
    assert!(utf16.rows.is_empty(), "ung vien loi khong mang hang nao");

    cleanup(&root);
}

/// I/O Matrix "Ten bilingual Chapters, all three signals measurable" + "One Chapter unusually
/// short" — mười Chương THẬT trên đường sản phẩm, mỗi Chương hai hàng (tiêu đề + nội dung) để
/// `length` (cột NGUỒN của cả hai hàng cộng lại) tản rộng thật, cùng quy ước
/// `review_contract.rs::a_very_short_chapter_among_ten_real_ones_is_flagged_short_length`.
#[test]
fn ten_bilingual_chapters_show_chip_counts_and_flag_the_short_one() {
    let root = temp_dir("chip-short");
    let mut csv = String::new();
    for i in 0..10 {
        let content_source = if i == 9 {
            "x".repeat(5)
        } else {
            "a".repeat(500 + i * 20)
        };
        csv.push_str(&format!("CHUONG {:02},dich tieu de {i}\n", i + 1));
        csv.push_str(&format!("{content_source},dich noi dung {i}\n"));
    }
    let path = write_file(&root, "muoi-chuong.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let pattern = ChapterPattern::literal("CHUONG");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        Some(&pattern),
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    let chapters_wire = selected
        .chapters
        .as_ref()
        .expect("duong co mau phai co khoi tach Chuong");

    assert_eq!(chapters_wire.chapter_count, 10);
    assert!(
        !chapters_wire.already_chaptered,
        "duong song ngu khong bao gio la hinh dang da chia Chuong"
    );
    assert!(
        chapters_wire.any_signal_participated,
        "10 Chuong voi length tan rong phai co hang rao"
    );
    let last = chapters_wire.chapters.last().expect("Chuong thu muoi");
    assert!(last.needs_review, "Chuong cuc ngan phai la CAN XEM");
    assert!(last.review_causes.contains(&ReviewCauseWire::ShortLength));
    assert_eq!(chapters_wire.needs_review_count, 1);
    assert_eq!(chapters_wire.clean_count, 9);
    assert_eq!(
        chapters_wire.broken_item_count, 0,
        "duong song ngu khong co khai niem muc hong"
    );

    cleanup(&root);
}

/// I/O Matrix "Cleanup rules hit only the target column" (Decision 2) — luật làm sạch chỉ
/// khớp ở CỘT ĐÍCH, cột nguồn 0 chỗ khớp; Chương vẫn bị gắn `high_cleanup_matches` vì Decision
/// 2 cộng CẢ HAI cột vào một tổng. Đối chứng cho chính rule đó: nếu tổng bị co về CHỈ cột
/// nguồn (Decision 2 gãy), `cleanup_match_count` của mọi Chương tụt về `Some(0)`, tín hiệu suy
/// biến (IQR = 0), và Chương thứ mười không còn bị gắn cờ — cả hai assert dưới đây đỏ.
#[test]
fn cleanup_matches_only_in_the_target_column_still_flags_the_chapter() {
    let root = temp_dir("cleanup-target-only");
    let mut csv = String::new();
    let counts = [1usize, 2, 3, 4, 5, 6, 7, 8, 9, 200];
    for (i, &count) in counts.iter().enumerate() {
        csv.push_str(&format!("CHUONG {:02},de\n", i + 1));
        let target = "QUANGCAO ".repeat(count);
        csv.push_str(&format!("Noi dung nguon khong doi.,{target}\n"));
    }
    let path = write_file(&root, "cleanup-dich.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let pattern = ChapterPattern::literal("CHUONG");
    let rule = CleanupRule {
        tier: CleanupRuleTier::Global,
        id: 1,
        pattern: "QUANGCAO".to_owned(),
        kind: CleanupRuleKind::Literal,
        enabled: true,
    };

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[rule],
        Some(&pattern),
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    let chapters_wire = selected
        .chapters
        .as_ref()
        .expect("duong co mau phai co khoi tach Chuong");

    assert_eq!(chapters_wire.chapter_count, 10);
    for (i, chapter) in chapters_wire.chapters.iter().enumerate() {
        assert_eq!(
            chapter.cleanup_match_count,
            Some(counts[i]),
            "Chuong {i}: tong phai bang DUNG so QUANGCAO o cot dich -- cot nguon 0 cho khop"
        );
    }
    let last = chapters_wire.chapters.last().expect("Chuong thu muoi");
    assert!(
        last.needs_review,
        "200 cho khop o cot dich phai vuot hang rao"
    );
    assert!(
        last.review_causes
            .contains(&ReviewCauseWire::HighCleanupMatches)
    );
    assert!(
        !last.review_causes.contains(&ReviewCauseWire::ShortLength),
        "length khong doi giua cac Chuong -- suy bien, khong duoc gan co"
    );
    assert_eq!(chapters_wire.needs_review_count, 1);
    assert_eq!(chapters_wire.clean_count, 9);

    cleanup(&root);
}

/// I/O Matrix "Normalize joins lines only in the target column" (Decision 2) — dòng bị NỐI
/// chỉ ở CỘT ĐÍCH (cột nguồn nguyên một dòng, 0 lần nối); Chương vẫn bị gắn `high_joined_lines`.
#[test]
fn joined_lines_only_in_the_target_column_still_flags_the_chapter() {
    let root = temp_dir("joined-target-only");
    let mut csv = String::new();
    // So dong moi o dich = i + 2 (2..=10 dong -> noi 1..=9 lan, tan rong that); Chuong thu
    // muoi 51 dong -> noi 50 lan, vuot han chin Chuong con lai.
    let line_counts = [2usize, 3, 4, 5, 6, 7, 8, 9, 10, 51];
    for (i, &n) in line_counts.iter().enumerate() {
        csv.push_str(&format!("CHUONG {:02},de\n", i + 1));
        let lines: Vec<String> = (0..n).map(|k| format!("dong {k}")).collect();
        let target_cell = format!("\"{}\"", lines.join("\n"));
        csv.push_str(&format!("Noi dung nguon khong doi.,{target_cell}\n"));
    }
    let path = write_file(&root, "noi-dong-dich.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let pattern = ChapterPattern::literal("CHUONG");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        Some(&pattern),
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    let chapters_wire = selected
        .chapters
        .as_ref()
        .expect("duong co mau phai co khoi tach Chuong");

    assert_eq!(chapters_wire.chapter_count, 10);
    for (i, chapter) in chapters_wire.chapters.iter().enumerate() {
        assert_eq!(
            chapter.joined_line_count_in_chapter,
            Some(line_counts[i] - 1),
            "Chuong {i}: so lan noi phai bang DUNG (so dong - 1) cua cot dich -- cot nguon 0 lan noi"
        );
    }
    let last = chapters_wire.chapters.last().expect("Chuong thu muoi");
    assert!(last.needs_review);
    assert!(
        last.review_causes
            .contains(&ReviewCauseWire::HighJoinedLines)
    );
    assert_eq!(chapters_wire.needs_review_count, 1);
    assert_eq!(chapters_wire.clean_count, 9);

    cleanup(&root);
}

/// I/O Matrix "Cleanup count `null` for one Chapter, fence live" + "Chapter missing both
/// optional signals" — một Chương THIẾU HẲN cột đích (hàng cụt cột: bảng khai ba cột nhưng
/// Chương này chỉ có hai) trong khi chín Chương còn lại đủ ba cột VÀ tản rộng thật ở cột đích
/// (hàng rào SỐNG). Chương cụt cột phải là CẦN XEM với `not_measured`, KHÔNG BAO GIỜ sạch, và
/// `not_measured` chỉ xuất hiện ĐÚNG MỘT LẦN dù CẢ HAI tín hiệu cùng thiếu (bất biến thứ hai
/// của `ReviewVerdict`, xem `core::segment::review.rs`).
#[test]
fn a_chapter_missing_the_target_column_entirely_is_not_measured_never_clean() {
    let root = temp_dir("ragged-column");
    let mut csv = String::new();
    for i in 0..9 {
        csv.push_str(&format!("CHUONG {:02},junk,de\n", i + 1));
        let target = "QUANGCAO ".repeat(i + 1);
        csv.push_str(&format!("Noi dung nguon khong doi.,junk,{target}\n"));
    }
    // Chuong thu muoi -- CUT COT: chi hai cot (0, 1), cot dich (chi so 2) khong ton tai o CA
    // HAI hang cua no (tieu de lan noi dung).
    csv.push_str("CHUONG 10,junk\n");
    csv.push_str("Noi dung nguon khong doi.,junk\n");

    let path = write_file(&root, "cut-cot.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let pattern = ChapterPattern::literal("CHUONG");
    let rule = CleanupRule {
        tier: CleanupRuleTier::Global,
        id: 1,
        pattern: "QUANGCAO".to_owned(),
        kind: CleanupRuleKind::Literal,
        enabled: true,
    };

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[rule],
        Some(&pattern),
        0,
        2,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    let chapters_wire = selected
        .chapters
        .as_ref()
        .expect("duong co mau phai co khoi tach Chuong");

    assert_eq!(chapters_wire.chapter_count, 10);
    assert!(
        chapters_wire.any_signal_participated,
        "chin Chuong con lai tan rong that o cot dich"
    );
    let last = chapters_wire.chapters.last().expect("Chuong thu muoi");
    assert_eq!(
        last.cleanup_match_count, None,
        "Chuong cut cot dich khong do duoc luat lam sach"
    );
    assert_eq!(
        last.joined_line_count_in_chapter, None,
        "cung ly do -- cot dich khong ton tai de do"
    );
    assert!(
        last.needs_review,
        "gia tri null duoi mot hang rao TON TAI phai la CAN XEM"
    );
    assert_eq!(
        last.review_causes,
        vec![ReviewCauseWire::NotMeasured],
        "NotMeasured phai xuat hien DUNG MOT LAN du hai tin hieu cung thieu"
    );
    for (i, chapter) in chapters_wire.chapters.iter().enumerate().take(9) {
        assert!(
            !chapter.needs_review,
            "Chuong {i}: du du lieu, khong duoc gan co oan"
        );
    }
    assert_eq!(chapters_wire.needs_review_count, 1);
    assert_eq!(chapters_wire.clean_count, 9);

    cleanup(&root);
}

/// I/O Matrix "Fewer than four Chapters" — dưới bốn Chương thật, không tín hiệu nào tham gia,
/// và không Chương nào bị phán "cần xem"/"sạch" theo một hàng rào không tồn tại.
#[test]
fn fewer_than_four_bilingual_chapters_makes_no_signal_participate() {
    let root = temp_dir("fewer-than-four");
    let csv = "CHUONG MOT,mot\nCHUONG HAI,hai ba\nCHUONG BA,bon nam sau\n";
    let path = write_file(&root, "ba-chuong-ngan.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let pattern = ChapterPattern::literal("CHUONG");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        Some(&pattern),
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    let chapters_wire = selected
        .chapters
        .as_ref()
        .expect("duong co mau phai co khoi tach Chuong");

    assert_eq!(chapters_wire.chapter_count, 3);
    assert!(
        !chapters_wire.any_signal_participated,
        "N = 3 phai bao 'chua du Chuong de so', khong tin hieu nao duoc tham gia"
    );
    for chapter in &chapters_wire.chapters {
        assert!(
            !chapter.needs_review,
            "khong tin hieu nao tham gia thi khong Chuong nao bi phan"
        );
    }

    cleanup(&root);
}

/// `broken_item_count` truyền `0` trên đường song ngữ — I/O Matrix nêu tên riêng vì đây là
/// nơi §Always spec 6.16b buộc hằng số đó, khác đường URL (Story 6.10) truyền số mục hỏng
/// thật. Đối chứng: nếu tham số đổi thành khác `0`, `needs_review_count` cộng thêm sai.
#[test]
fn broken_item_count_is_always_zero_on_the_bilingual_path() {
    let root = temp_dir("broken-zero");
    let long = "b".repeat(500);
    let mut csv = String::new();
    for i in 0..6 {
        csv.push_str(&format!("CHUONG {i},de\n"));
        csv.push_str(&format!("{long},dich\n"));
    }
    let path = write_file(&root, "sau-chuong.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le phai doc duoc");
    let pattern = ChapterPattern::literal("CHUONG");

    let preview = preview_bilingual_import(
        &shape,
        "en",
        &[],
        Some(&pattern),
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong");
    let selected = preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon phai co mat trong dai");
    let chapters_wire = selected
        .chapters
        .as_ref()
        .expect("duong co mau phai co khoi tach Chuong");

    assert_eq!(chapters_wire.chapter_count, 6);
    assert_eq!(
        chapters_wire.broken_item_count, 0,
        "duong song ngu khong co khai niem muc hong URL"
    );
    assert_eq!(
        chapters_wire.needs_review_count, 0,
        "khong tin hieu nao gan co that tren tap nay"
    );
    assert_eq!(chapters_wire.clean_count, 6);

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.16c (FR115) — nguon `.docx`: hang cua mot bang thay cho giai ma + parse_rows
// ═════════════════════════════════════════════════════════════════════════════════

mod docx_source {
    use super::*;
    use docx_rs::{Docx, Paragraph, Run, Table, TableCell, TableRow};

    fn para(text: &str) -> Paragraph {
        Paragraph::new().add_run(Run::new().add_text(text))
    }

    fn cell(text: &str) -> TableCell {
        TableCell::new().add_paragraph(para(text))
    }

    fn table(rows: &[&[&str]]) -> Table {
        Table::new(
            rows.iter()
                .map(|r| TableRow::new(r.iter().map(|c| cell(c)).collect()))
                .collect(),
        )
    }

    fn pack(docx: Docx) -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        docx.build()
            .pack(&mut buf)
            .expect("dong goi .docx fixture that bai");
        buf.into_inner()
    }

    const THREE_ROWS: [&[&str]; 3] = [
        &["Cau mot nguon.", "Cau mot dich."],
        &["Cau hai nguon. Cau ba nguon.", "Cau hai dich. Cau ba dich."],
        &["Cau bon nguon.", "Cau bon dich."],
    ];

    fn confirm(
        root: &Path,
        state: &PendingImportSourceState,
        name: &str,
        has_header: bool,
        table_index: Option<usize>,
    ) -> Result<thoixao_lib::commands::project::OpenWork, thoixao_lib::core::i18n::IpcError> {
        confirm_bilingual_import(
            root,
            state,
            name,
            "en",
            "",
            "UTF-8",
            Vec::new(),
            None,
            0,
            1,
            has_header,
            Vec::new(),
            table_index,
        )
    }

    #[test]
    fn a_single_top_level_table_writes_the_same_segments_as_the_equivalent_csv() {
        let root = temp_dir("docx-one-table");
        let docx_path = write_file(
            &root,
            "mot-bang.docx",
            &pack(
                Docx::new()
                    .add_paragraph(para("Mo dau."))
                    .add_table(table(&THREE_ROWS)),
            ),
        );
        let csv = "Cau mot nguon.,Cau mot dich.\n\"Cau hai nguon. Cau ba nguon.\",\"Cau hai dich. Cau ba dich.\"\nCau bon nguon.,Cau bon dich.\n";
        let csv_path = write_file(&root, "mot-bang.csv", csv.as_bytes());

        let shape = import_bilingual_file(&docx_path).expect("docx mot bang phai doc duoc");
        let preview = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        assert_eq!(preview.source_tables.len(), 1);
        assert_eq!(preview.table_index, Some(0));
        assert!(!preview.table_choice_required);
        assert_eq!(preview.row_count, 3);
        assert_eq!(
            preview.candidates.len(),
            1,
            "nguon bang khong do bang ma: dung mot ung vien"
        );
        assert!(entry_count(&root) == 2, "0 byte .atproj truoc xac nhan");

        let state = pending_state();
        stash_pending_import_source_for(&state, shape, None, None);
        let from_docx = confirm(&root, &state, "Tu Docx", false, None).expect("xac nhan docx");

        let csv_state = pending_state();
        stash_pending_import_source_for(
            &csv_state,
            import_bilingual_file(&csv_path).expect("csv"),
            None,
            None,
        );
        let from_csv = confirm(&root, &csv_state, "Tu Csv", false, None).expect("xac nhan csv");

        let docx_chapters = read_chapters(&from_docx.store);
        let csv_chapters = read_chapters(&from_csv.store);
        assert_eq!(docx_chapters.len(), 1);
        assert_eq!(docx_chapters[0].status, "in_progress");
        let docx_segments = read_segments(&from_docx.store, docx_chapters[0].id);
        assert_eq!(docx_segments.len(), 4);
        assert_eq!(
            docx_segments,
            read_segments(&from_csv.store, csv_chapters[0].id)
        );
        assert!(
            docx_segments
                .iter()
                .all(|s| s.translation_origin == "bilingual_import" && s.status == "draft")
        );

        cleanup(&root);
    }

    #[test]
    fn several_tables_without_a_choice_show_the_list_lock_confirm_and_write_nothing() {
        let root = temp_dir("docx-two-tables");
        let bytes = pack(
            Docx::new()
                .add_table(table(&[&["A nguon.", "A dich."]]))
                .add_paragraph(para("Giua."))
                .add_table(table(&[&["B nguon.", "B dich."], &["C nguon.", "C dich."]])),
        );
        let path = write_file(&root, "hai-bang.docx", &bytes);
        let shape = import_bilingual_file(&path).expect("doc");

        let preview = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("khong phai loi");
        assert!(preview.table_choice_required);
        assert_eq!(preview.table_index, None);
        assert_eq!(preview.source_tables.len(), 2);
        assert_eq!(
            (
                preview.source_tables[0].row_count,
                preview.source_tables[1].row_count
            ),
            (1, 2)
        );
        assert_eq!(preview.row_count, 0);
        assert!(preview.candidates.is_empty());

        let state = pending_state();
        stash_pending_import_source_for(&state, shape, None, None);
        let before = entry_count(&root);
        let err = confirm(&root, &state, "Chua Chon", false, None)
            .expect_err("chua chon phai bi tu choi");
        assert_eq!(err.message_key(), MessageKey::ImportBilingualTableNotChosen);
        assert_eq!(err.params().get("count").map(String::as_str), Some("2"));
        assert_eq!(entry_count(&root), before, "0 Work");

        cleanup(&root);
    }

    #[test]
    fn choosing_a_table_previews_and_writes_exactly_that_tables_rows() {
        let root = temp_dir("docx-choose");
        let bytes = pack(
            Docx::new()
                .add_table(table(&[&["A nguon.", "A dich."]]))
                .add_table(table(&[&["B nguon.", "B dich."], &["C nguon.", "C dich."]])),
        );
        let path = write_file(&root, "chon-bang.docx", &bytes);
        let shape = import_bilingual_file(&path).expect("doc");

        let preview = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            Some(1),
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        assert_eq!(preview.table_index, Some(1));
        assert!(!preview.table_choice_required);
        assert_eq!(preview.row_count, 2);
        assert_eq!(
            preview.sample_rows[0],
            vec!["B nguon.".to_owned(), "B dich.".to_owned()]
        );

        let state = pending_state();
        stash_pending_import_source_for(&state, shape, None, None);
        let opened = confirm(&root, &state, "Bang Hai", false, Some(1)).expect("xac nhan");
        let chapters = read_chapters(&opened.store);
        let segments = read_segments(&opened.store, chapters[0].id);
        let sources: Vec<&str> = segments.iter().map(|s| s.source_text.as_str()).collect();
        assert_eq!(sources, vec!["B nguon.", "C nguon."]);

        cleanup(&root);
    }

    #[test]
    fn an_out_of_range_table_index_is_refused_naming_index_and_count_never_falling_back() {
        let root = temp_dir("docx-out-of-range");
        let bytes = pack(
            Docx::new()
                .add_table(table(&[&["A nguon.", "A dich."]]))
                .add_table(table(&[&["B nguon.", "B dich."]])),
        );
        let path = write_file(&root, "ngoai-khoang.docx", &bytes);
        let shape = import_bilingual_file(&path).expect("doc");

        let err = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            Some(2),
            BilingualUnit::Sentence,
        )
        .expect_err("chi so ngoai khoang phai bi tu choi o man xem truoc");
        assert_eq!(
            err.message_key(),
            MessageKey::ImportBilingualTableOutOfRange
        );
        assert_eq!(err.params().get("index").map(String::as_str), Some("3"));
        assert_eq!(err.params().get("count").map(String::as_str), Some("2"));

        let state = pending_state();
        stash_pending_import_source_for(&state, shape, None, None);
        let before = entry_count(&root);
        let err = confirm(&root, &state, "Ngoai Khoang", false, Some(7))
            .expect_err("xac nhan cung bi tu choi");
        assert_eq!(
            err.message_key(),
            MessageKey::ImportBilingualTableOutOfRange
        );
        assert_eq!(entry_count(&root), before, "0 Work");

        let single = pack(Docx::new().add_table(table(&[&["A nguon.", "A dich."]])));
        let single_shape =
            import_bilingual_file(&write_file(&root, "mot.docx", &single)).expect("doc");
        let err = preview_bilingual_import(
            &single_shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            Some(1),
            BilingualUnit::Sentence,
        )
        .expect_err("mot bang: chi so 1 van ngoai khoang");
        assert_eq!(
            err.message_key(),
            MessageKey::ImportBilingualTableOutOfRange
        );

        cleanup(&root);
    }

    fn no_table_refusal(bytes: Vec<u8>, name: &str) {
        let root = temp_dir(name);
        let path = write_file(&root, &format!("{name}.docx"), &bytes);
        let err = import_bilingual_file(&path).expect_err("khong co bang hai cot phai bi tu choi");
        assert_eq!(
            thoixao_lib::core::i18n::IpcError::from(err).message_key(),
            MessageKey::ImportBilingualNoTable
        );
        assert_eq!(entry_count(&root), 1, "0 Work");
        cleanup(&root);
    }

    #[test]
    fn a_docx_with_no_table_is_refused_as_having_no_two_column_table() {
        no_table_refusal(
            pack(Docx::new().add_paragraph(para("Chi co doan van."))),
            "docx-no-table",
        );
    }

    #[test]
    fn a_docx_whose_only_two_column_table_is_nested_is_refused() {
        let nested = table(&[&["N nguon.", "N dich."]]);
        let outer = Table::new(vec![TableRow::new(vec![
            TableCell::new()
                .add_paragraph(para("Ngoai."))
                .add_table(nested),
        ])]);
        no_table_refusal(pack(Docx::new().add_table(outer)), "docx-only-nested");
    }

    #[test]
    fn a_one_column_table_with_a_blank_two_cell_row_is_refused_as_having_no_two_column_table() {
        no_table_refusal(
            pack(Docx::new().add_table(table(&[&["Mot cot."], &["", ""]]))),
            "docx-blank-wide-row",
        );
    }

    #[test]
    fn a_docx_with_only_one_column_tables_is_refused() {
        no_table_refusal(
            pack(Docx::new().add_table(table(&[&["Mot cot."], &["Van mot cot."]]))),
            "docx-one-column",
        );
    }

    #[test]
    fn a_nested_table_inside_a_two_column_table_does_not_count_and_does_not_refuse() {
        let root = temp_dir("docx-nested-plus-top");
        let nested = table(&[&["N nguon.", "N dich."]]);
        let outer = Table::new(vec![TableRow::new(vec![
            TableCell::new()
                .add_paragraph(para("Nguon ngoai."))
                .add_table(nested),
            cell("Dich ngoai."),
        ])]);
        let shape = import_bilingual_file(&write_file(
            &root,
            "long.docx",
            &pack(Docx::new().add_table(outer)),
        ))
        .expect("doc");
        let preview = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        assert_eq!(
            preview.source_tables.len(),
            1,
            "bang long khong vao danh sach"
        );
        assert!(!preview.table_choice_required);
        cleanup(&root);
    }

    #[test]
    fn a_one_column_table_beside_a_two_column_table_lists_only_the_two_column_one_and_uses_it() {
        let root = temp_dir("docx-one-and-two");
        let bytes = pack(
            Docx::new()
                .add_table(table(&[&["Mot cot."]]))
                .add_table(table(&[&["Nguon.", "Dich."]])),
        );
        let shape = import_bilingual_file(&write_file(&root, "mot-hai.docx", &bytes)).expect("doc");
        let preview = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        assert_eq!(preview.source_tables.len(), 1);
        assert_eq!(preview.table_index, Some(0));
        assert_eq!(
            preview.sample_rows[0],
            vec!["Nguon.".to_owned(), "Dich.".to_owned()]
        );
        cleanup(&root);
    }

    #[test]
    fn a_multi_paragraph_cell_stays_in_one_cell_and_a_mismatched_row_locks_confirm() {
        let root = temp_dir("docx-multi-paragraph");
        let two_paragraphs = TableCell::new()
            .add_paragraph(para("Doan mot."))
            .add_paragraph(para("Doan hai."));
        let t = Table::new(vec![TableRow::new(vec![
            two_paragraphs,
            cell("Chi mot cau dich."),
        ])]);
        let shape = import_bilingual_file(&write_file(
            &root,
            "nhieu-doan.docx",
            &pack(Docx::new().add_table(t)),
        ))
        .expect("doc");

        let preview = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        assert_eq!(preview.sample_rows[0][0], "Doan mot.\nDoan hai.");
        let selected = &preview.candidates[0];
        assert_eq!(
            selected.mismatches.len(),
            1,
            "hang lech cap vao danh sach lech cap"
        );

        let state = pending_state();
        stash_pending_import_source_for(&state, shape, None, None);
        let err = confirm(&root, &state, "Lech", false, None).expect_err("lech cap khoa xac nhan");
        assert_eq!(err.message_key(), MessageKey::ImportBilingualMismatchedRows);

        cleanup(&root);
    }

    #[test]
    fn the_header_checkbox_drops_the_first_table_row_and_row_numbers_follow_the_table() {
        let root = temp_dir("docx-header");
        let bytes = pack(Docx::new().add_table(table(&[
            &["Nguon", "Dich"],
            &["", ""],
            &["Mot nguon.", "Mot dich."],
        ])));
        let shape = import_bilingual_file(&write_file(&root, "tieu-de.docx", &bytes)).expect("doc");

        let off = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        let on = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            true,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        assert_eq!(off.row_count, 2, "hang rong khong tinh");
        assert_eq!(on.row_count, 1);
        assert_eq!(on.sample_rows[0][0], "Mot nguon.");
        cleanup(&root);
    }

    #[test]
    fn a_csv_or_tsv_source_lists_no_tables_and_ignores_table_index() {
        let root = temp_dir("docx-csv-no-tables");
        let path = write_file(&root, "x.csv", b"Nguon.,Dich.\n");
        let shape = import_bilingual_file(&path).expect("csv");
        let preview = preview_bilingual_import(
            &shape,
            "en",
            &[],
            None,
            0,
            1,
            false,
            &[],
            None,
            BilingualUnit::Sentence,
        )
        .expect("xem truoc");
        assert!(preview.source_tables.is_empty());
        assert_eq!(preview.table_index, None);
        assert!(!preview.table_choice_required);
        cleanup(&root);
    }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Append into an existing Work (bilingual path with a destination)
// ═════════════════════════════════════════════════════════════════════════════════

fn existing_work(root: &Path, chapters: usize) -> thoixao_lib::commands::project::OpenWork {
    use thoixao_lib::core::segment::pipeline::{ChapterInput, PipelineShape};
    let shape = PipelineShape::Chapters(
        (1..=chapters)
            .map(|i| ChapterInput::AlreadyText(format!("Chuong cu so {i}. Cau hai.")))
            .collect(),
    );
    thoixao_lib::commands::project::create_work(
        root,
        "Co San",
        "en",
        "",
        shape,
        encoding_rs::UTF_8,
        Vec::new(),
        None,
        Vec::new(),
        0,
        1,
        false,
        &[],
        &Mutex::new(Vec::new()),
        None,
        &[],
    )
    .expect("dung Tac pham dich that bai")
}

fn snapshot_chapters(store: &Store) -> Vec<Vec<String>> {
    store
        .read(|conn| {
            let mut rows = Vec::new();
            for (table, order) in [("chapter", "ord"), ("segment", "chapter_id, ord, id")] {
                let mut stmt = conn.prepare(&format!("SELECT * FROM {table} ORDER BY {order}"))?;
                let n = stmt.column_count();
                let mapped = stmt.query_map([], |r| {
                    let mut cells = vec![table.to_owned()];
                    for i in 0..n {
                        cells.push(format!("{:?}", r.get_ref(i)?));
                    }
                    Ok(cells)
                })?;
                for row in mapped {
                    rows.push(row?);
                }
            }
            Ok(rows)
        })
        .expect("doc chapter va segment that bai")
}

fn append_bilingual(
    open: &mut thoixao_lib::commands::project::OpenWork,
    state: &PendingImportSourceState,
    pattern: Option<ChapterPattern>,
    policy: thoixao_lib::core::segment::bilingual::MismatchedRowPolicy,
) -> Result<(), thoixao_lib::core::i18n::IpcError> {
    thoixao_lib::commands::project::confirm_bilingual_append_import_with_policy(
        open,
        state,
        "en",
        "UTF-8",
        Vec::new(),
        pattern,
        0,
        1,
        false,
        Vec::new(),
        None,
        policy,
        BilingualUnit::Sentence,
    )
}

#[test]
fn a_bilingual_append_adds_in_progress_chapters_after_the_last_one_and_leaves_old_rows_untouched() {
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let root = temp_dir("append-paired");
    let mut open = existing_work(&root, 3);
    let before = snapshot_chapters(&open.store);
    assert_eq!(read_chapters(&open.store).len(), 3);

    let csv = "CHUONG MOT,CHAPTER ONE\nCau mot day.,First line.\n\
               CHUONG HAI,CHAPTER TWO\nCau hai day.,Second line.\n";
    let path = write_file(&root, "them.csv", csv.as_bytes());
    let state = pending_state();
    stash_pending_import_source_for(
        &state,
        import_bilingual_file(&path).expect("tep hop le phai doc duoc"),
        None,
        None,
    );

    append_bilingual(
        &mut open,
        &state,
        Some(ChapterPattern::literal("CHUONG")),
        MismatchedRowPolicy::Refuse,
    )
    .expect("append song ngu phai thanh cong");

    let after = snapshot_chapters(&open.store);
    for row in &before {
        assert!(
            after.contains(row),
            "hang cu phai giu nguyen moi cot: {row:?}"
        );
    }
    let ords: Vec<i64> = open
        .store
        .read(|conn| {
            let mut stmt = conn.prepare("SELECT ord FROM chapter ORDER BY ord")?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc ord");
    assert_eq!(ords, vec![1, 2, 3, 4, 5]);
    let chapters = read_chapters(&open.store);
    for chapter in &chapters[3..] {
        assert_eq!(chapter.status, "in_progress");
        let segments = read_segments(&open.store, chapter.id);
        assert!(!segments.is_empty());
        for s in &segments {
            assert_eq!(s.translation_origin, "bilingual_import");
            assert!(!s.target_text.is_empty());
        }
    }
    assert_eq!(chapters[3].title.as_deref(), Some("CHUONG MOT"));
    assert_eq!(chapters[4].title.as_deref(), Some("CHUONG HAI"));
    assert_eq!(open.new_chapter_ids.len(), 2);
    assert!(
        state.lock().unwrap().is_none(),
        "thanh cong thi o dang cho duoc don"
    );

    drop(open);
    cleanup(&root);
}

#[test]
fn a_bilingual_append_with_the_unlinked_policy_imports_the_mismatched_row_as_one_unlinked_segment()
{
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let root = temp_dir("append-unlinked");
    let mut open = existing_work(&root, 1);
    let path = write_file(&root, "lech.csv", UNLINKED_CSV.as_bytes());
    let state = pending_state();
    stash_pending_import_source_for(
        &state,
        import_bilingual_file(&path).expect("tep hop le phai doc duoc"),
        None,
        None,
    );

    append_bilingual(&mut open, &state, None, MismatchedRowPolicy::ImportUnlinked)
        .expect("co co thi hang lech nhap duoc");

    let chapters = read_chapters(&open.store);
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[1].status, "in_progress");
    let segments = read_segments(&open.store, chapters[1].id);
    assert_eq!(segments.len(), 3, "mot hang = mot segment");
    assert_eq!(segments[1].source_text, "Hai cau day. Cau hai nua.");
    let marks: i64 = open
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_unlinked", [], |r| r.get(0)))
        .expect("dem dau");
    assert_eq!(marks, 2, "hai hang lech mang dau chua noi");

    drop(open);
    cleanup(&root);
}

#[test]
fn a_mismatched_bilingual_append_writes_nothing_and_keeps_the_pending_source() {
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let root = temp_dir("append-refused");
    let mut open = existing_work(&root, 2);
    let before = snapshot_chapters(&open.store);
    let path = write_file(&root, "lech.csv", UNLINKED_CSV.as_bytes());
    let state = pending_state();
    stash_pending_import_source_for(
        &state,
        import_bilingual_file(&path).expect("tep hop le phai doc duoc"),
        None,
        None,
    );

    let err = append_bilingual(&mut open, &state, None, MismatchedRowPolicy::Refuse)
        .expect_err("hang lech cap thi append bi tu choi O RUST");
    assert_eq!(err.message_key(), MessageKey::ImportBilingualMismatchedRows);
    assert_eq!(err.params().get("count").map(String::as_str), Some("2"));
    assert_eq!(snapshot_chapters(&open.store), before, "Tac pham khong doi");
    assert!(
        state.lock().unwrap().is_some(),
        "o dang cho giu nguyen de thu lai"
    );

    append_bilingual(&mut open, &state, None, MismatchedRowPolicy::ImportUnlinked)
        .expect("thu lai voi co thi thanh cong tren cung nguon da cat");
    assert_eq!(read_chapters(&open.store).len(), 3);

    drop(open);
    cleanup(&root);
}

#[test]
fn the_destination_stashed_at_preview_time_is_read_back_and_the_new_work_path_still_creates() {
    use thoixao_lib::commands::project::{
        current_pending_destination, stash_pending_import_source_for,
    };
    let root = temp_dir("destination-roundtrip");
    let path = write_file(&root, "mot.csv", b"Cau mot.,One.\n");
    let state = pending_state();
    stash_pending_import_source_for(
        &state,
        import_bilingual_file(&path).expect("tep hop le phai doc duoc"),
        None,
        Some("work-id-1".to_owned()),
    );
    assert_eq!(
        current_pending_destination(&state).as_deref(),
        Some("work-id-1")
    );

    stash_pending_import_source_for(
        &state,
        import_bilingual_file(&path).expect("tep hop le phai doc duoc"),
        None,
        None,
    );
    assert_eq!(current_pending_destination(&state), None);
    let opened = confirm_bilingual_import(
        &root,
        &state,
        "Moi",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("duong Tac pham moi khong doi");
    assert_eq!(read_chapters(&opened.store).len(), 1);

    drop(opened);
    cleanup(&root);
}

fn block_preview(
    shape: &thoixao_lib::core::segment::pipeline::PipelineShape,
    regroupings: &[BilingualRegrouping],
    unit: BilingualUnit,
) -> thoixao_lib::commands::project::BilingualImportEncodingPreview {
    preview_bilingual_import(shape, "en", &[], None, 0, 1, false, regroupings, None, unit)
        .expect("xem truoc phai thanh cong")
}

fn selected_candidate(
    preview: &thoixao_lib::commands::project::BilingualImportEncodingPreview,
) -> &thoixao_lib::commands::project::BilingualEncodingCandidateWire {
    preview
        .candidates
        .iter()
        .find(|c| c.encoding == preview.selected_encoding)
        .expect("ung vien dang chon")
}

fn confirm_block(
    root: &Path,
    shape: thoixao_lib::core::segment::pipeline::PipelineShape,
    regroupings: Vec<BilingualRegrouping>,
    unit: BilingualUnit,
) -> Result<thoixao_lib::commands::project::OpenWork, thoixao_lib::core::i18n::IpcError> {
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    thoixao_lib::commands::project::confirm_bilingual_import_with_policy(
        root,
        &state,
        "Khoi Doan",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        regroupings,
        None,
        thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        unit,
    )
}

#[test]
fn block_mode_with_one_paragraph_per_row_writes_each_whole_cell_as_one_segment() {
    let root = temp_dir("block-one-per-row");
    let csv = "A one. A two.,D mot. D hai.\nB one.,D ba.\nC one. C two. C three.,D bon.\n";
    let path = write_file(&root, "mot-doan.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");

    let sentence = block_preview(&shape, &[], BilingualUnit::Sentence);
    assert!(
        !selected_candidate(&sentence).mismatches.is_empty(),
        "che do cau: hang 1 (2 vs 2 cau) cap duoc nhung hang 3 (3 vs 1) lech"
    );
    let block = block_preview(&shape, &[], BilingualUnit::Paragraph);
    assert!(selected_candidate(&block).mismatches.is_empty());
    assert_eq!(selected_candidate(&block).pair_count, 3);

    let opened = confirm_block(&root, shape, Vec::new(), BilingualUnit::Paragraph)
        .expect("xac nhan che do khoi phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 3);
    assert_eq!(segments[0].source_text, "A one. A two.");
    assert_eq!(segments[0].target_text, "D mot. D hai.");
    assert_eq!(segments[2].source_text, "C one. C two. C three.");
    assert!(
        segments
            .iter()
            .all(|s| s.translation_origin == "bilingual_import")
    );
    cleanup(&root);
}

#[test]
fn block_mode_with_an_empty_target_cell_writes_one_untranslated_segment() {
    let root = temp_dir("block-empty-target");
    let csv = "Only source here. And more.,\nTwo.,Hai.\n";
    let path = write_file(&root, "rong-dich.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    assert!(
        !selected_candidate(&block_preview(&shape, &[], BilingualUnit::Sentence))
            .mismatches
            .is_empty(),
        "che do cau van coi o dich rong la hang lech"
    );
    assert!(
        selected_candidate(&block_preview(&shape, &[], BilingualUnit::Paragraph))
            .mismatches
            .is_empty()
    );
    let block = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let first_row = &selected_candidate(&block).rows[0];
    assert_eq!(first_row.status, "paired");
    assert_eq!(first_row.pairs.len(), 1);
    assert_eq!(first_row.pairs[0].source, "Only source here. And more.");
    assert_eq!(first_row.pairs[0].target, "");
    let opened = confirm_block(&root, shape, Vec::new(), BilingualUnit::Paragraph)
        .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].target_text, "");
    assert_eq!(segments[0].translation_origin, "");
    assert_eq!(segments[1].translation_origin, "bilingual_import");
    cleanup(&root);
}

#[test]
fn block_mode_with_an_empty_source_cell_is_refused_like_sentence_mode() {
    let root = temp_dir("block-empty-source");
    let csv = ",Chi co ban dich.\n";
    let path = write_file(&root, "rong-nguon.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let mismatches = &selected_candidate(&preview).mismatches;
    assert_eq!(mismatches.len(), 1);
    assert!(mismatches[0].source_sentences.is_empty());
    assert!(confirm_block(&root, shape, Vec::new(), BilingualUnit::Paragraph).is_err());
    cleanup(&root);
}

#[test]
fn block_mode_pairs_equal_paragraph_counts_in_order_and_flags_the_row_end() {
    let root = temp_dir("block-equal");
    let csv = "\"P1 a. P1 b.\nP2.\nP3 a. P3 b.\",\"Q1.\nQ2 a. Q2 b.\nQ3.\"\nLast.,Cuoi.\n";
    let path = write_file(&root, "ba-doan.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let opened = confirm_block(&root, shape, Vec::new(), BilingualUnit::Paragraph)
        .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    let pairs: Vec<(&str, &str)> = segments
        .iter()
        .map(|s| (s.source_text.as_str(), s.target_text.as_str()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("P1 a. P1 b.", "Q1."),
            ("P2.", "Q2 a. Q2 b."),
            ("P3 a. P3 b.", "Q3."),
            ("Last.", "Cuoi.")
        ]
    );
    let flags: Vec<bool> = segments.iter().map(|s| s.is_paragraph_end).collect();
    assert_eq!(flags, vec![true, true, true, false]);
    let target_flags: Vec<bool> = segments.iter().map(|s| s.is_target_paragraph_end).collect();
    assert_eq!(target_flags, flags);
    assert!(
        segments
            .iter()
            .all(|s| !s.source_text.contains('\n') && !s.target_text.contains('\n'))
    );
    cleanup(&root);
}

#[test]
fn block_mode_lists_a_mismatched_row_and_dropping_a_piece_resolves_it_to_paragraph_segments() {
    let root = temp_dir("block-mismatch");
    let csv = "\"Para one. Extra.\nPara two.\",\"Muc mot dich.\nMuc hai dich.\nMuc ba dich.\"\n";
    let path = write_file(&root, "lech-doan.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");

    let preview = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let mismatches = &selected_candidate(&preview).mismatches;
    assert_eq!(mismatches.len(), 1);
    let m = &mismatches[0];
    assert_eq!(m.source_sentences.len(), 2);
    assert_eq!(m.target_sentence_count, 3);
    assert!(
        m.proposed_cuts.is_empty(),
        "che do khoi khong co de xuat may"
    );

    assert!(
        confirm_block(&root, shape.clone(), Vec::new(), BilingualUnit::Paragraph).is_err(),
        "hang lech doan van khoa xac nhan"
    );

    let regrouping = marked_regrouping(m, Vec::new(), vec![2]);
    let rebuilt = block_preview(
        &shape,
        std::slice::from_ref(&regrouping),
        BilingualUnit::Paragraph,
    );
    assert!(selected_candidate(&rebuilt).mismatches.is_empty());
    assert_eq!(selected_candidate(&rebuilt).pair_count, 2);
    assert_eq!(
        selected_candidate(&rebuilt).skipped_target_sentence_count,
        1
    );

    let opened = confirm_block(&root, shape, vec![regrouping], BilingualUnit::Paragraph)
        .expect("xac nhan voi de xuat phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 2);
    assert!(segments.iter().all(|s| !s.target_text.contains('\n')));
    assert!(
        segments
            .iter()
            .all(|s| s.translation_origin == "bilingual_import")
    );
    cleanup(&root);
}

#[test]
fn a_sentence_regrouping_is_stale_in_block_mode_and_the_row_stays_listed() {
    let root = temp_dir("block-stale-regroup");
    let csv = "\"He left. She smiled.\nNext.\",\"Mot.\nHai.\nBa.\nBon.\"\n";
    let path = write_file(&root, "cu.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let sentence = block_preview(&shape, &[], BilingualUnit::Sentence);
    let sm = selected_candidate(&sentence).mismatches[0].clone();
    let stale = cuts_regrouping(&sm, sm.proposed_cuts.clone());
    let block = block_preview(
        &shape,
        std::slice::from_ref(&stale),
        BilingualUnit::Paragraph,
    );
    assert_eq!(
        selected_candidate(&block).mismatches.len(),
        1,
        "anh chup theo cau khong the ap len don vi doan"
    );
    cleanup(&root);
}

#[test]
fn switching_back_to_sentence_mode_gives_the_same_preview_as_a_fresh_sentence_open() {
    let root = temp_dir("block-switch-back");
    let csv = "One. Two.,Mot. Hai.\nThree. Four.,Ba bon\n";
    let path = write_file(&root, "doi-che-do.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let fresh = block_preview(&shape, &[], BilingualUnit::Sentence);
    let _ = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let back = block_preview(&shape, &[], BilingualUnit::Sentence);
    let (a, b) = (selected_candidate(&fresh), selected_candidate(&back));
    assert_eq!(a.pair_count, b.pair_count);
    assert_eq!(a.mismatches.len(), b.mismatches.len());
    assert_eq!(
        a.mismatches[0].source_sentences,
        b.mismatches[0].source_sentences
    );
    cleanup(&root);
}

#[test]
fn block_mode_append_writes_the_paragraph_segments_the_preview_showed() {
    use thoixao_lib::core::segment::bilingual::MismatchedRowPolicy;
    let root = temp_dir("block-append");
    let csv = "A one. A two.,D mot.\nB.,D ba.\n";
    let path = write_file(&root, "noi-them.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let shown =
        selected_candidate(&block_preview(&shape, &[], BilingualUnit::Paragraph)).pair_count;
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let mut open = existing_work(&root, 1);
    thoixao_lib::commands::project::confirm_bilingual_append_import_with_policy(
        &mut open,
        &state,
        "en",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
        MismatchedRowPolicy::Refuse,
        BilingualUnit::Paragraph,
    )
    .expect("noi them che do khoi phai thanh cong");
    let chapters = read_chapters(&open.store);
    let last = chapters.last().expect("co chuong moi");
    assert_eq!(read_segments(&open.store, last.id).len(), shown);
    cleanup(&root);
}

#[test]
fn block_mode_keeps_an_unpunctuated_line_as_its_own_unit_while_sentence_mode_joins_it() {
    let root = temp_dir("block-unpunctuated");
    let csv = "\"Title\nBody.\",\"Tieu de\nNoi dung.\"\nTail.,Duoi.\n";
    let path = write_file(&root, "dong-tran.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let sentence = block_preview(&shape, &[], BilingualUnit::Sentence);
    assert_eq!(selected_candidate(&sentence).pair_count, 2);
    let block = block_preview(&shape, &[], BilingualUnit::Paragraph);
    assert!(selected_candidate(&block).mismatches.is_empty());
    assert_eq!(selected_candidate(&block).pair_count, 3);
    let opened = confirm_block(&root, shape, Vec::new(), BilingualUnit::Paragraph)
        .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    let pairs: Vec<(&str, &str)> = segments
        .iter()
        .map(|s| (s.source_text.as_str(), s.target_text.as_str()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("Title", "Tieu de"),
            ("Body.", "Noi dung."),
            ("Tail.", "Duoi.")
        ]
    );
    cleanup(&root);
}

#[test]
fn block_mode_flags_every_resolved_and_untranslated_block_but_not_the_chapters_last() {
    let root = temp_dir("block-flags-resolved");
    let csv = "\"Para one. Extra.\nPara two.\",\"Muc mot dich.\nMuc hai dich.\nMuc ba dich.\"\nOnly source here. And more.,\nLast.,Cuoi.\n";
    let path = write_file(&root, "co-khoi.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let m = selected_candidate(&preview).mismatches[0].clone();
    let regrouping = marked_regrouping(&m, Vec::new(), vec![2]);
    let opened = confirm_block(&root, shape, vec![regrouping], BilingualUnit::Paragraph)
        .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    let flags: Vec<(bool, bool)> = segments
        .iter()
        .map(|s| (s.is_paragraph_end, s.is_target_paragraph_end))
        .collect();
    assert_eq!(
        flags,
        vec![(true, true), (true, true), (true, true), (false, false)]
    );
    cleanup(&root);
}

#[test]
fn block_mode_does_not_count_a_line_of_invisible_characters_as_a_paragraph() {
    let root = temp_dir("block-invisible-line");
    let csv = "\"\u{FEFF}A para.\n\u{FEFF}\n\u{200B} \nB para.\u{200B}\",\"A dich.\nB dich.\"\nTail.,Duoi.\n";
    let path = write_file(&root, "dong-vo-hinh.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let block = block_preview(&shape, &[], BilingualUnit::Paragraph);
    assert!(selected_candidate(&block).mismatches.is_empty());
    assert_eq!(selected_candidate(&block).pair_count, 3);
    let opened = confirm_block(&root, shape, Vec::new(), BilingualUnit::Paragraph)
        .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    let pairs: Vec<(&str, &str)> = segments
        .iter()
        .map(|s| (s.source_text.as_str(), s.target_text.as_str()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("A para.", "A dich."),
            ("B para.", "B dich."),
            ("Tail.", "Duoi.")
        ]
    );
    cleanup(&root);
}

#[test]
fn block_mode_offers_no_machine_proposal() {
    let root = temp_dir("block-proposal-boundary");
    let csv = "\"Para one.\nPara two.\",\"Aaa bbb ccc ddd eee fff ggg.\nXx.\nYy.\"\n";
    let path = write_file(&root, "de-xuat.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let m = &selected_candidate(&preview).mismatches[0];
    assert!(m.proposed_cuts.is_empty());
    cleanup(&root);
}

#[test]
fn block_mode_with_several_source_paragraphs_and_an_empty_target_imports_each_untranslated() {
    let root = temp_dir("block-empty-target-many");
    let csv = "\"One.\nTwo.\nThree.\",\nTail.,Duoi.\n";
    let path = write_file(&root, "rong-dich-nhieu.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    assert!(
        selected_candidate(&block_preview(&shape, &[], BilingualUnit::Paragraph))
            .mismatches
            .is_empty()
    );
    let opened = confirm_block(&root, shape, Vec::new(), BilingualUnit::Paragraph)
        .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 4);
    assert!(segments[..3].iter().all(|s| s.target_text.is_empty()));
    assert!(
        segments[..3]
            .iter()
            .all(|s| s.is_paragraph_end && s.is_target_paragraph_end)
    );
    cleanup(&root);
}

#[test]
fn block_mode_marking_a_source_untranslated_resolves_a_row_with_more_source_paragraphs() {
    let root = temp_dir("block-more-source");
    let csv = "\"One.\nTwo.\nThree.\",\"Aaa bbb ccc ddd eee fff.\nGgg hhh iii jjj kkk lll.\"\n";
    let path = write_file(&root, "nhieu-nguon.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let m = selected_candidate(&preview).mismatches[0].clone();
    assert!(m.proposed_cuts.is_empty());
    let regrouping = marked_regrouping(&m, vec![2], Vec::new());
    let rebuilt = block_preview(
        &shape,
        std::slice::from_ref(&regrouping),
        BilingualUnit::Paragraph,
    );
    assert!(selected_candidate(&rebuilt).mismatches.is_empty());
    cleanup(&root);
}

fn real_docx() -> Option<PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../docs/Bản sao của Chuộc tội, trong những ngày tuyết bay (Phần 1).docx");
    path.exists().then_some(path)
}

fn twin_docx_bytes() -> Vec<u8> {
    use docx_rs::{BreakType, Docx, Paragraph, Run, Table, TableCell, TableRow};
    let plain = |text: &str| Paragraph::new().add_run(Run::new().add_text(text));
    let source_cell = [
        plain("赎罪在飘雪的日子"),
        plain("艾蔻"),
        plain("\u{FEFF}"),
        plain("【正见网2006年04月】"),
        plain("离开明媚如画的江南，乘车北上。"),
        plain("天还没亮，灯火通明。"),
        Paragraph::new().add_run(
            Run::new()
                .add_text("第一行没有句号")
                .add_break(BreakType::TextWrapping)
                .add_text("第二行以句号结束。"),
        ),
        plain("第四段到此为止。"),
        plain("……"),
        plain("雨雪飘打在眼睛上。"),
    ]
    .into_iter()
    .fold(TableCell::new(), |c, p| c.add_paragraph(p));
    let target_cell = [
        "Chuộc tội trong ngày tuyết bay",
        "Ái Khấu",
        "[Chính Kiến 04/2006]",
        "Rời khỏi vùng Giang Nam, lên xe đi bắc.",
        "Trời chưa sáng, đèn đã sáng trưng.",
        "Dòng đầu không có dấu chấm",
        "Dòng hai kết thúc câu.",
        "Đoạn bốn dừng ở đây.",
        "Mưa tuyết táp vào mắt.",
        "(Còn tiếp)",
        "Dịch từ: https://example.org/chuoc-toi",
    ]
    .into_iter()
    .fold(TableCell::new(), |c, t| c.add_paragraph(plain(t)));
    let docx = Docx::new().add_table(Table::new(vec![TableRow::new(vec![
        source_cell,
        target_cell,
    ])]));
    let mut buf = std::io::Cursor::new(Vec::new());
    docx.build().pack(&mut buf).expect("dong goi .docx");
    buf.into_inner()
}

#[test]
fn synthetic_twin_of_the_real_docx_imports_every_pair_after_the_three_marks() {
    let root = temp_dir("block-twin-docx");
    let path = write_file(&root, "song-sinh.docx", &twin_docx_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = preview_bilingual_import(
        &shape,
        "zh",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Paragraph,
    )
    .expect("xem truoc");
    let m = selected_candidate(&preview).mismatches[0].clone();
    assert!(m.proposed_cuts.is_empty());
    assert_eq!(m.source_sentences.len(), 10);
    assert_eq!(m.initial_cuts.len() + 1, 11);
    let empty_source = m
        .source_sentences
        .iter()
        .position(|s| s == "……")
        .expect("doan nguon `……`");
    assert_eq!(empty_source, 8);
    let regrouping = marked_regrouping(&m, vec![empty_source], vec![9, 10]);
    let rebuilt = preview_bilingual_import(
        &shape,
        "zh",
        &[],
        None,
        0,
        1,
        false,
        std::slice::from_ref(&regrouping),
        None,
        BilingualUnit::Paragraph,
    )
    .expect("xem truoc");
    assert!(selected_candidate(&rebuilt).mismatches.is_empty());
    assert_eq!(
        selected_candidate(&rebuilt).skipped_target_sentence_count,
        2
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = thoixao_lib::commands::project::confirm_bilingual_import_with_policy(
        &root,
        &state,
        "Song Sinh",
        "zh",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![regrouping],
        None,
        thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        BilingualUnit::Paragraph,
    )
    .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    let written: Vec<(&str, &str)> = segments
        .iter()
        .map(|s| (s.source_text.as_str(), s.target_text.as_str()))
        .collect();
    assert_eq!(
        written,
        vec![
            ("赎罪在飘雪的日子", "Chuộc tội trong ngày tuyết bay"),
            ("艾蔻", "Ái Khấu"),
            ("【正见网2006年04月】", "[Chính Kiến 04/2006]"),
            (
                "离开明媚如画的江南，乘车北上。",
                "Rời khỏi vùng Giang Nam, lên xe đi bắc."
            ),
            ("天还没亮，灯火通明。", "Trời chưa sáng, đèn đã sáng trưng."),
            ("第一行没有句号", "Dòng đầu không có dấu chấm"),
            ("第二行以句号结束。", "Dòng hai kết thúc câu."),
            ("第四段到此为止。", "Đoạn bốn dừng ở đây."),
            ("……", ""),
            ("雨雪飘打在眼睛上。", "Mưa tuyết táp vào mắt."),
        ]
    );
    let flags: Vec<(bool, bool)> = segments
        .iter()
        .map(|s| (s.is_paragraph_end, s.is_target_paragraph_end))
        .collect();
    let mut expected = vec![(true, true); 9];
    expected.push((false, false));
    assert_eq!(flags, expected);
    assert_eq!(segments[8].translation_origin, "");
    assert!(
        segments
            .iter()
            .enumerate()
            .all(|(i, s)| i == 8 || s.translation_origin == "bilingual_import")
    );
    drop(opened);
    cleanup(&root);
}

#[test]
fn real_docx_block_mode_with_three_marks_writes_39_segments_with_the_anchor_pairs() {
    let Some(path) = real_docx() else {
        eprintln!("docs/ is git-ignored and absent here; real-docx case skipped");
        return;
    };
    let root = temp_dir("block-real-docx");
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = preview_bilingual_import(
        &shape,
        "zh",
        &[],
        None,
        0,
        1,
        false,
        &[],
        None,
        BilingualUnit::Paragraph,
    )
    .expect("xem truoc");
    let candidate = selected_candidate(&preview);
    assert_eq!(candidate.mismatches.len(), 1);
    let m = candidate.mismatches[0].clone();
    assert!(m.proposed_cuts.is_empty());
    assert_eq!(m.source_sentences.len(), 39);
    assert_eq!(m.initial_cuts.len() + 1, 40);
    let empty_source = m
        .source_sentences
        .iter()
        .position(|s| s == "……")
        .expect("doan nguon `……`");
    let regrouping = marked_regrouping(&m, vec![empty_source], vec![38, 39]);

    let rebuilt = preview_bilingual_import(
        &shape,
        "zh",
        &[],
        None,
        0,
        1,
        false,
        std::slice::from_ref(&regrouping),
        None,
        BilingualUnit::Paragraph,
    )
    .expect("xem truoc");
    assert!(selected_candidate(&rebuilt).mismatches.is_empty());
    assert_eq!(
        selected_candidate(&rebuilt).skipped_target_sentence_count,
        2
    );

    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    let opened = thoixao_lib::commands::project::confirm_bilingual_import_with_policy(
        &root,
        &state,
        "Khoi Doan Thuc",
        "zh",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        vec![regrouping],
        None,
        thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        BilingualUnit::Paragraph,
    )
    .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 39);
    let anchors = [
        (3, "离开明媚如画的江南", "Rời khỏi vùng Giang Nam"),
        (15, "的确不错", "Quả thực rất tốt"),
        (16, "那天回去很晚", "Hôm đó vì giúp Hoa"),
        (25, "──大不了", ".... Cùng lắm thì"),
        (26, "一阵《西游记》", "Một tràng nhạc chuông"),
        (36, "三天后", "Ba ngày sau"),
        (38, "雨雪", "Mưa tuyết"),
    ];
    for (i, source, target) in anchors {
        assert!(
            segments[i].source_text.starts_with(source)
                && segments[i].target_text.starts_with(target),
            "cap {i}: {:?} / {:?}",
            segments[i].source_text,
            segments[i].target_text
        );
    }
    assert_eq!(segments[37].source_text, "……");
    assert_eq!(segments[37].target_text, "");
    assert_eq!(segments[37].translation_origin, "");
    assert!(
        segments
            .iter()
            .enumerate()
            .all(|(i, s)| i == 37 || !s.target_text.is_empty())
    );
    drop(opened);
    cleanup(&root);
}

#[test]
fn block_mode_marks_in_sentence_mode_leave_the_row_listed() {
    let root = temp_dir("block-marks-sentence");
    let csv = "\"One. Two.\",\"Mot dich. Hai dich. Thua.\"\n";
    let path = write_file(&root, "dau-cau.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = block_preview(&shape, &[], BilingualUnit::Sentence);
    let m = selected_candidate(&preview).mismatches[0].clone();
    let regrouping = marked_regrouping(&m, Vec::new(), vec![2]);
    let rebuilt = block_preview(
        &shape,
        std::slice::from_ref(&regrouping),
        BilingualUnit::Sentence,
    );
    assert_eq!(selected_candidate(&rebuilt).mismatches.len(), 1);
    assert!(confirm_block(&root, shape, vec![regrouping], BilingualUnit::Sentence).is_err());
    cleanup(&root);
}

#[test]
fn block_mode_out_of_range_or_repeated_marks_leave_the_row_listed() {
    let root = temp_dir("block-marks-bad-index");
    let csv = "\"One.\nTwo.\",\"Mot dich.\nHai dich.\nThua.\"\n";
    let path = write_file(&root, "chi-so-xau.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let m = selected_candidate(&preview).mismatches[0].clone();
    for (untranslated, dropped) in [
        (Vec::new(), vec![9]),
        (Vec::new(), vec![2, 2]),
        (vec![5], vec![2]),
    ] {
        let regrouping = marked_regrouping(&m, untranslated, dropped);
        let rebuilt = block_preview(
            &shape,
            std::slice::from_ref(&regrouping),
            BilingualUnit::Paragraph,
        );
        assert_eq!(selected_candidate(&rebuilt).mismatches.len(), 1);
        assert!(
            confirm_block(
                &root,
                shape.clone(),
                vec![regrouping],
                BilingualUnit::Paragraph
            )
            .is_err()
        );
    }
    cleanup(&root);
}

#[test]
fn block_mode_every_source_untranslated_with_every_piece_dropped_writes_empty_targets() {
    let root = temp_dir("block-marks-all");
    let csv = "\"One.\nTwo.\",\"Mot dich.\nHai dich.\nBa dich.\"\nTail.,Duoi.\n";
    let path = write_file(&root, "het-chua-dich.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let preview = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let m = selected_candidate(&preview).mismatches[0].clone();
    let regrouping = marked_regrouping(&m, vec![0, 1], vec![0, 1, 2]);
    let rebuilt = block_preview(
        &shape,
        std::slice::from_ref(&regrouping),
        BilingualUnit::Paragraph,
    );
    assert_eq!(
        selected_candidate(&rebuilt).skipped_target_sentence_count,
        3
    );
    let opened = confirm_block(&root, shape, vec![regrouping], BilingualUnit::Paragraph)
        .expect("xac nhan phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 3);
    assert!(
        segments[..2]
            .iter()
            .all(|s| s.target_text.is_empty() && s.translation_origin.is_empty())
    );
    cleanup(&root);
}

#[test]
fn a_regrouping_wire_without_the_mark_lists_decodes_with_both_empty() {
    let wire: BilingualRegroupingWire = serde_json::from_str(
        r#"{"row_number":1,"source_sentences":["a"],"target_line":"b","kind":"cuts","cuts":[]}"#,
    )
    .expect("wire cu van giai ma duoc");
    let regrouping = BilingualRegrouping::from(wire);
    assert!(regrouping.untranslated_sources.is_empty());
    assert!(regrouping.dropped_targets.is_empty());
}

fn confirm_block_unlinked(
    root: &Path,
    shape: thoixao_lib::core::segment::pipeline::PipelineShape,
    lang: &str,
) -> Result<thoixao_lib::commands::project::OpenWork, thoixao_lib::core::i18n::IpcError> {
    let state = pending_state();
    stash_pending_import_source_for(&state, shape, None, None);
    thoixao_lib::commands::project::confirm_bilingual_import_with_policy(
        root,
        &state,
        "Nhap Luon Khoi",
        lang,
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
        thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::ImportUnlinked,
        BilingualUnit::Paragraph,
    )
}

fn unlinked_segment_count(opened: &thoixao_lib::commands::project::OpenWork) -> i64 {
    opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_unlinked", [], |r| r.get(0)))
        .expect("dem segment_unlinked")
}

#[test]
fn block_mode_import_unlinked_keeps_one_segment_per_source_paragraph_on_the_twin_docx() {
    let root = temp_dir("block-unlinked-twin");
    let path = write_file(&root, "song-sinh.docx", &twin_docx_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let opened = confirm_block_unlinked(&root, shape, "zh").expect("nhap luon phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    let written: Vec<(&str, &str)> = segments
        .iter()
        .map(|s| (s.source_text.as_str(), s.target_text.as_str()))
        .collect();
    assert_eq!(
        written,
        vec![
            ("赎罪在飘雪的日子", "Chuộc tội trong ngày tuyết bay"),
            ("艾蔻", "Ái Khấu"),
            ("【正见网2006年04月】", "[Chính Kiến 04/2006]"),
            (
                "离开明媚如画的江南，乘车北上。",
                "Rời khỏi vùng Giang Nam, lên xe đi bắc."
            ),
            ("天还没亮，灯火通明。", "Trời chưa sáng, đèn đã sáng trưng."),
            ("第一行没有句号", "Dòng đầu không có dấu chấm"),
            ("第二行以句号结束。", "Dòng hai kết thúc câu."),
            ("第四段到此为止。", "Đoạn bốn dừng ở đây."),
            ("……", "Mưa tuyết táp vào mắt."),
            (
                "雨雪飘打在眼睛上。",
                "(Còn tiếp) Dịch từ: https://example.org/chuoc-toi"
            ),
        ]
    );
    assert_eq!(unlinked_segment_count(&opened), 10);
    assert!(segments[..9].iter().all(|s| s.is_paragraph_end));
    assert!(!segments[9].is_paragraph_end);
    drop(opened);
    cleanup(&root);
}

#[test]
fn block_mode_import_unlinked_leaves_trailing_source_paragraphs_empty() {
    let root = temp_dir("block-unlinked-more-source");
    let csv = "A1,B1\n\"P1\nP2\nP3\",\"D1\nD2\"\n";
    let path = write_file(&root, "nhieu-nguon.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let opened = confirm_block_unlinked(&root, shape, "en").expect("nhap luon phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    let written: Vec<(&str, &str)> = segments
        .iter()
        .map(|s| (s.source_text.as_str(), s.target_text.as_str()))
        .collect();
    assert_eq!(
        written,
        vec![("A1", "B1"), ("P1", "D1"), ("P2", "D2"), ("P3", "")]
    );
    let unlinked_sources: Vec<String> = opened
        .store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT s.source_text FROM segment_unlinked m JOIN segment s ON s.id = m.segment_id \
                 ORDER BY s.ord",
            )?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc segment_unlinked");
    assert_eq!(unlinked_sources, vec!["P1", "P2", "P3"]);
    drop(opened);
    cleanup(&root);
}

#[test]
fn real_docx_block_mode_import_unlinked_writes_39_unlinked_segments() {
    let Some(path) = real_docx() else {
        eprintln!("docs/ is git-ignored and absent here; real-docx case skipped");
        return;
    };
    let root = temp_dir("block-unlinked-real-docx");
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let opened = confirm_block_unlinked(&root, shape, "zh").expect("nhap luon phai thanh cong");
    let chapters = read_chapters(&opened.store);
    let segments = read_segments(&opened.store, chapters[0].id);
    assert_eq!(segments.len(), 39);
    assert!(segments[3].source_text.starts_with("离开明媚如画的江南"));
    assert!(
        segments[3]
            .target_text
            .starts_with("Rời khỏi vùng Giang Nam")
    );
    assert_eq!(segments[37].source_text, "……");
    assert!(segments[37].target_text.starts_with("Mưa tuyết"));
    assert_eq!(unlinked_segment_count(&opened), 39);
    drop(opened);
    cleanup(&root);
}

#[test]
fn block_mode_import_unlinked_still_refuses_an_empty_source_cell() {
    let root = temp_dir("block-unlinked-empty-source");
    let path = write_file(&root, "rong-nguon.csv", ",Chi co ban dich.\n".as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    assert!(confirm_block_unlinked(&root, shape, "en").is_err());
    cleanup(&root);
}

fn sentence_preview(
    shape: &thoixao_lib::core::segment::pipeline::PipelineShape,
    regroupings: &[BilingualRegrouping],
    pattern: Option<&ChapterPattern>,
) -> thoixao_lib::commands::project::BilingualImportEncodingPreview {
    preview_bilingual_import(
        shape,
        "en",
        &[],
        pattern,
        0,
        1,
        false,
        regroupings,
        None,
        BilingualUnit::Sentence,
    )
    .expect("xem truoc phai thanh cong")
}

fn row_summary(
    rows: &[thoixao_lib::commands::project::BilingualRowWire],
) -> Vec<(usize, usize, &'static str, usize)> {
    rows.iter()
        .map(|r| (r.chapter_index, r.row_number, r.status, r.pairs.len()))
        .collect()
}

#[test]
fn preview_rows_list_every_row_in_file_order_with_only_the_last_one_mismatched() {
    let root = temp_dir("rows-39");
    let mut csv = String::new();
    for i in 1..=38 {
        csv.push_str(&format!("Nguon {i}.,Dich {i}.\n"));
    }
    csv.push_str("A one. A two.,D mot.\n");
    let path = write_file(&root, "39-hang.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");

    let preview = sentence_preview(&shape, &[], None);
    let rows = &selected_candidate(&preview).rows;
    assert_eq!(rows.len(), 39);
    assert!(
        rows[..38]
            .iter()
            .all(|r| r.status == "paired" && r.pairs.len() == 1)
    );
    assert_eq!(rows[37].pairs[0].source, "Nguon 38.");
    assert_eq!(rows[37].pairs[0].target, "Dich 38.");
    assert_eq!(rows[38].status, "mismatch");
    assert!(rows[38].pairs.is_empty());
    let row_numbers: Vec<usize> = rows.iter().map(|r| r.row_number).collect();
    assert!(row_numbers.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(
        selected_candidate(&preview).mismatches[0].row_number,
        rows[38].row_number
    );

    cleanup(&root);
}

#[test]
fn preview_rows_show_a_row_with_no_mismatch_and_omit_rows_with_both_cells_empty() {
    let root = temp_dir("rows-clean");
    let path = write_file(
        &root,
        "sach.csv",
        "A one.,D mot.\n,\nB one.,D hai.\n".as_bytes(),
    );
    let shape = import_bilingual_file(&path).expect("tep hop le");

    let preview = sentence_preview(&shape, &[], None);
    let candidate = selected_candidate(&preview);
    assert!(candidate.mismatches.is_empty());
    assert_eq!(candidate.rows.len(), 2);
    assert!(candidate.rows.iter().all(|r| r.status == "paired"));

    cleanup(&root);
}

#[test]
fn a_regrouped_row_becomes_paired_with_its_regrouped_pairs_and_a_skipped_row_has_none() {
    let root = temp_dir("rows-regroup");
    let path = write_file(
        &root,
        "quy-nhom.csv",
        "A one.,D mot.\nB one. B two.,D hai. D ba. D bon.\n,Chi dich.\n".as_bytes(),
    );
    let shape = import_bilingual_file(&path).expect("tep hop le");

    let first = sentence_preview(&shape, &[], None);
    let mismatches = &selected_candidate(&first).mismatches;
    let skip_target = mismatches
        .iter()
        .find(|m| m.source_sentences.is_empty())
        .expect("hang nguon rong lech cap");
    let skip = skip_regrouping(skip_target);

    let preview = sentence_preview(&shape, std::slice::from_ref(&skip), None);
    let rows = &selected_candidate(&preview).rows;
    let skipped = rows
        .iter()
        .find(|r| r.row_number == skip_target.row_number)
        .expect("hang bo qua con trong bang");
    assert_eq!(skipped.status, "skipped");
    assert!(skipped.pairs.is_empty());

    let other = mismatches
        .iter()
        .find(|m| !m.source_sentences.is_empty())
        .expect("hang lech thu hai");
    let regroup = cuts_regrouping(other, other.proposed_cuts.clone());
    let preview = sentence_preview(&shape, &[skip, regroup], None);
    let rows = &selected_candidate(&preview).rows;
    let regrouped = rows
        .iter()
        .find(|r| r.row_number == other.row_number)
        .expect("hang quy nhom");
    assert_eq!(regrouped.status, "paired");
    assert_eq!(regrouped.pairs.len(), other.source_sentences.len());
    assert!(selected_candidate(&preview).mismatches.is_empty());

    cleanup(&root);
}

#[test]
fn preview_rows_carry_the_chapter_index_and_keep_file_order_across_chapters() {
    let root = temp_dir("rows-chapters");
    let csv = "CHUONG MOT,CHAPTER ONE\nA one.,D mot.\nA two.,D hai.\n\
               CHUONG HAI,CHAPTER TWO\nB one.,D ba.\n";
    let path = write_file(&root, "nhieu-chuong.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");
    let pattern = ChapterPattern::literal("CHUONG");

    let preview = sentence_preview(&shape, &[], Some(&pattern));
    let summary = row_summary(&selected_candidate(&preview).rows);
    let chapter_indexes: Vec<usize> = summary.iter().map(|r| r.0).collect();
    assert_eq!(chapter_indexes, vec![0, 0, 0, 1, 1]);
    let row_numbers: Vec<usize> = summary.iter().map(|r| r.1).collect();
    assert!(row_numbers.windows(2).all(|w| w[0] < w[1]));

    cleanup(&root);
}

#[test]
fn block_mode_preview_rows_list_all_39_rows_and_a_dropped_piece_leaves_the_regrouped_pairs() {
    let root = temp_dir("rows-39-block");
    let mut csv = String::new();
    for i in 1..=38 {
        csv.push_str(&format!("Nguon {i}.,Dich {i}.\n"));
    }
    csv.push_str("Nguon 39.,\"Con tiep.\nDich tu: url.\"\n");
    let path = write_file(&root, "39-hang-khoi.csv", csv.as_bytes());
    let shape = import_bilingual_file(&path).expect("tep hop le");

    let first = block_preview(&shape, &[], BilingualUnit::Paragraph);
    let rows = &selected_candidate(&first).rows;
    assert_eq!(rows.len(), 39);
    assert!(rows[..38].iter().all(|r| r.status == "paired"));
    assert_eq!(rows[37].pairs[0].source, "Nguon 38.");
    assert_eq!(rows[37].pairs[0].target, "Dich 38.");
    assert_eq!(rows[38].status, "mismatch");
    let mismatch = &selected_candidate(&first).mismatches[0];
    assert_eq!(mismatch.row_number, rows[38].row_number);

    let regroup = marked_regrouping(mismatch, Vec::new(), vec![1]);
    let second = block_preview(
        &shape,
        std::slice::from_ref(&regroup),
        BilingualUnit::Paragraph,
    );
    let row = &selected_candidate(&second).rows[38];
    assert_eq!(row.status, "paired");
    assert_eq!(row.pairs.len(), 1);
    assert_eq!(row.pairs[0].source, "Nguon 39.");
    assert_eq!(row.pairs[0].target, "Con tiep.");
    assert!(selected_candidate(&second).mismatches.is_empty());

    cleanup(&root);
}
