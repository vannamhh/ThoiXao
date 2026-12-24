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

// ═════════════════════════════════════════════════════════════════════════════════
// Story 5.13 — marker bền vững khi đọc (`reading_mark`, FR119). §I/O Matrix.
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn marking_a_live_reading_segment_is_idempotent_and_the_same_reading_snapshot_reports_it() {
    let root = temp_dir("5-13-mark-idempotent");
    let mut opened = create_work_from_text(
        &root,
        "5.13 danh dau",
        "zh",
        "",
        "Cau mot。Cau hai。".to_owned(),
    )
    .expect("tao Tac pham that bai");
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment");
    let id = loaded.segments[1].id;

    let first = mark_reading_segment(Some(&opened), id).expect("danh dau lan dau");
    let second = mark_reading_segment(Some(&opened), id).expect("danh dau lan hai");
    assert_eq!(first.segment_id, id);
    assert_eq!(
        first.marked_at, second.marked_at,
        "bam M lan hai khong duoc tao/toggle marker"
    );
    let rows: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM reading_mark", [], |r| r.get(0)))
        .expect("dem marker");
    assert_eq!(rows, 1, "INSERT idempotent phai giu dung mot hang");

    let chapter_id = opened.chapter_id.expect("open chapter");
    translate_every_segment(&opened);
    set_chapter_status(Some(&mut opened), chapter_id, "done").expect("dat Chuong done");
    let reading = read_reading_run(Some(&opened)).expect("doc ReadingRun");
    let wire = paragraph_blocks(&reading.chapters[0])[0];
    assert!(wire.iter().any(|s| s.id == id && s.is_marked));
    assert!(wire.iter().any(|s| s.id != id && !s.is_marked));

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

#[test]
fn reading_marks_reject_no_work_and_unknown_ids_without_creating_rows() {
    assert_eq!(
        mark_reading_segment(None, 1).unwrap_err().code(),
        "work.none_open"
    );
    assert_eq!(
        list_reading_marks(None).unwrap_err().code(),
        "work.none_open"
    );

    let root = temp_dir("5-13-mark-unknown");
    let opened = create_work_from_text(&root, "5.13 la", "zh", "", "Mot cau。".to_owned())
        .expect("tao Tac pham");
    assert_eq!(
        mark_reading_segment(Some(&opened), 999_999)
            .unwrap_err()
            .code(),
        "segment.not_found"
    );
    assert!(
        list_reading_marks(Some(&opened))
            .expect("liet ke")
            .is_empty()
    );
    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

#[test]
fn a_dangling_reading_mark_anchor_is_an_error_instead_of_a_silently_short_list() {
    let root = temp_dir("5-13-mark-dangling-anchor");
    let opened = create_work_from_text(&root, "5.13 neo hong", "zh", "", "Mot cau。".to_owned())
        .expect("tao Tac pham");
    let segment_id = read_open_chapter_segments(Some(&opened))
        .expect("nap segment")
        .segments[0]
        .id;
    mark_reading_segment(Some(&opened), segment_id).expect("danh dau");
    opened
        .store
        .write(move |tx| {
            tx.execute(
                "UPDATE reading_mark SET navigation_segment_id = ?1 WHERE segment_id = ?2",
                [999_999_i64, segment_id],
            )?;
            Ok(())
        })
        .expect("tao neo hong doi chung");

    assert_eq!(
        list_reading_marks(Some(&opened)).unwrap_err().code(),
        "store.read_failed",
        "neo hong khong duoc bien mat nhu mot danh sach hop le ngan hon",
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

#[test]
fn a_mark_keeps_its_original_identity_while_repeated_regroup_rebases_the_live_anchor() {
    let root = temp_dir("5-13-mark-regroup-repeat");
    let opened = create_work_from_text(
        &root,
        "5.13 regroup",
        "zh",
        "",
        "Cau mot。Cau hai。Cau ba。".to_owned(),
    )
    .expect("tao Tac pham");
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment");
    let original = loaded.segments[1].id;
    mark_reading_segment(Some(&opened), original).expect("danh dau");

    let merged = merge_segments(Some(&opened), original).expect("gop lan mot");
    let first_anchor = merged.new_segments[0].id;
    let after_merge = list_reading_marks(Some(&opened)).expect("liet ke sau gop");
    assert_eq!(after_merge.len(), 1);
    assert_eq!(
        after_merge[0].segment_id, original,
        "danh tinh goc khong doi"
    );
    assert_eq!(after_merge[0].navigation_segment_id, first_anchor);
    assert!(
        after_merge[0].is_retired,
        "ghi chu retired den tu segment goc"
    );

    let cut = merged.new_segments[0].source_text.chars().count() / 2;
    let split = split_segment(Some(&opened), first_anchor, vec![cut]).expect("tach lan hai");
    let after_split = list_reading_marks(Some(&opened)).expect("liet ke sau tach");
    assert_eq!(after_split[0].segment_id, original);
    assert_eq!(
        after_split[0].navigation_segment_id,
        split.new_segments[0].id
    );
    assert_ne!(after_split[0].navigation_segment_id, first_anchor);

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

#[test]
fn a_failed_marker_rebase_rolls_back_the_whole_regroup_transaction() {
    let root = temp_dir("5-13-mark-regroup-rollback");
    let opened = create_work_from_text(
        &root,
        "5.13 rollback",
        "zh",
        "",
        "Cau mot。Cau hai。".to_owned(),
    )
    .expect("tao Tac pham");
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment");
    let original = loaded.segments[1].id;
    mark_reading_segment(Some(&opened), original).expect("danh dau");
    opened
        .store
        .write(|tx| {
            tx.execute_batch(
                "CREATE TRIGGER reject_reading_mark_rebase \
                 BEFORE UPDATE OF navigation_segment_id ON reading_mark \
                 BEGIN SELECT RAISE(ABORT, 'reject rebase'); END;",
            )
        })
        .expect("tao trigger doi chung");

    assert!(
        merge_segments(Some(&opened), original).is_err(),
        "trigger phai lam regroup truot"
    );
    let after = read_open_chapter_segments(Some(&opened)).expect("nap lai");
    assert_eq!(
        after.segments.len(),
        2,
        "retire + insert phai rollback cung marker rebase"
    );
    assert!(
        after
            .segments
            .iter()
            .any(|s| s.id == original && s.retired_at.is_none())
    );
    let mark = list_reading_marks(Some(&opened))
        .expect("liet ke")
        .remove(0);
    assert_eq!(mark.navigation_segment_id, original);

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

#[test]
fn a_mark_list_follows_the_live_anchor_to_its_new_chapter_and_never_crosses_work_stores() {
    let root_a = temp_dir("5-13-mark-work-a");
    let root_b = temp_dir("5-13-mark-work-b");
    let mut a = create_work_from_text(
        &root_a,
        "5.13 A",
        "zh",
        "",
        "Cau mot。Cau hai。Cau ba。".to_owned(),
    )
    .expect("tao A");
    let b =
        create_work_from_text(&root_b, "5.13 B", "zh", "", "Cau khac。".to_owned()).expect("tao B");
    let loaded = read_open_chapter_segments(Some(&a)).expect("nap A");
    let moving = loaded.segments[1].id;
    mark_reading_segment(Some(&a), moving).expect("danh dau A");
    assert!(list_reading_marks(Some(&b)).expect("liet ke B").is_empty());

    let old_chapter = a.chapter_id.expect("open chapter");
    split_chapter_at_segment(Some(&mut a), moving).expect("tach Chuong tai marker");
    let mark = list_reading_marks(Some(&a)).expect("liet ke A").remove(0);
    assert_ne!(
        mark.chapter_id, old_chapter,
        "Chuong phai lay tu neo song sau to chuc lai"
    );
    let navigation_segment_id = mark.navigation_segment_id;
    let anchor_chapter: i64 = a
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT chapter_id FROM segment WHERE id = ?1",
                [navigation_segment_id],
                |row| row.get(0),
            )
        })
        .expect("doc Chuong cua neo song");
    assert_eq!(mark.chapter_id, anchor_chapter);

    let dir_a = a.dir.clone();
    let dir_b = b.dir.clone();
    drop(a);
    drop(b);
    cleanup(&dir_a);
    cleanup(&dir_b);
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

// ═════════════════════════════════════════════════════════════════════════════
// AC1 — nhánh tiếng Trung tách theo `。！？`
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn chinese_splits_on_each_of_the_three_terminators() {
    let cases: [(&str, usize); 3] = [
        ("他走了。她笑了。", 2),
        ("真的吗？太好了。", 2),
        ("太好了！他走了。", 2),
    ];

    for (input, expected) in cases {
        let got = split_source_text(input, LANG_CHINESE);
        assert_eq!(
            got.len(),
            expected,
            "dau ket cau tieng Trung khong tach: {input:?} -> {:?}",
            texts(&got)
        );
    }
}

#[test]
fn a_chinese_semicolon_does_not_end_a_sentence() {
    assert_eq!(
        texts(&split_source_text("他走了；她笑了。", LANG_CHINESE)),
        vec!["他走了；她笑了。"],
        "`；` khong phai ranh gioi cau"
    );
}

// ═════════════════════════════════════════════════════════════════════════════
// AC2 — nhánh tiếng Anh, bốn luật của Quyết định #5
// ═════════════════════════════════════════════════════════════════════════════

/// Khuôn *"đối chiếu một bảng trong tài liệu từng hàng"* — mỗi hàng của Quyết định #5
/// một ca, kèm ca đối chứng cho thấy dấu chấm THẬT vẫn cắt.
#[test]
fn the_english_abbreviation_rules_match_decision_five_row_by_row() {
    // ⚠️ Cap nhat code review 2026-08-12: bang thieu 5/6 muc cua nhom thu ba, va ca `etc.`
    // duoi day tung mong `n=2` — no xanh nho LUAT DU PHONG (chu HOA theo sau), khong nho
    // bang viet tat, nen no khong kiem thu no tu khai dang kiem. Ice ky them CA NAM muc,
    // dung chu Quyet dinh #5 ⇒ ky vong doi sang `n=1`.
    let cases: [(&str, usize, &str); 13] = [
        // luat 1 — bang viet tat
        ("Mr. Smith went home. He slept.", 2, "danh xung"),
        ("Acme Inc. bought it. Nobody cared.", 2, "Inc."),
        // luat 1 — nam muc them 2026-08-12, moi muc mot ca, chu HOA ngay sau dau cham
        ("We sell books, pens, etc. They are cheap.", 1, "etc."),
        ("Real Madrid vs. Barcelona played.", 1, "vs."),
        ("Use a tool, e.g. Cargo builds it.", 1, "e.g."),
        ("One thing, i.e. The result matters.", 1, "i.e."),
        ("See cf. Chapter Three for more.", 1, "cf."),
        ("Smith et al. Then we checked.", 1, "al."),
        // luat 2 — chu cai dau don
        (
            "J. R. R. Tolkien wrote books. He died.",
            2,
            "chu cai dau don",
        ),
        // luat 3 — so thap phan
        ("It costs 3.50 dollars. That is fine.", 2, "so thap phan"),
        // luat 4 — dau ba cham
        ("Wait... What now?", 1, "ba cham ASCII"),
        ("Wait… What now?", 1, "ba cham U+2026"),
        // doi chung duong — dau cham THAT van cat
        ("He went home. He slept.", 2, "doi chung duong"),
    ];

    for (input, expected, label) in cases {
        let got = split_source_text(input, "en");
        assert_eq!(
            got.len(),
            expected,
            "luat `{label}` sai tren {input:?} -> {:?}",
            texts(&got)
        );
    }
}

/// Run đúng **hai** dấu chấm — code review 2026-08-12 bắt được ca này chưa có cổng nào.
///
/// Luật 4 của Quyết định #5 nói *"dấu ba chấm"*, nhưng mã khai rộng hơn bằng chữ: **mọi**
/// run từ 2 dấu chấm trở lên không kết câu (`en_run_is_boundary`). `".."` là một lỗi gõ
/// thường gặp, không phải một dấu ba chấm — ca này khoá hành vi đó lại thay vì để nó là
/// một tác dụng phụ không ai tuyên bố.
#[test]
fn a_run_of_exactly_two_periods_does_not_end_a_sentence() {
    assert_eq!(
        texts(&split_source_text("Wait.. What now?", "en")),
        vec!["Wait.. What now?"],
        "run hai dau cham phai di vao than segment, cung luat voi `...`"
    );
}

/// 🔴 Dấu kết câu **mồ côi** ở đầu segment kế tiếp — code review 2026-08-12, đo trước khi vá.
///
/// Trước bản vá, `split_source_text("你好？”！再见。", LANG_CHINESE)` cho
/// `["你好？”", "！再见。"]`: sau ranh giới, `pending_has_letter` về `false`, nên `！` không
/// tự cắt được (luật *"một câu phải có ít nhất một chữ"* chặn) và rơi vào **đầu** segment
/// hai. `TRAILING_CLOSERS` chỉ ngăn hình dạng hỏng ở phía sau ranh giới, không phía trước.
///
/// Ca này đỏ nếu `absorb_tail` thôi lặp xen kẽ dấu đóng ↔ dấu kết câu.
#[test]
fn no_segment_ever_opens_with_an_orphan_terminator() {
    assert_eq!(
        texts(&split_source_text("你好？”！再见。", LANG_CHINESE)),
        vec!["你好？”！", "再见。"],
        "dau ket cau dung sau dau dong phai o lai segment TRUOC"
    );

    // Doi chung — ca thuong gap khong duoc doi hanh vi.
    assert_eq!(
        texts(&split_source_text("他说：“真的吗？”她笑了。", LANG_CHINESE)),
        vec!["他说：“真的吗？”", "她笑了。"],
        "ca dau dong thuong gap phai giu nguyen ket qua"
    );
}

#[test]
fn an_abbreviation_keeps_the_whole_sentence_together() {
    assert_eq!(
        texts(&split_source_text("Mr. Smith went home. He slept.", "en")),
        vec!["Mr. Smith went home.", "He slept."],
        "UAX #29 cat ngay sau `Mr.` (do 2026-08-12, n=3) -- bo tach nay khong duoc phep"
    );
}

/// Bảng viết tắt là một hằng đã **sắp xếp và không trùng**. Một mục chép hai lần đi qua
/// mọi phép kiểm khác mà không ai thấy; đây là chỗ rẻ nhất bắt được nó, và là điều kiện để
/// `binary_search` dùng được thay cho một lượt quét tuyến tính.
#[test]
fn the_abbreviation_table_is_sorted_and_free_of_duplicates() {
    assert!(
        EN_ABBREVIATIONS.len() >= 20,
        "bang viet tat chi con {} muc -- qua nho de la that",
        EN_ABBREVIATIONS.len()
    );

    for pair in EN_ABBREVIATIONS.windows(2) {
        assert!(
            pair[0] < pair[1],
            "bang viet tat phai sap tang dan va khong trung: {:?} dung truoc {:?}",
            pair[0],
            pair[1]
        );
    }

    for entry in EN_ABBREVIATIONS {
        assert!(
            entry.ends_with('.'),
            "muc `{entry}` khong ket thuc bang dau cham -- no khong bao gio khop duoc"
        );
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// AC11 + bổ sung Quyết định #3 — `\r` và `\n` không bao giờ nằm trong một segment
// ═════════════════════════════════════════════════════════════════════════════

/// AC11 nguyên văn: tách `"Câu một.\r\nCâu hai."` ⇒ segment thứ nhất là `"Câu một."`,
/// **không** `"Câu một.\r"`.
#[test]
fn a_carriage_return_never_sticks_to_the_end_of_a_segment() {
    let got = split_source_text("Cau mot.\r\nCau hai.", "en");

    assert_eq!(
        texts(&got),
        vec!["Cau mot.", "Cau hai."],
        "`\\r` cua CRLF dinh vao segment -- xem AC11"
    );
}

/// Đối chứng âm của AC11, mở rộng theo bổ sung của Quyết định #3: **không** segment nào
/// mang một ký tự xuống dòng nào, bất kể đầu vào và bất kể nhánh ngôn ngữ.
///
/// Vì sao mệnh đề rộng hơn AC11: AD-37 nói cờ kết đoạn mô tả *"sau câu này là xuống dòng"*,
/// và Story 8.4/8.6 dựng lại đoạn lúc xuất **chỉ từ cờ đã lưu**. Một `\n` nằm trong thân
/// segment là một ranh giới đoạn mà cờ không nói được — và AD-4 đóng băng nó vĩnh viễn.
#[test]
fn no_segment_ever_carries_a_line_break() {
    let inputs = [
        "第一章 开端\n他走了。",
        "Chapter One\r\nHe went home.",
        "a\rb\rc",
        "他走了。\n\n她笑了。\r\n\r\n第三段",
        "no terminator at all\nsecond line\nthird line",
    ];

    for input in inputs {
        for lang in [LANG_CHINESE, "en"] {
            for seg in split_source_text(input, lang) {
                assert!(
                    !seg.text.contains('\n') && !seg.text.contains('\r'),
                    "segment {:?} (lang={lang}) mang mot ky tu xuong dong -- dau vao {input:?}",
                    seg.text
                );
            }
        }
    }
}

/// Ca mà bổ sung của Quyết định #3 tồn tại để giải: một dòng **không** kết thúc bằng dấu
/// kết câu (tiêu đề chương) đứng trước một câu bình thường.
#[test]
fn a_line_that_does_not_end_in_a_terminator_is_still_its_own_segment() {
    let got = split_source_text("第一章 开端\n他走了。", LANG_CHINESE);

    assert_eq!(texts(&got), vec!["第一章 开端", "他走了。"]);
    assert_eq!(
        flags(&got),
        vec![true, false],
        "tieu de mang co ket doan; segment cuoi luon tat (AC7)"
    );
}

// ═════════════════════════════════════════════════════════════════════════════
// Bốn ca biên của Task 1
// ═════════════════════════════════════════════════════════════════════════════

/// Ca ① — văn bản rỗng hoặc chỉ khoảng trắng ⇒ **0 segment**.
#[test]
fn blank_text_yields_no_segments_at_all() {
    for input in ["", "   ", "\n\n\n", " \r\n \t \r\n ", "\u{3000}\u{3000}"] {
        for lang in [LANG_CHINESE, "en"] {
            assert!(
                split_source_text(input, lang).is_empty(),
                "dau vao trang {input:?} (lang={lang}) phai cho 0 segment"
            );
        }
    }
}

/// Ca ② — văn bản không kết thúc bằng dấu kết câu ⇒ phần đuôi vẫn là **một** segment.
#[test]
fn a_tail_without_a_terminator_is_still_a_segment() {
    assert_eq!(
        texts(&split_source_text("他走了。她还在", LANG_CHINESE)),
        vec!["他走了。", "她还在"]
    );
    assert_eq!(
        texts(&split_source_text("He left. She stayed", "en")),
        vec!["He left.", "She stayed"]
    );
    assert_eq!(
        texts(&split_source_text("khong dau cham nao", "en")),
        vec!["khong dau cham nao"]
    );
}

/// Ca ③ — nhiều dấu kết câu liền nhau ⇒ **một** ranh giới, không segment rỗng.
#[test]
fn a_run_of_terminators_is_one_boundary_not_many() {
    let got = split_source_text("真的吗？？！太好了。", LANG_CHINESE);
    assert_eq!(texts(&got), vec!["真的吗？？！", "太好了。"]);

    let got_en = split_source_text("Really?! He left.", "en");
    assert_eq!(texts(&got_en), vec!["Really?!", "He left."]);
}

/// Ca ④ — **không** segment nào rỗng hoặc chỉ khoảng trắng, bất kể đầu vào.
#[test]
fn no_segment_is_ever_empty_or_blank() {
    let inputs = [
        "",
        "。。。",
        "！！！他走了。",
        "  \n  他走了。  \n  ",
        "...",
        ". . . .",
        "他走了。\n\n\n\n她笑了。",
        "Mr. Mrs. Dr. Smith.",
    ];

    for input in inputs {
        for lang in [LANG_CHINESE, "en"] {
            for seg in split_source_text(input, lang) {
                assert!(
                    !seg.text.trim().is_empty(),
                    "segment rong hoac chi khoang trang tu dau vao {input:?} (lang={lang})"
                );
                assert_eq!(
                    seg.text,
                    seg.text.trim(),
                    "segment {:?} chua bi cat trang hai dau",
                    seg.text
                );
            }
        }
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// AC6 · AC7 — cờ kết đoạn
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn the_paragraph_flag_is_on_exactly_where_a_line_break_follows() {
    let got = split_source_text("他走了。她笑了。\n第二段。他还在。", LANG_CHINESE);

    assert_eq!(
        texts(&got),
        vec!["他走了。", "她笑了。", "第二段。", "他还在。"]
    );
    assert_eq!(
        flags(&got),
        vec![false, true, false, false],
        "chi segment ngay TRUOC mot xuong dong moi mang co"
    );
}

/// AC7 — segment cuối cùng của một Chương: cờ **tắt, luôn luôn**, kể cả khi văn bản gốc
/// kết thúc bằng một dòng trống.
#[test]
fn the_last_segment_never_ends_a_paragraph() {
    for input in [
        "他走了。",
        "他走了。\n",
        "他走了。\n\n\n",
        "他走了。\r\n\r\n",
        "他走了。   \n   \n   ",
    ] {
        let got = split_source_text(input, LANG_CHINESE);
        let last = got
            .last()
            .unwrap_or_else(|| panic!("dau vao {input:?} phai cho >=1 segment"));
        assert!(
            !last.is_paragraph_end,
            "segment cuoi cua {input:?} mang co ket doan -- AC7 cam tuyet doi"
        );
    }
}

/// Luật thứ năm — **một câu phải có ít nhất một chữ**. Một dấu chấm sau một chuỗi chỉ gồm
/// chữ số và dấu là một **mốc đánh số**, không phải một câu.
///
/// 🔴 Ca này dựng từ dữ liệu THẬT, không từ một giả định: Chương lớn nhất của Epic 1 là một
/// tài liệu Markdown, và mục lục đánh số của nó cho **26 ranh giới sai trên 99** trước luật
/// này (đo 2026-08-12). Xem doc-comment của `split_source_text`.
#[test]
fn a_numbering_marker_is_not_a_sentence() {
    // Nguyen van mot dong muc luc cua Chuong 01 trong bo Epic 1.
    let got = split_source_text(
        "* 0\\. Triet Ly Nen Tang FreshBrand & Mo Hinh 5 Lop Thuong Hieu (Brand Philosophy)",
        "en",
    );
    assert_eq!(
        got.len(),
        1,
        "moc danh sach markdown bi doc la dau ket cau -> {:?}",
        texts(&got)
    );

    // Ca khong dau `\` — mot danh sach danh so binh thuong.
    assert_eq!(split_source_text("1. He went home.", "en").len(), 1);

    // Luat ap cho CA HAI nhanh.
    assert_eq!(split_source_text("1。他走了。", LANG_CHINESE).len(), 1);

    // 🔴 Doi chung duong — luat KHONG duoc nuot mot cau that chi vi no ngan.
    assert_eq!(split_source_text("He left. She stayed.", "en").len(), 2);
    assert_eq!(split_source_text("他走了。她笑了。", LANG_CHINESE).len(), 2);
}

/// Luật thứ năm áp cho ranh giới **dấu kết câu**, KHÔNG cho ranh giới **xuống dòng** — một
/// dòng không có chữ vẫn là một dòng riêng.
#[test]
fn a_line_without_letters_is_still_its_own_segment() {
    let got = split_source_text("Tieu de\n---\nThan bai.", "en");
    assert_eq!(texts(&got), vec!["Tieu de", "---", "Than bai."]);
}

/// Bổ sung Quyết định #5 — dấu đóng ngay sau dấu kết câu ở LẠI với câu mà nó đóng.
#[test]
fn a_closing_quote_stays_with_the_sentence_it_closes() {
    assert_eq!(
        texts(&split_source_text("他说：“真的吗？”她笑了。", LANG_CHINESE)),
        vec!["他说：“真的吗？”", "她笑了。"],
        "mot `”` mo coi o dau segment sau la hinh dang hong ma AD-4 dong bang vinh vien"
    );
    assert_eq!(
        texts(&split_source_text("He said \"Go home.\" She left.", "en")),
        vec!["He said \"Go home.\"", "She left."]
    );
}

// ═════════════════════════════════════════════════════════════════════════════
// Nhánh ngôn ngữ đến từ `work.source_lang`, KHÔNG đoán từ nội dung
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn the_language_branch_comes_from_source_lang_not_from_the_content() {
    // Van ban tieng Trung, nhung khai `en` ⇒ nhanh tieng Anh, khong dau `。` nao duoc doc.
    assert_eq!(
        split_source_text("他走了。她笑了。", "en").len(),
        1,
        "nhanh tieng Anh khong duoc tach theo `。` -- neu no tach, ma dang doan ngon ngu"
    );

    // Van ban tieng Anh, nhung khai `zh` ⇒ nhanh tieng Trung, khong dau `.` nao duoc doc.
    assert_eq!(
        split_source_text("He left. She stayed.", LANG_CHINESE).len(),
        1,
        "nhanh tieng Trung khong duoc tach theo `.`"
    );

    // Mot gia tri la bat ky ⇒ nhanh tieng Anh (xem doc-comment cua `split_source_text`).
    assert_eq!(split_source_text("He left. She stayed.", "vi").len(), 2);
}

// ═════════════════════════════════════════════════════════════════════════════
// AC10 — bước di trú số 5, và cổng cấm số 4 quay lại
// ═════════════════════════════════════════════════════════════════════════════

/// 🔴 **Cổng còn thiếu mà `deferred-work.md §*Deferred from: code review of 1-19-bat-tat-nguon-tu-dien-va-ghi-cong (2026-08-10)*` ghi nợ.**
///
/// `validate_strictly_increasing` KHÔNG bắt được ca này: `[1, 2, 3, 4]` là một danh sách
/// tăng dần nghiêm ngặt hoàn hảo. Số **4** là một số **đã cháy** — một `project.db` tạo ra
/// giữa hai lượt ký của Story 1.20 mang `user_version = 4` với một lược đồ KHÁC. Tái dùng
/// số đó là hai đường lược đồ cho cùng một số, và chúng rẽ nhau ở máy người dùng.
///
/// Chạy đỏ-rồi-xanh: đổi `to_version: 5` thành `4` trong `schema.rs`, ca này phải ĐỎ.
#[test]
fn the_project_migration_set_never_reuses_the_burned_number_four() {
    let burned: Vec<u32> = PROJECT_MIGRATIONS
        .iter()
        .map(|m| m.to_version)
        .filter(|v| *v == 4)
        .collect();

    assert!(
        burned.is_empty(),
        "`PROJECT_MIGRATIONS` khai lai buoc di tru so 4 -- so do DA CHAY (xem \
         `schema.rs`, vet seo Story 1.20). Buoc ke tiep sau 3 la 5."
    );
}

/// 🔴 **Tiêu đề của một bộ di trú phải nói ĐÚNG cái đích mà mảng của nó chạm tới.**
///
/// Doc-comment của [`PROJECT_MIGRATIONS`] tự khai đây là lý do kỷ luật ấy tồn tại: *"Một
/// dòng tiêu đề nói một số mà bảng hằng ngay dưới nói một số khác là đúng thứ rot mà cả
/// kiến trúc này dựa vào doc-comment để tránh"*. Nó đã sai **hai lần** — bắt bằng mắt ở code
/// review 2026-08-11, rồi lại ở vòng rà Epic 3 2026-08-25 (Story 3.10 bump doc-comment của
/// [`GLOBAL_MIGRATIONS`] cho bước song sinh mà bỏ sót bộ kia, nên suốt ba ngày tiêu đề đọc
/// *"mười ba bước, đích là 14"* trên một mảng 14 mục chạm `to_version` 15).
///
/// ⚠️ **Không cổng nào hiện có bắt được ca này, và đó không phải một lượt quên.**
/// `validate_strictly_increasing` chỉ đọc MẢNG; `a_fresh_database_migrates_up_to_target_and_logs_it`
/// đỏ khi **đích** đổi, tức nó cưỡng chế đúng chiều ngược lại — nó bắt người sửa nhận ra
/// mình vừa đổi lược đồ, rồi để mặc người đó bump con số trong văn xuôi hay không. Hai lần
/// hụt liên tiếp là ngưỡng của dự án cho *"đừng canh bằng kỷ luật của người sửa"*.
///
/// 🔴 Ca này đọc **văn bản nguồn** chứ không chỉ hằng, tức lệch một nhịp với câu ở dòng 1 của
/// tệp (*hành vi lúc chạy*). Nó ở ĐÂY thay vì `store_boundary.rs` vì nó là anh em ruột của
/// [`the_project_migration_set_never_reuses_the_burned_number_four`] ngay trên — cùng canh
/// một doc-comment, cùng canh cùng một vết sẹo, và tách hai ca đó ra hai tệp là dựng đúng
/// thứ *"hai bản chép phải đồng bộ bằng tay"* mà `deferred-work.md` đang ghi nợ ở chỗ khác.
///
/// Chạy đỏ-rồi-xanh: hạ *"đích là phiên bản 15"* trong `schema.rs` về **14**, ca này phải ĐỎ.
#[test]
fn the_migration_doc_headers_state_the_target_their_array_reaches() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/core/store/schema.rs");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("doc {}: {e}", path.display()));

    // San quan the: mot duong dan go sai lam `find` truot va MOI khang dinh duoi day xanh ma
    // khong kiem gi ca -- dung bai hoc "cay rong doc thanh sach" cua `store_boundary.rs`.
    // 40_000 = mot PHAN BA kich thuoc that (do 2026-08-25: 127.262 byte). Con so nay canh
    // "duong dan go sai / tep rong / doc truot", KHONG canh "tep teo di" -- mot san sat kich
    // thuoc that se do o moi luot ai do go bot doc-comment, tuc no se bi ha dan cho het do va
    // chet im lang. Sai so ba lan la co y.
    assert!(
        text.len() > 40_000,
        "doc duoc {} byte tu `schema.rs` -- duoi mot phan ba kich thuoc that (127k, do          2026-08-25), qua nho de la tep that. Duong dan da doi?",
        text.len()
    );

    for (name, anchor, migrations) in [
        (
            "GLOBAL_MIGRATIONS",
            "pub const GLOBAL_MIGRATIONS: &[Migration] = &[",
            GLOBAL_MIGRATIONS,
        ),
        (
            "PROJECT_MIGRATIONS",
            "pub const PROJECT_MIGRATIONS: &[Migration] = &[",
            PROJECT_MIGRATIONS,
        ),
    ] {
        let target = migrations
            .iter()
            .map(|m| m.to_version)
            .max()
            .unwrap_or_else(|| panic!("`{name}` rong -- khong con dich nao de doi chieu"));

        // Doc-comment cua hang la doan van ban NGAY TRUOC dong khai bao no. Cat tai anchor
        // roi lui ve dong `pub const` gan nhat phia truoc de khong nham sang doc-comment cua
        // hang KIA -- hai bo nam trong cung mot tep.
        let decl = text
            .find(anchor)
            .unwrap_or_else(|| panic!("khong tim thay khai bao `{name}` -- da doi ten?"));
        let doc_start = text[..decl].rfind("\npub const ").map_or(0, |i| i + 1);
        let doc = &text[doc_start..decl];

        let claim = format!("đích là phiên bản {target}");
        assert!(
            doc.contains(&claim),
            "doc-comment cua `{name}` KHONG chua cau {claim:?}, trong khi mang cua no cham \
             `to_version` {target}. Tieu de noi mot so ma bang hang ngay duoi noi mot so khac \
             la dung thu rot ma chinh doc-comment do goi ten -- sua VAN XUOI cho no noi that, \
             va them mot khoi `🔵 CAP NHAT <ngay> (Story x.y)` thay vi sua lang le."
        );
    }
}

/// 🔵 **CẬP NHẬT 2026-08-14 (Story 2.5).** Ca này trước đây tên
/// `..._reaches_six_through_five_steps` và khẳng định `[1, 2, 3, 5, 6]`. Bước **7** ra đời
/// cùng máy trạng thái AD-31, nên phép kiểm được **nâng cho nó nói thật về lược đồ mới** —
/// không phải nới cho hết đỏ: nó vẫn khẳng định danh sách **nguyên văn**, kể cả lỗ hổng ở 4.
///
/// 🔵 **CẬP NHẬT 2026-08-15 (Story 2.5c, AC7).** Bước **8** ra đời cùng cột `is_omitted`
/// (FR133). Tên hàm đổi theo — nó là một **câu khẳng định**, nên một cái tên nói "bảy qua
/// sáu bước" trên một bộ tám bước là một câu **sai** mà trình biên dịch không bao giờ báo.
///
/// 🔵 **CẬP NHẬT 2026-08-16 (Story 2.5d, AC5) — và lượt này GỠ HẲN SỐ KHỎI TÊN.**
/// Bước **9** ra đời cùng cột `segment.is_target_paragraph_end` (FR134/AD-46). Đây là lần
/// thứ **ba** cái tên phải đổi vì đúng một lý do, và hai lần trước đều là một lượt sửa thủ
/// công mà **không cổng nào** nhắc: một tên mang số hiệu là một câu khẳng định **sai lại ở
/// mỗi story thêm một bước**, và trình biên dịch không bao giờ báo. Story 2.5c đã gỡ số
/// khỏi **bốn** tên khác vì lý do này nhưng để sót tên này.
/// ⇒ Tên mới **không mang số**. Mệnh đề không đổi một chữ: bậc thang khai ở `schema.rs` là
/// bậc thang mà bộ di trú thật sự trèo, **nguyên văn**, kể cả lỗ hổng ở 4.
///
/// 🔵 **CẬP NHẬT 2026-08-19 (Story 3.1).** Bước **12** ra đời cùng bảng `glossary_entry`
/// (AD-18/AD-36, cùng hằng `GLOSSARY_ENTRY_DDL` với bước 4 của `global.db`). Danh sách
/// **nguyên văn** dưới đây nói thật đúng lý do cái tên không mang số: nó đổi lại ở đây mà
/// không đổi một chữ nào của chính hàm test.
///
/// 🔵 **CẬP NHẬT 2026-08-20 (Story 3.2).** Bước **13** ra đời cùng bảng `glossary_candidate`
/// (AD-20/AD-36, KHÔNG có bước song sinh ở `GLOBAL_MIGRATIONS` — bảng chờ chỉ ở tầng Tác
/// phẩm). Danh sách **nguyên văn** dưới đây lại đổi, hàm test lại không đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-08-22 (Story 3.5).** Bước **14** ra đời cùng hai cột
/// `occurrence_count`/`context_example` của `glossary_candidate` (KHÔNG có bước song sinh ở
/// `GLOBAL_MIGRATIONS` — cùng lý do bước 13). Danh sách **nguyên văn** dưới đây lại đổi,
/// hàm test lại không đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-08-24 (Story 3.10).** Bước **15** ra đời cùng lượt dựng lại
/// `glossary_entry` để thêm giá trị `term_origin` thứ tư, `file_import` (FR49/NFR9, CÙNG một
/// hằng với bước 5 của `global.db`). Danh sách **nguyên văn** dưới đây lại đổi, hàm test lại
/// không đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-08-27 (Story 5.4).** Bước **16** ra đời cùng cột
/// `work.status_override` (FR6, KHÔNG có bước song sinh ở `GLOBAL_MIGRATIONS` — bảng `work`
/// chỉ tồn tại ở `project.db`). Danh sách **nguyên văn** dưới đây lại đổi, hàm test lại
/// không đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-08-29 (Story 5.7).** Bước **17** ra đời cùng bảng `chapter_position`
/// (AD-3, KHÔNG có bước song sinh ở `GLOBAL_MIGRATIONS` — bảng đó chỉ tồn tại ở
/// `project.db`). Danh sách **nguyên văn** dưới đây lại đổi, hàm test lại không đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-09-05 (Story 6.5).** Bước **19** ra đời cùng bảng
/// `import_cleanup_rule` (AD-18/FR124, CÙNG một hằng với bước 7 của `global.db`). Danh sách
/// **nguyên văn** dưới đây lại đổi, hàm test lại không đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-09-08 (Story 6.11).** Bước **20** ra đời cùng bảng `asset` (FR127,
/// KHÔNG có bước song sinh ở `GLOBAL_MIGRATIONS` — ảnh chỉ thuộc về một Tác phẩm). Danh sách
/// **nguyên văn** dưới đây lại đổi, hàm test lại không đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-09-09 (Story 6.13).** Bước **21** ra đời cùng cột `segment.role`
/// (AD-42, KHÔNG có bước song sinh ở `GLOBAL_MIGRATIONS` — `role` chỉ có nghĩa cho segment
/// của một Tác phẩm cụ thể). Danh sách **nguyên văn** dưới đây lại đổi, hàm test lại không
/// đổi một chữ.
///
/// 🔵 **CẬP NHẬT 2026-09-10 (Story 6.15).** Bước **22** ra đời cùng bốn cột
/// `chapter.origin_*` (FR128/AD-43, KHÔNG có bước song sinh ở `GLOBAL_MIGRATIONS` — xuất xứ
/// chỉ có nghĩa cho Chương của một Tác phẩm cụ thể). Danh sách **nguyên văn** dưới đây lại
/// đổi, hàm test lại không đổi một chữ.
/// ⚠️ Bậc thang di trú có **HAI** sổ đăng ký, không một: sổ này VÀ `pinned_contract.rs:226`
/// (số bước + `schema_version`). Story 6.15 nâng sổ kia trước và bỏ sót sổ này — ca đỏ ở
/// đúng dòng `assert_eq!` dưới đây là thứ bắt được. Nâng một sổ mà không nâng sổ kia thì
/// `cargo test` đỏ, không im — nhưng phải chạy TRỌN bộ mới thấy.
///
/// 🔵 **CẬP NHẬT 2026-09-17 (Story 4.4).** Bước **24** ra đời cùng bảng `prompt_set` (bộ
/// prompt theo thể loại, FR69, CÙNG một hằng với bước 9 của `global.db`). Danh sách
/// **nguyên văn** dưới đây lại đổi, hàm test lại không đổi một chữ.
///
/// Step 25 adds `glossary_entry.occurrence_count` + two zero-width triggers (same row as
/// global.db step 10). The literal list below changes again; the test fn name doesn't.
///
/// Step 26 adds `work.last_chapter_id` (`open_work` reopens the last Chapter instead of
/// always the first). Step 27 adds `tm_unit`; step 28 adds the two baseline columns.
#[test]
fn the_project_migration_set_matches_the_declared_ladder_step_for_step() {
    let versions: Vec<u32> = PROJECT_MIGRATIONS.iter().map(|m| m.to_version).collect();

    assert_eq!(
        versions,
        vec![
            1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47
        ],
        "bo di tru cua `project.db` phai la 1 -> 2 -> 3 -> 5 -> 6 -> 7 -> 8 -> 9 -> 10 -> 11 \
         -> 12 -> 13 -> 14 -> 15 -> 16 -> 17 -> 18 -> 19 -> 20 -> 21 -> 22 -> 23 -> 24 -> 25 \
         -> 26 -> 27 -> 28 -> 29 -> 30 -> 31 -> 32 -> 33 -> 34 -> 35 -> 36 -> 37 -> 38 -> 39 -> 40 -> 41 -> 42 -> 43 -> 44 -> 45 -> 46 -> 47 (4 la so da chay)"
    );
}

/// 🔴 **Vết sẹo `user_version = 4` chạy THẬT, không chỉ đọc bằng mắt trong doc-comment.**
///
/// Code review 2026-08-12 bắt được: nâng target của `project.db` từ 3 lên 5 **đổi hành vi
/// trên dữ liệu có thật** — một `project.db` mang `user_version = 4` (tạo giữa hai lượt ký
/// của Story 1.20, mang `pinned_entry` mà `project.db` không còn dùng) trước đây bị
/// `Store::open` **từ chối** bằng `store.schema_too_new` (4 > target 3); sau lượt này nó
/// **mở được** và di trú thẳng lên 5. Mệnh đề đó chỉ được ghi ở doc-comment `schema.rs`, và
/// hai ca ngay trên chỉ đọc **danh sách hằng** `[1, 2, 3, 5]` — không ca nào dàn một tệp
/// `.db` thật ở phiên bản 4 rồi mở nó.
///
/// Fixture dựng từ **ba bước THẬT** của `PROJECT_MIGRATIONS` cộng đúng bước 4 đã bị gỡ —
/// cùng luật với `pinned_contract.rs::an_older_global_database_migrates_up_and_keeps_its_rows`:
/// một fixture chép tay sẽ trôi khỏi sự thật đúng vào ngày một bước cũ được sửa.
#[test]
fn a_project_database_stranded_at_the_burned_version_four_opens_and_migrates_past_it() {
    static OLD_STEPS: [Migration; 4] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        // Dung buoc 4 ma ban dau Story 1.20 da them roi go — day la thu tao ra vet seo.
        Migration {
            to_version: 4,
            sql: PINNED_ENTRY_DDL,
        },
    ];

    let dir = temp_dir("stranded-at-four");
    let db = dir.join("project.db");

    let stranded = Store::open(StoreSpec {
        migrations: &OLD_STEPS,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 4");
    assert_eq!(
        stranded.schema_version(),
        4,
        "fixture phai dung o dung phien ban 4 -- neu khong ca nay khong kiem gi ca"
    );
    drop(stranded);

    // Day la dong menh de that: bo di tru THAT mo duoc mot tep o phien ban 4.
    let migrated = Store::open(StoreSpec::project(db)).expect(
        "mot `project.db` o `user_version = 4` phai MO DUOC sau khi target len 5 -- \
         truoc Story 2.1 no bi tu choi bang `store.schema_too_new`",
    );
    // 🔵 CAP NHAT 2026-08-14 (Story 2.5): dich chuyen tu 6 len 7 — buoc 7 ra doi. Menh de
    // cua ca nay KHONG doi mot chu: mot tep mac ket o so DA CHAY phai di qua duoc **moi**
    // buoc con lai, khong dung o buoc dau tien sau no.
    // 🔵 CAP NHAT 2026-08-15 (Story 2.5c): dich 7 → 8 — buoc 8 ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-08-16 (Story 2.5d): dich 8 → 9 — buoc 9 ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-08-16 (Story 2.6): dich 9 → 10 — buoc 10 ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12 — buoc 12 (glossary_entry) ra doi.
    // Menh de van khong doi.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13 — buoc 13 (glossary_candidate) ra doi.
    // Menh de van khong doi.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14 — buoc 14 (occurrence_count/
    // context_example) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15 — buoc 15 (dung lai glossary_entry,
    // gia tri term_origin thu tu) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override,
    // FR6) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich len 21 — buoc 21 (cot segment.role, AD-42)
    // ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich len 22 — buoc 22 (bon cot chapter.origin_*,
    // FR128/AD-43) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich len 24 — buoc 24 (bang prompt_set, FR69) ra
    // doi. Menh de van khong doi.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers, extra step), then 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    // Target moved 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    assert_eq!(
        migrated.schema_version(),
        47,
        "buoc 5..25 phai da chay tren mot tep dung o phien ban 4"
    );

    let has_segment: i64 = migrated
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'segment'",
                [],
                |r| r.get(0),
            )
        })
        .expect("dem bang segment");
    assert_eq!(has_segment, 1, "buoc 5 phai dung bang `segment`");

    // Bang mo coi di theo, va do la mot GHI CHEP chu khong phai mot loi -- xem `schema.rs`.
    let orphan: i64 = migrated
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'pinned_entry'",
                [],
                |r| r.get(0),
            )
        })
        .expect("dem bang mo coi");
    assert_eq!(
        orphan, 1,
        "`pinned_entry` mo coi phai O LAI -- di tru khong duoc tu y xoa bang cua nguoi dung"
    );

    drop(migrated);
    cleanup(&dir);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.2 · AC13 · Task 1 — cột `target_text` và bước di trú 6
// ═════════════════════════════════════════════════════════════════════════════

/// Một `project.db` **mới** dừng ở phiên bản **6**, và bảng `segment` mang `target_text`.
///
/// ⚠️ Hai mệnh đề, không một: số phiên bản là PROXY, còn mệnh đề thật là phép đọc
/// `PRAGMA table_info` ngay dưới. Một bước di trú khai đúng số mà chạy sai DDL đi lọt phép
/// kiểm thứ nhất.
/// 🔵 **CẬP NHẬT 2026-08-14 (Story 2.5).** Ca này trước tên
/// `..._lands_at_version_six_with_a_target_text_column` và mở đầu bằng một khẳng định
/// *"phiên bản mới phải là 6"*. Khẳng định đó **đã hết đúng** (đích nay là 7), và nó cũng
/// **không phải chủ đề** của ca này — chủ đề là **hình dạng cột `target_text`**. Mệnh đề
/// *"một `project.db` mới dừng ở đâu"* nay có đúng một chủ:
/// `a_fresh_project_database_lands_at_version_seven_with_a_status_column_and_a_version_table`.
/// ⇒ Gỡ khẳng định trùng thay vì sửa số ở hai chỗ — hai chỗ khai cùng một mệnh đề là hai
/// chỗ sẽ lệch nhau.
#[test]
fn a_fresh_project_database_carries_a_non_null_target_text_column_defaulting_to_empty() {
    let root = temp_dir("fresh-target-text");
    let opened = create_work_from_text(&root, "Sau", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (notnull, default_value): (i64, String) = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT \"notnull\", COALESCE(dflt_value, '<NULL>') FROM pragma_table_info('segment') \
                 WHERE name = 'target_text'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
        .expect("cot `target_text` phai co mat trong `segment`");

    assert_eq!(
        notnull, 1,
        "`target_text` phai `NOT NULL` -- \"chua dich\" la CHUOI RONG, khong phai mot gia \
         tri vang mat (Story 2.2, Task 1.4)"
    );
    assert_eq!(
        default_value, "''",
        "`target_text` phai mac dinh chuoi rong -- mot `DEFAULT NULL` lam `ADD COLUMN NOT \
         NULL` khong chay duoc tren bang da co du lieu"
    );

    let blanks: i64 = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM segment WHERE target_text = ''",
                [],
                |r| r.get(0),
            )
        })
        .expect("dem segment chua dich");
    assert_eq!(
        blanks, 2,
        "moi segment vua nhap phai o trang thai \"chua dich\" -- chuoi rong, khong du lieu moi"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Một `project.db` ĐANG ở phiên bản 5 di trú lên 6 mà KHÔNG mất một hàng `segment` nào.**
///
/// Đây là ca duy nhất chạm đúng đường mà dữ liệu thật của Ice sẽ đi: 21 `project.db` đã ở
/// phiên bản 5 kể từ Story 2.1, mang **10.477** hàng `segment`. Hai ca ở trên chỉ dựng tệp
/// mới; một bước 6 viết bằng `DROP TABLE` + `CREATE TABLE` sẽ đi lọt cả hai.
///
/// Fixture dựng từ **bốn bước THẬT** của [`PROJECT_MIGRATIONS`], không chép tay DDL — cùng
/// luật với ca `stranded_at_the_burned_version_four` ngay trên.
#[test]
fn a_project_database_at_version_five_migrates_up_and_keeps_every_segment_row() {
    static STEPS_TO_FIVE: [Migration; 4] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        PROJECT_MIGRATIONS[3],
    ];

    let dir = temp_dir("five-to-six");
    let db = dir.join("project.db");

    let old = Store::open(StoreSpec {
        migrations: &STEPS_TO_FIVE,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 5");
    assert_eq!(
        old.schema_version(),
        5,
        "fixture phai dung o dung phien ban 5 -- neu khong ca nay khong kiem gi ca"
    );

    // ⚠️ KHONG chen hang `chapter` nao: `SEGMENT_DDL` co y KHONG khai `FOREIGN KEY` (xem
    // doc-comment cua no), nen ca nay chi can dung ba hang `segment` de do buoc 6.
    old.write(|tx: &Transaction<'_>| {
        for ord in 1..=3i64 {
            tx.execute(
                "INSERT INTO segment (chapter_id, ord, source_text, is_paragraph_end, created_at, updated_at) \
                 VALUES (1, ?1, ?2, 0, '2026-08-12T00:00:00.000Z', '2026-08-12T00:00:00.000Z')",
                (ord, format!("cau {ord}")),
            )?;
        }
        Ok(())
    })
    .expect("bom ba hang segment vao fixture");
    drop(old);

    let migrated = Store::open(StoreSpec::project(db))
        .expect("mot `project.db` o phien ban 5 phai mo duoc va di tru len dich");
    // 🔵 CAP NHAT 2026-08-14 (Story 2.5): dich 6 → 7. Chu de cua ca nay khong doi — no do
    // menh de "buoc 6 la mot `ALTER TABLE`, khong mot `DROP` + `CREATE`" bang cach dem lai
    // ba hang cu; nay no do menh de do cho **ca hai** buoc 6 va 7 cung mot luot.
    // 🔵 CAP NHAT 2026-08-15 (Story 2.5c): dich 7 → 8, va nay la BA buoc mot luot.
    // 🔵 CAP NHAT 2026-08-16 (Story 2.6): dich 9 → 10, nay la NAM buoc mot luot.
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12, nay la SAU buoc mot luot.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13, nay la BAY buoc mot luot.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14, nay la TAM buoc mot luot.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15, nay la CHIN buoc mot luot.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override,
    // FR6) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich len 21 — buoc 21 (cot segment.role, AD-42)
    // ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich len 22 — buoc 22 (bon cot chapter.origin_*,
    // FR128/AD-43) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich len 24 — buoc 24 (prompt_set, FR69) ra doi.
    // Menh de van khong doi.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers, extra step), then 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    assert_eq!(
        migrated.schema_version(),
        47,
        "buoc 6..25 phai chay tren mot tep dung o phien ban 5"
    );

    let rows: Vec<(i64, String, String)> = migrated
        .read(|conn| {
            let mut stmt =
                conn.prepare("SELECT ord, source_text, target_text FROM segment ORDER BY ord")?;
            let mapped = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            mapped.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc lai ba hang segment sau di tru");

    assert_eq!(
        rows,
        vec![
            (1, "cau 1".to_owned(), String::new()),
            (2, "cau 2".to_owned(), String::new()),
            (3, "cau 3".to_owned(), String::new()),
        ],
        "buoc 6 phai la mot `ALTER TABLE` -- moi hang `segment` cu phai o lai nguyen ven, \
         va `target_text` cua chung la CHUOI RONG"
    );

    drop(migrated);
    cleanup(&dir);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.5 · AC9 — bước di trú 7: cột `segment.status` + bảng `segment_version`
// ═════════════════════════════════════════════════════════════════════════════

/// Một `project.db` **mới** dừng ở phiên bản đích, mang cột `status` và bảng
/// `segment_version`.
///
/// ⚠️ Ba mệnh đề, không một: số phiên bản là PROXY; mệnh đề thật là hai phép đọc
/// `pragma_table_info` ngay dưới. Một bước di trú khai đúng số mà chạy sai DDL đi lọt
/// phép kiểm thứ nhất — cùng luật ca `..._lands_at_version_six_...` đã đặt.
///
/// 🔵 **CẬP NHẬT 2026-08-15 (Story 2.5c): số hiệu ĐÍCH gỡ khỏi TÊN hàm, giữ trong phép
/// khẳng định.** Tên cũ nói *"lands at version seven"* và nó **sai** ngay khi bước 8 vào —
/// tức mỗi story thêm một bước lại phải đổi tên một ca **không nói về bước của nó**. Số
/// vẫn viết **thẳng** ở `assert_eq!` chứ không dẫn xuất từ `PROJECT_MIGRATIONS`: một phán
/// quyết đọc tham số từ chính thứ nó đang kiểm thì không phán quyết gì cả.
#[test]
fn a_fresh_project_database_lands_at_the_target_with_a_status_column_and_a_version_table() {
    let root = temp_dir("fresh-at-target");
    let opened = create_work_from_text(&root, "Bay", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    // 🔵 CAP NHAT 2026-08-16 (Story 2.6): dich 9 → 10 — buoc 10 (index tren
    // `segment_version`). Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12 — buoc 12 (`glossary_entry`,
    // AD-18/AD-36). Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13 — buoc 13 (`glossary_candidate`,
    // AD-20/AD-36). Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14 — buoc 14 (occurrence_count/
    // context_example). Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15 — buoc 15 (dung lai glossary_entry,
    // gia tri term_origin thu tu). Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override, FR6).
    // Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-08-29 (Story 5.7): dich 16 → 17 — buoc 17 (chapter_position, AD-3).
    // Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-08-31 (Story 5.13): dich 17 → 18 — buoc 18 (reading_mark, FR119).
    // Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-09-05 (Story 6.5): dich 18 → 19 — buoc 19 (import_cleanup_rule,
    // AD-18/FR124). Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-09-08 (Story 6.11): dich 19 → 20 — buoc 20 (asset, FR127).
    // Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich 20 → 21 — buoc 21 (segment.role, AD-42).
    // Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich 20 → 21 → 22 — buoc 22 (bon cot
    // chapter.origin_*, FR128/AD-43). Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-09-16 (Story 4.2): dich 22 → 23 — buoc 23 (ai_config, FR68).
    // Menh de cua ca nay KHONG doi mot chu.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich 23 → 24 — buoc 24 (prompt_set, FR69).
    // Menh de cua ca nay KHONG doi mot chu.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers step), then 25 -> 26 (work.last_chapter_id). Assertion unchanged.
    assert_eq!(
        opened.store.schema_version(),
        47,
        "mot `project.db` moi phai dung o phien ban 45"
    );

    let (notnull, default_value): (i64, String) = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT \"notnull\", COALESCE(dflt_value, '<NULL>') FROM pragma_table_info('segment') \
                 WHERE name = 'status'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
        .expect("cot `status` phai co mat trong `segment`");

    assert_eq!(
        notnull, 1,
        "`status` phai `NOT NULL` -- mot segment KHONG co trang thai la mot trang thai thu \
         ba khong ai khai, va no se duoc doc thanh \"chua xac nhan\" o cho nay va \"loi\" o cho khac"
    );
    assert_eq!(
        default_value, "'draft'",
        "`status` phai mac dinh `'draft'` -- SQLite doi mot DEFAULT khac NULL cho moi \
         `ADD COLUMN NOT NULL` tren bang da co du lieu (10.477 hang tren du lieu that)"
    );

    // Bang `segment_version` co that, va DUNG bon cot -- Quyet dinh #6 (Ice ky 2026-08-14).
    let cols: Vec<String> = opened
        .store
        .read(|conn| {
            let mut stmt =
                conn.prepare("SELECT name FROM pragma_table_info('segment_version') ORDER BY cid")?;
            let mapped = stmt.query_map([], |r| r.get(0))?;
            mapped.collect::<Result<Vec<_>, _>>()
        })
        .expect("bang `segment_version` phai co mat");

    assert_eq!(
        cols,
        vec![
            "id",
            "segment_id",
            "target_text",
            "created_at",
            "translation_origin"
        ],
        "`segment_version` co dung nam cot: bon cot cua Story 2.6 va `translation_origin` (buoc 39)"
    );

    // Moi segment vua nhap phai o `'draft'` -- khong mot gia tri moi nao.
    let drafts: i64 = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM segment WHERE status = 'draft'",
                [],
                |r| r.get(0),
            )
        })
        .expect("dem segment o trang thai draft");
    assert_eq!(drafts, 2, "moi segment vua nhap phai o `'draft'`");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Một `project.db` ĐANG ở phiên bản 6 di trú lên 7 mà KHÔNG mất một hàng nào, và
/// mọi hàng cũ nhận đúng `'draft'`.**
///
/// Đây là ca chạm đúng đường mà dữ liệu thật của Ice sẽ đi: 21 `project.db` đã ở phiên bản
/// 6 kể từ Story 2.2. Ca `..._lands_at_version_seven_...` ở trên chỉ dựng tệp **mới**; một
/// bước 7 viết bằng `DROP TABLE` + `CREATE TABLE` sẽ đi lọt nó.
///
/// Fixture dựng từ **năm bước THẬT** của [`PROJECT_MIGRATIONS`], không chép tay DDL.
#[test]
fn a_project_database_at_version_six_migrates_up_and_every_old_row_becomes_draft() {
    static STEPS_TO_SIX: [Migration; 5] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        PROJECT_MIGRATIONS[3],
        PROJECT_MIGRATIONS[4],
    ];

    let dir = temp_dir("six-to-seven");
    let db = dir.join("project.db");

    let old = Store::open(StoreSpec {
        migrations: &STEPS_TO_SIX,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 6");
    assert_eq!(
        old.schema_version(),
        6,
        "fixture phai dung o dung phien ban 6 -- neu khong ca nay khong kiem gi ca"
    );

    old.write(|tx: &Transaction<'_>| {
        for ord in 1..=3i64 {
            tx.execute(
                "INSERT INTO segment (chapter_id, ord, source_text, target_text, is_paragraph_end, \
                 created_at, updated_at) \
                 VALUES (1, ?1, ?2, ?3, 0, '2026-08-13T00:00:00.000Z', '2026-08-13T00:00:00.000Z')",
                (ord, format!("cau {ord}"), format!("ban dich {ord}")),
            )?;
        }
        Ok(())
    })
    .expect("bom ba hang segment vao fixture");
    drop(old);

    let migrated = Store::open(StoreSpec::project(db))
        .expect("mot `project.db` o phien ban 6 phai mo duoc va di tru len dich");
    // 🔵 CAP NHAT 2026-08-15 (Story 2.5c): dich 7 → 8. Chu de cua ca nay khong doi — no do
    // menh de "buoc 7 backfill 'draft'", va buoc 8 chay them mot luot khong dung toi `status`.
    // 🔵 CAP NHAT 2026-08-16 (Story 2.6): dich 9 → 10, va buoc 10 cung khong dung toi `status`.
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12, va buoc 12 cung khong dung toi `status`.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13, va buoc 13 cung khong dung toi `status`.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14, va buoc 14 cung khong dung toi `status`.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15, va buoc 15 cung khong dung toi `status`.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override,
    // FR6) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich len 21 — buoc 21 (cot segment.role, AD-42)
    // ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich len 22 — buoc 22 (bon cot chapter.origin_*,
    // FR128/AD-43) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich len 24 — buoc 24 (prompt_set, FR69) ra doi.
    // Menh de van khong doi.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers, extra step), then 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    assert_eq!(
        migrated.schema_version(),
        47,
        "buoc 7..25 phai chay tren mot tep dung o phien ban 6"
    );

    let rows: Vec<(i64, String, String, String)> = migrated
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT ord, source_text, target_text, status FROM segment ORDER BY ord",
            )?;
            let mapped =
                stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
            mapped.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc lai ba hang segment sau di tru");

    assert_eq!(
        rows,
        vec![
            (
                1,
                "cau 1".to_owned(),
                "ban dich 1".to_owned(),
                "draft".to_owned()
            ),
            (
                2,
                "cau 2".to_owned(),
                "ban dich 2".to_owned(),
                "draft".to_owned()
            ),
            (
                3,
                "cau 3".to_owned(),
                "ban dich 3".to_owned(),
                "draft".to_owned()
            ),
        ],
        "buoc 7 phai la mot `ALTER TABLE` -- moi hang cu o lai nguyen ven, VA `status` cua \
         chung la `'draft'`. 🔴 Mot ban dich CU khong duoc tu dong thanh \"da xac nhan\": \
         khong ai ky no, va mot lan ky gia se ghi mot cap TM chua ai duyet o Epic 7"
    );

    // Bang lich su phai RONG sau di tru -- khong mot phien ban mo nao duoc sinh ra.
    let versions: i64 = migrated
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_version", [], |r| r.get(0)))
        .expect("dem hang segment_version");
    assert_eq!(
        versions, 0,
        "buoc di tru KHONG duoc sinh mot `SegmentVersion` nao -- no la DDL, khong phai mot \
         quy tac nghiep vu (Quyet dinh #4 cua Story 2.1)"
    );

    drop(migrated);
    cleanup(&dir);
}

/// **Cột `is_omitted` có mặt trên một `project.db` mới, và có ĐÚNG hình dạng đã ký** —
/// Story 2.5c, AC7 · Quyết định #5 đường (a).
///
/// ⚠️ Số phiên bản là một **PROXY**; mệnh đề thật là phép đọc `pragma_table_info` ngay
/// dưới. Một bước di trú khai đúng số 8 mà chạy sai DDL đi lọt mọi ca đếm phiên bản — cùng
/// luật ca `..._lands_at_the_target_...` đã đặt cho bước 7.
///
/// 🔴 Ca này canh cả **ba** vế mà Quyết định #5(a) chốt, và mỗi vế hỏng theo một kiểu khác:
/// `NOT NULL` *(một segment không có cờ là một trạng thái thứ ba không ai khai)* · `DEFAULT
/// 0` *(thiếu nó thì `ADD COLUMN NOT NULL` không chạy nổi trên bảng đã có dữ liệu)* · và
/// **không `CHECK`** *(một `CHECK` ở đây dựng quy ước thứ hai cho cùng một việc, khác hẳn
/// `status` và `chapter.status`)*.
#[test]
fn a_fresh_project_database_carries_an_is_omitted_column_with_the_shape_ice_signed() {
    let root = temp_dir("fresh-is-omitted");
    let opened = create_work_from_text(&root, "Cat Bo", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (col_type, notnull, default_value): (String, i64, String) = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT type, \"notnull\", COALESCE(dflt_value, '<NULL>') \
                 FROM pragma_table_info('segment') WHERE name = 'is_omitted'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
        })
        .expect("cot `is_omitted` phai co mat trong `segment`");

    assert_eq!(
        col_type, "INTEGER",
        "`is_omitted` phai la INTEGER -- Quyet dinh #5 duong (a), khuon \
         `is_paragraph_end`. Duong (b) (`omitted_at TEXT`) da bi Ice loai 2026-08-15"
    );
    assert_eq!(
        notnull, 1,
        "`is_omitted` phai `NOT NULL` -- mot segment KHONG co co la mot trang thai thu ba \
         khong ai khai, va no se duoc doc thanh \"khong cat bo\" o cho nay va \"loi\" o cho khac"
    );
    assert_eq!(
        default_value, "0",
        "`is_omitted` phai mac dinh 0 -- SQLite doi mot DEFAULT khac NULL cho moi \
         `ADD COLUMN NOT NULL` tren bang da co du lieu, VA 0 la su that ve moi hang co san"
    );

    // KHONG `CHECK` -- cung khuon `status` va `chapter.status`. `sqlite_master` chi mot
    // cach doc duoc menh de nay: cau DDL cua bang khong duoc mang tu `CHECK`.
    let ddl: String = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'segment'",
                [],
                |r| r.get(0),
            )
        })
        .expect("doc DDL cua bang `segment`");
    assert!(
        !ddl.to_uppercase().contains("CHECK"),
        "bang `segment` mang mot rang buoc `CHECK` -- gia tri hop le cuong che o tang Rust, \
         dung khuon `status` va `chapter.status` (Quyet dinh #5, 2026-08-15). DDL: {ddl}"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.6 · AC1 · AC5 — bước 10: index cho đường ĐỌC lịch sử phiên bản
// ═════════════════════════════════════════════════════════════════════════════

/// 🔴 **Index của `segment_version` có đúng hình dạng Ice ký, và bảng KHÔNG mọc thêm ràng
/// buộc nào.**
///
/// Ca này đọc `sqlite_master` chứ không tin hằng DDL: một hằng đúng mà bước di trú quên gắn
/// vào [`PROJECT_MIGRATIONS`] thì hằng vẫn đúng và **đĩa vẫn không có index nào**. Đây là
/// đúng lớp lỗi mà Story 2.5 đã gặp thật ở một hình dạng khác *(cột thêm vào kiểu TypeScript
/// mà quên thêm vào struct và vào `SELECT`)*: **thứ được khai và thứ chạy là hai chuyện.**
///
/// Hai nửa của phép kiểm, cố ý không tách thành hai ca — chúng nói về cùng một câu DDL:
/// ① index tồn tại, đúng tên, đúng bảng, đúng **hai cột theo đúng thứ tự** *(Quyết định #7
///   đường (a): `(segment_id, created_at DESC)`)*;
/// ② `segment_version` **không** mọc thêm `CHECK` và **không** mọc thêm `FOREIGN KEY`.
///
/// 🔴 Vế ② không phải một phép kiểm thừa. Bảng này cố ý **không** có khoá ngoại — AD-5 nói
/// *"về hưu = tombstone"*, không phải một lượt xoá — và đó là thứ làm **AC4 đúng theo cấu
/// trúc**: lịch sử của một segment đã về hưu không đi đâu cả. Một `ON DELETE CASCADE` thêm
/// vào "cho chặt chẽ" ở một story sau sẽ **phá AC4 mà không một ca nào khác đỏ**.
#[test]
fn the_segment_version_index_has_the_shape_ice_signed_and_the_table_grew_no_new_constraint() {
    let root = temp_dir("fresh-version-index");
    let opened = create_work_from_text(&root, "Lich Su", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    // ① Index co mat, dung ten, dung bang -- doc tu `sqlite_master`, khong tu hang DDL.
    let index_sql: String = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT COALESCE(sql, '<NULL>') FROM sqlite_master \
                 WHERE type = 'index' AND name = 'idx_segment_version_segment_created'",
                [],
                |r| r.get(0),
            )
        })
        .expect(
            "index `idx_segment_version_segment_created` phai co mat tren dia -- buoc di tru \
             10 (Story 2.6, Quyet dinh #7 duong (a)). Khong thay no tuc hang DDL dung ma \
             `PROJECT_MIGRATIONS` chua gan buoc vao",
        );

    let normalized = index_sql.to_uppercase();
    assert!(
        normalized.contains("ON SEGMENT_VERSION"),
        "index phai nam tren bang `segment_version`. DDL doc duoc: {index_sql}"
    );

    // Hai cot, DUNG THU TU. Doc qua `pragma_index_info` thay vi so chuoi: thu tu cot la thu
    // ca nay noi ve, va mot phep so chuoi tho se xanh voi `(created_at, segment_id)` neu ai
    // do doi cho hai cot.
    let cols: Vec<String> = opened
        .store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT name FROM pragma_index_info('idx_segment_version_segment_created') \
                 ORDER BY seqno",
            )?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            rows.collect::<Result<Vec<String>, _>>()
        })
        .expect("doc cac cot cua index that bai");
    assert_eq!(
        cols,
        vec!["segment_id".to_owned(), "created_at".to_owned()],
        "index phai la `(segment_id, created_at)` DUNG THU TU DO -- AC1 loc theo \
         `segment_id` roi sap theo thoi diem, nen `segment_id` phai dung truoc"
    );
    assert!(
        normalized.contains("CREATED_AT DESC"),
        "cot `created_at` phai giam dan (`DESC`) -- AC1 doi \"moi nhat truoc\". DDL: {index_sql}"
    );

    // ② Bang chi mang `CHECK` cua `translation_origin` (buoc 39), KHONG mang khoa ngoai.
    let table_ddl: String = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'segment_version'",
                [],
                |r| r.get(0),
            )
        })
        .expect("doc DDL cua bang `segment_version`");
    let table_up = table_ddl.to_uppercase();
    assert_eq!(
        table_up.matches("CHECK").count(),
        1,
        "bang `segment_version` chi duoc mang MOT `CHECK`, tren `translation_origin`. DDL: {table_ddl}"
    );
    assert!(
        table_up.contains("TRANSLATION_ORIGIN TEXT CHECK"),
        "`CHECK` phai gan voi cot `translation_origin`. DDL: {table_ddl}"
    );
    assert!(
        !table_up.contains("FOREIGN KEY") && !table_up.contains("REFERENCES"),
        "bang `segment_version` mang mot khoa ngoai -- no CO Y khong co. AD-5 noi \"ve huu = \
         tombstone\", khong mot luot xoa, va chinh viec khong co khoa ngoai la thu lam AC4 \
         (\"segment da ve huu van tra duoc lich su\") dung THEO CAU TRUC. DDL: {table_ddl}"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Bước 10 chạy trên dữ liệu ĐÃ CÓ và KHÔNG đụng một hàng `segment_version` nào.**
///
/// Khuôn `a_project_database_at_version_eight_backfills_the_target_flag_...`, nhưng mệnh đề
/// **ngược lại**: bước 9 cố ý sửa dữ liệu *(backfill cờ đích)*, còn bước 10 cố ý **không**.
/// Index là một cấu trúc **dẫn xuất** — SQLite dựng nó từ dữ liệu đã có ngay trong câu
/// `CREATE`, và không hàng nào đổi một byte.
///
/// ⚠️ Fixture dựng bằng các bước **THẬT** của [`PROJECT_MIGRATIONS`], không chép tay DDL.
/// Một fixture chép tay là một nguồn sự thật thứ hai cho lược đồ, và nó **trôi khỏi** hằng
/// thật ở đúng story mà hằng thật đổi — tức đúng lúc ca này cần nói thật nhất.
#[test]
fn a_project_database_at_version_nine_gains_the_index_and_no_version_row_is_touched() {
    let dir = temp_dir("v9-gains-index");
    let db = dir.join("project.db");

    // Fixture o phien ban 9: chin buoc THAT tru buoc cuoi.
    static THROUGH_NINE: [Migration; 8] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        PROJECT_MIGRATIONS[3],
        PROJECT_MIGRATIONS[4],
        PROJECT_MIGRATIONS[5],
        PROJECT_MIGRATIONS[6],
        PROJECT_MIGRATIONS[7],
    ];

    let old = Store::open(StoreSpec {
        migrations: &THROUGH_NINE,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 9");
    assert_eq!(
        old.schema_version(),
        9,
        "fixture phai dung o 9 -- neu no da la 10 thi ca nay khong do gi ca"
    );

    // Bom bon hang `segment_version` THAT vao fixture, kem thoi diem tang dan.
    old.write(|tx: &Transaction<'_>| {
        tx.execute(
            "INSERT INTO segment (id, chapter_id, ord, source_text, is_paragraph_end, \
             created_at, updated_at) VALUES (1, 1, 1, 'mot', 0, 'x', 'x')",
            [],
        )?;
        for (id, text, at) in [
            (1_i64, "ban dau", "2026-08-16T09:00:00.000Z"),
            (2, "ban hai", "2026-08-16T10:00:00.000Z"),
            (3, "ban ba", "2026-08-16T11:00:00.000Z"),
            (4, "ban bon", "2026-08-16T12:00:00.000Z"),
        ] {
            tx.execute(
                "INSERT INTO segment_version (id, segment_id, target_text, created_at) \
                 VALUES (?1, 1, ?2, ?3)",
                (id, text, at),
            )?;
        }
        Ok(())
    })
    .expect("bom bon hang segment_version vao fixture");

    let before: Vec<(i64, i64, String, String)> = old
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, segment_id, target_text, created_at FROM segment_version ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc bon hang truoc luot di tru");
    drop(old);

    // Di tru len dich.
    let migrated =
        Store::open(StoreSpec::project(db)).expect("mot `project.db` o phien ban 9 phai mo duoc");
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12 — buoc 12 (`glossary_entry`) ra doi.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13 — buoc 13 (`glossary_candidate`) ra doi.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14 — buoc 14 ra doi.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15 — buoc 15 ra doi.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override,
    // FR6) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich len 21 — buoc 21 (cot segment.role, AD-42)
    // ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich len 22 — buoc 22 (bon cot chapter.origin_*,
    // FR128/AD-43) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich len 24 — buoc 24 (prompt_set, FR69) ra doi.
    // Menh de van khong doi.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers, extra step), then 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    assert_eq!(
        migrated.schema_version(),
        47,
        "buoc 10..25 phai chay tren mot tep dung o phien ban 9"
    );

    // Index co mat SAU luot di tru -- day la nua "buoc 10 that su da chay".
    let index_count: i64 = migrated
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' \
                 AND name = 'idx_segment_version_segment_created'",
                [],
                |r| r.get(0),
            )
        })
        .expect("dem index that bai");
    assert_eq!(
        index_count, 1,
        "index phai co mat sau luot di tru tu 9 len 10"
    );

    // Va KHONG hang nao doi mot byte.
    let after: Vec<(i64, i64, String, String)> = migrated
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, segment_id, target_text, created_at FROM segment_version ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc bon hang sau luot di tru");

    assert_eq!(
        after, before,
        "buoc 10 KHONG duoc dung toi mot hang `segment_version` nao -- no chi dung mot cau \
         truc dan xuat. Khac buoc 9 (backfill co dich), buoc nay thuan DDL"
    );

    cleanup(&dir);
}

/// 🔴 **Một `project.db` ĐANG ở phiên bản 7 di trú lên 8 mà KHÔNG mất một hàng nào, và mọi
/// hàng cũ nhận `is_omitted = 0`** — Story 2.5c, AC7 · Task 1.7.
///
/// Cùng vai với ca `..._six_migrates_to_seven_...` ngay trên, cho bước kế tiếp: dữ liệu
/// thật của Ice *(đo 2026-08-12: **10.477** hàng `segment` từ 21 Chương)* đi **đúng** đường
/// này, và một bước 8 viết bằng `DROP TABLE` + `CREATE TABLE` sẽ đi lọt mọi ca dựng tệp mới.
///
/// 🔴 Giá trị backfill `0` là một **quyết định nghiệp vụ**, không một chi tiết kỹ thuật:
/// *"chưa ai bấm cắt bỏ câu này"* là sự thật về mọi hàng có sẵn. Backfill `1` sẽ **xoá sạch
/// bản dịch của người dùng khỏi mọi đầu ra** trong im lặng — AC5 nói *"ẩn hoàn toàn, không
/// dấu vết"*, nên một cờ đặt nhầm ở đây không biểu hiện thành lỗi, nó biểu hiện thành **văn
/// bản biến mất**.
#[test]
fn a_project_database_at_version_seven_migrates_up_and_no_old_row_is_omitted() {
    static STEPS_TO_SEVEN: [Migration; 6] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        PROJECT_MIGRATIONS[3],
        PROJECT_MIGRATIONS[4],
        PROJECT_MIGRATIONS[5],
    ];

    let dir = temp_dir("seven-to-eight");
    let db = dir.join("project.db");

    let old = Store::open(StoreSpec {
        migrations: &STEPS_TO_SEVEN,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 7");
    assert_eq!(
        old.schema_version(),
        7,
        "fixture phai dung o dung phien ban 7 -- neu khong ca nay khong kiem gi ca"
    );

    // Ba hang mang BA trang thai khac nhau — de ca nay cung canh duoc menh de cua AC2:
    // co cat bo la mot TRUC DOC LAP, no khong duoc dung toi `status` cua ai.
    old.write(|tx: &Transaction<'_>| {
        for (ord, status) in [(1i64, "draft"), (2, "confirmed"), (3, "draft")] {
            tx.execute(
                "INSERT INTO segment (chapter_id, ord, source_text, target_text, status, \
                 is_paragraph_end, created_at, updated_at) \
                 VALUES (1, ?1, ?2, ?3, ?4, 0, '2026-08-15T00:00:00.000Z', \
                 '2026-08-15T00:00:00.000Z')",
                (ord, format!("cau {ord}"), format!("ban dich {ord}"), status),
            )?;
        }
        Ok(())
    })
    .expect("bom ba hang segment vao fixture");
    drop(old);

    let migrated = Store::open(StoreSpec::project(db))
        .expect("mot `project.db` o phien ban 7 phai mo duoc va di tru len dich");
    // 🔵 CAP NHAT 2026-08-16 (Story 2.6): dich 9 → 10 — buoc 10 ra doi.
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12 — buoc 12 ra doi.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13 — buoc 13 ra doi.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14 — buoc 14 ra doi.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15 — buoc 15 ra doi.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override,
    // FR6) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich len 21 — buoc 21 (cot segment.role, AD-42)
    // ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich len 22 — buoc 22 (bon cot chapter.origin_*,
    // FR128/AD-43) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich len 24 — buoc 24 (prompt_set, FR69) ra doi.
    // Menh de van khong doi.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers, extra step), then 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    assert_eq!(
        migrated.schema_version(),
        47,
        "buoc 8..25 phai chay tren mot tep dung o phien ban 7"
    );

    let rows: Vec<(i64, String, String, String, i64)> = migrated
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT ord, source_text, target_text, status, is_omitted FROM segment \
                 ORDER BY ord",
            )?;
            let mapped = stmt.query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?;
            mapped.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc lai ba hang segment sau di tru");

    assert_eq!(
        rows,
        vec![
            (
                1,
                "cau 1".to_owned(),
                "ban dich 1".to_owned(),
                "draft".to_owned(),
                0
            ),
            (
                2,
                "cau 2".to_owned(),
                "ban dich 2".to_owned(),
                "confirmed".to_owned(),
                0
            ),
            (
                3,
                "cau 3".to_owned(),
                "ban dich 3".to_owned(),
                "draft".to_owned(),
                0
            ),
        ],
        "buoc 8 phai la mot `ALTER TABLE` -- moi hang cu o lai nguyen ven, `status` cua \
         chung KHONG doi (AC2: cat bo la mot truc doc lap), va `is_omitted` cua chung la 0"
    );

    drop(migrated);
    cleanup(&dir);
}

/// **Cột `is_target_paragraph_end` có mặt trên một `project.db` mới, và có ĐÚNG hình dạng
/// đã ký** — Story 2.5d, AC5 · Quyết định #5 đường (c) (Ice ký 2026-08-15).
///
/// ⚠️ Số phiên bản là một **PROXY**; mệnh đề thật là phép đọc `pragma_table_info` ngay
/// dưới. Cùng luật mà ca của bước 8 đã đặt: một bước khai đúng số 9 mà chạy sai DDL đi lọt
/// mọi ca đếm phiên bản.
///
/// 🔴 Ba vế của Quyết định #5(c), mỗi vế hỏng theo một kiểu khác: `NOT NULL` *(một segment
/// không có cờ đích là một trạng thái thứ ba không ai khai)* · `DEFAULT 0` *(thiếu nó thì
/// `ADD COLUMN NOT NULL` không chạy nổi trên bảng đã có dữ liệu)* · **không `CHECK`** *(một
/// `CHECK` ở đây dựng quy ước thứ hai cho cùng một việc — `status`, `is_omitted` và
/// `chapter.status` đều cưỡng chế ở tầng Rust)*.
///
/// ⚠️ **Vế `DEFAULT 0` KHÔNG mâu thuẫn với AC2.** `DEFAULT` của SQLite phải là **hằng**,
/// nên nó không diễn đạt được *"bằng cờ nguồn"* — thứ đóng AC2 là câu `UPDATE` chạy **cùng
/// giao dịch**, và ca ngay dưới (`..._backfills_the_target_flag_from_the_source_flag_...`)
/// là chỗ canh nó. `DEFAULT 0` chỉ phục vụ **hàng chèn mới sau này**, và mọi đường chèn
/// đều set cờ tường minh.
#[test]
fn a_fresh_project_database_carries_an_is_target_paragraph_end_column_with_the_shape_ice_signed() {
    let root = temp_dir("fresh-target-para-end");
    let opened = create_work_from_text(&root, "Ngat Doan", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (col_type, notnull, default_value): (String, i64, String) = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT type, \"notnull\", COALESCE(dflt_value, '<NULL>') \
                 FROM pragma_table_info('segment') WHERE name = 'is_target_paragraph_end'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
        })
        .expect("cot `is_target_paragraph_end` phai co mat trong `segment`");

    assert_eq!(
        col_type, "INTEGER",
        "`is_target_paragraph_end` phai la INTEGER -- khuon `is_paragraph_end` va \
         `is_omitted`. SQLite khong co kieu boolean"
    );
    assert_eq!(
        notnull, 1,
        "`is_target_paragraph_end` phai `NOT NULL` -- mot segment KHONG co co dich la mot \
         trang thai thu ba khong ai khai"
    );
    assert_eq!(
        default_value, "0",
        "`is_target_paragraph_end` phai mac dinh 0 -- SQLite doi mot DEFAULT khac NULL cho \
         moi `ADD COLUMN NOT NULL` tren bang da co du lieu, VA no PHAI la mot hang: \
         `DEFAULT is_paragraph_end` khong ton tai. Ve \"bang co nguon\" cua AC2 do cau \
         `UPDATE` cung giao dich dong"
    );

    let ddl: String = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'segment'",
                [],
                |r| r.get(0),
            )
        })
        .expect("doc DDL cua bang `segment`");
    assert!(
        !ddl.to_uppercase().contains("CHECK"),
        "bang `segment` mang mot rang buoc `CHECK` -- gia tri hop le cuong che o tang Rust, \
         dung khuon `status`, `is_omitted` va `chapter.status`. DDL: {ddl}"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Bước 9 BACKFILL cờ đích BẰNG CỜ NGUỒN — TỪNG HÀNG, không phải "mọi hàng nhận 0"**
/// — Story 2.5d, AC2 · AC5 · Task 2.9.
///
/// ⚠️ **Ca này KHÁC HẲN năm ca backfill trước của kho, và khác ở chỗ dễ đọc lướt qua.**
/// Bước 6, 7 và 8 backfill một **hằng** *(`''`, `'draft'`, `0`)*, nên một ca kiểm chúng chỉ
/// cần khẳng định *"mọi hàng nhận giá trị X"*. Bước 9 backfill một giá trị **theo hàng**,
/// nên một ca viết theo khuôn cũ — *"mọi hàng nhận 0"* — sẽ **XANH trên một bước di trú
/// chạy sai**, vì nó xanh với đúng cái `DEFAULT 0` mà `ALTER TABLE` để lại.
/// ⇒ Fixture ở đây bắt buộc phải có **cả hai** loại hàng, và phép khẳng định phải so **cặp**
/// `(is_paragraph_end, is_target_paragraph_end)` từng hàng một.
///
/// 🔴 Vì sao nó là một quyết định nghiệp vụ chứ không một chi tiết kỹ thuật: **21**
/// `project.db` thật và **10.477** hàng `segment` *(đo 2026-08-12)* chạy bước này. Một
/// `DEFAULT 0` trần nói *"không đoạn nào của bản dịch kết thúc"* — **sai** với mọi Chương đã
/// nhập, và sai theo kiểu không biểu hiện thành lỗi nào: nó biểu hiện thành **bản dịch xuất
/// ra mất hết ngắt đoạn**, ở Epic 8, nhiều tháng sau.
///
/// ⚠️ Fixture dựng từ các bước **THẬT** của [`PROJECT_MIGRATIONS`], không chép tay DDL —
/// một DDL chép tay là một lược đồ thứ hai, và nó sẽ trôi khỏi lược đồ thật trong im lặng.
#[test]
fn a_project_database_at_version_eight_backfills_the_target_flag_from_the_source_flag_row_by_row() {
    static STEPS_TO_EIGHT: [Migration; 7] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        PROJECT_MIGRATIONS[3],
        PROJECT_MIGRATIONS[4],
        PROJECT_MIGRATIONS[5],
        PROJECT_MIGRATIONS[6],
    ];

    let dir = temp_dir("eight-to-nine");
    let db = dir.join("project.db");

    let old = Store::open(StoreSpec {
        migrations: &STEPS_TO_EIGHT,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 8");
    assert_eq!(
        old.schema_version(),
        8,
        "fixture phai dung o dung phien ban 8 -- neu khong ca nay khong kiem gi ca"
    );

    // 🔴 CA BON HANG, va bon hang la so TOI THIEU de menh de nay phan biet duoc:
    // hai hang co nguon TAT va hai hang co nguon BAT. Mot fixture chi co hang tat se xanh
    // voi ca mot buoc di tru khong chay cau `UPDATE` nao.
    old.write(|tx: &Transaction<'_>| {
        for (ord, is_para_end) in [(1i64, 0i64), (2, 1), (3, 0), (4, 1)] {
            tx.execute(
                "INSERT INTO segment (chapter_id, ord, source_text, target_text, status, \
                 is_paragraph_end, is_omitted, created_at, updated_at) \
                 VALUES (1, ?1, ?2, ?3, 'draft', ?4, 0, '2026-08-16T00:00:00.000Z', \
                 '2026-08-16T00:00:00.000Z')",
                (
                    ord,
                    format!("cau {ord}"),
                    format!("ban dich {ord}"),
                    is_para_end,
                ),
            )?;
        }
        Ok(())
    })
    .expect("bom bon hang segment vao fixture");
    drop(old);

    let migrated = Store::open(StoreSpec::project(db))
        .expect("mot `project.db` o phien ban 8 phai mo duoc va di tru len dich");
    // 🔵 CAP NHAT 2026-08-16 (Story 2.6): dich 9 → 10. Chu de cua ca nay khong doi — no do
    // menh de "buoc 9 backfill co dich BANG CO NGUON, tung hang"; buoc 10 chay them mot
    // luot va no KHONG dung toi mot hang nao (no chi dung mot index).
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12 — buoc 12 ra doi.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13 — buoc 13 ra doi.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14 — buoc 14 ra doi.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15 — buoc 15 ra doi.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override,
    // FR6) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich len 21 — buoc 21 (cot segment.role, AD-42)
    // ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich len 22 — buoc 22 (bon cot chapter.origin_*,
    // FR128/AD-43) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich len 24 — buoc 24 (prompt_set, FR69) ra doi.
    // Menh de van khong doi.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers, extra step), then 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    assert_eq!(
        migrated.schema_version(),
        47,
        "buoc 9..25 phai chay tren mot tep dung o phien ban 8"
    );

    let rows: Vec<(i64, i64, i64)> = migrated
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT ord, is_paragraph_end, is_target_paragraph_end FROM segment \
                 ORDER BY ord",
            )?;
            let mapped = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            mapped.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc lai bon hang segment sau di tru");

    assert_eq!(
        rows,
        vec![(1, 0, 0), (2, 1, 1), (3, 0, 0), (4, 1, 1)],
        "buoc 9 phai backfill `is_target_paragraph_end` = `is_paragraph_end` TUNG HANG \
         (AC2: ban dich soi guong ban goc cho toi khi nguoi dung doi). Neu ket qua doc ra \
         la (1,0,0) (2,1,0) (3,0,0) (4,1,0) thi cau `UPDATE` KHONG chay -- chi con \
         `DEFAULT 0` cua `ALTER TABLE`"
    );

    drop(migrated);
    cleanup(&dir);
}

/// 🔴 **AD-30 — một `project.db` MỚI HƠN ứng dụng bị TỪ CHỐI MỞ, không bao giờ ghi vào.**
///
/// Ca này canh đúng nửa mà bước 7 làm dịch chuyển: trước lượt này target là 6, nên một tệp
/// ở 7 bị từ chối; sau lượt này một tệp ở **8** phải bị từ chối đúng như vậy. Không có ca
/// này thì việc nâng target là một lượt đổi hành vi **không ai đo**.
///
/// 🔵 **CẬP NHẬT 2026-08-15 (Story 2.5c, Task 1.5) — fixture nâng từ 8 lên 9.**
/// 🔴 Đây **không** phải một lượt nới cho hết đỏ; nếu để nguyên, ca này **vẫn xanh** mà
/// **mất hết ý nghĩa**: số 8 nay là một bước **THẬT** của [`PROJECT_MIGRATIONS`], nên một
/// fixture dừng ở 8 không còn mô phỏng *"một bản ứng dụng tương lai"* — nó mô phỏng đúng
/// bản ứng dụng hôm nay, và phép từ chối được khẳng định ở dưới sẽ **không bao giờ chạy**
/// vào nhánh AD-30. Số của fixture phải luôn là `target + 1`.
///
/// 🔵 **CẬP NHẬT 2026-08-16 (Story 2.5d, Task 2.6) — fixture nâng từ 9 lên 10**, và đây là
/// **lượt lặp lại thứ hai** của luật ngay trên. Bước 9 (`is_target_paragraph_end`) nay là
/// một bước THẬT, nên một fixture dừng ở 9 mô phỏng đúng bản hôm nay và ca này sẽ **chết
/// lâm sàng: xanh mà không bao giờ chạm nhánh AD-30**.
/// ⚠️ Tên hằng cũng đổi theo (`STEP_NINE` → `STEP_TEN`) — cùng lý do với tên hàm ở
/// `..._matches_the_declared_ladder_step_for_step`: một cái tên mang số là một câu khẳng
/// định sai lại ở mỗi story thêm một bước.
///
/// 🔵 **CẬP NHẬT 2026-08-16 (Story 2.6, Task 1.5) — fixture nâng từ 10 lên 11**, và đây là
/// **lượt lặp lại thứ BA** của cùng một luật. Bước 10 (`idx_segment_version_segment_created`)
/// nay là một bước THẬT, nên một fixture dừng ở 10 mô phỏng đúng bản hôm nay ⇒ ca này chết
/// lâm sàng: **xanh mà không bao giờ chạm nhánh AD-30**.
/// 🔴 Ba lượt lặp lại là đủ để gọi tên khuôn: **cái tên `STEP_*` và số của nó là hai thứ
/// KHÔNG cổng nào canh**, và cả hai sai lại ở *mỗi* story thêm một bước. Sửa được vì có
/// người đọc doc-comment này, không vì có gì đỏ. ⇒ Nếu một story sau thêm bước 11 thật, đây
/// là chỗ phải sửa **trước** khi tin ca này còn nói gì.
///
/// 🔵 **CẬP NHẬT 2026-08-16 (Story 2.7) — fixture nâng từ 11 lên 12**, và đây là **lượt lặp
/// lại thứ TƯ**. Đúng như dòng ngay trên đã dặn: bước 11
/// (`SEGMENT_TRANSLATION_ORIGIN_DDL`, FR117/AD-47) nay là một bước **thật**, nên một fixture
/// dừng ở 11 mô phỏng đúng bản hôm nay ⇒ ca này **xanh mà không bao giờ chạm nhánh AD-30**.
/// ⚠️ Ba thứ phải đổi **cùng lượt** và không cái nào có cổng canh: **tên hằng** · kích thước
/// mảng `[Migration; N]` · số giả trong `Migration`. Kích thước mảng là thứ duy nhất trong ba
/// cái báo được — bằng một **lỗi biên dịch `E0080`**, không một ca đỏ.
///
/// 🔵 **CẬP NHẬT 2026-08-19 (Story 3.1) — fixture nâng từ 12 lên 13**, và đây là **lượt lặp
/// lại thứ NĂM**. Bước 12 (`GLOSSARY_ENTRY_DDL`, AD-18/AD-36) nay là một bước **thật**, nên
/// một fixture dừng ở 12 mô phỏng đúng bản hôm nay ⇒ ca này sẽ **xanh mà không bao giờ chạm
/// nhánh AD-30**.
///
/// 🔵 **CẬP NHẬT 2026-08-20 (Story 3.2) — fixture nâng từ 13 lên 14**, và đây là **lượt lặp
/// lại thứ SÁU**. Bước 13 (`GLOSSARY_CANDIDATE_DDL`, AD-20/AD-36) nay là một bước **thật**,
/// nên một fixture dừng ở 13 mô phỏng đúng bản hôm nay ⇒ ca này sẽ **xanh mà không bao giờ
/// chạm nhánh AD-30**. `STEP_THIRTEEN` → `STEP_FOURTEEN` (cùng luật đặt tên đã dặn ở trên);
/// mảng lên `[Migration; 13]`; bước giả lên `to_version: 14`.
///
/// 🔵 **CẬP NHẬT 2026-08-22 (Story 3.5) — fixture nâng từ 14 lên 15**, và đây là **lượt lặp
/// lại thứ BẢY**. Bước 14 (`GLOSSARY_CANDIDATE_OCCURRENCE_CONTEXT_DDL`) nay là một bước
/// **thật**, nên một fixture dừng ở 14 mô phỏng đúng bản hôm nay ⇒ ca này sẽ **xanh mà
/// không bao giờ chạm nhánh AD-30**. `STEP_FOURTEEN` → `STEP_FIFTEEN`; mảng lên
/// `[Migration; 14]`; bước giả lên `to_version: 15`.
///
/// 🔵 **CẬP NHẬT 2026-08-24 (Story 3.10) — fixture nâng từ 15 lên 16**, và đây là **lượt lặp
/// lại thứ TÁM**. Bước 15 (`GLOSSARY_ENTRY_ADD_FILE_IMPORT_ORIGIN_DDL`) nay là một bước
/// **thật**, nên một fixture dừng ở 15 mô phỏng đúng bản hôm nay ⇒ ca này sẽ **xanh mà
/// không bao giờ chạm nhánh AD-30**. `STEP_FIFTEEN` → `STEP_SIXTEEN`; mảng lên
/// `[Migration; 15]`; bước giả lên `to_version: 16`.
///
/// 🔵 **CẬP NHẬT 2026-08-27 (Story 5.4) — fixture nâng từ 16 lên 17**, và đây là **lượt lặp
/// lại thứ CHÍN**. Bước 16 (`WORK_STATUS_OVERRIDE_DDL`, FR6) nay là một bước **thật**, nên
/// một fixture dừng ở 16 mô phỏng đúng bản hôm nay ⇒ ca này sẽ **xanh mà không bao giờ chạm
/// nhánh AD-30**. `STEP_SIXTEEN` → `STEP_SEVENTEEN`; mảng lên `[Migration; 16]`; bước giả
/// lên `to_version: 17`.
///
/// 🔵 **CẬP NHẬT 2026-08-29 (Story 5.7) — fixture nâng từ 17 lên 18**, và đây là **lượt lặp
/// lại thứ MƯỜI**. Bước 17 (`CHAPTER_POSITION_DDL`, AD-3) nay là một bước **thật**, nên một
/// fixture dừng ở 17 mô phỏng đúng bản hôm nay ⇒ ca này sẽ **xanh mà không bao giờ chạm
/// nhánh AD-30**. `STEP_SEVENTEEN` → `STEP_EIGHTEEN`; mảng lên `[Migration; 17]`; bước giả
/// lên `to_version: 18`.
///
/// 🔵 **CẬP NHẬT 2026-08-31 (Story 5.13) — fixture nâng từ 18 lên 19.** Bước 18
/// (`READING_MARK_DDL`) nay là bước thật; một fixture dừng ở 18 không còn mới hơn app.
///
/// 🔵 **CẬP NHẬT 2026-09-05 (Story 6.5) — fixture nâng từ 19 lên 20.** Bước 19
/// (`IMPORT_CLEANUP_RULE_DDL`) nay là bước thật; một fixture dừng ở 19 không còn mới hơn app.
///
/// 🔵 **CẬP NHẬT 2026-09-08 (Story 6.11) — fixture nâng từ 20 lên 21.** Bước 20
/// (`ASSET_DDL`) nay là bước thật; một fixture dừng ở 20 không còn mới hơn app.
/// `STEP_TWENTY` → `STEP_TWENTYONE`; mảng lên `[Migration; 20]`; bước giả lên `to_version: 21`.
///
/// 🔵 **CẬP NHẬT 2026-09-09 (Story 6.13) — fixture nâng từ 21 lên 22.** Bước 21
/// (`SEGMENT_ROLE_DDL`) nay là bước thật; một fixture dừng ở 21 không còn mới hơn app —
/// `Store::open` thật sẽ không TỪ CHỐI nó nữa (21 == 21, không còn `21 > 21`). `STEP_TWENTYONE`
/// → `STEP_TWENTYTWO`; mảng lên `[Migration; 21]`; bước giả lên `to_version: 22`.
///
/// 🔵 **CẬP NHẬT 2026-09-10 (Story 6.15) — fixture nâng từ 22 lên 23.** Bước 22
/// (`CHAPTER_ORIGIN_DDL`) nay là bước thật; một fixture dừng ở 22 không còn mới hơn app —
/// `Store::open` thật sẽ không TỪ CHỐI nó nữa (22 == 22, không còn `22 > 22`). `STEP_TWENTYTWO`
/// → `STEP_TWENTYTHREE`; mảng lên `[Migration; 22]`; bước giả lên `to_version: 23`.
///
/// 🔵 **CẬP NHẬT 2026-09-16 (Story 4.2) — fixture nâng từ 23 lên 24.** Bước 23
/// (`AI_CONFIG_DDL`) nay là bước thật; một fixture dừng ở 23 không còn mới hơn app —
/// `Store::open` thật sẽ không TỪ CHỐI nó nữa (23 == 23, không còn `23 > 23`). `STEP_TWENTYTHREE`
/// → `STEP_TWENTYFOUR`; mảng lên `[Migration; 23]`; bước giả lên `to_version: 24`.
///
/// 🔵 **CẬP NHẬT 2026-09-17 (Story 4.4) — fixture nâng từ 24 lên 25.** Bước 24
/// (`PROMPT_SET_DDL`) nay là bước thật; một fixture dừng ở 24 không còn mới hơn app —
/// `Store::open` thật sẽ không TỪ CHỐI nó nữa (24 == 24, không còn `24 > 24`). `STEP_TWENTYFOUR`
/// → `STEP_TWENTYFIVE`; mảng lên `[Migration; 24]`; bước giả lên `to_version: 25`.
///
/// Fixture bumped 25 -> 26: step 25 is now real, so a fixture stopping at 25 would no longer
/// be newer than the app.
///
/// Fixture bumped 26 -> 27: step 26 (`WORK_LAST_CHAPTER_ID_DDL`) is now real too; array
/// `[Migration; 26]`, fake step `to_version: 27`.
///
/// Fixture bumped 27 -> 28: step 27 (`tm_unit`) is now real; array `[Migration; 27]`, fake
/// step `to_version: 28`.
///
/// Fixture bumped 28 -> 29: step 28 (baseline columns) is now real; array `[Migration; 28]`,
/// fake step `to_version: 29`.
///
/// Fixture bumped 29 -> 30: step 29 (`tm_unit_source_text` index) is now real; array
/// `[Migration; 29]`, fake step `to_version: 30`.
#[test]
fn a_project_database_newer_than_the_app_is_refused_and_never_written_to() {
    static STEP_THIRTYFOUR: [Migration; 47] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        PROJECT_MIGRATIONS[3],
        PROJECT_MIGRATIONS[4],
        PROJECT_MIGRATIONS[5],
        PROJECT_MIGRATIONS[6],
        PROJECT_MIGRATIONS[7],
        PROJECT_MIGRATIONS[8],
        PROJECT_MIGRATIONS[9],
        PROJECT_MIGRATIONS[10],
        PROJECT_MIGRATIONS[11],
        PROJECT_MIGRATIONS[12],
        PROJECT_MIGRATIONS[13],
        PROJECT_MIGRATIONS[14],
        PROJECT_MIGRATIONS[15],
        PROJECT_MIGRATIONS[16],
        PROJECT_MIGRATIONS[17],
        PROJECT_MIGRATIONS[18],
        PROJECT_MIGRATIONS[19],
        PROJECT_MIGRATIONS[20],
        PROJECT_MIGRATIONS[21],
        PROJECT_MIGRATIONS[22],
        PROJECT_MIGRATIONS[23],
        PROJECT_MIGRATIONS[24],
        PROJECT_MIGRATIONS[25],
        PROJECT_MIGRATIONS[26],
        PROJECT_MIGRATIONS[27],
        PROJECT_MIGRATIONS[28],
        PROJECT_MIGRATIONS[29],
        PROJECT_MIGRATIONS[30],
        PROJECT_MIGRATIONS[31],
        PROJECT_MIGRATIONS[32],
        PROJECT_MIGRATIONS[33],
        PROJECT_MIGRATIONS[34],
        PROJECT_MIGRATIONS[35],
        PROJECT_MIGRATIONS[36],
        PROJECT_MIGRATIONS[37],
        PROJECT_MIGRATIONS[38],
        PROJECT_MIGRATIONS[39],
        PROJECT_MIGRATIONS[40],
        PROJECT_MIGRATIONS[41],
        PROJECT_MIGRATIONS[42],
        PROJECT_MIGRATIONS[43],
        PROJECT_MIGRATIONS[44],
        PROJECT_MIGRATIONS[45],
        Migration {
            to_version: 48,
            sql: "CREATE TABLE tu_tuong_lai (id INTEGER PRIMARY KEY);",
        },
    ];

    let dir = temp_dir("newer-refused");
    let db = dir.join("project.db");

    let future = Store::open(StoreSpec {
        migrations: &STEP_THIRTYFOUR,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 48");
    assert_eq!(future.schema_version(), 48);
    drop(future);

    let before = fs::metadata(&db).expect("doc metadata truoc").len();

    let refused = Store::open(StoreSpec::project(db.clone()));
    let err = refused.expect_err(
        "mot `project.db` o phien ban 48 PHAI bi tu choi mo -- AD-30 noi \"khong bao gio ghi vao\"",
    );
    let ipc: thoixao_lib::core::i18n::IpcError = err.into();
    assert_eq!(
        ipc.message_key(),
        MessageKey::StoreSchemaTooNew,
        "phep tu choi phai phan biet duoc, khong phai mot loi mo kho chung chung"
    );

    assert_eq!(
        fs::metadata(&db).expect("doc metadata sau").len(),
        before,
        "mot lan tu choi mo KHONG duoc dung toi mot byte nao cua tep"
    );

    cleanup(&dir);
}

// ═════════════════════════════════════════════════════════════════════════════
// AC5 · AC9 — `AUTOINCREMENT` là cơ chế duy nhất, và nó nằm trong DDL
// ═════════════════════════════════════════════════════════════════════════════

/// Bản sao đúng khuôn `project_contract.rs::a_retired_chapter_id_is_never_handed_out_again`.
/// `INTEGER PRIMARY KEY` trần tái dùng rowid lớn nhất vừa xoá; `AUTOINCREMENT` thì không.
#[test]
fn a_retired_segment_id_is_never_handed_out_again() {
    let root = temp_dir("retired-segment-id");

    let opened = create_work_from_text(&root, "Ba Cau", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham that bai");
    let store = opened.store;

    let ids: Vec<i64> = store
        .read(|conn| {
            let mut stmt = conn.prepare("SELECT id FROM segment ORDER BY ord")?;
            let rows = stmt.query_map([], |row| row.get::<_, i64>(0))?;
            rows.collect::<Result<Vec<i64>, _>>()
        })
        .expect("doc id segment that bai");
    assert_eq!(ids, vec![1, 2, 3], "ba cau phai cho ba segment id 1..3");

    // Xoa segment CUOI roi chen mot segment moi. Voi `INTEGER PRIMARY KEY` tran, SQLite
    // phat lai dung id vua mat (3). Voi AUTOINCREMENT, id moi phai la 4.
    store
        .write(move |tx: &Transaction<'_>| {
            tx.execute("DELETE FROM segment WHERE ord = 3", [])?;
            tx.execute(
                "INSERT INTO segment (chapter_id, ord, source_text, is_paragraph_end, \
                 created_at, updated_at) VALUES (1, 3, 'bon.', 0, \
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'), strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
                [],
            )?;
            Ok(())
        })
        .expect("job ghi that bai");

    let new_id: i64 = store
        .read(|conn| conn.query_row("SELECT id FROM segment WHERE ord = 3", [], |row| row.get(0)))
        .expect("doc id segment moi that bai");

    assert_ne!(new_id, 3, "id da ve huu (3) khong duoc phat lai -- AC5");
    assert_eq!(new_id, 4, "AUTOINCREMENT phai cap id tang dan nghiem ngat");

    drop(store);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// AC3 · AC4 · AC13 — đường nhập ghi segment cùng giao dịch với `chapter`
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn creating_a_work_lays_down_its_segments_in_the_same_go() {
    let root = temp_dir("create-lays-segments");

    let opened = create_work_from_text(&root, "Bon Cau", "zh", "", "一。二。\n三。四。".to_owned())
        .expect("tao tac pham that bai");
    let store = opened.store;

    let rows: Vec<(i64, i64, String, i64)> = store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT chapter_id, ord, source_text, is_paragraph_end FROM segment ORDER BY ord",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc segment that bai");

    assert_eq!(rows.len(), 4, "bon cau phai cho bon segment");

    // AC4 — `ord` danh so tu 1, lien tuc, khong lo. Story 2.10 dung tren gia dinh nay.
    let ords: Vec<i64> = rows.iter().map(|r| r.1).collect();
    assert_eq!(
        ords,
        vec![1, 2, 3, 4],
        "`ord` phai danh so tu 1 va lien tuc"
    );

    // Moi segment tro ve dung hang `chapter` vua sinh ra chung.
    let chapter_id: i64 = store
        .read(|conn| {
            conn.query_row("SELECT id FROM chapter ORDER BY ord LIMIT 1", [], |r| {
                r.get(0)
            })
        })
        .expect("doc chapter_id that bai");
    assert!(
        rows.iter().all(|r| r.0 == chapter_id),
        "moi segment phai tro ve hang `chapter` sinh ra no"
    );

    assert_eq!(
        rows.iter().map(|r| r.2.as_str()).collect::<Vec<_>>(),
        vec!["一。", "二。", "三。", "四。"]
    );
    // AC6 — co ket doan luu XUONG DIA, khong suy ra luc nap.
    assert_eq!(
        rows.iter().map(|r| r.3).collect::<Vec<_>>(),
        vec![0, 1, 0, 0],
        "co ket doan phai la 0/1 tren dia, va segment cuoi luon 0 (AC7)"
    );

    drop(store);
    cleanup(&root);
}

/// AC13 — một lỗi giữa chừng ⇒ **không** hàng `chapter` nào và **không** hàng `segment`
/// nào còn lại. Kiểm bằng chính cơ chế mà hợp đồng dựa vào: một job `Store::write` chèn
/// `chapter` rồi trượt ở lượt chèn `segment`.
#[test]
fn a_failure_midway_leaves_neither_a_chapter_nor_a_segment() {
    let root = temp_dir("midway-failure");

    let opened = create_work_from_text(&root, "Nua Voi", "zh", "", "一。".to_owned())
        .expect("tao tac pham that bai");
    let store = opened.store;

    let before: (i64, i64) = store
        .read(|conn| {
            Ok((
                conn.query_row("SELECT COUNT(*) FROM chapter", [], |r| r.get(0))?,
                conn.query_row("SELECT COUNT(*) FROM segment", [], |r| r.get(0))?,
            ))
        })
        .expect("dem truoc that bai");
    assert_eq!(before, (1, 1));

    // Chen mot Chuong thu hai roi truot o segment cua no (`source_text` NOT NULL).
    let outcome = store.write(move |tx: &Transaction<'_>| {
        tx.execute(
            "INSERT INTO chapter (ord, title, source_text, status, created_at, updated_at) \
             VALUES (2, NULL, 'hai.', 'not_started', \
             strftime('%Y-%m-%dT%H:%M:%fZ','now'), strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
            [],
        )?;
        tx.execute(
            "INSERT INTO segment (chapter_id, ord, source_text, is_paragraph_end, \
             created_at, updated_at) VALUES (2, 1, NULL, 0, \
             strftime('%Y-%m-%dT%H:%M:%fZ','now'), strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
            [],
        )?;
        Ok(())
    });
    assert!(
        outcome.is_err(),
        "job phai truot -- `source_text` la NOT NULL"
    );

    let after: (i64, i64) = store
        .read(|conn| {
            Ok((
                conn.query_row("SELECT COUNT(*) FROM chapter", [], |r| r.get(0))?,
                conn.query_row("SELECT COUNT(*) FROM segment", [], |r| r.get(0))?,
            ))
        })
        .expect("dem sau that bai");
    assert_eq!(
        after, before,
        "giao dich phai rollback tron ven -- khong nua Chuong nao o lai (AC13)"
    );

    drop(store);
    cleanup(&root);
}

/// Một Chương **0 segment** (văn bản chỉ khoảng trắng) không được làm đường nhập hỏng —
/// ca ① của Task 1 nói bộ tách trả 0 segment, và Task 4 phải chịu được điều đó.
#[test]
fn a_chapter_with_no_segments_still_creates_a_work() {
    let root = temp_dir("zero-segments");

    let opened = create_work_from_text(&root, "Trang", "zh", "", "   \n  ".to_owned())
        .expect("tao tac pham voi van ban trang phai thanh cong");
    let store = opened.store;

    let count: i64 = store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment", [], |r| r.get(0)))
        .expect("dem segment that bai");
    assert_eq!(count, 0);

    let chapters: i64 = store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM chapter", [], |r| r.get(0)))
        .expect("dem chapter that bai");
    assert_eq!(chapters, 1, "hang `chapter` van phai ton tai");

    drop(store);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// AC8 vế một + AC14 — lệnh tách tường minh
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn splitting_without_an_open_work_is_refused() {
    let err = split_chapter_into_segments(None, 1).expect_err("phai tu choi khi chua mo Tac pham");
    assert_eq!(err.code(), "work.none_open");
    assert_eq!(err.message_key(), MessageKey::WorkNoneOpen);
}

#[test]
fn splitting_an_unknown_chapter_is_refused() {
    let root = temp_dir("unknown-chapter");

    let opened = create_work_from_text(&root, "Khong Co", "zh", "", "一。".to_owned())
        .expect("tao tac pham that bai");

    let err = split_chapter_into_segments(Some(&opened), 999)
        .expect_err("phai tu choi mot chapter_id khong ton tai");
    assert_eq!(err.code(), "segment.chapter_not_found");
    assert_eq!(err.message_key(), MessageKey::SegmentChapterNotFound);
    assert_eq!(
        err.params().get("chapter_id").map(String::as_str),
        Some("999")
    );

    drop(opened);
    cleanup(&root);
}

/// Lệnh **từ chối** một Chương đã có segment — không ghi đè im lặng (Quyết định #4).
#[test]
fn splitting_a_chapter_that_already_has_segments_is_refused() {
    let root = temp_dir("already-split");

    let opened = create_work_from_text(&root, "Da Tach", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let err = split_chapter_into_segments(Some(&opened), 1)
        .expect_err("phai tu choi mot Chuong da co segment");
    assert_eq!(err.code(), "segment.already_split");
    assert_eq!(err.message_key(), MessageKey::SegmentAlreadySplit);
    assert_eq!(err.params().get("count").map(String::as_str), Some("2"));

    // Va khong ghi de: hai segment cu van nguyen ven.
    let count: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment", [], |r| r.get(0)))
        .expect("dem segment that bai");
    assert_eq!(count, 2, "lenh bi tu choi khong duoc cham mot hang nao");

    drop(opened);
    cleanup(&root);
}

/// Đường mà Quyết định #4 tồn tại để phục vụ: một Chương Epic 1 với `segment_count = 0`.
#[test]
fn an_explicit_split_lays_down_segments_for_an_old_chapter() {
    let root = temp_dir("explicit-split");

    let opened = create_work_from_text(&root, "Cu", "zh", "", "一。二。\n三。".to_owned())
        .expect("tao tac pham that bai");

    // Dung lai trang thai Epic 1: mot Chuong co that, KHONG segment nao.
    opened
        .store
        .write(|tx: &Transaction<'_>| {
            tx.execute("DELETE FROM segment", [])?;
            Ok(())
        })
        .expect("don segment that bai");

    let outcome: SplitOutcome =
        split_chapter_into_segments(Some(&opened), 1).expect("tach tuong minh phai thanh cong");
    assert_eq!(outcome.chapter_id, 1);
    assert_eq!(outcome.segment_count, 3);

    let rows: Vec<(i64, String, i64)> = opened
        .store
        .read(|conn| {
            let mut stmt = conn
                .prepare("SELECT ord, source_text, is_paragraph_end FROM segment ORDER BY ord")?;
            let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc segment that bai");

    assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(
        rows.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(),
        vec!["一。", "二。", "三。"]
    );
    assert_eq!(rows.iter().map(|r| r.2).collect::<Vec<_>>(), vec![0, 1, 0]);

    // 🔴 AC5 — id KHONG bat dau lai tu 1 sau khi ba id dau da ve huu.
    let ids: Vec<i64> = opened
        .store
        .read(|conn| {
            let mut stmt = conn.prepare("SELECT id FROM segment ORDER BY ord")?;
            let rows = stmt.query_map([], |row| row.get::<_, i64>(0))?;
            rows.collect::<Result<Vec<i64>, _>>()
        })
        .expect("doc id that bai");
    assert_eq!(
        ids,
        vec![4, 5, 6],
        "id da ve huu (1..3) khong duoc phat lai"
    );

    drop(opened);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.2 · AC13 — lệnh nạp segment của Chương đang mở
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn loading_segments_without_an_open_work_is_refused() {
    let err = read_open_chapter_segments(None).expect_err("phai tu choi khi chua mo Tac pham");
    assert_eq!(err.code(), "work.none_open");
    assert_eq!(err.message_key(), MessageKey::WorkNoneOpen);
}

#[test]
#[cfg(unix)]
fn a_non_utf8_assets_dir_fails_distinguishably_instead_of_degrading_to_u_fffd() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let root = temp_dir("assets-dir-non-utf8");
    let mut opened = create_work_from_text(&root, "Khong UTF-8", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    // Mot byte KHONG the la UTF-8 hop le o bat ky vi tri nao (0xFF).
    let bad_name = OsString::from_vec(vec![b'x', 0xFF, b'y']);
    opened.dir = std::env::temp_dir().join(bad_name);

    let err = read_open_chapter_segments(Some(&opened))
        .expect_err("assets_dir khong UTF-8 phai bi tu choi");
    assert_eq!(err.code(), "segment.assets_dir_not_utf8");
    assert_eq!(err.message_key(), MessageKey::SegmentAssetsDirNotUtf8);

    let err2 = read_reading_run(Some(&opened))
        .expect_err("assets_dir khong UTF-8 phai bi tu choi (ReadingRun)");
    assert_eq!(err2.code(), "segment.assets_dir_not_utf8");
    assert_eq!(err2.message_key(), MessageKey::SegmentAssetsDirNotUtf8);
}

/// Lượt nạp trả **đúng** các hàng đã ghi, **theo `ord`**, kèm cờ kết đoạn đã lưu.
///
/// 🔴 Ca này canh AD-37 ở đúng chỗ nó dễ trôi nhất: `is_paragraph_end` đi qua dây **từ dữ
/// liệu đã lưu**, không phải một phép suy lúc render. Đổi lệnh thành tự đoán đoạn từ nội
/// dung sẽ làm hàng thứ hai *(cau ket doan giua Chuong)* sai ngay.
#[test]
fn the_open_chapter_hands_back_every_segment_in_reading_order() {
    let root = temp_dir("load-in-order");

    // Ba cau, dau xuong dong sau cau thu hai ⇒ co ket doan bat o dung hang do.
    let opened = create_work_from_text(&root, "Nap Segment", "zh", "", "一。二。\n三。".to_owned())
        .expect("tao tac pham that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");

    assert_eq!(
        loaded.segments.iter().map(|s| s.ord).collect::<Vec<_>>(),
        vec![1, 2, 3],
        "`ORDER BY ord` -- thu tu doc la hop dong, khong phai thu tu SQLite tra ve tinh co"
    );
    assert_eq!(
        loaded
            .segments
            .iter()
            .map(|s| s.source_text.as_str())
            .collect::<Vec<_>>(),
        vec!["一。", "二。", "三。"]
    );
    assert_eq!(
        loaded
            .segments
            .iter()
            .map(|s| s.is_paragraph_end)
            .collect::<Vec<_>>(),
        vec![false, true, false],
        "co ket doan phai la thu DA LUU (AD-37), khong phai mot phep suy luc nap"
    );
    assert!(
        loaded.segments.iter().all(|s| s.target_text.is_empty()),
        "moi segment vua nhap phai o trang thai \"chua dich\" -- CHUOI RONG"
    );
    assert!(
        loaded.segments.iter().all(|s| s.retired_at.is_none()),
        "hom nay chua duong nao cho segment ve huu -- do la Story 2.8"
    );

    let chapter_id: i64 = opened
        .store
        .read(|conn| {
            conn.query_row("SELECT id FROM chapter ORDER BY ord LIMIT 1", [], |r| {
                r.get(0)
            })
        })
        .expect("doc chapter_id that bai");
    assert_eq!(
        loaded.chapter_id, chapter_id,
        "`chapter_id` phai di kem -- webview khong duoc doan no, va mot luot hoi lai keo \
         theo nguyen khoi `source_text`"
    );

    drop(opened);
    cleanup(&root);
}

/// 🔴 **Chương KHÔNG có segment nào cho một danh sách RỖNG, không một lỗi.**
///
/// Đây là trạng thái thật của **25 Chương Epic 1** (`deferred-work.md §*Deferred from: 1-12-matcher-dung-chung (2026-08-05)*`) cho tới khi ai
/// đó bấm lệnh tách tường minh. Trả lỗi ở đây sẽ làm Panel Editor hiện một câu lỗi cho một
/// Tác phẩm hoàn toàn lành lặn; câu đúng là một trạng thái rỗng CÓ GIẢI THÍCH, và nó thuộc
/// tầng giao diện (UX-DR27), không thuộc tầng lỗi IPC (AD-21).
#[test]
fn a_chapter_with_no_segments_loads_as_an_empty_list_not_an_error() {
    let root = temp_dir("load-empty");

    // Mot Chuong chi co khoang trang cho 0 segment -- ca bien ① cua bo tach.
    let opened = create_work_from_text(&root, "Rong", "zh", "", "   \n  ".to_owned())
        .expect("tao tac pham that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert!(
        loaded.segments.is_empty(),
        "khong segment nao ⇒ danh sach rong, khong mot loi"
    );
    assert!(
        loaded.chapter_id > 0,
        "`chapter_id` van phai co that -- Chuong ton tai, chi la chua tach"
    );

    drop(opened);
    cleanup(&root);
}

/// 🔴 **FIXTURE CỦA TASK 7 — `target_text` THẬT, bơm bằng SQL, đọc lại qua ĐÚNG lệnh IPC.**
///
/// Ice chốt Quyết định #1 đường (b) ngày 2026-08-12, kèm **một điều kiện**: vì bề mặt
/// chỉ-đọc làm mọi `target_text` rỗng, AC2/AC4/AC5 không nghiệm thu được trên dữ liệu thật,
/// nên story phải dựng **một fixture có bản dịch thật** và nghiệm thu trên đó. Ca này là nửa
/// **dữ liệu** của điều kiện đó; nửa **thị giác** ở
/// `_bmad-output/implementation-artifacts/2-2-ban-do-editor.html`, và hai bên dùng **cùng
/// năm câu**.
///
/// ⚠️ Bơm bằng `UPDATE` trên một `project.db` **TẠM** dựng trong thư mục tạm của ca này —
/// **không** mở một `.atproj` nào của người dùng bằng app. Cùng kỷ luật Task 8 của Story 2.1
/// đã giữ, và nay nó còn chặt hơn: lược đồ đã lên target **6**, nên một lượt mở là một lượt
/// **di trú thật trên dữ liệu thật**.
///
/// 🔴 Mệnh đề của ca này **không** phải "SQL chạy được" — nó là: bản dịch đi qua **trọn**
/// đường của sản phẩm *(cột → truy vấn → struct → dây)* mà không rơi mất ở khúc nào. Bốn giá
/// trị vạch chỉ có nghĩa nếu `target_text` tới được webview.
#[test]
fn a_chapter_with_real_translations_round_trips_through_the_load_command() {
    let root = temp_dir("fixture-translations");

    // Nam cau nguon — dung nam cau ma ban do thi giac dung.
    let opened = create_work_from_text(
        &root,
        "Fixture 2.2",
        "zh",
        "",
        "一。二。\n三。四。五。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let translations = [
        (
            1i64,
            "Hắn đẩy cánh cửa ấy ra, bước vào giữa bóng tối dày đặc của gian phòng đã bỏ hoang từ lâu lắm rồi.",
        ),
        (
            2,
            "Gió thổi tới từ cuối hành lang, mang theo mùi gỉ sắt và một thứ gì đó ẩm ướt hơn thế.",
        ),
        (3, "Thiếu niên không quay đầu lại."),
        // ord 4 CO Y de rong -- no la nhanh *khong vach* (chua dich) cua AC3.
        (
            5,
            "Câu này đã về hưu sau một lượt gộp — lịch sử của nó vẫn tra lại được.",
        ),
    ];

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            for (ord, text) in translations {
                tx.execute(
                    "UPDATE segment SET target_text = ?1 WHERE ord = ?2",
                    (text, ord),
                )?;
            }
            // 🔵 2026-08-17 (Story 2.8) — VAI CUA HANG NAY DA DOI, va no doi NGUOC.
            //
            // Luc viet (Story 2.2), cau nay la "nguon du lieu DUY NHAT cua gia tri vach
            // `ornament`": chua duong san pham nao dat duoc `retired_at`, nen bom bang SQL la
            // cach duy nhat nhin thay nhanh do chay.
            //
            // Story 2.8 dung duong do THAT (gop/tach), roi Ice LAT chu ky #6(b) sau mot luot
            // dung that: hang ve huu **khong** duoc hien trong luoi nua. ⇒ Hang nay nay canh
            // menh de NGUOC LAI: duong nap phai LOC no ra.
            //
            // ⚠️ No **o lai** trong fixture chu khong bi xoa, va do la ca gia tri nhat: mot
            // fixture chi co hang con song khong phan biet duoc "loc dung" voi "khong co gi de
            // loc".
            tx.execute(
                "UPDATE segment SET retired_at = '2026-08-12T00:00:00.000Z' WHERE ord = 5",
                [],
            )?;
            Ok(())
        })
        .expect("bom ban dich bang SQL that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert_eq!(
        loaded.segments.len(),
        4,
        "🔵 2026-08-17 (Story 2.8): fixture co NAM hang tren dia, nhung duong nap tra ve BON \
         -- hang thu nam da ve huu. Mot con so 5 o day nghia la `WHERE retired_at IS NULL` \
         da bi go, va trieu chung o nguoi dung la dung cau Ice bao: \"cau cu van ton tai va \
         so thu tu van chiem, gay roi noi dung\""
    );
    // Va hang do van NAM TREN DIA -- loc khoi luoi KHONG phai xoa. AD-5 + AC4 doi lich su
    // phien ban cua no tra lai duoc, ma mot hang bi xoa thi khong con gi de tra.
    let tren_dia: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment", [], |r| r.get(0)))
        .expect("dem hang tren dia");
    assert_eq!(
        tren_dia, 5,
        "loc khoi LUOI, khong xoa khoi DIA -- xoa la mat lich su VINH VIEN (AD-5)"
    );

    let got: Vec<(&str, bool)> = loaded
        .segments
        .iter()
        .map(|s| (s.target_text.as_str(), s.retired_at.is_some()))
        .collect();
    assert_eq!(
        got,
        vec![
            (translations[0].1, false),
            (translations[1].1, false),
            (translations[2].1, false),
            ("", false),
        ],
        "ban dich phai di qua TRON duong cua san pham -- ke ca cau RONG (nhanh *khong vach*). \
         🔵 Cau thu nam (da ve huu) KHONG con o day tu Story 2.8: no bi loc o tang Rust. Moi \
         phan tu con lai phai mang `retired_at = None` -- mot `true` lot vao day nghia la bo \
         loc dang de mot hang ve huu di qua"
    );

    // Co ket doan van la thu DA LUU, khong bi luot `UPDATE` dung toi.
    assert_eq!(
        loaded
            .segments
            .iter()
            .map(|s| s.is_paragraph_end)
            .collect::<Vec<_>>(),
        vec![false, true, false, false],
    );

    drop(opened);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.3 — ĐƯỜNG FLUSH của AD-35: AC4 · AC12 · AC13 · AC14 · AC15 · AC16
// ═════════════════════════════════════════════════════════════════════════════
//
// ⚠️ Mọi ca dưới đây gọi HÀM THUẦN `save_segment_targets`, không vỏ `wire` — cùng khuôn
// mọi ca của Story 2.1/2.2. Đó là thứ nghiệm thu được **mà không cần webview**.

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

/// 🔴 **Cổng tự kiểm: số cột mà [`read_all_segment_rows`] đọc phải bằng số cột THẬT của
/// bảng `segment`.**
///
/// Không có ca này, một bước di trú tương lai thêm cột thứ mười một sẽ để
/// `a_flush_touches_exactly_target_text_and_updated_at_and_nothing_else` **mù với đúng cột
/// mới** — nó vẫn xanh, và mệnh đề *"auto-save chạm đúng hai cột"* âm thầm hết được canh.
/// Đây là lớp lỗi mà chính Story 2.5 vừa suýt tạo ra, ghi thành một lưới thay vì một lời dặn.
#[test]
fn the_raw_column_reader_sees_every_column_the_segment_table_actually_has() {
    let root = temp_dir("column-count");
    let opened = create_work_from_text(&root, "Dem cot", "zh", "", "一。".to_owned())
        .expect("tao tac pham that bai");

    let real: i64 = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM pragma_table_info('segment')",
                [],
                |r| r.get(0),
            )
        })
        .expect("dem cot that bai");

    assert_eq!(
        real, 16,
        "bang `segment` co {real} cot, ma `read_all_segment_rows` doc 16. Mot cot moi PHAI \
         duoc them vao `SegmentRow` CUNG LUOT voi buoc di tru sinh ra no -- neu khong, cong \
         AC8 (`a_flush_touches_exactly_...`) mu voi dung cot do va van xanh"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

fn edit(id: i64, text: &str) -> SegmentTargetEdit {
    SegmentTargetEdit {
        id,
        target_text: text.to_owned(),
    }
}

// ── AC13 — MỘT lô, nhiều segment, MỘT lượt gọi ──────────────────────────────────

#[test]
fn one_flush_writes_every_changed_segment_in_a_single_call() {
    let root = temp_dir("flush-batch");
    let opened = create_work_from_text(&root, "Lo ghi", "zh", "", "一。二。三。四。".to_owned())
        .expect("tao tac pham that bai");

    let before = read_all_segment_rows(&opened);
    assert_eq!(before.len(), 4, "fixture phai co bon cau");
    let ids: Vec<i64> = before.iter().map(|r| r.0).collect();

    // Nguoi dung go xuyen qua BA cau trong mot nhip flush — ca that nhat cua AD-35.
    let outcome = save_segment_targets(
        Some(&opened),
        before[0].1,
        &[
            edit(ids[0], "Cau mot da dich."),
            edit(ids[1], "Cau hai da dich."),
            edit(ids[3], "Cau bon da dich."),
        ],
    )
    .expect("lo ghi that bai");

    assert_eq!(
        outcome.saved, 3,
        "ca ba hang phai duoc UPDATE trong MOT luot"
    );
    assert_eq!(outcome.chapter_id, before[0].1);

    let after = read_all_segment_rows(&opened);
    assert_eq!(
        after.iter().map(|r| r.8.as_str()).collect::<Vec<_>>(),
        vec![
            "Cau mot da dich.",
            "Cau hai da dich.",
            "",
            "Cau bon da dich."
        ],
        "cau THU BA khong nam trong lo, nen ban dich cua no phai con RONG"
    );

    drop(opened);
    cleanup(&root);
}

#[test]
fn an_empty_batch_is_a_valid_no_op_and_opens_no_transaction() {
    // Nhip flush co the bat gap mot luot khong con gi de ghi — do khong phai mot loi, va no
    // KHONG duoc mo mot giao dich rong tren writer noi tiep cua AD-11.
    let root = temp_dir("flush-empty");
    let opened = create_work_from_text(&root, "Lo rong", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let before = read_all_segment_rows(&opened);

    let outcome =
        save_segment_targets(Some(&opened), before[0].1, &[]).expect("lo rong bi tu choi");

    assert_eq!(outcome.saved, 0);
    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "mot lo rong khong duoc dung toi mot byte nao"
    );

    drop(opened);
    cleanup(&root);
}

// ── AC14 — câu `UPDATE` chạm ĐÚNG hai cột ───────────────────────────────────────

#[test]
fn a_flush_touches_exactly_target_text_and_updated_at_and_nothing_else() {
    let root = temp_dir("flush-two-columns");
    let opened = create_work_from_text(&root, "Hai cot", "zh", "", "一。二。\n三。".to_owned())
        .expect("tao tac pham that bai");

    let before = read_all_segment_rows(&opened);
    assert_eq!(before.len(), 3);
    let chapter_id = before[0].1;

    // `created_at` va `updated_at` sinh cung mot luot `strftime` luc INSERT, nen chung bang
    // nhau truoc luot flush. Do la dieu kien de phep kiem duoi day phan biet duoc hai cot.
    assert_eq!(
        before[0].6, before[0].7,
        "truoc luot flush, `created_at` va `updated_at` phai bang nhau"
    );

    save_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(before[0].0, "Ban dich moi.")],
    )
    .expect("lo ghi that bai");

    let after = read_all_segment_rows(&opened);
    let (b, a) = (&before[0], &after[0]);

    // Hai cot ĐƯỢC phep doi.
    assert_eq!(a.8, "Ban dich moi.", "`target_text` phai doi");
    assert_ne!(
        a.7, b.7,
        "`updated_at` phai doi — va no sinh o tang SQL (`strftime`), khong truyen tu Rust"
    );

    // TAM cot con lai phai y nguyen TUNG BYTE — day la thu cuong che AD-31 hang 1 that su.
    // 🔵 CAP NHAT 2026-08-14 (Story 2.5): BAY → TAM, cot thu tam la `status`.
    assert_eq!(a.0, b.0, "`id` doi");
    assert_eq!(a.1, b.1, "`chapter_id` doi");
    assert_eq!(a.2, b.2, "`ord` doi");
    assert_eq!(a.3, b.3, "`source_text` doi — AD-4 dong bang ranh gioi");
    assert_eq!(
        a.4, b.4,
        "`is_paragraph_end` doi — AD-37 noi do la du lieu DA LUU"
    );
    assert_eq!(a.5, b.5, "`retired_at` doi");
    assert_eq!(
        a.6, b.6,
        "`created_at` doi — no la moc TAO, khong phai moc sua"
    );
    assert_eq!(
        a.9, b.9,
        "🔴 `status` doi — AD-31 HANG 1 noi auto-save de trang thai NGUYEN. Nhet `status` vao \
         cau `UPDATE` cua `save_segment_targets` la pha dung hang do; phep ha ve `'draft'` cua \
         AD-31 hang 3 song o `unconfirm_edited_segments`, mot ham RIENG"
    );

    // 🔴 LUOI TRON HANG — Story 2.7, 2026-08-16. Va no vao mot khuyet tat CO SAN.
    //
    // ⚠️ Danh sach `assert_eq!` tung cot o tren mu voi BA cot luc phep do nay chay: `.10`
    // (`is_omitted`, buoc 8) · `.11` (`is_target_paragraph_end`, buoc 9) · `.12`
    // (`translation_origin`, buoc 11). Doc-comment cua `SegmentRow` khai rang bo doc duoc nang
    // "CUNG LUOT voi buoc di tru sinh ra no" de cong nay khong mu -- ve do da lam dung; ve
    // con lai, THEM MOT DONG `assert_eq!` vao day, roi ca hai lan. Dung khuon "chu ky thi hanh
    // dung MOT NUA" da lap bon lan o 2.5b va 2.6: nua kho thi lam, nua la mot dong thi rot.
    //
    // ⇒ Phep khang dinh nay khong the muc lai: no dung hang KY VONG bang chinh hang truoc do,
    // thay dung HAI truong ma AC8 cho phep doi, roi so TRON HANG. Mot cot thu muoi bon them
    // vao mai sau di vao ca nay **mien phi** -- khong ai phai nho gi ca.
    //
    // ⚠️ Cac `assert_eq!` tung cot o tren KHONG bi thay the: chung o lai vi CAU THONG BAO cua
    // chung: mot lot do o `.9` phai noi "AD-31 hang 1", khong noi "mot hang khac nhau o dau do".
    let expected = SegmentRow(
        b.0,
        b.1,
        b.2,
        b.3.clone(),
        b.4,
        b.5.clone(),
        b.6.clone(),
        a.7.clone(),
        a.8.clone(),
        b.9.clone(),
        b.10,
        b.11,
        b.12.clone(),
        // 🔴 Story 6.13 — cột thứ mười bốn (`role`) đi vào MIỄN PHÍ đúng như chú thích trên đã
        // hứa: thiếu dòng này là một lỗi BIÊN DỊCH (tuple thiếu phần tử), không phải một cổng
        // âm thầm mù. `role` không nằm trong hai cột `save_segment_targets` được phép chạm,
        // nên giá trị mong đợi là NGUYÊN VẸN từ trước lượt flush.
        b.13.clone(),
        b.14.clone(),
        b.15.clone(),
    );
    assert_eq!(
        a, &expected,
        "AC8: mot luot flush duoc phep cham DUNG `target_text` va `updated_at`. Moi cot khac \
         phai y nguyen TUNG BYTE -- ke ca `translation_origin`, thu ma Epic 7 doc de gan nhan \
         mot cap TM: mot cau `UPDATE` cua flush lo cham vao no se khai `toi dich` cho mot cau \
         nguoi dung CHUA ky, va khong mot loi nao duoc nem"
    );

    // Hai cau KHONG nam trong lo phai y nguyen tron ven, ke ca `updated_at`.
    assert_eq!(&after[1..], &before[1..], "cau ngoai lo bi dung toi");

    drop(opened);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.5 — MÁY TRẠNG THÁI AD-31: xác nhận segment
//
// 🔴 Sáu ca dưới đây phủ **từng hàng** của bảng AD-31 mà story này chạm tới, cộng ba
//    lối từ chối của AC14/Quyết định #7. Bất biến #1 của story (*"bảng AD-31 đúng từng
//    hàng"*) là bất biến **vi phạm được mà không cổng nào đỏ** — đây là lý do chúng tồn tại.
// ═════════════════════════════════════════════════════════════════════════════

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

/// 🔴 **Một `\n` đi TRỌN một vòng đĩa — không chặng nào cắt nó.** Story 2.5d, AC1 · Task 4.3.
///
/// ⚠️ Đây là mệnh đề mà **không** đường nghiệm thu nào khác canh được ở tầng dữ liệu:
/// `vitest` chạy trên fixture chép tay *(nó khẳng định tập chờ nhận `\n`, không khẳng định
/// đĩa nhận)*; bàn đo dừng ở DOM; e2e canh **cả** đường nhưng chỉ chạy tay và không nằm
/// trong CI. Ca này là chỗ duy nhất chạy mỗi lần `cargo test`.
///
/// 🔴 Ba chặng mà một `\n` có thể chết **mà không lỗi nào được ném**, và cả ba đều rẻ để ai
/// đó "cải thiện" sau này: một `trim()` ở đường ghi *(nghe rất hợp lý: "cắt khoảng trắng
/// thừa của người dùng")* · một `replace('\n', " ")` để *"chuẩn hoá"* · một `TEXT` collation
/// làm phẳng. Cả ba cho một chuỗi **trông như thật** đi xuống đĩa, và ngắt đoạn của người
/// dùng biến mất vĩnh viễn.
///
/// ⚠️ Ca này cố ý dùng một chuỗi mang **ba hình dạng biên** cùng lúc: `\n` giữa câu, `\n\n`
/// liền *(một dòng trống)*, và khoảng trắng **bao quanh** một `\n` — thứ mà một `trim()` theo
/// dòng sẽ ăn mất trong khi `trim()` toàn chuỗi thì không.
#[test]
fn a_newline_survives_the_whole_disk_round_trip_untouched() {
    let root = temp_dir("newline-round-trip");
    let opened = create_work_from_text(&root, "Xuong Dong", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    let with_newlines = "Dong mot.\nDong hai.\n\nDong bon co  khoang trang .\n";
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, with_newlines)])
        .expect("lo ghi that bai");

    let back: String = opened
        .store
        .read(move |conn| {
            conn.query_row("SELECT target_text FROM segment WHERE id = ?1", [id], |r| {
                r.get(0)
            })
        })
        .expect("doc lai `target_text` that bai");

    assert_eq!(
        back, with_newlines,
        "`target_text` phai ve NGUYEN VAN tu dia -- khong `trim`, khong `replace`, khong mot \
         luot \"chuan hoa\" nao. Neu chuoi doc ra thieu mot `\\n` hay mot khoang trang, mot \
         chang tren duong ghi da lam phang no, va ngat doan cua nguoi dung mat VINH VIEN"
    );

    // Va lenh doc cua san pham cung phai tra ve dung chuoi do -- mot chang thu hai, doc bang
    // duong ma that su chay o san pham.
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai that bai");
    let target = loaded
        .segments
        .iter()
        .find(|s| s.id == id)
        .expect("khong thay segment vua ghi");
    assert_eq!(
        target.target_text, with_newlines,
        "lenh doc `read_open_chapter_segments` phai mang `\\n` qua day y nguyen"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Một ô CHỈ CÓ xuống dòng vẫn bị `confirm_segment` TỪ CHỐI ký.** Story 2.5d, Task 4.4.
///
/// ⚠️ Ca này canh một hành vi **đã đúng sẵn**, và nó tồn tại vì đúng lý do đó: `confirm_segment`
/// dùng `target_text.trim().is_empty()`, và `str::trim()` cắt theo `char::is_whitespace` của
/// Unicode — trong đó **có** `\n`. Nên một ô mà người dùng chỉ bấm `Enter` vài lần vẫn bị từ
/// chối, **hôm nay**.
///
/// 🔴 Vì sao phải canh: Story 2.5d là story đầu tiên làm `\n` thành một ký tự **hợp lệ và
/// thường gặp** trong `target_text`. Một người sau đọc `trim().is_empty()` rất dễ thấy nó
/// *"quá tay với dữ liệu mới"* và nới thành `is_empty()` — và lượt nới đó đi qua **mọi** cổng.
/// Hậu quả đã ghi sẵn ở doc-comment của `SegmentNothingToConfirm`: một `SegmentVersion` gần
/// như trống vào lịch sử FR101, rồi Epic 7 ghi một cặp TM có vế dịch là khoảng trắng, rồi
/// FR58 điền sẵn khoảng trắng đó ở một Chương sau. Hỏng vĩnh viễn.
#[test]
fn a_cell_holding_only_newlines_is_still_refused_by_confirm() {
    let root = temp_dir("confirm-only-newlines");
    let opened = create_work_from_text(&root, "Chi Xuong Dong", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    for only_whitespace in ["\n", "\n\n\n", " \n \n "] {
        save_segment_targets(Some(&opened), chapter_id, &[edit(id, only_whitespace)])
            .expect("lo ghi that bai");

        let err = confirm_segment(Some(&opened), id)
            .err()
            .unwrap_or_else(|| panic!("mot o chi co {only_whitespace:?} PHAI bi tu choi ky"));
        assert_eq!(
            err.message_key(),
            MessageKey::SegmentNothingToConfirm,
            "phep tu choi phai PHAN BIET DUOC -- khong mot loi chung chung"
        );
        assert_eq!(
            read_state(&opened, id),
            ("draft".to_owned(), 0),
            "mot luot tu choi KHONG duoc doi trang thai va KHONG duoc sinh phien ban nao"
        );
    }

    // Doi chung: cung o do, them mot chu, thi ky duoc -- de ca nay khong xanh vi mot ly do
    // khac (vi du `confirm_segment` hong han).
    save_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(id, "Dong mot.\nDong hai.")],
    )
    .expect("lo ghi that bai");
    confirm_segment(Some(&opened), id).expect("mot o CO chu va co `\\n` phai ky duoc");
    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// AD-31 hàng 2 — **xác nhận ⇒ `'confirmed'` VÀ đúng MỘT `SegmentVersion`.** (AC1, AC2)
#[test]
fn confirming_a_segment_sets_it_confirmed_and_writes_exactly_one_version() {
    let root = temp_dir("confirm-one");
    let opened = create_work_from_text(&root, "Xac nhan", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Ban dich cua toi.")])
        .expect("lo ghi that bai");

    assert_eq!(read_state(&opened, id), ("draft".to_owned(), 0));

    let outcome = confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(outcome.segment_id, id);
    assert_eq!(outcome.status, "confirmed");
    assert!(outcome.version_created, "luot nay PHAI sinh mot phien ban");
    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));

    // Phien ban giu **van ban luc ky**, khong mot con tro toi hang segment.
    let saved: String = opened
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT target_text FROM segment_version WHERE segment_id = ?1",
                [id],
                |r| r.get(0),
            )
        })
        .expect("doc phien ban that bai");
    assert_eq!(
        saved, "Ban dich cua toi.",
        "`SegmentVersion` phai chep van ban TAI THOI DIEM KY -- FR101 khoi phuc ve chinh no"
    );

    // Cau thu hai KHONG bi cham -- mot luot xac nhan cham DUNG mot segment.
    let other = rows[1].0;
    assert_eq!(read_state(&opened, other), ("draft".to_owned(), 0));

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// AD-31 hàng 1 — **auto-save sau khi xác nhận KHÔNG đổi trạng thái và KHÔNG tạo phiên
/// bản.** (AC4)
///
/// ⚠️ Trước Story 2.5, mệnh đề này chỉ nghiệm thu được bằng một doc-comment: cột `status`
/// và bảng `segment_version` chưa tồn tại, nên một test *"không có `SegmentVersion` nào"*
/// là một test **XANH RỖNG** (`commands/segment.rs`, doc-comment của `save_segment_targets`).
/// Nay hai thứ đó có thật, và ca này là lưới thật.
#[test]
fn an_auto_save_that_changes_nothing_leaves_the_state_machine_untouched() {
    let root = temp_dir("confirm-autosave");
    let opened = create_work_from_text(&root, "Auto save", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Cau da dich.")])
        .expect("lo ghi that bai");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");
    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));

    // Mot nhip flush mang DUNG van ban da co -- ca thuong nhat cua AD-35 (tran cung 5 giay
    // ban ra khi nguoi dung khong sua gi them).
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Cau da dich.")])
        .expect("lo ghi that bai");

    assert_eq!(
        read_state(&opened, id),
        ("confirmed".to_owned(), 1),
        "auto-save KHONG duoc doi trang thai va KHONG duoc tao phien ban thu hai (AD-31 hang 1)"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// AD-31 hàng 3 — **sửa văn bản của segment đã xác nhận ⇒ về `'draft'`, KHÔNG tạo phiên
/// bản.** (AC3)
///
/// 🔴 Đây là hố (2) của AD-31 §Prevents: nếu sửa xong mà nó **vẫn** ở *đã xác nhận* thì
/// không lần xác nhận nào nữa xảy ra, và **cặp TM mới không bao giờ được ghi** (Epic 7).
#[test]
fn editing_a_confirmed_segment_returns_it_to_draft_without_writing_a_version() {
    let root = temp_dir("confirm-edit-back");
    let opened = create_work_from_text(&root, "Sua lai", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Ban dau.")]).expect("lo ghi");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");
    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));

    // Nguoi dung go tiep vao cau da ky -- di qua DUNG duong flush cua san pham.
    flush_segment_targets(Some(&opened), chapter_id, &[edit(id, "Sua lai roi.")])
        .expect("duong flush that bai");

    assert_eq!(
        read_state(&opened, id),
        ("draft".to_owned(), 1),
        "sua van ban cua mot cau da ky PHAI ha no ve `'draft'`, va KHONG tao phien ban thu hai"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **THỨ TỰ của đường flush là một mệnh đề nghiệm thu, không một chi tiết cài đặt.**
///
/// `unconfirm_edited_segments` so văn bản **đang có trên đĩa** với văn bản trong lô. Chạy nó
/// **sau** lượt ghi thì hai vế đã bằng nhau ⇒ phép so không phát hiện được gì, và một câu đã
/// ký ở lại `'confirmed'` mang một văn bản khác. Đó là hố (2) của AD-31 §Prevents: không lần
/// xác nhận nào nữa xảy ra ⇒ **cặp TM mới không bao giờ được ghi** (Epic 7), im lặng vĩnh viễn.
///
/// ⚠️ **Ca này ra đời từ một phép đo, không từ một lo lắng.** Bản đầu đặt thứ tự trong vỏ
/// `wire::save_segment_targets`; đảo hai dòng ở đó cho **54/54 xanh**, vì `tests/**` gọi một
/// vỏ cần `AppHandle` không được. Chạy đỏ-rồi-xanh: đảo hai dòng trong
/// `flush_segment_targets`, ca này phải ĐỎ.
#[test]
fn the_flush_path_lowers_the_state_before_it_writes_the_new_text() {
    let root = temp_dir("flush-order");
    let opened = create_work_from_text(&root, "Thu tu", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Van ban cu.")]).expect("lo ghi");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    let (lowered, saved) =
        flush_segment_targets(Some(&opened), chapter_id, &[edit(id, "Van ban moi.")])
            .expect("duong flush that bai");

    assert_eq!(
        lowered, 1,
        "duong flush PHAI ha dung mot hang -- neu no chay SAU luot ghi, phep so van ban khong \
         con gi de so va con so nay la 0"
    );
    assert_eq!(saved.saved, 1);
    assert_eq!(read_state(&opened, id), ("draft".to_owned(), 1));

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Hợp đồng phụ của AD-31: so bằng VĂN BẢN, cấm cờ *dirty*.** (AC3, AC11)
///
/// Người dùng gõ rồi **hoàn tác về nguyên trạng**. Cờ dirty nói *đã sửa*; so sánh văn bản
/// nói *không đổi*, và so sánh văn bản mới đúng ý nghĩa *"câu này là chữ của ai"*.
/// ⇒ Một lô flush mang **đúng** văn bản đang có KHÔNG được hạ trạng thái.
#[test]
fn a_flush_carrying_identical_text_never_unconfirms_because_the_contract_compares_text() {
    let root = temp_dir("confirm-undo");
    let opened = create_work_from_text(&root, "Hoan tac", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Y nguyen.")]).expect("lo ghi");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    let touched = unconfirm_edited_segments(Some(&opened), chapter_id, &[edit(id, "Y nguyen.")])
        .expect("ha trang thai that bai");

    assert_eq!(
        touched, 0,
        "van ban KHONG doi thi KHONG mot hang nao duoc ha trang thai -- day la hop dong phu \
         cua AD-31, va mot co `dirty` se cho ket qua nguoc lai o dung ca nay"
    );
    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

#[test]
fn a_flush_reports_exactly_the_sentences_of_its_batch_that_are_draft_afterwards() {
    let root = temp_dir("flush-draft-ids");
    let opened = create_work_from_text(&root, "Bao nhap", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let chapter_id = rows[0].1;
    let (edited, untouched, never_signed) = (rows[0].0, rows[1].0, rows[2].0);
    for id in [edited, untouched] {
        save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Da ky.")]).expect("lo ghi");
        confirm_segment(Some(&opened), id).expect("xac nhan that bai");
    }

    let (_, saved) = flush_segment_targets(
        Some(&opened),
        chapter_id,
        &[
            edit(edited, "Sua lai."),
            edit(untouched, "Da ky."),
            edit(never_signed, "Nhap."),
        ],
    )
    .expect("duong flush that bai");
    assert_eq!(saved.draft_ids, vec![edited, never_signed]);

    let (_, empty) =
        flush_segment_targets(Some(&opened), chapter_id, &[]).expect("lo rong la hop le");
    assert!(empty.draft_ids.is_empty());

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

#[test]
fn a_retry_after_a_failed_write_still_reports_the_sentence_the_first_try_lowered() {
    let root = temp_dir("flush-draft-ids-retry");
    let opened = create_work_from_text(&root, "Thu lai", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Da ky.")]).expect("lo ghi");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    let run_sql = |sql: &'static str| {
        opened
            .store
            .write(move |tx: &Transaction<'_>| tx.execute_batch(sql))
            .expect("chay SQL that bai");
    };
    run_sql(
        "CREATE TRIGGER reject_target_write BEFORE UPDATE OF target_text ON segment \
         BEGIN SELECT RAISE(ABORT, 'test'); END;",
    );
    flush_segment_targets(Some(&opened), chapter_id, &[edit(id, "Sua lai.")])
        .expect_err("luot ghi PHAI truot");
    assert_eq!(
        read_state(&opened, id),
        ("draft".to_owned(), 1),
        "luot ha da commit truoc khi luot ghi truot -- tien de cua ca nay"
    );
    run_sql("DROP TRIGGER reject_target_write;");

    let (lowered, saved) =
        flush_segment_targets(Some(&opened), chapter_id, &[edit(id, "Sua lai.")])
            .expect("luot thu lai that bai");
    assert_eq!(lowered, 0, "luot thu lai khong con gi de ha");
    assert_eq!(saved.draft_ids, vec![id]);

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// AC13 — **xác nhận lại một câu đã xác nhận, văn bản không đổi, là VÔ HẠI.**
///
/// 🔴 Không có mệnh đề này, giữ phím xác nhận sẽ bơm lịch sử đầy bản sao y hệt và FR101
/// thành vô dụng — đúng hố (1) mà AD-31 §Prevents nêu tên.
#[test]
fn confirming_an_already_confirmed_segment_writes_no_second_version_and_no_new_timestamp() {
    let root = temp_dir("confirm-again");
    let opened = create_work_from_text(&root, "Ky lai", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Mot lan thoi.")]).expect("lo ghi");
    confirm_segment(Some(&opened), id).expect("xac nhan lan dau that bai");

    let before = read_all_segment_rows(&opened);

    // Giu phim: nam luot xac nhan lien tiep tren cung mot cau.
    for _ in 0..5 {
        let again = confirm_segment(Some(&opened), id).expect("xac nhan lai PHAI vo hai");
        assert_eq!(again.status, "confirmed");
        assert!(
            !again.version_created,
            "mot segment DA o dich thi khong chuyen tiep -- khong phien ban nao duoc sinh"
        );
    }

    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));
    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "xac nhan lai KHONG duoc dung toi mot byte nao cua hang `segment`, ke ca `updated_at`"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// AC14 + Quyết định #7 — **ba lối từ chối, và cả ba PHÂN BIỆT ĐƯỢC.**
///
/// *"Rỗng IM LẶNG bị cấm; rỗng CÓ LÝ DO thì không"* — không lối nào trả *"đã xong"* cho
/// một lượt không ghi gì.
#[test]
fn every_refusal_of_confirm_carries_its_own_message_key_and_writes_nothing() {
    let root = temp_dir("confirm-refusals");
    let opened = create_work_from_text(&root, "Tu choi", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    let retired_id = rows[1].0;

    // ① Chua Tac pham nao mo.
    assert_eq!(
        confirm_segment(None, id)
            .expect_err("phai tu choi")
            .message_key(),
        MessageKey::WorkNoneOpen
    );

    // ② `segment.id` khong ton tai.
    assert_eq!(
        confirm_segment(Some(&opened), 9_999_999)
            .expect_err("phai tu choi")
            .message_key(),
        MessageKey::SegmentNotFound
    );

    // ③ Cau CHUA DICH (`target_text` rong) -- Quyet dinh #7, Ice ky 2026-08-14.
    assert_eq!(
        confirm_segment(Some(&opened), id)
            .expect_err("mot cau chua dich PHAI bi tu choi")
            .message_key(),
        MessageKey::SegmentNothingToConfirm,
        "cho phep se ghi mot cap TM co ve dich RONG o Epic 7, roi FR58 dien san bao rong do"
    );

    // ④ Segment DA VE HUU. ⚠️ Chua duong san pham nao cho segment ve huu (chu: Story 2.8),
    //    nen trang thai nay dung bang SQL TRUC TIEP -- day la mot HANG RAO VIET TRUOC.
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = 'Da dich roi.', \
                 retired_at = '2026-08-14T00:00:00.000Z' WHERE id = ?1",
                [retired_id],
            )?;
            Ok(())
        })
        .expect("dung trang thai ve huu that bai");

    assert_eq!(
        confirm_segment(Some(&opened), retired_id)
            .expect_err("mot segment da ve huu PHAI bi tu choi")
            .message_key(),
        MessageKey::SegmentRetired
    );

    // Khong lot tu choi nao duoc ghi mot phien ban.
    let total: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_version", [], |r| r.get(0)))
        .expect("dem phien ban");
    assert_eq!(
        total, 0,
        "bon luot tu choi KHONG duoc sinh mot phien ban nao"
    );
    assert_eq!(read_state(&opened, id), ("draft".to_owned(), 0));

    // Va khong lot nao dung toi Chuong -- `chapter_id` chi de doc cho ro fixture.
    let _ = chapter_id;

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **LỆNH ĐỌC CỦA SẢN PHẨM PHẢI CHỞ `status` QUA DÂY — và ca này ra đời từ một lỗi THẬT.**
///
/// Bắt được bằng `e2e/specs/editor-confirm-segment.e2e.mjs` ngày 2026-08-14, **sau khi** cả bốn
/// đường nghiệm thu đã xanh: bản đầu của Story 2.5 thêm `status` vào kiểu TypeScript và cho
/// `segmentRuleInputOf` đọc nó, nhưng **quên** thêm vào `ChapterSegment` phía Rust và vào câu
/// `SELECT`. Rust không gửi trường đó ⇒ `segment.status` là `undefined` trong webview ⇒
/// `isConfirmed` **luôn `false`** ⇒ vạch `confirmed` không bao giờ hiện **trên sản phẩm thật**.
///
/// ⚠️ Nó đi lọt **74/74** test frontend, vì fixture vitest dựng `ChapterSegment` **bằng tay** và
/// có cấp `status`. Một fixture chép tay trôi được khỏi sự thật của dây; ca này đi qua **chính
/// lệnh đọc của sản phẩm**, nên nó không trôi được.
///
/// 🔴 Ca này canh **cả hai vế**, và vế thứ hai mới là vế đắt: trường phải **có mặt**, và giá trị
/// của nó phải **đi theo dữ liệu thật** — một hằng `"draft"` viết cứng ở tầng dựng struct sẽ đi
/// lọt một phép kiểm chỉ hỏi *"trường có tồn tại không"*.
#[test]
fn the_load_command_carries_the_status_column_over_the_wire() {
    let root = temp_dir("wire-status");
    let opened = create_work_from_text(&root, "Day", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (first, second) = (rows[0].0, rows[1].0);
    let chapter_id = rows[0].1;

    // Moi segment moi nhap phai di ra ngoai day o `'draft'`.
    let fresh = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert!(
        fresh.segments.iter().all(|s| s.status == "draft"),
        "moi segment vua nhap phai di ra day o `'draft'` -- mot ban dich cu KHONG duoc tu ky"
    );

    // Xac nhan DUNG MOT cau, roi doc lai qua chinh lenh cua san pham.
    save_segment_targets(Some(&opened), chapter_id, &[edit(first, "Da dich.")])
        .expect("lo ghi that bai");
    confirm_segment(Some(&opened), first).expect("xac nhan that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    let a = loaded
        .segments
        .iter()
        .find(|s| s.id == first)
        .expect("khong thay segment vua xac nhan");
    let b = loaded
        .segments
        .iter()
        .find(|s| s.id == second)
        .expect("khong thay segment thu hai");

    assert_eq!(
        a.status, "confirmed",
        "cau vua xac nhan phai di ra day o `'confirmed'` -- neu no van la `'draft'`, tang \
         hien thi khong bao gio ve duoc vach `confirmed` va KHONG mot test frontend nao bat duoc"
    );
    assert_eq!(
        b.status, "draft",
        "cau KHONG duoc xac nhan phai o `'draft'` -- neu hai cau cho cung mot gia tri thi \
         truong nay dang la mot hang viet cung, khong phai du lieu that"
    );
}

/// 🔴 **LỆNH ĐỌC CỦA SẢN PHẨM PHẢI CHỞ `is_omitted` QUA DÂY** — Story 2.5c, Task 2.3.
///
/// Ca ngay trên ghi lại một lỗi **đã xảy ra thật**: bản đầu của Story 2.5 thêm `status` vào
/// CSDL và vào kiểu TypeScript nhưng **quên** hai chỗ — struct [`ChapterSegment`] và câu
/// `SELECT` — nên trường đó là `undefined` trong webview trong khi **74/74** test frontend
/// vẫn xanh *(fixture vitest chép tay có sẵn cột)*. Chỉ e2e bắt được.
///
/// 🔴 Story 2.5c thêm **đúng một cột nữa vào đúng đường đó** ⇒ **cùng cái bẫy, cùng vị
/// trí**. Ca này là lưới, viết **trước** khi cột đi vào struct.
///
/// ⚠️ Cờ đặt bằng **SQL trực tiếp**, không qua lệnh của Task 3, và đó là chủ ý: mệnh đề ở
/// đây là *"câu `SELECT` chở cột"*, không phải *"lệnh ghi được cờ"*. Trộn hai mệnh đề vào
/// một ca là dựng một ca đỏ vì hai lý do khác nhau — và ca của lệnh đã có chủ riêng.
///
/// 🔴 Vế đắt là vế thứ hai: giá trị phải **đi theo dữ liệu thật**. Một `is_omitted: false`
/// viết cứng ở tầng dựng struct đi lọt mọi phép kiểm chỉ hỏi *"trường có tồn tại không"* —
/// nên ca này đòi **hai** segment cho **hai** giá trị khác nhau trong **cùng một** lượt nạp.
#[test]
fn the_load_command_carries_the_is_omitted_column_over_the_wire() {
    let root = temp_dir("wire-omitted");
    let opened = create_work_from_text(&root, "Day cat bo", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (first, second) = (rows[0].0, rows[1].0);

    // Moi segment moi nhap phai di ra ngoai day o "khong cat bo".
    let fresh = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert!(
        fresh.segments.iter().all(|s| !s.is_omitted),
        "moi segment vua nhap phai di ra day o `is_omitted = false` -- backfill cua buoc 8 \
         la 0, va mot cau tu nhien bien mat khoi ban dich la lop loi nang nhat cua AC5"
    );

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute("UPDATE segment SET is_omitted = 1 WHERE id = ?1", [first])?;
            Ok(())
        })
        .expect("dat co bang SQL truc tiep that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    let a = loaded
        .segments
        .iter()
        .find(|s| s.id == first)
        .expect("khong thay segment da cat bo");
    let b = loaded
        .segments
        .iter()
        .find(|s| s.id == second)
        .expect("khong thay segment thu hai");

    assert!(
        a.is_omitted,
        "cau da cat bo phai di ra day o `is_omitted = true` -- neu no van `false`, tang hien \
         thi khong bao gio gach ngang duoc no va KHONG mot test frontend nao bat duoc"
    );
    assert!(
        !b.is_omitted,
        "cau KHONG cat bo phai o `false` -- neu hai cau cho cung mot gia tri thi truong nay \
         dang la mot hang viet cung, khong phai du lieu that"
    );

    // AC2 — TRUC DOC LAP: mot luot dat co KHONG duoc dung toi `status` hay `target_text`.
    assert_eq!(
        (a.status.as_str(), a.target_text.as_str()),
        ("draft", ""),
        "cat bo la mot truc doc lap -- no khong duoc cham `status` lan `target_text`"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Cột `is_target_paragraph_end` đi qua dây** — Story 2.5d, AC4 · Task 5.3.
///
/// ⚠️ **Cột thứ BA đi vào đúng đường đã hỏng một lần**, và vụ đó ghi nguyên văn ở
/// `segment.rs:144-153`: Story 2.5 thêm `status` vào kiểu TypeScript nhưng quên struct và
/// quên câu `SELECT` ⇒ `undefined` phía webview, `isConfirmed` **luôn `false` trên sản phẩm
/// thật**, mà **74/74** test frontend vẫn xanh vì fixture vitest chép tay có sẵn cột.
///
/// 🔴 Và cột này là cột **nguy hiểm nhất trong ba**, vì hỏng của nó **không nhìn thấy được ở
/// bề mặt đang có**: AC4 nói *"cần cấu trúc đoạn của bản dịch thì đọc dữ liệu đã lưu"*, mà
/// bề mặt tiêu thụ thật của nó là **đường xuất** (Epic 8) — chưa tồn tại. Một `undefined`
/// im lặng ở đây sẽ nằm chờ tới ngày Epic 8 chạy, rồi biểu hiện thành *"bản dịch xuất ra
/// mất hết ngắt đoạn"* mà không ai lần về được story này.
///
/// ⚠️ Cờ đặt bằng **SQL trực tiếp**: mệnh đề ở đây là *"câu `SELECT` chở cột"*, không phải
/// *"lệnh ghi được cờ"* — ca của lệnh có chủ riêng.
#[test]
fn the_load_command_carries_the_target_paragraph_end_column_over_the_wire() {
    let root = temp_dir("wire-target-para");
    let opened = create_work_from_text(&root, "Day ngat doan", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (first, second) = (rows[0].0, rows[1].0);

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET is_target_paragraph_end = 1 WHERE id = ?1",
                [first],
            )?;
            tx.execute(
                "UPDATE segment SET is_target_paragraph_end = 0 WHERE id = ?1",
                [second],
            )?;
            Ok(())
        })
        .expect("dat co bang SQL truc tiep that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    let a = loaded
        .segments
        .iter()
        .find(|s| s.id == first)
        .expect("khong thay segment thu nhat");
    let b = loaded
        .segments
        .iter()
        .find(|s| s.id == second)
        .expect("khong thay segment thu hai");

    // 🔴 HAI segment cho HAI gia tri trong CUNG mot luot nap -- mot `false` viet cung o tang
    // dung struct di lot moi phep kiem chi hoi "truong co ton tai khong".
    assert!(
        a.is_target_paragraph_end,
        "cau co co dich BAT phai di ra day o `true`"
    );
    assert!(
        !b.is_target_paragraph_end,
        "cau co co dich TAT phai di ra day o `false` -- neu hai cau cho cung mot gia tri thi \
         truong nay dang la mot hang viet cung, khong phai du lieu that"
    );

    // 🔴 Va co DICH khong duoc dung toi co NGUON: AD-37 van so huu `is_paragraph_end`.
    assert!(
        !a.is_paragraph_end && !b.is_paragraph_end,
        "mot luot dat co DICH khong duoc doi co NGUON -- hai cot doc lap tu buoc 9"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **AC2 — một Chương VỪA NHẬP có cờ đích BẰNG cờ nguồn từng hàng, gồm cả hàng cuối.**
/// Story 2.5d, AC2 · AC3 · Task 6.1.
///
/// ⚠️ **Ca này canh một đường mà bước di trú 9 KHÔNG chạm tới, và đó là cả điểm của nó.**
/// Bước 9 backfill các hàng **đã có trên đĩa**. Một Chương nhập *sau* lượt di trú đi qua
/// `insert_segments`, và ở đó `DEFAULT 0` của `ALTER TABLE` là thứ duy nhất cấp giá trị —
/// tức **mọi Chương mới sẽ có cờ đích tắt hết** trong khi cờ nguồn bật đúng chỗ, nếu câu
/// `INSERT` không set tường minh.
/// 🔴 Đó là ca **thường nhất** của AC2 *(một Chương vừa nhập)*, không một ca biên, và nó
/// **không** được ca backfill ở trên canh: hai ca, hai đường, hai chủ.
///
/// 🔴 **AC3 — ba ca biên của AD-37 áp Y NGUYÊN, và ca này đo vế duy nhất có mã thi hành:**
/// *"segment cuối Chương ⇒ cờ tắt, luôn luôn"* (`split.rs::mark_paragraph_end`). Vì cờ đích
/// **bằng** cờ nguồn lúc nhập, ba ca biên đúng cho cờ đích **theo dẫn xuất** — và mệnh đề đó
/// chỉ đứng chừng nào phép bằng nhau ở đây còn đúng. Ca này là chỗ nó được cưỡng chế.
#[test]
fn a_freshly_imported_chapter_mirrors_the_source_flag_into_the_target_flag_row_by_row() {
    let root = temp_dir("fresh-mirror");
    // Ba doan: hai cau doan mot, mot cau doan hai, hai cau doan ba -- de co ca hang BAT
    // lan hang TAT, va de hang CUOI roi vao ca bien cua AD-37.
    let source = "一。二。\n三。\n四。五。".to_owned();
    let opened =
        create_work_from_text(&root, "Soi Guong", "zh", "", source).expect("tao tac pham that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert!(
        loaded.segments.len() >= 3,
        "fixture phai co it nhat ba cau -- neu khong ca nay khong phan biet duoc gi"
    );

    // 🔴 Menh de trung tam: TUNG HANG, khong phai "tat ca deu 0" hay "tat ca deu 1".
    let mismatched: Vec<(i64, bool, bool)> = loaded
        .segments
        .iter()
        .filter(|s| s.is_paragraph_end != s.is_target_paragraph_end)
        .map(|s| (s.ord, s.is_paragraph_end, s.is_target_paragraph_end))
        .collect();
    assert!(
        mismatched.is_empty(),
        "mot Chuong vua nhap phai co co dich BANG co nguon tung hang (AC2 -- \"ban dich soi \
         guong ban goc cho toi khi nguoi dung doi\"). Cac hang lech (ord, nguon, dich): \
         {mismatched:?}. Neu MOI hang lech deu co dang (_, true, false) thi cau `INSERT` cua \
         `insert_segments` chua set cot moi va `DEFAULT 0` dang cap gia tri"
    );

    // Doi chung: fixture phai that su co CA HAI loai hang, neu khong phep kiem tren vo nghia.
    assert!(
        loaded.segments.iter().any(|s| s.is_paragraph_end),
        "fixture phai co it nhat mot hang ket doan -- neu khong, \"bang nhau tung hang\" xanh \
         mot cach vo nghia voi ca mot cot toan 0"
    );

    // 🔴 AC3, ca bien co ma thi hanh: cau CUOI Chuong ⇒ co TAT, luon luon -- va vi hai co
    // bang nhau luc nhap, no tat o CA HAI cot.
    let last = loaded
        .segments
        .last()
        .expect("Chuong phai co it nhat mot cau");
    assert!(
        !last.is_paragraph_end && !last.is_target_paragraph_end,
        "cau CUOI Chuong khong bao gio ket doan (AD-37, `split.rs::mark_paragraph_end`), va \
         co dich thua ke dung menh de do qua phep bang nhau luc nhap"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.5c — CẮT BỎ CÂU KHỎI BẢN DỊCH (FR133): AC1 · AC2 · AC4
// ═════════════════════════════════════════════════════════════════════════════
//
// ⚠️ Mọi ca dưới đây gọi **hàm thuần** `set_segment_omitted`, không vỏ `wire` — cùng khuôn
// mọi ca của Story 2.1/2.2/2.3/2.5. Đó là thứ nghiệm thu được **mà không cần webview**.

/// 🔴 **AC2 — CẮT BỎ LÀ MỘT TRỤC ĐỘC LẬP: nó KHÔNG chạm `status` lẫn `target_text`.**
///
/// Đây là mệnh đề trung tâm của story, và nó là thứ làm AC4 đúng **mà không một dòng mã
/// khôi phục nào**: nếu lượt cắt bỏ không xoá gì thì lượt bỏ cờ không phải dựng lại gì.
///
/// ⚠️ Ca này cố ý chọn một câu **đã xác nhận** *(`status = 'confirmed'`)* chứ không một câu
/// `'draft'`: một cài đặt sai hạ trạng thái về `'draft'` *("cắt bỏ rồi thì còn xác nhận gì
/// nữa")* đi lọt hoàn toàn nếu câu thử vốn đã là `'draft'`.
#[test]
fn omitting_a_segment_touches_the_flag_and_nothing_else() {
    let root = temp_dir("omit-independent");
    let opened = create_work_from_text(&root, "Truc doc lap", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Da dich va da ky.")])
        .expect("lo ghi that bai");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    let before = read_all_segment_rows(&opened);

    let outcome = set_segment_omitted(Some(&opened), id, true).expect("cat bo that bai");
    assert_eq!(outcome.segment_id, id);
    assert!(outcome.is_omitted, "outcome phai noi dung trang thai MOI");

    let after = read_all_segment_rows(&opened);
    assert_eq!(
        after.len(),
        before.len(),
        "mot luot cat bo KHONG duoc them hay bot mot hang `segment` nao"
    );

    for (b, a) in before.iter().zip(after.iter()) {
        if b.0 == id {
            assert_eq!(a.10, 1, "cau vua cat bo phai co `is_omitted = 1`");
            // 🔴 Muoi cot con lai y nguyen -- ke ca `updated_at`. Cat bo KHONG sua mot ky
            // tu van ban nao, va `updated_at` mang nghia "moc sua VAN BAN" (xem
            // `SEGMENT_DDL` va doc-comment cua `confirm_segment`).
            assert_eq!(
                (a.0, a.1, a.2, &a.3, a.4, &a.5, &a.6, &a.7, &a.8, &a.9),
                (b.0, b.1, b.2, &b.3, b.4, &b.5, &b.6, &b.7, &b.8, &b.9),
                "cat bo la mot TRUC DOC LAP -- muoi cot kia phai y nguyen, ke ca `status` \
                 (`'confirmed'` o day), `target_text` va `updated_at`"
            );
        } else {
            assert_eq!(a, b, "luot cat bo KHONG duoc dung toi mot cau nao khac");
        }
    }

    // Va khong mot `SegmentVersion` nao duoc sinh -- cat bo khong phai mot chuyen tiep AD-31.
    let versions: i64 = opened
        .store
        .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_version", [], |r| r.get(0)))
        .expect("dem hang segment_version");
    assert_eq!(
        versions, 1,
        "chi mot phien ban tu luot XAC NHAN o tren -- cat bo KHONG duoc sinh them cai nao"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **AC4 — bỏ cờ ⇒ câu quay về ĐÚNG trạng thái cũ với NỘI DUNG cũ.**
///
/// Ca này đi trọn vòng: ký → cắt bỏ → bỏ cờ, rồi so **từng byte** của hàng với ảnh chụp
/// trước lượt cắt bỏ. Nó là phép đo cho mệnh đề *"không gì bị mất thì không gì phải khôi
/// phục"* — nếu một cài đặt nào đó hạ `status` hay xoá `target_text` lúc cắt bỏ, ca này đỏ
/// **ngay cả khi** lượt bỏ cờ có một đường khôi phục chạy đúng, vì đường đó không thể đoán
/// lại được `'confirmed'`.
#[test]
fn restoring_a_segment_brings_back_the_exact_old_state_and_the_old_text() {
    let root = temp_dir("omit-round-trip");
    let opened = create_work_from_text(&root, "Dao nguoc", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);
    save_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(id, "Cau nay da duoc ky.")],
    )
    .expect("lo ghi that bai");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    let before = read_all_segment_rows(&opened);

    set_segment_omitted(Some(&opened), id, true).expect("cat bo that bai");
    let restored = set_segment_omitted(Some(&opened), id, false).expect("bo co that bai");
    assert!(!restored.is_omitted, "outcome phai noi dung trang thai MOI");

    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "sau mot vong cat bo -> bo co, hang `segment` phai khop TUNG BYTE voi truoc do -- \
         AC4 doi \"dung trang thai cu voi noi dung cu\""
    );

    // Va lenh doc cua san pham cung phai noi dieu do.
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai that bai");
    let s = loaded
        .segments
        .iter()
        .find(|s| s.id == id)
        .expect("khong thay segment");
    assert!(!s.is_omitted);
    assert_eq!(s.status, "confirmed");
    assert_eq!(s.target_text, "Cau nay da duoc ky.");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **Đặt cờ về đúng giá trị nó đang có là một no-op** — không ghi một byte nào.
///
/// Cùng luật AC13 của `confirm_segment` và cùng lý do: giữ phím không được sinh ra một lượt
/// ghi thứ hai. Ở đây cái giá thấp hơn *(không có `segment_version` để nhân bản)*, nhưng
/// mệnh đề *"không chạm `updated_at`"* thì y hệt.
#[test]
fn setting_the_omitted_flag_to_the_value_it_already_has_writes_nothing() {
    let root = temp_dir("omit-idempotent");
    let opened = create_work_from_text(&root, "Bap benh", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let id = read_all_segment_rows(&opened)[0].0;

    // ① Bo co tren mot cau VON KHONG cat bo.
    let untouched = read_all_segment_rows(&opened);
    set_segment_omitted(Some(&opened), id, false).expect("bo co tren mot cau chua cat bo");
    assert_eq!(
        read_all_segment_rows(&opened),
        untouched,
        "bo co mot cau VON khong cat bo phai la mot no-op"
    );

    // ② Cat bo hai lan lien tiep.
    set_segment_omitted(Some(&opened), id, true).expect("cat bo lan dau");
    let after_first = read_all_segment_rows(&opened);
    for _ in 0..5 {
        let again = set_segment_omitted(Some(&opened), id, true).expect("cat bo lai PHAI vo hai");
        assert!(again.is_omitted);
    }
    assert_eq!(
        read_all_segment_rows(&opened),
        after_first,
        "cat bo lai KHONG duoc dung toi mot byte nao, ke ca `updated_at`"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **Ba lối từ chối, và cả ba PHÂN BIỆT ĐƯỢC** — *"Rỗng IM LẶNG bị cấm"*.
///
/// ⚠️ Không khoá `err.segment.*` **mới** nào được thêm cho story này: ba nhánh từ chối ở
/// đây đã có khoá riêng từ Story 2.5 *(`WorkNoneOpen` · `SegmentNotFound` ·
/// `SegmentRetired`)*, và không nhánh nào của cắt bỏ là một lý do từ chối **mới**. Một khoá
/// thứ tư nói cùng một điều là một danh mục đóng bị nới không lý do.
#[test]
fn every_refusal_of_omitting_carries_its_own_message_key_and_writes_nothing() {
    let root = temp_dir("omit-refusals");
    let opened = create_work_from_text(&root, "Tu choi", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, retired_id) = (rows[0].0, rows[1].0);

    // ① Chua Tac pham nao mo.
    assert_eq!(
        set_segment_omitted(None, id, true)
            .expect_err("phai tu choi")
            .message_key(),
        MessageKey::WorkNoneOpen
    );

    // ② `segment.id` khong ton tai.
    assert_eq!(
        set_segment_omitted(Some(&opened), 9_999_999, true)
            .expect_err("phai tu choi")
            .message_key(),
        MessageKey::SegmentNotFound
    );

    // ③ Segment DA VE HUU (AD-5). ⚠️ Chua duong san pham nao cho segment ve huu (chu: Story
    //    2.8), nen trang thai nay dung bang SQL TRUC TIEP -- mot HANG RAO VIET TRUOC, dung
    //    khuon `every_refusal_of_confirm_...` da dat.
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET retired_at = '2026-08-15T00:00:00.000Z' WHERE id = ?1",
                [retired_id],
            )?;
            Ok(())
        })
        .expect("dung trang thai ve huu that bai");

    let before = read_all_segment_rows(&opened);
    assert_eq!(
        set_segment_omitted(Some(&opened), retired_id, true)
            .expect_err("mot segment DA VE HUU phai bi tu choi")
            .message_key(),
        MessageKey::SegmentRetired
    );
    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "mot luot bi tu choi KHONG duoc ghi mot byte nao"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ── AC5 — CHỐT LỌC cho mọi đầu ra (Quyết định #2 đường (b), Ice ký 2026-08-15) ──
//
// 🔴 ĐỌC ĐÚNG MỨC: hai ca dưới đây khẳng định **cái chốt** lọc đúng. Chúng **KHÔNG** khẳng
// định AC5 đã đóng — Chế độ đọc và bản xuất đều là khung rỗng, nên vế *"không dấu vết,
// không `[…]`, không chỗ trống"* **không có bề mặt nào để nghiệm thu**. Vế đó là 🟡 và có
// chủ ở `deferred-work.md` (Epic 5 · Epic 8). Đừng đọc hai ca này thành "AC5 xong".

/// **Chốt lọc bỏ đúng câu đã cắt bỏ, và giữ nguyên THỨ TỰ của phần còn lại.**
///
/// ⚠️ Vế thứ tự không thừa: bản xuất render theo `ord`, và một phép lọc dựng lại danh sách
/// theo một thứ tự khác cho ra một Chương xáo trộn — một khuyết tật **không** biểu hiện
/// thành lỗi, chỉ thành một bản dịch đọc không hiểu.
#[test]
fn the_output_filter_drops_omitted_segments_and_keeps_the_order_of_the_rest() {
    use thoixao_lib::core::segment::omit::{count_in_translation, segments_in_translation};

    let root = temp_dir("output-filter");
    let opened = create_work_from_text(&root, "Chot loc", "zh", "", "一。二。三。四。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    assert_eq!(rows.len(), 4, "fixture phai co bon cau");
    let (second, third) = (rows[1].0, rows[2].0);

    // Cat bo cau THU HAI va THU BA — hai cau LIEN TIEP o GIUA, ca kho nhat cho mot phep loc.
    set_segment_omitted(Some(&opened), second, true).expect("cat bo cau hai");
    set_segment_omitted(Some(&opened), third, true).expect("cat bo cau ba");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    let kept = segments_in_translation(&loaded.segments);

    assert_eq!(
        kept.iter().map(|s| s.id).collect::<Vec<_>>(),
        vec![rows[0].0, rows[3].0],
        "chot loc phai bo DUNG hai cau da cat bo, va giu THU TU cua hai cau con lai"
    );
    assert!(
        kept.iter().all(|s| !s.is_omitted),
        "khong mot cau da cat bo nao duoc lot qua chot"
    );
    assert_eq!(
        count_in_translation(&loaded.segments),
        2,
        "phep dem phai dung CUNG mot vi tu -- hai ban sao cua vi tu se lech nhau im lang"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **Chốt lọc KHÔNG đọc `status` lẫn `target_text`** — nó lọc trên **một** trục.
///
/// 🔴 Đây là AC2 nói ở tầng đầu ra. Một cài đặt "tiện tay" lọc luôn câu chưa dịch *("xuất
/// làm gì một câu rỗng")* là một **quyết định sản phẩm** chưa ai ký, và nó sẽ nuốt mất
/// những câu người dùng cố ý để trống. Ca này khoá vị từ lại ở đúng một vế.
#[test]
fn the_output_filter_looks_at_exactly_one_axis() {
    use thoixao_lib::core::segment::omit::segments_in_translation;

    let root = temp_dir("filter-one-axis");
    let opened = create_work_from_text(&root, "Mot truc", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (first, chapter_id) = (rows[0].0, rows[0].1);

    // Cau 1: da dich VA da ky. Cau 2 va 3: CHUA DICH (`target_text` rong, `status` 'draft').
    save_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(first, "Da dich va da ky.")],
    )
    .expect("lo ghi that bai");
    confirm_segment(Some(&opened), first).expect("xac nhan that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert_eq!(
        segments_in_translation(&loaded.segments).len(),
        3,
        "khong cau nao bi cat bo ⇒ chot loc phai giu DU ba cau, ke ca hai cau CHUA DICH. \
         Loc them cau rong o day la mot quyet dinh san pham chua ai ky"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.5d — AC3: BẢNG BA CA BIÊN CỦA AD-37, ÁP CHO MỘT **CẶP** CỜ
// ═════════════════════════════════════════════════════════════════════════════
//
// 🔴 Ba ca dưới đây canh một hàm mà **hôm nay chưa ai gọi** — Quyết định #6 đường (b), Ice
// ký 2026-08-15. Chủ thi hành là **Story 2.8** (gộp/tách tường minh, `backlog`).
//
// ⚠️ Chúng **không** đóng AC3. AC3 nói *"áp y nguyên"*, và một bảng không có chỗ áp thì
// chưa áp được — vế đó là 🟡 với chủ ghi ở `deferred-work.md`. Thứ ba ca này mua là: ngày
// Story 2.8 tới, bảng đã có **một** nguồn sự thật đã chạy, và một lượt cài chỉ cho cờ nguồn
// sẽ đỏ ở đây thay vì xoá quyết định ngắt đoạn của người dùng trong im lặng.

/// **Ca ① — segment cuối Chương: cả hai cờ tắt, LUÔN LUÔN.**
///
/// 🔴 Vế *"luôn luôn"* đo bằng một cặp cờ mà người dùng **đã đổi** (`source: false,
/// target: true`): nếu hàm chỉ chép cờ cũ khi nó tắt thì ca này đỏ. Đây là ca biên duy nhất
/// không hỏi cờ cũ, và cũng là ca duy nhất **đã có mã thi hành** ở đường nhập.
#[test]
fn the_last_segment_of_a_chapter_ends_no_paragraph_in_either_column() {
    use thoixao_lib::core::segment::paragraph::{ParagraphFlags, at_end_of_chapter};

    for current in [
        ParagraphFlags::mirrored(false),
        ParagraphFlags::mirrored(true),
        ParagraphFlags {
            source: false,
            target: true,
        },
        ParagraphFlags {
            source: true,
            target: false,
        },
    ] {
        assert_eq!(
            at_end_of_chapter(current),
            ParagraphFlags {
                source: false,
                target: false
            },
            "cau CUOI Chuong khong bao gio ket doan o CA HAI cot -- ke ca khi nguoi dung da \
             tu bat co dich ({current:?}). Khong co gi dung sau no de tach khoi"
        );
    }
}

/// **Ca ② — gộp: hai cờ đi theo câu cuối MỘT CÁCH ĐỘC LẬP.**
///
/// 🔴 Fixture cố ý cho câu cuối một cặp cờ **lệch nhau** (`source: false, target: true`) —
/// đúng hình dạng mà một lượt cài *"cờ đích chắc cũng như cờ nguồn"* sẽ làm hỏng. Một nhóm
/// gộp mà mọi cặp đều soi gương sẽ xanh với **cả** một hàm chỉ chép cờ nguồn.
#[test]
fn merging_takes_both_flags_from_the_last_sentence_independently() {
    use thoixao_lib::core::segment::paragraph::{ParagraphFlags, merged};

    let group = [
        ParagraphFlags::mirrored(true),
        ParagraphFlags {
            source: true,
            target: false,
        },
        ParagraphFlags {
            source: false,
            target: true,
        },
    ];

    assert_eq!(
        merged(&group),
        Some(ParagraphFlags {
            source: false,
            target: true
        }),
        "cap co sau khi gop phai la cap cua CAU CUOI, tung cot mot -- khong phai mot phep OR, \
         khong phai co nguon nhan doi sang cot dich"
    );

    // 🔴 Nhom RONG ⇒ `None`, khong mot cap co tat bia ra. Mot nhom gop rong la loi cua cho
    // goi, va tra loi cho no la dung lop "rong im lang" ma `project-context.md` cam.
    assert_eq!(
        merged(&[]),
        None,
        "mot nhom gop RONG phai tra `None` -- tra mot cap co tat la bia ra cau tra loi cho \
         mot cau hoi vo nghia"
    );
}

/// **Ca ③ — tách: mảnh cuối giữ cặp cờ, mọi mảnh trước tắt CẢ HAI cột.**
#[test]
fn splitting_keeps_both_flags_on_the_last_piece_and_clears_every_piece_before_it() {
    use thoixao_lib::core::segment::paragraph::{ParagraphFlags, split_into};

    let current = ParagraphFlags {
        source: true,
        target: false,
    };
    let pieces = split_into(current, 3);

    assert_eq!(
        pieces,
        vec![
            ParagraphFlags {
                source: false,
                target: false
            },
            ParagraphFlags {
                source: false,
                target: false
            },
            current,
        ],
        "manh CUOI giu nguyen cap co; moi manh truoc no tat CA HAI cot -- mot luot tach de \
         co dich nguyen o moi manh se sinh n ranh gioi doan tu cho truoc do chi co mot"
    );

    // Mot manh ⇒ chinh no giu cap co: tach thanh mot la khong tach.
    assert_eq!(split_into(current, 1), vec![current]);
    // 🔴 `0` manh ⇒ danh sach RONG, cung luat khong-bia voi `merged`.
    assert!(split_into(current, 0).is_empty());
}

/// **Phép soi gương lúc nhập có ĐÚNG MỘT tên trong Rust** — AC2.
///
/// ⚠️ Ca này trông tầm thường và nó không tầm thường: `insert_segments` viết phép soi gương
/// thẳng trong câu `INSERT` *(một giá trị vào hai cột)* vì nó ở tầng SQL. Nếu tầng logic
/// cũng viết lại nó bằng tay ở mỗi chỗ gọi thì có **hai** bản sao của cùng một quy tắc, và
/// chúng sẽ lệch nhau vào ngày quy tắc đổi.
#[test]
fn mirroring_at_import_time_gives_the_target_flag_the_source_value() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;

    assert_eq!(
        ParagraphFlags::mirrored(true),
        ParagraphFlags {
            source: true,
            target: true
        }
    );
    assert_eq!(
        ParagraphFlags::mirrored(false),
        ParagraphFlags {
            source: false,
            target: false
        }
    );
}

/// 🔴 **Lệnh đổi cờ đích ghi NGAY, đúng MỘT cột, và không đụng cờ nguồn.**
/// Story 2.5d, AC2 · AC4 · Quyết định #3 đường (c).
#[test]
fn setting_the_target_paragraph_flag_writes_one_column_and_leaves_the_source_flag_alone() {
    use thoixao_lib::commands::segment::set_segment_paragraph_end;

    let root = temp_dir("set-target-para");
    // "一。二。\n三。" ⇒ cau 2 ket doan o CA HAI cot luc nhap (soi guong).
    let opened = create_work_from_text(&root, "Doi co", "zh", "", "一。二。\n三。".to_owned())
        .expect("tao tac pham that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    let first = loaded.segments[0].id;
    assert!(
        !loaded.segments[0].is_paragraph_end && !loaded.segments[0].is_target_paragraph_end,
        "cau dau cua fixture phai TAT o ca hai cot -- neu khong ca nay khong do duoc gi"
    );

    // ── BAT co dich cho cau dau: nguoi dung muon ban dich xuong doan som hon ban goc ──
    let out = set_segment_paragraph_end(Some(&opened), first, true).expect("dat co that bai");
    assert_eq!(out.segment_id, first);
    assert!(
        out.is_target_paragraph_end,
        "ket qua tra ve trang thai SAU luot goi"
    );

    let rows = read_all_segment_rows(&opened);
    let row = rows.iter().find(|r| r.0 == first).expect("khong thay hang");
    // 🔴 Cot 4 = `is_paragraph_end`, cot 11 = `is_target_paragraph_end` (xem `SegmentRow`).
    assert_eq!(row.11, 1, "co DICH phai bat");
    assert_eq!(
        row.4, 0,
        "co NGUON phai NGUYEN -- AD-37 van so huu no, va AD-46 khai bang chu \"AD-37 khong \
         sua mot chu\""
    );
    // AC2 -- truc doc lap: khong dung toi `status` lan `target_text`.
    assert_eq!(row.9, "draft", "`status` khong duoc doi");
    assert_eq!(row.8, "", "`target_text` khong duoc doi");

    // ── Dat lai DUNG gia tri dang co ⇒ khong ghi mot byte nao (cung luat AC13) ──
    let again = set_segment_paragraph_end(Some(&opened), first, true).expect("dat lai phai vo hai");
    assert!(again.is_target_paragraph_end);

    // ── TAT lai ⇒ ve dung trang thai cu ──
    set_segment_paragraph_end(Some(&opened), first, false).expect("bo co that bai");
    let rows = read_all_segment_rows(&opened);
    assert_eq!(
        rows.iter()
            .find(|r| r.0 == first)
            .expect("khong thay hang")
            .11,
        0,
        "bo co phai dua cot ve 0"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **Mọi phép từ chối của lệnh đổi cờ đích có hình dạng phân biệt được, và KHÔNG ghi gì.**
/// Story 2.5d, Task 9.3.
///
/// ⚠️ Hai nhánh đầu **dùng lại** khoá của `set_segment_omitted` thay vì dựng khoá mới: chúng
/// nói **cùng một** sự thật *("không có câu đó" / "câu đó đã về hưu")*, và hai cách gọi tên cho
/// một sự thật là hai chỗ phải dịch, phải đồng bộ, phải sửa cùng lúc.
///
/// 🔵 **CẬP NHẬT 2026-08-16 (code review) — nhánh ④ THÊM VÀO, kèm một khoá RIÊNG.** Bản đầu
/// của test này viết *"Hai nhánh"*, và lượt rà tìm ra nhánh thứ ba mà nó bỏ sót: **ca ① của
/// AD-37** *(segment cuối Chương → cờ tắt, LUÔN LUÔN)*. Trước lượt vá, hàng rào đó chỉ sống ở
/// đường **nhập** (`split::mark_paragraph_end`), nên một lệnh `Mod+Alt+P` trên câu cuối Chương
/// **bật được** cờ và lưới vẽ một ranh giới đoạn dưới câu cuối cùng. `SegmentEndsChapter` nói
/// một sự thật mà `not_found` lẫn `retired` đều không diễn đạt nổi: câu **tồn tại**, **còn
/// sống**, và vẫn không mang cờ được.
#[test]
fn every_refusal_of_the_target_paragraph_command_carries_its_own_message_key() {
    use thoixao_lib::commands::segment::set_segment_paragraph_end;

    let root = temp_dir("set-target-para-refuse");
    let opened = create_work_from_text(&root, "Tu choi", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    // ① Chua Tac pham nao mo.
    let err = set_segment_paragraph_end(None, 1, true)
        .expect_err("khong co Tac pham nao mo PHAI bi tu choi");
    assert_eq!(err.message_key(), MessageKey::WorkNoneOpen);

    // ② Segment khong ton tai.
    let err = set_segment_paragraph_end(Some(&opened), 9_999_999, true)
        .expect_err("mot segment la PHAI bi tu choi");
    assert_eq!(err.message_key(), MessageKey::SegmentNotFound);

    // ③ Segment da ve huu (AD-5).
    let rows = read_all_segment_rows(&opened);
    let retired_id = rows[0].0;
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET retired_at = '2026-08-16T00:00:00.000Z' WHERE id = ?1",
                [retired_id],
            )?;
            Ok(())
        })
        .expect("cho mot segment ve huu that bai");

    let before = read_all_segment_rows(&opened);
    let err = set_segment_paragraph_end(Some(&opened), retired_id, true)
        .expect_err("mot segment DA VE HUU PHAI bi tu choi");
    assert_eq!(err.message_key(), MessageKey::SegmentRetired);
    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "mot luot tu choi KHONG duoc ghi mot byte nao"
    );

    // ── ④ Segment CUOI Chuong ⇒ khong BAT duoc co, LUON LUON (AC3, ca ① cua AD-37) ──
    //
    // 🔴 Fixture nay co DUNG HAI cau va cau dau vua bi cho ve huu o nhanh ③, nen cau cuoi la
    //    segment con song duy nhat. Do la chu y: phep kiem "co ke tiep khong" hoi
    //    `retired_at IS NULL`, nen mot hang da ve huu KHONG duoc tinh la nguoi ke tiep.
    let last_id = rows[rows.len() - 1].0;
    let before = read_all_segment_rows(&opened);
    let err = set_segment_paragraph_end(Some(&opened), last_id, true)
        .expect_err("cau CUOI Chuong PHAI bi tu choi khi xin BAT co");
    assert_eq!(err.message_key(), MessageKey::SegmentEndsChapter);
    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "mot luot tu choi KHONG duoc ghi mot byte nao"
    );

    // ── ⑤ Chieu NGUOC LAI di tiep: BO co tren cau cuoi Chuong phai duoc phep ──
    //
    // 🔴 Day la nua thu hai cua quyet dinh, va no quan trong ngang nua thu nhat: neu dia dang
    //    mang `1` o cau cuoi (du lieu co truoc luot va nay, hoac mot lan sua bang SQL) thi day
    //    la duong DUY NHAT sua no ve dung. Tu choi ca hai chieu la khoa cung mot hang sai
    //    VINH VIEN.
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET is_target_paragraph_end = 1 WHERE id = ?1",
                [last_id],
            )?;
            Ok(())
        })
        .expect("dung mot hang SAI bang SQL that bai");

    let out = set_segment_paragraph_end(Some(&opened), last_id, false)
        .expect("BO co tren cau cuoi Chuong PHAI duoc phep -- day la duong sua duy nhat");
    assert!(!out.is_target_paragraph_end);
    assert_eq!(
        read_all_segment_rows(&opened)
            .iter()
            .find(|r| r.0 == last_id)
            .expect("khong thay hang")
            .11,
        0,
        "hang sai phai duoc sua ve 0"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ── AC16 — round-trip: gõ → flush → nạp lại, và ranh giới KHÔNG đổi ─────────────

#[test]
fn typed_text_round_trips_through_the_flush_and_the_load_command() {
    let root = temp_dir("flush-round-trip");
    let opened = create_work_from_text(
        &root,
        "Round trip",
        "zh",
        "",
        "一。二。\n三。四。五。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let before = read_all_segment_rows(&opened);
    assert_eq!(before.len(), 5);
    let chapter_id = before[0].1;
    let ids: Vec<i64> = before.iter().map(|r| r.0).collect();
    let ords: Vec<i64> = before.iter().map(|r| r.2).collect();
    let flags_before: Vec<i64> = before.iter().map(|r| r.4).collect();

    // Chuoi co dau tieng Viet, mot em-dash, va mot chuoi RONG (nguoi dung xoa sach mot cau).
    let typed = [
        (ids[0], "Hắn đẩy cánh cửa ấy ra — bóng tối dày đặc."),
        (ids[1], "Gió thổi tới từ cuối hành lang."),
        (ids[2], ""),
        (ids[4], "Câu cuối cùng, có dấu đầy đủ: ăn, ắt, ệ, ỡ, ự."),
    ];
    let edits: Vec<SegmentTargetEdit> = typed.iter().map(|(id, t)| edit(*id, t)).collect();

    save_segment_targets(Some(&opened), chapter_id, &edits).expect("lo ghi that bai");

    // Nap lai qua DUNG lenh cua san pham.
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");

    assert_eq!(
        loaded.segments.len(),
        5,
        "so hang KHONG duoc doi — go khong phai mot luot tach"
    );
    assert_eq!(
        loaded.segments.iter().map(|s| s.id).collect::<Vec<_>>(),
        ids,
        "`id` phai y nguyen — AD-3 cam tai dung id da ve huu"
    );
    assert_eq!(
        loaded.segments.iter().map(|s| s.ord).collect::<Vec<_>>(),
        ords,
        "`ord` phai y nguyen"
    );
    assert_eq!(
        loaded
            .segments
            .iter()
            .map(|s| i64::from(s.is_paragraph_end))
            .collect::<Vec<_>>(),
        flags_before,
        "co ket doan phai y nguyen — AD-37"
    );
    assert_eq!(
        loaded
            .segments
            .iter()
            .map(|s| s.target_text.as_str())
            .collect::<Vec<_>>(),
        vec![typed[0].1, typed[1].1, "", "", typed[3].1],
        "ban dich phai khop TUNG CHUOI, ke ca chuoi rong"
    );
    // Ranh gioi cau (`source_text`) khong doi mot byte.
    assert_eq!(
        loaded
            .segments
            .iter()
            .map(|s| s.source_text.clone())
            .collect::<Vec<_>>(),
        before.iter().map(|r| r.3.clone()).collect::<Vec<_>>(),
        "`source_text` doi — AD-4 dong bang ranh gioi vinh vien"
    );

    drop(opened);
    cleanup(&root);
}

// ── AC13 vế "từ chối TRỌN lô" + ba ca biên (Task 2.9) ──────────────────────────

#[test]
fn saving_without_an_open_work_is_refused() {
    let err = save_segment_targets(None, 1, &[edit(1, "gi cung duoc")])
        .expect_err("ghi ma chua mo Tac pham phai bi tu choi");
    assert_eq!(err.code(), "work.none_open");
    assert_eq!(err.message_key(), MessageKey::WorkNoneOpen);
}

#[test]
fn saving_into_an_unknown_chapter_is_refused() {
    let root = temp_dir("flush-bad-chapter");
    let opened = create_work_from_text(&root, "Chuong la", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let before = read_all_segment_rows(&opened);

    let err = save_segment_targets(Some(&opened), 9_999, &[edit(before[0].0, "x")])
        .expect_err("chuong khong ton tai phai bi tu choi");

    assert_eq!(err.code(), "segment.chapter_not_found");
    assert_eq!(err.message_key(), MessageKey::SegmentChapterNotFound);
    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "mot lo bi tu choi khong duoc de lai mot byte nao"
    );

    drop(opened);
    cleanup(&root);
}

#[test]
fn a_batch_with_one_unknown_segment_id_is_refused_whole_and_writes_nothing() {
    // 🔴 Ca DAT NHAT cua lenh nay: mot lo ghi MOT PHAN de lai dung trang thai ma khong ai
    //    quan sat duoc — nguoi dung thay chu tren man hinh, dia giu mot nua, khong dau hieu
    //    nao bao. `Store::write` tra `Err` ⇒ ROLLBACK, va day la phep kiem cua menh de do.
    let root = temp_dir("flush-unknown-id");
    let opened = create_work_from_text(&root, "Id la", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham that bai");

    let before = read_all_segment_rows(&opened);
    let chapter_id = before[0].1;

    let err = save_segment_targets(
        Some(&opened),
        chapter_id,
        &[
            edit(before[0].0, "Cau nay HOP LE."),
            edit(before[1].0, "Cau nay cung hop le."),
            edit(9_999_999, "Cau nay khong thuoc Chuong nao."),
        ],
    )
    .expect_err("lo mang mot id la phai bi tu choi TRON");

    assert_eq!(err.code(), "segment.unknown_ids");
    assert_eq!(err.message_key(), MessageKey::SegmentUnknownIds);
    assert_eq!(err.params().get("count").map(String::as_str), Some("1"));
    assert!(
        !err.retryable(),
        "mot id la khong sua duoc bang cach thu lai"
    );

    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "HAI cau hop le trong lo cung KHONG duoc ghi — tu choi TRON, khong ghi mot phan"
    );

    drop(opened);
    cleanup(&root);
}

#[test]
fn a_segment_id_from_another_chapter_is_refused_and_never_crosses_over() {
    // `WHERE id = ?2 AND chapter_id = ?3` la nua thu hai cua phep kiem id. Khong co ve
    // `AND chapter_id`, mot id thuoc Chuong KHAC se duoc ghi vao — im lang, va lo tinh la
    // day nen khong phep kiem nao do.
    let root_a = temp_dir("flush-cross-a");
    let opened_a = create_work_from_text(&root_a, "Tac pham A", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham A that bai");
    let rows_a = read_all_segment_rows(&opened_a);
    let chapter_a = rows_a[0].1;

    // MOT Chuong thu hai trong CUNG `project.db`, bom bang SQL: Epic 1 tao dung mot Chuong
    // moi Tac pham, nen day la cach duy nhat dung duoc ca nay hom nay (Story 2.11 mang duong
    // san pham cho nhieu Chuong).
    opened_a
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "INSERT INTO chapter (ord, title, source_text, status, created_at, updated_at) \
                 SELECT 2, 'Chuong hai', 'Ba。Bon。', status, created_at, updated_at \
                 FROM chapter WHERE id = ?1",
                [chapter_a],
            )?;
            let other: i64 = tx.query_row("SELECT id FROM chapter WHERE ord = 2", [], |r| r.get(0))?;
            tx.execute(
                "INSERT INTO segment (chapter_id, ord, source_text, is_paragraph_end, created_at, updated_at) \
                 VALUES (?1, 1, 'Ba。', 0, strftime('%Y-%m-%dT%H:%M:%fZ','now'), \
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
                [other],
            )?;
            Ok(())
        })
        .expect("bom Chuong thu hai that bai");

    let all_before = read_all_segment_rows(&opened_a);
    let foreign = all_before
        .iter()
        .find(|r| r.1 != chapter_a)
        .expect("phai co mot segment thuoc Chuong khac");

    let err = save_segment_targets(
        Some(&opened_a),
        chapter_a,
        &[edit(foreign.0, "Ghi lan Chuong.")],
    )
    .expect_err("mot id thuoc Chuong khac phai bi tu choi");

    assert_eq!(err.code(), "segment.unknown_ids");
    assert_eq!(
        read_all_segment_rows(&opened_a),
        all_before,
        "khong hang nao duoc doi — ke ca hang cua Chuong kia"
    );

    drop(opened_a);
    cleanup(&root_a);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Code review 2026-08-14 — HAI LƯỚI CHO HAI KHE HỞ KHÔNG CỔNG NÀO BẮT ĐƯỢC
// ═════════════════════════════════════════════════════════════════════════════════

/// 🔴 **Một lô hỏng phải chết ở giao dịch MỘT, khi chưa một chữ ký nào bị hạ.**
///
/// `flush_segment_targets` chạy hai giao dịch nối tiếp: `unconfirm_edited_segments` commit
/// **trước**, `save_segment_targets` chạy **sau**. Trước lượt rà, phép kiểm *"lô phải ghi
/// đủ"* chỉ có ở giao dịch **thứ hai** — nên một lô mang một id lạ vẫn kịp hạ những câu hợp
/// lệ về `'draft'` rồi mới bị từ chối, và người dùng nhận một lỗi *"lô bị từ chối"* trong khi
/// một chữ ký thật đã âm thầm biến mất.
///
/// ⚠️ Ca này **không** trùng `a_batch_with_one_unknown_segment_id_is_refused_whole_and_writes_nothing`:
/// ca kia gọi thẳng `save_segment_targets` *(một giao dịch)* và so `target_text`; ca này đi
/// đường `flush_segment_targets` *(hai giao dịch)* và so `status`. Đúng chỗ lệch giữa hai hàm
/// là chỗ khuyết tật sống, nên nó cần một ca riêng.
#[test]
fn the_flush_path_refuses_an_unknown_id_before_it_lowers_a_single_signature() {
    let root = temp_dir("flush-unknown-id-no-lower");
    let opened = create_work_from_text(
        &root,
        "Ha truoc khi tu choi",
        "zh",
        "",
        "一。二。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let chapter_id = rows[0].1;
    let signed = rows[0].0;

    // Dung mot chu ky THAT, khong mot co gia: ghi van ban roi xac nhan.
    save_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(signed, "Ban dich da ky.")],
    )
    .expect("ghi van ban that bai");
    confirm_segment(Some(&opened), signed).expect("xac nhan that bai");

    let before = read_all_segment_rows(&opened);
    assert_eq!(
        read_state(&opened, signed),
        ("confirmed".to_owned(), 1),
        "tien de cua ca nay: segment PHAI dang o 'confirmed' voi dung mot version"
    );

    // Lo tron: mot id hop le DA KY mang van ban MOI (du ca ba dieu kien de bi ha), cong mot
    // id la. Truoc ban va, dong dau tien cua `flush_segment_targets` ha `signed` ve 'draft'
    // va COMMIT, roi giao dich hai moi tu choi.
    let err = flush_segment_targets(
        Some(&opened),
        chapter_id,
        &[
            edit(signed, "Ban dich vua sua, khac han ban da ky."),
            edit(9_999_999, "Cau nay khong thuoc Chuong nao."),
        ],
    )
    .expect_err("lo mang mot id la phai bi tu choi TRON");

    assert_eq!(err.code(), "segment.unknown_ids");
    assert_eq!(err.message_key(), MessageKey::SegmentUnknownIds);
    assert!(
        !err.retryable(),
        "mot id la khong sua duoc bang cach thu lai"
    );

    assert_eq!(
        read_state(&opened, signed),
        ("confirmed".to_owned(), 1),
        "🔴 CHU KY PHAI CON NGUYEN — mot lo bi tu choi khong duoc de lai mot byte nao, ke ca \
         mot lan ha trang thai o giao dich dau"
    );
    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "va khong mot cot nao khac bi cham"
    );

    drop(opened);
    cleanup(&root);
}

/// 🔴 **Quyết định #7 phải bắt cả câu chỉ có khoảng trắng, không riêng chuỗi rỗng.**
///
/// `str::is_empty()` một mình cho `"   "` đi lọt: nó **không** rỗng. Hậu quả đúng bằng hậu quả
/// của ca rỗng thật mà doc-comment của `SegmentNothingToConfirm` mô tả — một `SegmentVersion`
/// gần như trống vào lịch sử FR101, rồi một cặp TM có vế đích là khoảng trắng ở Epic 7, rồi
/// FR58 điền sẵn đúng khoảng trắng đó ở một Chương sau. Hỏng **vĩnh viễn**.
#[test]
fn a_target_of_only_whitespace_is_refused_exactly_like_an_empty_one() {
    let root = temp_dir("confirm-whitespace-only");
    let opened = create_work_from_text(&root, "Toan khoang trang", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let chapter_id = rows[0].1;
    let target = rows[0].0;

    // Ba hinh dang khoang trang, ca ba deu KHONG rong theo `str::is_empty()`.
    // `U+00A0` la ca that: contenteditable de lai no sau mot lan go phim cach o cuoi dong.
    for blank in ["   ", "\t\n ", "\u{00a0}\u{00a0}"] {
        save_segment_targets(Some(&opened), chapter_id, &[edit(target, blank)])
            .expect("ghi van ban that bai");

        let err = confirm_segment(Some(&opened), target)
            .expect_err("mot cau chi co khoang trang phai bi tu choi");

        assert_eq!(err.code(), "segment.nothing_to_confirm", "voi {blank:?}");
        assert_eq!(err.message_key(), MessageKey::SegmentNothingToConfirm);
        assert_eq!(
            err.params().get("segment_id").map(String::as_str),
            Some(target.to_string().as_str())
        );

        assert_eq!(
            read_state(&opened, target),
            ("draft".to_owned(), 0),
            "🔴 KHONG mot SegmentVersion nao duoc sinh cho {blank:?}, va trang thai o nguyen"
        );
    }

    drop(opened);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.6 · FR101 — đường ĐỌC lịch sử phiên bản
// ═════════════════════════════════════════════════════════════════════════════

/// 🔴 **AC1 — mới nhất trước, và giá trị phải ĐI THEO DỮ LIỆU THẬT.**
///
/// Ca này đi qua **chính lệnh đọc của sản phẩm**, đúng khuôn và đúng lý do của
/// `the_load_command_carries_the_status_column_over_the_wire`: Story 2.6 dựng một **struct mới
/// hoàn toàn** ([`SegmentVersionRow`]), tức cùng lớp rủi ro *"khai một đằng, `SELECT` một nẻo"*
/// ở một hình dạng khác. Một trường quên trong `SELECT` cho `undefined` phía webview và **không
/// một test frontend nào bắt được**, vì fixture vitest dựng struct bằng tay.
///
/// 🔴 Ba lượt ký cho **ba** hàng, và ca này khẳng định cả **thứ tự** lẫn **nội dung** — một
/// phép kiểm chỉ đếm số hàng sẽ xanh trên một danh sách sắp ngược.
#[test]
fn the_history_command_returns_every_version_newest_first_with_the_real_text() {
    let root = temp_dir("history-newest-first");
    let opened = create_work_from_text(&root, "Ba Ban", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let first = rows[0].0;
    let chapter_id = rows[0].1;

    // Ba luot ky, moi luot mot van ban khac.
    //
    // 🔴 Thu tu HAI HAM la duong THAT cua san pham, khong mot chi tiet cua ca nay. Chot AC13
    // cua `confirm_segment` tra `Ok(false)` khi ky lai mot cau DA o `'confirmed'`, va
    // `save_segment_targets` CO Y khong dung toi `status` (AD-31 hang 1: auto-save khong ky
    // va khong huy chu ky). Thu ha `'confirmed'` xuong `'draft'` la
    // `unconfirm_edited_segments`, va vo `wire::save_segment_targets` goi no TRUOC -- ha-roi-ghi,
    // vi ghi-roi-ha ma sap o giua thi van ban da doi trong khi segment van `'confirmed'`, tuc
    // khong lan xac nhan nao nua xay ra (ho (2) cua AD-31 §Prevents).
    // ⚠️ Ca nay vi the phai goi CA HAI, dung thu tu do. Mot ca chi goi `save_segment_targets`
    // roi `confirm_segment` se do -- va no do vi CHINH NO sai duong, khong vi san pham hong.
    for text in ["Ban mot.", "Ban hai.", "Ban ba."] {
        unconfirm_edited_segments(Some(&opened), chapter_id, &[edit(first, text)])
            .expect("ha trang thai that bai");
        save_segment_targets(Some(&opened), chapter_id, &[edit(first, text)])
            .expect("lo ghi that bai");
        confirm_segment(Some(&opened), first).expect("xac nhan that bai");
    }

    let history = read_segment_history(Some(&opened), first)
        .expect("doc lich su that bai")
        .versions;

    assert_eq!(
        history.len(),
        3,
        "ba luot ky tren ba van ban khac nhau phai cho DUNG ba phien ban"
    );

    let texts: Vec<&str> = history.iter().map(|v| v.target_text.as_str()).collect();
    assert_eq!(
        texts,
        vec!["Ban ba.", "Ban hai.", "Ban mot."],
        "AC1 doi MOI NHAT TRUOC. Mot danh sach sap nguoc van co ba hang va van di lot mot \
         phep kiem chi dem"
    );

    assert!(
        history.iter().all(|v| v.segment_id == first),
        "moi hang phai mang dung `segment_id` da hoi -- neu truong nay khong di theo du lieu \
         that thi mot hang cua segment KHAC se lot vao ma khong ai thay"
    );

    // `created_at` phai la ISO-8601 UTC co mili giay (AC5, ve luu).
    for v in &history {
        assert!(
            v.created_at.ends_with('Z') && v.created_at.contains('T') && v.created_at.len() == 24,
            "`created_at` phai la ISO-8601 UTC co mili giay (`YYYY-MM-DDTHH:MM:SS.sssZ`, 24 \
             ky tu) -- AC5. Doc duoc: {}",
            v.created_at
        );
    }

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **AC3 — một segment CHƯA TỪNG được xác nhận trả danh sách RỖNG, và cái rỗng đó phải
/// PHÂN BIỆT ĐƯỢC với "không tìm thấy".**
///
/// Đây là §*"Rỗng IM LẶNG bị cấm; rỗng CÓ LÝ DO thì không"* (`project-context.md:473`) ở đúng
/// hình dạng nguy hiểm nhất của nó: một `segment_id` **gõ sai** và một câu **chưa ai ký** cho
/// cùng một kết quả rỗng trong 0,01 ms, không lỗi nào ném ra, và triệu chứng là *"lịch sử không
/// hiện gì"*. Hai nhánh phải rẽ, và ca này là chỗ chứng minh chúng rẽ.
///
/// ⚠️ Vế **giao diện** của AC3 *(trạng thái rỗng phải nói ra cơ chế)* không thuộc ca này — nó
/// thuộc vitest. Tầng này chỉ chịu trách nhiệm làm cái rỗng **phân biệt được**.
#[test]
fn a_segment_never_confirmed_returns_an_empty_history_not_an_error_and_not_a_missing_segment() {
    let root = temp_dir("history-empty-vs-missing");
    let opened = create_work_from_text(&root, "Chua Ky", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let first = rows[0].0;
    let chapter_id = rows[0].1;

    // ① Segment CO THAT, chua tung ky ⇒ RONG, khong loi.
    let empty = read_segment_history(Some(&opened), first)
        .expect("mot segment chua tung ky KHONG duoc la mot loi -- day la rong CO LY DO")
        .versions;
    assert!(
        empty.is_empty(),
        "mot segment chua tung duoc xac nhan phai cho lich su RONG"
    );

    // ② Van con rong sau khi CHI GO ma khong ky -- AD-31 hang 1: auto-save KHONG tao phien ban.
    save_segment_targets(Some(&opened), chapter_id, &[edit(first, "Go ma chua ky.")])
        .expect("lo ghi that bai");
    let still_empty = read_segment_history(Some(&opened), first)
        .expect("doc lich su that bai")
        .versions;
    assert!(
        still_empty.is_empty(),
        "AD-31 hang 1: auto-save KHONG tao mot `SegmentVersion` nao. Neu ca nay do, mot luot \
         go dang sinh phien ban va FR101 se day ban sao sau mot gio go"
    );

    // ③ Segment KHONG ton tai ⇒ mot loi PHAN BIET DUOC, khong mot danh sach rong.
    let missing = read_segment_history(Some(&opened), 999_999);
    let err = missing.expect_err(
        "mot `segment_id` khong ton tai PHAI la mot loi -- neu no cung cho danh sach rong thi \
         mot id go sai va mot cau chua ai ky khong phan biet duoc, va do la RONG IM LANG",
    );
    assert_eq!(
        err.message_key(),
        MessageKey::SegmentNotFound,
        "phep tu choi phai la `segment.not_found`, phan biet duoc"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **AC4 — một segment ĐÃ VỀ HƯU vẫn tra được lịch sử, và đường ĐỌC KHÔNG từ chối nó.**
///
/// Ba lệnh **ghi** (`confirm_segment` · `set_segment_omitted` · `set_segment_paragraph_end`)
/// đều trả `MessageKey::SegmentRetired` khi `retired_at` khác `NULL`, và chúng **đúng** — ghi
/// lên một tombstone là sửa lịch sử. Lượt này đọc, nên nó phải đi ngược lại. Ca này tồn tại
/// để một lượt "cho nhất quán" ở story sau **đỏ** thay vì đi lọt.
///
/// ⚠️ Trạng thái về hưu dựng bằng **SQL trực tiếp** — đó là khuôn Story 2.5 đã dùng, và hôm
/// nay nó là đường **duy nhất**: `retired_at` là `None` cho mọi segment, `merge_segment` cho
/// **0 đường mã**, và Story 2.8 *(gộp/tách tường minh)* là `backlog`.
/// 🔴 Vế **bề mặt vào** vì thế **không** đối chứng được ở story này — AC4 đóng một nửa 🟡, ghi
/// nợ có chủ **Story 2.8**. Không tự chấm đạt.
#[test]
fn a_retired_segment_still_hands_back_its_full_history_because_reading_is_not_writing() {
    let root = temp_dir("history-retired");
    let opened = create_work_from_text(&root, "Ve Huu", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let first = rows[0].0;
    let chapter_id = rows[0].1;

    // Hai luot ky TRUOC khi cho no ve huu. Ha-roi-ghi-roi-ky, dung duong cua vo `wire`.
    for text in ["Ban mot.", "Ban hai."] {
        unconfirm_edited_segments(Some(&opened), chapter_id, &[edit(first, text)])
            .expect("ha trang thai that bai");
        save_segment_targets(Some(&opened), chapter_id, &[edit(first, text)])
            .expect("lo ghi that bai");
        confirm_segment(Some(&opened), first).expect("xac nhan that bai");
    }

    // Cho ve huu bang SQL truc tiep -- duong DUY NHAT hom nay.
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET retired_at = '2026-08-16T12:00:00.000Z' WHERE id = ?1",
                [first],
            )?;
            Ok(())
        })
        .expect("cho segment ve huu that bai");

    // Duong GHI tu choi -- day la doi chung, khong phai muc tieu cua ca nay.
    let write_refused = confirm_segment(Some(&opened), first);
    assert_eq!(
        write_refused
            .expect_err("mot lenh GHI phai tu choi mot segment da ve huu")
            .message_key(),
        MessageKey::SegmentRetired,
        "duong GHI phai tu choi -- neu ca nay do thi doi chung ben duoi khong con nghia gi"
    );

    // Va duong DOC thi KHONG.
    let history = read_segment_history(Some(&opened), first)
        .expect(
            "AC4: lich su cua mot segment DA VE HUU phai tra lai duoc. Mot phep tu choi o day la \
         mot luot chep hang rao cua ba lenh GHI sang mot duong DOC",
        )
        .versions;
    assert_eq!(
        history.len(),
        2,
        "lich su phai con DU hai phien ban -- ve huu la mot tombstone (AD-5), khong mot luot \
         xoa, va `segment_version` co y KHONG co `ON DELETE CASCADE`"
    );
    assert_eq!(
        history[0].target_text, "Ban hai.",
        "va no van sap moi nhat truoc"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Lịch sử của một segment KHÔNG được lẫn hàng của segment khác.**
///
/// Khuôn `a_segment_id_from_another_chapter_is_refused_and_never_crosses_over`. Mệnh đề mỏng
/// và đúng lý do đó nó cần một ca: mệnh đề `WHERE segment_id = ?1` là **một dòng**, và một
/// lượt sửa truy vấn sau này *(thêm một `JOIN`, đổi một tên cột)* làm nó rơi mà **không** ca
/// nào khác đỏ — cả ba ca trên đều chỉ dùng **một** segment.
#[test]
fn the_history_of_one_segment_never_carries_a_row_belonging_to_another() {
    let root = temp_dir("history-no-crossover");
    let opened = create_work_from_text(&root, "Hai Cau", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (first, second) = (rows[0].0, rows[1].0);
    let chapter_id = rows[0].1;

    // Cau MOT ky hai lan, cau HAI ky mot lan. Ha-roi-ghi-roi-ky, dung duong cua vo `wire`.
    for text in ["A mot.", "A hai."] {
        unconfirm_edited_segments(Some(&opened), chapter_id, &[edit(first, text)])
            .expect("ha trang thai that bai");
        save_segment_targets(Some(&opened), chapter_id, &[edit(first, text)])
            .expect("lo ghi that bai");
        confirm_segment(Some(&opened), first).expect("xac nhan that bai");
    }
    save_segment_targets(Some(&opened), chapter_id, &[edit(second, "B mot.")])
        .expect("lo ghi that bai");
    confirm_segment(Some(&opened), second).expect("xac nhan that bai");

    let a = read_segment_history(Some(&opened), first)
        .expect("doc lich su cau mot that bai")
        .versions;
    let b = read_segment_history(Some(&opened), second)
        .expect("doc lich su cau hai that bai")
        .versions;

    assert_eq!(a.len(), 2, "cau mot phai co dung hai phien ban");
    assert_eq!(b.len(), 1, "cau hai phai co dung mot phien ban");
    assert!(
        a.iter().all(|v| v.segment_id == first),
        "lich su cua cau mot mang mot hang cua cau khac"
    );
    assert_eq!(
        b[0].target_text, "B mot.",
        "lich su cua cau hai phai la van ban cua chinh no"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Hai phiên bản trùng ĐÚNG mili giây vẫn có một thứ tự TẤT ĐỊNH — và vế `id DESC` là
/// thứ mua được điều đó.**
///
/// ⚠️ **Đo 2026-08-16, và con số này là lý do ca tồn tại:** mười hai lượt ký liên tiếp trên
/// cùng một segment cho **11 mốc `created_at` khác nhau** — hai lượt rơi trúng cùng một mili
/// giây (`…55.856Z`). `strftime('%Y-%m-%dT%H:%M:%fZ','now')` chính xác tới mili giây, và một
/// lượt ký mất **~1 ms**, nên va chạm không phải một khả năng lý thuyết: nó xảy ra trong vòng
/// mười hai lượt.
///
/// 🔴 SQLite **không bảo đảm** thứ tự của các hàng bằng nhau ở cột sắp. ⇒ Thiếu vế `id DESC`,
/// thứ tự hiển thị của hai hàng đó là **không tất định** — đổi giữa hai lượt đọc, trên cùng
/// một dữ liệu, và AC1 *(mới nhất trước)* nói sai ở đúng cặp hàng đó.
///
/// ⚠️ Ca này dựng va chạm bằng **SQL trực tiếp** thay vì ký thật mười hai lượt. Cố ý: một ca
/// dựa vào việc đồng hồ *tình cờ* va chạm là một ca **chập chờn** — nó xanh giả ở đa số lượt
/// chạy và chỉ đỏ khi máy đủ nhanh. Đã đo: bốn ca đọc kia chạy **8/8 xanh** ngay cả khi vế
/// `id DESC` bị gỡ, tức chúng **không** canh mệnh đề này. Va chạm phải được **dựng**, không
/// được **chờ**.
#[test]
fn two_versions_sharing_a_millisecond_still_come_back_in_a_deterministic_order() {
    let root = temp_dir("history-same-ms");
    let opened = create_work_from_text(&root, "Trung Mili", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let first = rows[0].0;

    // Ba hang CUNG mot moc, id tang dan. `id` la AUTOINCREMENT nen no la thu tu ky THAT.
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            for (n, text) in ["som nhat", "giua", "muon nhat"].iter().enumerate() {
                tx.execute(
                    "INSERT INTO segment_version (segment_id, target_text, created_at, translation_origin) \
                     VALUES (?1, ?2, '2026-08-16T02:10:55.856Z', 'self')",
                    (first, format!("{text} ({n})")),
                )?;
            }
            Ok(())
        })
        .expect("bom ba hang trung moc that bai");

    let history = read_segment_history(Some(&opened), first)
        .expect("doc lich su that bai")
        .versions;

    let texts: Vec<&str> = history.iter().map(|v| v.target_text.as_str()).collect();
    assert_eq!(
        texts,
        vec!["muon nhat (2)", "giua (1)", "som nhat (0)"],
        "ba hang trung DUNG mot mili giay phai ra theo `id` GIAM DAN -- `id` la AUTOINCREMENT \
         nen no la thu tu ky that, va no la thu duy nhat go hoa duoc. Thieu ve `id DESC`, \
         SQLite khong bao dam thu tu cua cac hang bang nhau va AC1 noi sai o dung cap hang do"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.6 · AC2 — đường KHÔI PHỤC
// ═════════════════════════════════════════════════════════════════════════════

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

/// 🔴 **AC2 — khôi phục đặt lại `target_text` VÀ hạ `status` về `'draft'`, và lịch sử KHÔNG
/// dài thêm một hàng nào (Quyết định #1 đường (a)).**
///
/// Vế thứ hai là vế mang chữ ký. Mockup viết đậm *"Khôi phục là tạo phiên bản mới… đẩy nó lên
/// thành phiên bản thứ sáu"*, còn bảng Rule của AD-31 có đúng **sáu hàng và không hàng nào là
/// "khôi phục"**. Ice ký AD-31. ⇒ Ca này khoá mệnh đề đó lại: nếu một story sau thêm một
/// `INSERT` vào đường khôi phục *(tức hàng thứ bảy của AD-31)*, ca này **đỏ** và buộc lượt đó
/// đi qua thủ tục viết một `AD` mới thay vì một dòng mã tiện tay.
///
/// ⚠️ Lời hứa *"lịch sử chỉ dài thêm"* vẫn giữ — ca này khẳng định luôn nửa đó: **lượt xác
/// nhận kế tiếp** mới sinh hàng thứ tư, do hàng 2 của AD-31.
#[test]
fn restoring_rewrites_the_target_and_drops_the_status_without_growing_the_history() {
    let root = temp_dir("restore-basic");
    let opened = create_work_from_text(&root, "Khoi Phuc", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (id, chapter_id) = sign_repeatedly(&opened, &["Ban mot.", "Ban hai.", "Ban ba."]);

    let before = read_segment_history(Some(&opened), id)
        .expect("doc lich su that bai")
        .versions;
    assert_eq!(before.len(), 3, "ba luot ky phai cho ba phien ban");

    // Phien ban CU NHAT (`Ban mot.`) la hang cuoi cua danh sach moi-nhat-truoc.
    let oldest = before.last().expect("phai co mot phien ban cu nhat");
    assert_eq!(oldest.target_text, "Ban mot.");

    let outcome =
        restore_segment_version(Some(&opened), id, oldest.id, false).expect("khoi phuc that bai");

    assert!(outcome.restored, "luot nay PHAI ghi");
    assert!(
        !outcome.needs_confirmation,
        "van ban hien tai (`Ban ba.`) DA duoc ky nen no co ban sao trong `segment_version` \
         ⇒ khong co gi de mat ⇒ khong hoi lai"
    );
    assert_eq!(
        outcome.status, "draft",
        "AC2 noi thang: trang thai segment ve CHUA XAC NHAN"
    );

    // Doc lai tu DIA qua chinh lenh cua san pham.
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    let seg = loaded
        .segments
        .iter()
        .find(|s| s.id == id)
        .expect("khong thay segment vua khoi phuc");
    assert_eq!(
        seg.target_text, "Ban mot.",
        "van ban dich phai quay ve dung noi dung cua phien ban da chon"
    );
    assert_eq!(
        seg.status, "draft",
        "va trang thai tren DIA phai la `'draft'` -- mot `RestoreOutcome` noi `draft` trong \
         khi dia van `confirmed` la dung lop loi \"khai mot dang, ghi mot neo\""
    );

    // 🔴 Lich su KHONG dai them -- chu ky #1(a).
    let after = read_segment_history(Some(&opened), id)
        .expect("doc lai lich su that bai")
        .versions;
    assert_eq!(
        after.len(),
        3,
        "khoi phuc KHONG duoc `INSERT` mot hang `segment_version` nao (Quyet dinh #1 duong \
         (a), Ice ky 2026-08-16). Bang Rule cua AD-31 co dung SAU hang va khong hang nao la \
         \"khoi phuc\"; mot hang thu bay phai di qua thu tuc viet mot `AD` moi"
    );
    let stored = |rows: &[thoixao_lib::commands::segment::SegmentVersionRow]| {
        rows.iter()
            .map(|v| {
                (
                    v.id,
                    v.target_text.clone(),
                    v.created_at.clone(),
                    v.translation_origin.clone(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        stored(&after),
        stored(&before),
        "va khong hang cu nao bi dung toi -- \"lich su chi dai them, khong bao gio ngan di\""
    );

    // Va no dai them o LUOT XAC NHAN KE TIEP, dung nhu loi hua cua mockup -- chi muon mot nhip.
    confirm_segment(Some(&opened), id).expect("xac nhan lai that bai");
    let grown = read_segment_history(Some(&opened), id)
        .expect("doc lai lich su that bai")
        .versions;
    assert_eq!(
        grown.len(),
        4,
        "phien ban \"thu sau\" cua mockup sinh o luot XAC NHAN ke tiep, do hang 2 cua AD-31 -- \
         loi hua \"lich su chi dai them\" duoc giu, chi muon hon mot nhip"
    );
    assert_eq!(grown[0].target_text, "Ban mot.");
    let _ = chapter_id;

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Chốt chống mất bản nháp CHƯA TỪNG ĐƯỢC KÝ — chữ ký #2(a), và không AC nào nêu nó.**
///
/// Một hàng `segment_version` chỉ sinh ở **đúng một chỗ** (trong `confirm_segment`), nên văn
/// bản `'draft'` có nội dung mà chưa ai ký **không có một bản sao nào ở bất cứ đâu**. Khôi
/// phục lên nó xoá vĩnh viễn.
///
/// Ca này khẳng định **ba** mệnh đề, và mệnh đề giữa là mệnh đề đắt:
/// ① lượt gọi đầu (`force = false`) **giữ lại** lượt ghi và mang bản nháp đó ra;
/// ② **không một byte nào** đã được ghi — đĩa còn nguyên;
/// ③ lượt gọi thứ hai (`force = true`) ghi thật.
#[test]
fn restoring_over_an_unsigned_draft_holds_the_write_until_the_caller_confirms() {
    let root = temp_dir("restore-holds");
    let opened = create_work_from_text(&root, "Giu Lai", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (id, chapter_id) = sign_repeatedly(&opened, &["Ban da ky."]);

    // Go them mot ban nhap va KHONG ky -- day la van ban khong co ban sao nao.
    unconfirm_edited_segments(
        Some(&opened),
        chapter_id,
        &[edit(id, "Ban nhap chua ai ky.")],
    )
    .expect("ha trang thai that bai");
    save_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(id, "Ban nhap chua ai ky.")],
    )
    .expect("lo ghi that bai");

    let history = read_segment_history(Some(&opened), id)
        .expect("doc lich su that bai")
        .versions;
    assert_eq!(history.len(), 1, "chi mot luot ky ⇒ mot phien ban");
    let target = &history[0];

    // ① Luot goi dau: GIU LAI.
    let held = restore_segment_version(Some(&opened), id, target.id, false)
        .expect("mot luot giu lai KHONG phai mot loi -- no la mot ket qua");
    assert!(
        held.needs_confirmation,
        "van ban hien tai chua tung duoc ky va khac ban se khoi phuc ⇒ PHAI hoi lai. \
         Chu ky #2(a) cua Ice, 2026-08-16"
    );
    assert!(!held.restored, "va no KHONG duoc ghi mot byte nao");
    assert_eq!(
        held.unsigned_draft.as_deref(),
        Some("Ban nhap chua ai ky."),
        "ban nhap sap mat phai di ra ngoai de webview HIEN NO RA, khong chi noi \"co thu se mat\""
    );

    // ② Dia con NGUYEN.
    let untouched = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    let seg = untouched
        .segments
        .iter()
        .find(|s| s.id == id)
        .expect("khong thay segment");
    assert_eq!(
        seg.target_text, "Ban nhap chua ai ky.",
        "mot luot GIU LAI khong duoc dung toi mot byte nao cua dia"
    );

    // ③ Luot goi thu hai voi `force`: ghi that.
    let forced =
        restore_segment_version(Some(&opened), id, target.id, true).expect("khoi phuc that bai");
    assert!(forced.restored, "voi `force` thi no phai ghi");
    assert!(!forced.needs_confirmation);
    let after = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    assert_eq!(
        after
            .segments
            .iter()
            .find(|s| s.id == id)
            .expect("khong thay segment")
            .target_text,
        "Ban da ky."
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

#[test]
fn restoring_over_a_draft_that_is_only_whitespace_writes_without_asking() {
    let root = temp_dir("restore-blank");
    let opened = create_work_from_text(&root, "Xoa Trang", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let (id, chapter_id) = sign_repeatedly(&opened, &["Ban da ky."]);
    unconfirm_edited_segments(Some(&opened), chapter_id, &[edit(id, "\n")])
        .expect("ha trang thai that bai");
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "\n")]).expect("lo ghi that bai");
    let history = read_segment_history(Some(&opened), id)
        .expect("doc lich su that bai")
        .versions;

    let outcome = restore_segment_version(Some(&opened), id, history[0].id, false)
        .expect("khoi phuc that bai");

    assert!(
        !outcome.needs_confirmation,
        "o chi con xuong dong la chua dich"
    );
    assert!(outcome.restored);
    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Phép so là "văn bản này có bản sao không", KHÔNG một cờ `dirty` — hợp đồng phụ AD-31.**
///
/// Ca phân biệt hai cách: người dùng gõ một thứ khác rồi **hoàn tác về đúng một bản đã ký**.
/// - Cờ `dirty` nói *"đã sửa"* ⇒ hỏi lại ⇒ **hỏi thừa**, và một hộp thoại hỏi thừa là thứ làm
///   người dùng bấm "đồng ý" theo phản xạ, tức làm chốt thật mất tác dụng.
/// - Phép so văn bản nói *"cái sắp mất có bản sao trong `segment_version`"* ⇒ không hỏi.
///
/// ⚠️ Đây là mệnh đề mà `AND target_text <> ?3` của `unconfirm_edited_segments` đã khoá cho
/// đường xác nhận; ca này khoá nó cho đường khôi phục.
#[test]
fn text_that_still_has_a_copy_in_the_history_does_not_trigger_the_confirmation_hold() {
    let root = temp_dir("restore-has-copy");
    let opened = create_work_from_text(&root, "Co Ban Sao", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (id, chapter_id) = sign_repeatedly(&opened, &["Ban mot.", "Ban hai."]);

    // Nguoi dung go ve DUNG `Ban mot.` -- mot van ban DA tung duoc ky, tuc CO ban sao.
    unconfirm_edited_segments(Some(&opened), chapter_id, &[edit(id, "Ban mot.")])
        .expect("ha trang thai that bai");
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Ban mot.")])
        .expect("lo ghi that bai");

    let history = read_segment_history(Some(&opened), id)
        .expect("doc lich su that bai")
        .versions;
    let newest = &history[0];
    assert_eq!(newest.target_text, "Ban hai.");

    let outcome =
        restore_segment_version(Some(&opened), id, newest.id, false).expect("khoi phuc that bai");

    assert!(
        !outcome.needs_confirmation,
        "van ban hien tai (`Ban mot.`) CO mot ban sao trong `segment_version` ⇒ khong mat gi \
         ⇒ KHONG duoc hoi lai. Mot co `dirty` se hoi o day, va do la cho hai cach re nhau"
    );
    assert!(outcome.restored, "va no ghi thang");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Khôi phục về ĐÚNG nội dung đang có là VÔ HẠI: không ghi gì, và KHÔNG hạ chữ ký.**
///
/// Khuôn AC13 của `confirm_segment` *(ký lại một câu đã ký ⇒ `Ok(false)`, không hàng mới)*.
/// Vế **không hạ `status`** là vế quan trọng hơn: hạ một chữ ký mà không đổi lấy gì là huỷ
/// công của người dùng — họ phải ký lại một câu chưa hề đổi.
///
/// ⚠️ Và `restored = false` ở đây phải **phân biệt được** với `needs_confirmation = true`:
/// một cái là *"không có gì để làm"*, cái kia là *"đang chờ bạn"*.
#[test]
fn restoring_to_the_text_already_in_place_writes_nothing_and_keeps_the_signature() {
    let root = temp_dir("restore-noop");
    let opened = create_work_from_text(&root, "Vo Hai", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (id, _) = sign_repeatedly(&opened, &["Ban mot.", "Ban hai."]);

    // Segment dang o `confirmed` voi `Ban hai.`; phien ban moi nhat cung la `Ban hai.`
    let history = read_segment_history(Some(&opened), id)
        .expect("doc lich su that bai")
        .versions;
    let newest = &history[0];
    assert_eq!(newest.target_text, "Ban hai.");

    let outcome =
        restore_segment_version(Some(&opened), id, newest.id, false).expect("khoi phuc that bai");

    assert!(
        !outcome.restored,
        "khoi phuc ve dung noi dung dang co KHONG duoc ghi mot byte nao -- khuon AC13"
    );
    assert!(
        !outcome.needs_confirmation,
        "va no KHONG phai mot luot cho nguoi dung tra loi -- hai trang thai nay phai phan biet duoc"
    );
    assert_eq!(
        outcome.status, "confirmed",
        "🔴 chu ky cua nguoi dung PHAI duoc giu. Ha `confirmed` xuong `draft` vi ho bam khoi \
         phuc len chinh ban dang dung la huy cong ma khong doi lay gi -- ho phai ky lai mot \
         cau chua he doi"
    );

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    assert_eq!(
        loaded
            .segments
            .iter()
            .find(|s| s.id == id)
            .expect("khong thay segment")
            .status,
        "confirmed",
        "va tren DIA no cung phai con `confirmed`"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Một `version_id` THUỘC SEGMENT KHÁC bị từ chối, và KHÔNG ghi gì.**
///
/// Khuôn `a_segment_id_from_another_chapter_is_refused_and_never_crosses_over`. Nếu hàng rào
/// `AND segment_id = ?2` rơi, lượt khôi phục ghi văn bản của **câu khác** vào câu này — hỏng
/// âm thầm, và người dùng không có đường nào lần ra: cả hai đều là câu tiếng Việt hợp lệ.
#[test]
fn a_version_belonging_to_another_segment_is_refused_and_never_crosses_over() {
    let root = temp_dir("restore-crossover");
    let opened = create_work_from_text(&root, "Cheo Nhau", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (first, second) = (rows[0].0, rows[1].0);
    let chapter_id = rows[0].1;

    for (id, text) in [(first, "Cua cau MOT."), (second, "Cua cau HAI.")] {
        unconfirm_edited_segments(Some(&opened), chapter_id, &[edit(id, text)])
            .expect("ha trang thai that bai");
        save_segment_targets(Some(&opened), chapter_id, &[edit(id, text)])
            .expect("lo ghi that bai");
        confirm_segment(Some(&opened), id).expect("xac nhan that bai");
    }

    // Phien ban cua cau HAI, dem ap len cau MOT.
    let b_history = read_segment_history(Some(&opened), second)
        .expect("doc lich su that bai")
        .versions;
    let b_version = b_history[0].id;

    let refused = restore_segment_version(Some(&opened), first, b_version, false);
    let err = refused.expect_err(
        "mot `version_id` thuoc segment KHAC phai bi tu choi -- neu no di lot, luot khoi phuc \
         ghi van ban cua cau khac vao cau nay va khong ai lan ra duoc",
    );
    assert_eq!(
        err.message_key(),
        MessageKey::SegmentNotFound,
        "phep tu choi phai phan biet duoc"
    );

    // Va KHONG ghi gi.
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap lai segment that bai");
    assert_eq!(
        loaded
            .segments
            .iter()
            .find(|s| s.id == first)
            .expect("khong thay cau mot")
            .target_text,
        "Cua cau MOT.",
        "mot luot tu choi KHONG duoc dung toi mot byte nao"
    );

    // 🔴 Ke ca voi `force` -- `force` chi bo qua CHOT CHONG MAT BAN NHAP, no khong bo qua
    //    hang rao quyen so huu.
    let refused_forced = restore_segment_version(Some(&opened), first, b_version, true);
    assert!(
        refused_forced.is_err(),
        "`force` chi bo qua chot chong mat ban nhap (chu ky #2(a)). No KHONG duoc bo qua hang \
         rao \"phien ban phai thuoc segment nay\" -- gop hai thu do lam mot la bien mot loi \
         xac nhan cua nguoi dung thanh mot giay phep ghi bat ky dau"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Đường KHÔI PHỤC từ chối một segment đã về hưu — ngược với đường ĐỌC.**
///
/// Cặp đôi với `a_retired_segment_still_hands_back_its_full_history_because_reading_is_not_writing`.
/// Hai ca này nói **hai nửa của cùng một mệnh đề**, và chúng phải cùng tồn tại: một lượt
/// "cho nhất quán" ở story sau sẽ làm **một trong hai** đỏ, dù nó đi theo chiều nào.
#[test]
fn restoring_onto_a_retired_segment_is_refused_because_writing_is_not_reading() {
    let root = temp_dir("restore-retired");
    let opened = create_work_from_text(&root, "Ve Huu Ghi", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let (id, _) = sign_repeatedly(&opened, &["Ban mot.", "Ban hai."]);
    let history = read_segment_history(Some(&opened), id)
        .expect("doc lich su that bai")
        .versions;
    let oldest = history.last().expect("phai co phien ban cu nhat").id;

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET retired_at = '2026-08-16T12:00:00.000Z' WHERE id = ?1",
                [id],
            )?;
            Ok(())
        })
        .expect("cho segment ve huu that bai");

    let refused = restore_segment_version(Some(&opened), id, oldest, false);
    assert_eq!(
        refused
            .expect_err("khoi phuc len mot tombstone phai bi tu choi")
            .message_key(),
        MessageKey::SegmentRetired,
        "duong KHOI PHUC GHI, nen no tu choi mot segment da ve huu (AD-5). Duong DOC thi \
         nguoc lai -- xem ca `a_retired_segment_still_hands_back_its_full_history_...`"
    );

    // Va lich su van doc duoc -- hai nua cua cung mot menh de, khang dinh canh nhau.
    let still = read_segment_history(Some(&opened), id)
        .expect("AC4: doc van phai duoc")
        .versions;
    assert_eq!(still.len(), 2);

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// `restore_segment_version` trên một hàng do GỘP sinh ra, khi cả hai câu nguồn đều CHƯA XÁC
/// NHẬN và `target_text` rỗng (`regroup::merge`/`split_at` đã lọc mảnh rỗng từ trước, nên
/// khuôn này không phải mã sản phẩm mới): một hàng gộp từ hai câu chưa từng ký không mang
/// một hàng `segment_version` nào — không phương án khôi phục nào để chọn.
///
/// Không sửa mã sản phẩm: `regroup::merge`'s bộ lọc mảnh rỗng và miễn trừ
/// `!current_text.is_empty()` ở `restore_segment_version` đều ĐÃ ĐÚNG (xem doc-comment hàm
/// đó) — ca này chỉ ghi lại hành vi THẬT hôm nay.
#[test]
fn restoring_a_row_born_from_merging_two_unsigned_empty_segments_finds_no_version_to_restore() {
    let root = temp_dir("restore-merge-empty");
    let opened = create_work_from_text(&root, "Gop Rong Chua Ky", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows_before = read_all_segment_rows(&opened);
    assert_eq!(
        rows_before.len(),
        2,
        "tien de: hai cau nguon, CHUA cau nao xac nhan"
    );
    for row in &rows_before {
        assert_eq!(
            row.8, "",
            "tien de: target_text rong -- chua ai dich cau nao"
        );
        assert_eq!(row.9, "draft", "tien de: chua cau nao xac nhan");
    }
    let second_id = rows_before[1].0;

    let out = merge_segments(Some(&opened), second_id).expect("gop hai cau chua ky that bai");
    assert_eq!(
        out.new_segments.len(),
        1,
        "mot luot gop sinh dung MOT hang moi"
    );
    let merged_id = out.new_segments[0].id;
    assert_eq!(
        out.new_segments[0].target_text, "",
        "hai ve rong ghep lai van la rong -- khong mot ky tu nao tu dau ra"
    );

    // Menh de THAT can khoa: khong mot hang `segment_version` nao ton tai cho hang moi nay.
    let version_count: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM segment_version WHERE segment_id = ?1",
                [merged_id],
                |r| r.get(0),
            )
        })
        .expect("dem hang segment_version that bai");
    assert_eq!(
        version_count, 0,
        "hai cau nguon chua tung duoc ky ⇒ hang gop ra doi tu chung KHONG the mang mot ban \
         sao nao trong segment_version -- `segment_version` chi sinh o DUNG mot cho, ben trong \
         `confirm_segment`, sau chot AC13"
    );

    // Khong mot `version_id` nao THUOC hang nay -- moi lan goi deu roi vao nhanh
    // `VersionNotOfThisSegment`, tai dung `segment.not_found` (xem doc-comment cua ham).
    let refused = restore_segment_version(Some(&opened), merged_id, 999_999, false);
    assert_eq!(
        refused
            .expect_err("khoi phuc len mot version khong ton tai phai bi tu choi")
            .code(),
        "segment.not_found",
        "khong mot phien ban nao THUOC hang gop rong nay -- moi `version_id` deu la mot phien \
         ban KHONG THUOC segment nay, kha nang duy nhat khi 0 hang segment_version ton tai"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.7 — XUẤT XỨ BẢN DỊCH CẤP SEGMENT (FR117 · AD-31 · AD-47)
// ═════════════════════════════════════════════════════════════════════════════
//
// ⚠️ **Vì sao mọi ca dưới đây sống ở đường Rust, không ở vitest** — bảng §Testing của story:
// phép phân xử xuất xứ là một **quy tắc nghiệp vụ** (AD-1) và nó chạy trong một **giao dịch**.
// `happy-dom` không có giao dịch nào để quan sát, và một fixture chép tay ở vitest luôn có sẵn
// mọi trường — đúng lớp lỗi đã cho 74/74 xanh trên một sản phẩm hỏng ở Story 2.5.
//
// 🔴 **Tham số thứ ba của `confirm_segment` là MỐC, và ở mọi ca cũ nó là `""`** — đó là sự
// thật của các fixture đó chứ không một giá trị mồi: `create_work_from_text` tách segment từ
// văn bản **nguồn**, nên bản dịch lúc nạp là chuỗi rỗng.

/// Xuất xứ đang nằm trên đĩa của một segment.
fn read_origin(open: &thoixao_lib::commands::project::OpenWork, id: i64) -> String {
    open.store
        .read(move |conn| {
            conn.query_row(
                "SELECT translation_origin FROM segment WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
        })
        .expect("doc xuat xu that bai")
}

/// 🔴 **Danh mục xuất xứ là ĐÓNG — AD-47 ⑥.**
///
/// Đây là **cổng** của một lượt nới đặc tả, không một phép kiểm hình thức. AD-47 ⑥ đặt hai
/// điều kiện cho mọi giá trị thêm vào: nó phải khai nó rơi về vế nào của **trục nhị phân
/// FR118**, và vì tập giá trị nằm trên **đĩa người dùng** nên lượt nới là **một bước di trú
/// nữa**. Cả hai điều kiện đó là công việc của một `AD`, không của một dòng mã — nên một giá
/// trị thứ năm lặng lẽ thêm vào phải làm một thứ gì đó **đỏ**, và đây là thứ đó.
///
/// Chạy đỏ-rồi-xanh: thêm một phần tử vào `TRANSLATION_ORIGINS`, ca này phải ĐỎ.
#[test]
fn the_translation_origin_catalogue_matches_ad_47_row_by_row() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGINS;

    assert_eq!(
        TRANSLATION_ORIGINS.len(),
        4,
        "danh muc xuat xu phai co DUNG BON phan tu -- ba gia tri cua FR117 cong `''` \
         (chua co ban dich). Mot gia tri thu nam la mot luot NOI FR117: no doi mot `AD` moi \
         VA mot buoc di tru (AD-47 ⑥), khong mot dong ma"
    );
    assert_eq!(
        TRANSLATION_ORIGINS,
        ["", "self", "other", "bilingual_import"],
        "bon gia tri tren DIA, nguyen van. Doi mot cai ten o day la doi du lieu cua moi \
         `.atproj` da ton tai -- tuc mot buoc di tru, khong mot luot doi ten"
    );
}

/// 🔴 **Câu `UPDATE` backfill của bước 11 chép nguyên văn một hằng — và bản sao đó có lưới.**
///
/// `Migration::sql` là `&'static str` và `concat!` chỉ nhận **literal**, nên `'self'` trong
/// [`SEGMENT_TRANSLATION_ORIGIN_DDL`] **không** trỏ về được `TRANSLATION_ORIGIN_SELF`. Bản sao
/// là bắt buộc; thứ **không** bắt buộc là để nó trôi. Đổi hằng mà quên câu SQL cho ra một cột
/// mang hai từ vựng cho cùng một khái niệm, và mọi hàng backfill sẽ rơi ra ngoài danh mục đóng
/// **mà không ca nào khác đỏ** — `is_omitted`/`status` không có lớp lỗi này vì DDL của chúng
/// không nhắc tới giá trị nào ngoài `DEFAULT`.
///
/// Chạy đỏ-rồi-xanh: đổi `TRANSLATION_ORIGIN_SELF` thành `"mine"`, ca này phải ĐỎ.
#[test]
fn the_backfill_literal_matches_the_origin_constant_it_copies() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_SELF;
    use thoixao_lib::core::store::SEGMENT_TRANSLATION_ORIGIN_DDL;

    let expected = format!("translation_origin = '{TRANSLATION_ORIGIN_SELF}'");
    assert!(
        SEGMENT_TRANSLATION_ORIGIN_DDL.contains(&expected),
        "cau backfill cua buoc 11 phai chep DUNG `TRANSLATION_ORIGIN_SELF`. Doc duoc: {SEGMENT_TRANSLATION_ORIGIN_DDL}"
    );
}

/// **AC1 — gõ bản dịch rồi xác nhận ⇒ *tôi dịch*.**
#[test]
fn confirming_text_the_user_typed_records_it_as_their_own() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_SELF;

    let root = temp_dir("origin-typed");
    let opened = create_work_from_text(&root, "Go moi", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    // Truoc luot go: chua co ban dich ⇒ chua co xuat xu nao.
    assert_eq!(
        read_origin(&opened, id),
        "",
        "mot segment vua tach ra tu van ban NGUON chua co ban dich, nen no chua co xuat xu"
    );

    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Chu cua toi.")])
        .expect("lo ghi that bai");
    // Moc xuat xu la chuoi rong -- day la mot Chuong vua nhap.
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_SELF,
        "van ban KHAC moc luc nap ⇒ chu cua nguoi dung ⇒ `self` (FR117 hang 1)"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **AC2 — sửa một câu đến từ nơi khác rồi xác nhận ⇒ *tôi dịch*.**
///
/// ⚠️ Fixture dựng bằng **SQL trực tiếp**, và đó là một quyết định có tiền lệ *(chữ ký #8(a)
/// của Story 2.6 cho `retired_at`)*: hôm nay **không đường sản phẩm nào** sinh ra một xuất xứ
/// khác mặc định — FR115 là Epic 6, FR58 là Epic 7, AI là Epic 4, FR94 là Epic 8. Một ca đợi
/// đường sản phẩm là một ca không chạy được cho tới Epic 6.
#[test]
fn confirming_an_edit_of_a_sentence_that_came_from_elsewhere_claims_it_as_their_own() {
    use thoixao_lib::commands::segment::{TRANSLATION_ORIGIN_OTHER, TRANSLATION_ORIGIN_SELF};

    let root = temp_dir("origin-edited");
    let opened = create_work_from_text(&root, "Sua lai", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    // Mot cau "san co": van ban VA xuat xu do mot co che khac dat vao (AD-47 ①(a)+(b)).
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                ("Nguoi khac dich.", TRANSLATION_ORIGIN_OTHER, id),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");

    // Nguoi dung SUA no roi xac nhan. Moc la van ban luc nap.
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Toi sua lai roi.")])
        .expect("lo ghi that bai");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_SELF,
        "cau SAU KHI SUA la chu cua nguoi dung -- FR117 hang 2, nguyen van"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **AC3 — duyệt NGUYÊN VĂN một câu sẵn có ⇒ giữ nguyên xuất xứ lúc nạp.**
///
/// 🔴 Đây là ca mà **hình dạng lược đồ** được nghiệm thu, không chỉ phép phân xử: nó đọc một
/// xuất xứ **lúc nạp**, tức trước bất kỳ lượt xác nhận nào — và đó chính là phép đo đã bác
/// đường (c) của Quyết định #1 *(một segment chưa từng ký có **0** hàng `segment_version`, nên
/// một cột chỉ ở bảng đó không biểu diễn được AC này)*.
#[test]
fn reviewing_a_sentence_word_for_word_keeps_the_baseline_origin() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_BILINGUAL_IMPORT;

    let root = temp_dir("origin-kept");
    let opened = create_work_from_text(&root, "Duyet nguyen van", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let id = read_all_segment_rows(&opened)[0].0;

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                (
                    "Nhap tu tai lieu song ngu.",
                    TRANSLATION_ORIGIN_BILINGUAL_IMPORT,
                    id,
                ),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");

    // Khong mot lan `save_segment_targets` nao: nguoi dung KHONG go mot ky tu.
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_BILINGUAL_IMPORT,
        "y het moc ⇒ GIU NGUYEN xuat xu nap vao (AD-31 bang xuat xu, hang 2). Ghi `self` o \
         day la khai chu cua nguoi dung cho mot cau ho khong go -- dung lop hong ma FR117 \
         ton tai de chong"
    );
    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **AC5 — gõ rồi HOÀN TÁC về đúng nguyên trạng ⇒ coi như không sửa.**
///
/// 🔴 Đây là ca phân biệt **phép so văn bản** với một **cờ dirty**, tức chính hợp đồng phụ của
/// AD-31. Và nó là ca mà Quyết định #2 đường *"Rust tự so với đĩa"* **bị bác**: đĩa bị ghi đè
/// dần theo từng lượt flush, nên hai lượt `save_segment_targets` dưới đây đều thấy *"khác"* ở
/// thời điểm chúng chạy — chỉ mốc **lúc nạp** mới trả lời đúng.
#[test]
fn typing_and_undoing_back_to_the_mark_counts_as_untouched() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_OTHER;

    let root = temp_dir("origin-undo");
    let opened = create_work_from_text(&root, "Hoan tac", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                ("Ban goc.", TRANSLATION_ORIGIN_OTHER, id),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");

    // Go them, roi hoan tac ve dung nguyen trang. Ca hai luot deu di qua dia.
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Ban goc. Them chu.")])
        .expect("luot flush thu nhat that bai");
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Ban goc.")])
        .expect("luot flush thu hai that bai");

    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_OTHER,
        "go roi hoan tac ve nguyen trang ⇒ van ban Y HET moc ⇒ KHONG sua. Mot co dirty se noi \
         `da sua` o day, va no sai -- AD-31 §Hop dong phu goi ten dung ca nay"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔵 **Code review 2026-08-16 — một `U+00A0` do `contenteditable` để lại KHÔNG phải một lượt
/// sửa.** Chữ ký thứ **mười** của Ice.
///
/// 🔴 Ca này canh đúng nửa mà lượt rà tìm ra là còn hở: nhánh ② của `confirm_segment` đã được
/// một lượt code review TRƯỚC (2026-08-14) đổi từ `is_empty()` sang `trim().is_empty()` vì
/// `contenteditable` để lại ký tự vô hình — nhưng nhánh ④ *(phép so mốc)* vẫn so `String` THÔ,
/// nên cùng một ký tự vô hình đó làm một câu người dùng **chỉ duyệt** mang nhãn *tôi dịch*.
///
/// ⚠️ **Vì sao fixture phải dùng `TRANSLATION_ORIGIN_OTHER`, ghi ra vì đây là chỗ ca này rất
/// dễ thành một ca XANH GIẢ:** với `''` hay `'self'` — hai giá trị **duy nhất** một `.atproj`
/// thật mang hôm nay — hai nhánh của phép phân xử cho **cùng** kết quả `self`, nên ca sẽ xanh
/// bất kể có `trim()` hay không. Chỉ một xuất xứ **phi-`self`** mới phân biệt được hai nhánh.
/// ⇒ Ca này đo một đường **chưa tới được trên sản phẩm**, và nó có mặt vì Epic 4/6/7/8 sẽ mở
/// đường đó ra — đúng vai *"lớp chặn đặt TRƯỚC"* mà doc-comment ở chỗ dùng đã ghi.
///
/// Chạy đỏ-rồi-xanh: bỏ `.trim()` ở một trong hai vế của `segment.rs`, ca này phải ĐỎ.
#[test]
fn a_stray_invisible_space_is_not_an_edit() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_OTHER;

    let root = temp_dir("origin-nbsp");
    let opened = create_work_from_text(
        &root,
        "Khoang trang vo hinh",
        "zh",
        "",
        "一。二。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                ("Ban goc.", TRANSLATION_ORIGIN_OTHER, id),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");

    // `U+00A0` (NO-BREAK SPACE) cuoi dong + mot khoang trang thuong. Day la thu `contenteditable`
    // de lai khi tieu diem ra vao mot o, KHONG phai thu nguoi dung go.
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Ban goc.\u{00A0} ")])
        .expect("luot flush that bai");

    // Moc van la ban LUC NAP, khong mang ky tu vo hinh nao.
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_OTHER,
        "mot `U+00A0` do contenteditable de lai KHONG phai mot luot sua. So THO o day gan nhan \
         `self` cho mot cau nguoi dung chi DUYET, va nhan sai do di vinh vien vao kho TM cua \
         Epic 7 -- `str::trim()` cat theo `char::is_whitespace` cua Unicode nen no phu `U+00A0`"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// An NFC-composed `baseline_target_text` and an NFD-equivalent `target_text` render as the
/// same string but differ byte-for-byte. The arbitration normalizes both sides before
/// comparing, so this must not flip the origin to `self`.
///
/// Red-then-green: replace `.nfc().collect()` with a plain `.trim()` on either side in
/// `segment.rs`, this case must go red.
#[test]
fn text_that_differs_only_by_unicode_normalization_form_keeps_the_baseline_origin() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_OTHER;

    let root = temp_dir("origin-nfc-nfd");
    let opened = create_work_from_text(&root, "Chuan hoa Unicode", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, _chapter_id) = (rows[0].0, rows[0].1);

    // "café" — NFD form: "e" followed by a combining acute accent (U+0301), not the
    // single precomposed "é" (U+00E9).
    let target_nfd = "cafe\u{0301}.";
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                (target_nfd, TRANSLATION_ORIGIN_OTHER, id),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");

    // The baseline holds the same string NFC-composed: the precomposed "é" (U+00E9).
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET baseline_target_text = ?1 WHERE id = ?2",
                ("café.", id),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_OTHER,
        "NFC-composed baseline and an NFD-equivalent target_text are the same text \
         on screen; a byte-for-byte compare would wrongly flip this to `self`"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **AC6 — xác nhận lại một câu ĐÃ ký không ghi một byte nào, kể cả xuất xứ.**
///
/// Nhánh ③ của `confirm_segment` (AC13 của Story 2.5) trả về **trước** nhánh chuyển tiếp, nên
/// mệnh đề *"ghi cùng lúc với chuyển tiếp, không ở chỗ nào khác"* phải đúng cả khi chỗ gọi
/// truyền một mốc **sai**.
#[test]
fn re_confirming_an_already_signed_segment_leaves_the_origin_alone() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_OTHER;

    let root = temp_dir("origin-noop");
    let opened = create_work_from_text(&root, "Ky lai", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let id = read_all_segment_rows(&opened)[0].0;

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                ("Cua nguoi khac.", TRANSLATION_ORIGIN_OTHER, id),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");

    confirm_segment(Some(&opened), id).expect("luot ky dau that bai");
    assert_eq!(read_origin(&opened, id), TRANSLATION_ORIGIN_OTHER);

    // Luot thu hai, VA voi mot moc sai han. Nhanh ③ phai chan no truoc khi toi phep phan xu --
    // xuat xu lucnap cung sai han o day, va no PHAI vo hai vi luot nay khong toi duoc phep
    // phan xu.
    let again = confirm_segment(Some(&opened), id).expect("xac nhan lai PHAI vo hai");
    assert!(
        !again.version_created,
        "luot thu hai KHONG duoc la mot chuyen tiep"
    );
    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_OTHER,
        "AC6: xuat xu ghi DUNG tai chuyen tiep. Khong co chuyen tiep ⇒ khong mot byte nao doi, \
         KE CA khi cho goi truyen mot moc sai"
    );
    assert_eq!(read_state(&opened, id), ("confirmed".to_owned(), 1));

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// **Ký → sửa → ký lại → sửa về đúng văn bản mốc → ký lần nữa.** Mốc nằm trên `segment` và
/// lượt xác nhận không bao giờ ghi nó, nên lượt ký thứ ba vẫn thấy xuất xứ nhập song ngữ, không
/// phải `self` mà lượt ký thứ hai vừa ghi xuống `translation_origin`.
#[test]
fn re_signing_after_an_edit_and_an_undo_uses_the_baseline_origin() {
    use thoixao_lib::commands::segment::{
        TRANSLATION_ORIGIN_BILINGUAL_IMPORT, TRANSLATION_ORIGIN_SELF,
    };

    let root = temp_dir("origin-wire-round-trip");
    let opened = create_work_from_text(&root, "Vong tron qua day", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                (
                    "Nhap tu tai lieu song ngu.",
                    TRANSLATION_ORIGIN_BILINGUAL_IMPORT,
                    id,
                ),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");

    let text_at_baseline = "Nhap tu tai lieu song ngu.";

    // Ký lần một — văn bản y hệt mốc, xuất xứ GIỮ NGUYÊN.
    confirm_segment(Some(&opened), id).expect("luot ky dau that bai");
    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_BILINGUAL_IMPORT
    );

    // Sửa. `flush_segment_targets` -- ĐÚNG đường sản phẩm (`unconfirm_edited_segments` rồi
    // `save_segment_targets`), không `save_segment_targets` trần: câu vừa ký cần hạ về
    // `'draft'` trước khi một lượt ký thứ hai có gì để chuyển tiếp.
    flush_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(id, "Nhap tu tai lieu song ngu. Them chu.")],
    )
    .expect("luot flush thu nhat that bai");

    // Ký lần hai — văn bản KHÁC mốc ⇒ nhánh `self`.
    confirm_segment(Some(&opened), id).expect("luot ky hai that bai");
    assert_eq!(read_origin(&opened, id), TRANSLATION_ORIGIN_SELF);

    // Sửa VỀ ĐÚNG văn bản mốc.
    flush_segment_targets(Some(&opened), chapter_id, &[edit(id, text_at_baseline)])
        .expect("luot flush thu hai that bai");

    // Ký lần ba — đĩa giờ mang `self` ở `translation_origin`, nhưng mốc không bị lượt ký chạm.
    confirm_segment(Some(&opened), id).expect("luot ky ba that bai");
    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_BILINGUAL_IMPORT,
        "van ban lai y het moc ⇒ GIU xuat xu cua moc, khong phai xuat xu `self` ma luot ky hai \
         vua ghi vao `translation_origin`"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **MỘT CÂU ĐÃ KÝ KHÔNG BAO GIỜ ĐƯỢC MANG NHÃN *"chưa có bản dịch"*.**
///
/// ⚠️ **Không AC nào của story nêu ca này, và nó là ca THƯỜNG NHẬT** — tìm ra lúc đọc lại
/// đường ghi, không lúc thi hành đặc tả. Kịch bản, từng bước, mọi bước đều có thật hôm nay:
/// người dùng gõ bản dịch → flush ghi xuống đĩa → **đóng Tác phẩm mà chưa xác nhận** → mở lại.
/// Lúc này mốc lúc nạp **bằng** văn bản trên đĩa *(cả hai là thứ vừa flush)*, còn
/// `translation_origin` vẫn `''`: bước di trú 11 chỉ backfill các hàng `confirmed`, và flush
/// **không** đụng cột này *(AD-47 ① nói rõ flush không phải một lượt ghi không-phải-người-dùng
/// — nó chở đúng bộ đệm gõ)*. ⇒ Xác nhận mà không sửa đi vào nhánh *"y hệt mốc"*.
///
/// Không có nhánh sửa sentinel, kết quả là một hàng **tự mâu thuẫn**: `status = 'confirmed'`
/// với `target_text` có chữ, mà xuất xứ nói *"chưa có bản dịch"*. Và nó hỏng **im lặng** —
/// không cổng nào đỏ, cho tới khi Epic 7 đọc cột đó để gắn nhãn một cặp TM.
///
/// Chạy đỏ-rồi-xanh: gỡ `|| translation_origin.is_empty()` khỏi `confirm_segment`, ca này ĐỎ.
#[test]
fn a_signed_sentence_can_never_be_left_claiming_it_has_no_translation() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_SELF;

    let root = temp_dir("origin-sentinel");
    let opened = create_work_from_text(&root, "Ban nhap chua ky", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");

    let rows = read_all_segment_rows(&opened);
    let (id, chapter_id) = (rows[0].0, rows[0].1);

    // Phien MOT: go, flush, dong Tac pham ma KHONG xac nhan.
    save_segment_targets(Some(&opened), chapter_id, &[edit(id, "Ban nhap cua toi.")])
        .expect("lo ghi that bai");
    assert_eq!(
        read_origin(&opened, id),
        "",
        "flush KHONG dat xuat xu -- no cho bo dem go, khong phai mot luot ghi \
         khong-phai-nguoi-dung (AD-47 ①)"
    );

    // Phien HAI: moc xuat xu rong, van ban tren dia la cua bo dem go. Xac nhan ma khong sua mot ky tu.
    confirm_segment(Some(&opened), id).expect("xac nhan that bai");

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_SELF,
        "mot cau CO ban dich ma xuat xu rong nghia la KHONG luot ghi khong-phai-nguoi-dung \
         nao dat van ban do (AD-47 ①(b) doi hai thu di cung mot thao tac) ⇒ no den tu bo dem \
         go ⇒ `self`. Giu `''` o day la de lai mot hang tu mau thuan tren dia nguoi dung"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **`insert_segments` set cột mới TƯỜNG MINH — bài học 2.5d, cột thứ hai liên tiếp.**
///
/// ⚠️ Ca này **xanh cả khi bỏ `?6`** khỏi câu `INSERT` hôm nay, vì giá trị đúng trùng với
/// `DEFAULT ''`. Nó vẫn đáng tồn tại, và lý do phải nói ra chứ không giả vờ: nó khoá **mệnh
/// đề** *"một Chương vừa nhập chưa có xuất xứ"*, thứ mà Epic 6 (FR115) sắp phá — lúc đường
/// nhập song ngữ ra đời, `DEFAULT` thôi là giá trị đúng, và ca này là chỗ lượt đổi đó phải đi
/// qua thay vì trôi.
/// 🔵 **SỬA 2026-09-11 (Story 6.16) — dự đoán đã xảy ra, mệnh đề THU HẸP còn đường KHÔNG song
/// ngữ.** `create_work_from_text` (đường `AlreadyText`/prose) ở ca này đi qua ĐÚNG
/// `insert_segments` — không đổi, vẫn `DEFAULT ''`. Đường mới, `PipelineShape::Bilingual`, đi
/// qua một hàm RIÊNG (`commands::segment::insert_bilingual_segments`, `bilingual_import_contract.rs`
/// đối chứng), không chạm câu `INSERT` mà ca này canh — "một Chương vừa nhập chưa có xuất xứ"
/// vẫn đúng NGUYÊN VĂN, chỉ còn đọc là "…trên đường không song ngữ".
#[test]
fn a_freshly_imported_chapter_starts_with_no_translation_origin() {
    let root = temp_dir("origin-import");
    let opened = create_work_from_text(&root, "Nhap moi", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham that bai");

    let pair_origins: Vec<String> = read_all_segment_rows(&opened)
        .iter()
        .map(|r| r.12.clone())
        .collect();

    assert_eq!(
        pair_origins,
        vec!["".to_owned(), "".to_owned(), "".to_owned()],
        "mot Chuong vua nhap chua co ban dich nao, nen chua cau nao co xuat xu"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// 🔴 **Bước 11 backfill theo HÀNG — `confirmed` ⇒ *tôi dịch*, phần còn lại giữ `''`.**
///
/// Khuôn `a_project_database_at_version_eight_backfills_the_target_flag_...` (bước 9), và
/// mệnh đề cùng hạng: một bước DDL+DML phải nghiệm thu được **cả hai vế**, không chỉ vế cột
/// đã có mặt.
///
/// ⚠️ Fixture dựng bằng các bước **THẬT** của `PROJECT_MIGRATIONS`, không chép tay DDL — một
/// fixture chép tay trôi khỏi hằng thật ở đúng story mà hằng thật đổi.
#[test]
fn a_project_database_at_version_ten_backfills_the_origin_only_for_signed_rows() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_SELF;

    let dir = temp_dir("v10-backfills-origin");
    let db = dir.join("project.db");

    // Fixture o phien ban 10: muoi buoc THAT tru buoc cuoi.
    static THROUGH_TEN: [Migration; 9] = [
        PROJECT_MIGRATIONS[0],
        PROJECT_MIGRATIONS[1],
        PROJECT_MIGRATIONS[2],
        PROJECT_MIGRATIONS[3],
        PROJECT_MIGRATIONS[4],
        PROJECT_MIGRATIONS[5],
        PROJECT_MIGRATIONS[6],
        PROJECT_MIGRATIONS[7],
        PROJECT_MIGRATIONS[8],
    ];

    let old = Store::open(StoreSpec {
        migrations: &THROUGH_TEN,
        ..StoreSpec::project(db.clone())
    })
    .expect("dung fixture o phien ban 10");
    assert_eq!(
        old.schema_version(),
        10,
        "fixture phai dung o 10 -- neu no da la 11 thi ca nay khong do gi ca"
    );

    // Bon hang THAT, phu ca bon to hop cua (status, target_text).
    old.write(|tx: &Transaction<'_>| {
        for (id, ord, target, status) in [
            (1_i64, 1_i64, "Da ky, co chu.", "confirmed"),
            (2, 2, "Ban nhap, chua ky.", "draft"),
            (3, 3, "", "draft"),
            (4, 4, "Da ky, cau thu hai.", "confirmed"),
        ] {
            tx.execute(
                "INSERT INTO segment (id, chapter_id, ord, source_text, is_paragraph_end, \
                 target_text, status, created_at, updated_at) \
                 VALUES (?1, 1, ?2, 'nguon', 0, ?3, ?4, 'x', 'x')",
                (id, ord, target, status),
            )?;
        }
        Ok(())
    })
    .expect("bom bon hang segment vao fixture");
    drop(old);

    // Di tru len dich.
    let migrated =
        Store::open(StoreSpec::project(db)).expect("mot `project.db` o phien ban 10 phai mo duoc");
    // 🔵 CAP NHAT 2026-08-19 (Story 3.1): dich 11 → 12 — buoc 12 ra doi.
    // 🔵 CAP NHAT 2026-08-20 (Story 3.2): dich 12 → 13 — buoc 13 ra doi.
    // 🔵 CAP NHAT 2026-08-22 (Story 3.5): dich 13 → 14 — buoc 14 ra doi.
    // 🔵 CAP NHAT 2026-08-24 (Story 3.10): dich 14 → 15 — buoc 15 ra doi.
    // 🔵 CAP NHAT 2026-08-27 (Story 5.4): dich 15 → 16 — buoc 16 (work.status_override,
    // FR6) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-09 (Story 6.13): dich len 21 — buoc 21 (cot segment.role, AD-42)
    // ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-10 (Story 6.15): dich len 22 — buoc 22 (bon cot chapter.origin_*,
    // FR128/AD-43) ra doi. Menh de van khong doi.
    // 🔵 CAP NHAT 2026-09-17 (Story 4.4): dich len 24 — buoc 24 (prompt_set, FR69) ra doi.
    // Menh de van khong doi.
    // Target moved 24 -> 25 (occurrence_count + zero-width triggers, extra step), then 25 -> 26 (work.last_chapter_id). Assertion unaffected.
    assert_eq!(
        migrated.schema_version(),
        47,
        "buoc 11..25 phai chay tren mot tep dung o phien ban 10"
    );

    let after: Vec<(i64, String, String)> = migrated
        .read(|conn| {
            let mut stmt =
                conn.prepare("SELECT id, status, translation_origin FROM segment ORDER BY ord")?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc bon hang sau luot di tru");

    assert_eq!(
        after,
        vec![
            (
                1,
                "confirmed".to_owned(),
                TRANSLATION_ORIGIN_SELF.to_owned()
            ),
            (2, "draft".to_owned(), String::new()),
            (3, "draft".to_owned(), String::new()),
            (
                4,
                "confirmed".to_owned(),
                TRANSLATION_ORIGIN_SELF.to_owned()
            ),
        ],
        "Quyet dinh #6(a): chi hang DA KY nhan `self`. Mot cau CHUA ky chua duoc ai duyet, \
         nen khai bat cu xuat xu nao cho no la mot loi khai ve mot thu chua xay ra. \
         ⚠️ Menh de bien minh cho `confirmed ⇒ self` la MOT PHEP DO ve hom nay -- khong co \
         che nao ngoai nguoi dung dat duoc van ban vao mot segment (FR115 Epic 6, FR58 Epic 7, \
         AI Epic 4, FR94 Epic 8 deu chua ton tai). No se het dung, va no khong het dung LUI \
         VE QUA KHU"
    );

    drop(migrated);
    cleanup(&dir);
}

// ═════════════════════════════════════════════════════════════════════════════════
// STORY 2.8 — GỘP VÀ TÁCH SEGMENT TƯỜNG MINH (FR78 · AD-5 · AD-37 · AD-47 ④)
//
// 🔴 Tám ca dưới đây chạy trên **hàm thuần** `core::segment::regroup`, không chạm đĩa.
// Đó là cả lý do module đó tách khỏi closure `Store::write`: bốn luật ngoài mã (AD-37 ·
// AD-47 ④ · chữ ký #5(a) · #3(b)) phải gọi tới được từ đây.
// ═════════════════════════════════════════════════════════════════════════════════

/// **Chữ ký #3(b)** — dấu nối `source_text` đi theo **ngôn ngữ NGUỒN**.
///
/// 🔴 Ca này là lý do đường (a) bị loại: `" "` cho mọi ngôn ngữ **sai** ở Tác phẩm tiếng
/// Trung, tức ca thường nhất của sản phẩm.
#[test]
fn merging_joins_chinese_sources_without_a_space_and_every_other_language_with_one() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{SegmentPart, merge};

    let parts = [
        SegmentPart {
            source_text: "他走了。",
            target_text: "",
            flags: ParagraphFlags::mirrored(false),
            is_omitted: false,
            translation_origin: "",
        },
        SegmentPart {
            source_text: "她留下。",
            target_text: "",
            flags: ParagraphFlags::mirrored(false),
            is_omitted: false,
            translation_origin: "",
        },
    ];

    assert_eq!(
        merge(&parts, "zh")
            .expect("nhom hai phan tu phai gop duoc")
            .source_text,
        "他走了。她留下。",
        "hai cau tieng Trung noi nhau KHONG co khoang trang -- day la ve ma duong (a) lam sai"
    );

    // ⚠️ Mọi giá trị khác `"zh"` đi nhánh khoảng trắng, đúng luật mặc định đã khai bằng chữ
    // ở `split.rs::LANG_CHINESE`. Kiểm cả một giá trị KHÔNG có trong FR23 — cột
    // `work.source_lang` nhận chuỗi tự do.
    for lang in ["en", "fr", ""] {
        let parts = [
            SegmentPart {
                source_text: "He left.",
                target_text: "",
                flags: ParagraphFlags::mirrored(false),
                is_omitted: false,
                translation_origin: "",
            },
            SegmentPart {
                source_text: "She stayed.",
                target_text: "",
                flags: ParagraphFlags::mirrored(false),
                is_omitted: false,
                translation_origin: "",
            },
        ];
        assert_eq!(
            merge(&parts, lang).expect("gop duoc").source_text,
            "He left. She stayed.",
            "`source_lang = {lang:?}` phai di nhanh khoang trang -- chi `zh` la ngoai le"
        );
    }
}

/// 🔴 **Một lượt gộp không được đẻ ra một ký tự người dùng chưa từng gõ.**
///
/// Nối `"A"` với `""` bằng `" "` cho `"A "`, và khoảng trắng đó **nằm trên đĩa vĩnh viễn**
/// mà không bề mặt nào lộ ra: `confirm_segment` nay `trim()` hai vế nên phép so mốc vẫn
/// đúng, và không cổng nào đọc `target_text`. Một lỗi im lặng hoàn hảo.
#[test]
fn merging_never_manufactures_whitespace_the_user_never_typed() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{SegmentPart, merge};

    let da_dich = SegmentPart {
        source_text: "他走了。",
        target_text: "Anh ta di roi.",
        flags: ParagraphFlags::mirrored(false),
        is_omitted: false,
        translation_origin: "self",
    };
    let chua_dich = SegmentPart {
        source_text: "她留下。",
        target_text: "",
        flags: ParagraphFlags::mirrored(false),
        is_omitted: false,
        translation_origin: "",
    };

    assert_eq!(
        merge(&[da_dich, chua_dich], "zh")
            .expect("gop duoc")
            .target_text,
        "Anh ta di roi.",
        "manh RONG bi bo qua -- khong mot khoang trang duoi duoc noi vao"
    );
    assert_eq!(
        merge(&[chua_dich, da_dich], "zh")
            .expect("gop duoc")
            .target_text,
        "Anh ta di roi.",
        "va cung the o chieu nguoc lai -- khong mot khoang trang DAU nao"
    );
    assert_eq!(
        merge(&[chua_dich, chua_dich], "zh")
            .expect("gop duoc")
            .target_text,
        "",
        "hai cau CHUA DICH gop lai van la chua dich -- khong phai mot chuoi mot khoang trang"
    );
    assert_eq!(
        merge(&[da_dich, da_dich], "zh")
            .expect("gop duoc")
            .target_text,
        "Anh ta di roi. Anh ta di roi.",
        "hai ban dich THAT thi van noi bang dung mot khoang trang"
    );
}

/// **Chữ ký #5(a) của Ice** — bất kỳ mảnh nào đã cắt bỏ ⇒ hàng mới đã cắt bỏ.
///
/// ⚠️ Chiều này **ngược** AD-47 ④ ở ca bất đồng, và ca kế tiếp canh chính chỗ đó.
#[test]
fn merging_carries_the_omitted_flag_from_any_piece_not_from_all_of_them() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{SegmentPart, merge};

    let base = SegmentPart {
        source_text: "x",
        target_text: "",
        flags: ParagraphFlags::mirrored(false),
        is_omitted: false,
        translation_origin: "",
    };
    let da_cat = SegmentPart {
        is_omitted: true,
        ..base
    };

    assert!(
        merge(&[base, da_cat], "zh").expect("gop duoc").is_omitted,
        "MOT manh da cat la du -- chu ky #5(a) chon chieu an toan cho quyet dinh cua nguoi dung"
    );
    assert!(
        merge(&[da_cat, base], "zh").expect("gop duoc").is_omitted,
        "va thu tu khong doi ket qua"
    );
    assert!(
        !merge(&[base, base], "zh").expect("gop duoc").is_omitted,
        "khong manh nao da cat thi hang moi KHONG cat -- luat khong duoc bat co tu hu khong"
    );
}

/// **AD-47 ④, nguyên văn** — đồng ý ⇒ giữ; **bất kỳ** bất đồng nào ⇒ `other`.
///
/// 🔴 Ca cuối canh đúng **cái mất** mà AD-47 ④ ghi sẵn bằng chữ: gộp một câu `""` *(chưa
/// dịch)* với một câu *tôi dịch* **cũng** rơi vào nhánh bất đồng. Ai đọc ca này sau đừng
/// "sửa" nó thành `self` — đó là luật, không phải một lỗi.
#[test]
fn merging_keeps_a_unanimous_origin_and_falls_back_to_other_on_any_disagreement() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{ORIGIN_OTHER, SegmentPart, merge};

    let part = |pair_origin: &'static str| SegmentPart {
        source_text: "x",
        target_text: "y",
        flags: ParagraphFlags::mirrored(false),
        is_omitted: false,
        translation_origin: pair_origin,
    };

    assert_eq!(
        merge(&[part("self"), part("self")], "zh")
            .expect("gop duoc")
            .translation_origin,
        "self",
        "moi manh cung mot gia tri ⇒ giu nguyen gia tri do (AD-47 ④, ve dong y)"
    );
    assert_eq!(
        merge(&[part(""), part("")], "zh")
            .expect("gop duoc")
            .translation_origin,
        "",
        "hai cau chua dich dong y voi nhau o gia tri rong -- va rong la mot GIA TRI, khong \
         phai mot cho trong de doan lai"
    );
    assert_eq!(
        merge(&[part("self"), part("bilingual_import")], "zh")
            .expect("gop duoc")
            .translation_origin,
        ORIGIN_OTHER,
        "bat ky bat dong nao ⇒ `other` (AD-47 ④, ve bat dong)"
    );
    assert_eq!(
        merge(&[part(""), part("self")], "zh")
            .expect("gop duoc")
            .translation_origin,
        ORIGIN_OTHER,
        "🔴 CAI MAT ma AD-47 ④ da ghi san bang chu: gop mot cau CHUA DICH voi mot cau `self` \
         cung roi vao nhanh bat dong. Day la LUAT, khong phai mot loi -- dung sua ca nay \
         thanh `self`"
    );
}

/// Nhóm **rỗng** ⇒ `None`, ở cả hai luật cùng lúc.
#[test]
fn merging_an_empty_group_invents_nothing() {
    use thoixao_lib::core::segment::regroup::merge;

    assert_eq!(
        merge(&[], "zh"),
        None,
        "mot nhom gop RONG phai tra `None` -- dung lop \"rong im lang\" ma project-context cam"
    );
}

/// 🔴 **Mảnh SAU của một lượt tách không có bản dịch ⇒ không có xuất xứ để khai.**
///
/// Đây là một **suy dẫn** từ AD-47 ④ cộng mệnh đề mà `insert_segments` đã khai bằng chữ,
/// không một luật mới. Làm ngược lại cho một hàng **tự mâu thuẫn** trên đĩa người dùng:
/// *"tôi đã dịch câu này"* + `target_text` rỗng.
#[test]
fn splitting_gives_the_tail_piece_no_translation_and_therefore_no_origin() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{ORIGIN_NONE, SegmentPart, split_at};

    let part = SegmentPart {
        source_text: "Mr. Smith den.",
        target_text: "Ong Smith den.",
        flags: ParagraphFlags {
            source: true,
            target: false,
        },
        is_omitted: true,
        translation_origin: "self",
    };

    let pieces = split_at(&part, &[3]).expect("cat o giua chuoi phai ra hai manh");
    assert_eq!(pieces.len(), 2, "tach doi cho dung HAI manh");

    assert_eq!(pieces[0].source_text, "Mr.");
    assert_eq!(pieces[1].source_text, " Smith den.");

    assert_eq!(
        pieces[0].target_text, "Ong Smith den.",
        "manh DAU giu tron ban dich (chu ky #3(b), ve tach)"
    );
    assert_eq!(
        pieces[1].target_text, "",
        "manh SAU khong co ban dich -- khong co phep chieu nao tu cho cat ben nguon sang \
         ban dich (FR78)"
    );
    assert_eq!(
        pieces[0].translation_origin, "self",
        "manh mang ban dich giu nguyen xuat xu cua no (AD-47 ④, ca tam thuong)"
    );
    assert_eq!(
        pieces[1].translation_origin, ORIGIN_NONE,
        "🔴 manh KHONG co ban dich thi khong co xuat xu nao de khai. Cho no `self` la dung \
         mot hang TU MAU THUAN tren dia: \"toi da dich cau nay\" + \"chua co ban dich\""
    );

    // Cắt bỏ là một **trục độc lập** và nó đi theo **cả hai** mảnh: người dùng đã quyết định
    // câu này không thuộc bản dịch, và một lượt tách không đảo quyết định đó.
    assert!(pieces[0].is_omitted && pieces[1].is_omitted);

    // AD-37 ca ③ — mảnh CUỐI giữ cặp cờ, mảnh trước tắt **cả hai** cột.
    assert_eq!(
        pieces[0].flags,
        ParagraphFlags {
            source: false,
            target: false
        },
        "manh TRUOC tat ca hai cot"
    );
    assert_eq!(
        pieces[1].flags,
        ParagraphFlags {
            source: true,
            target: false
        },
        "manh CUOI giu nguyen CAP co -- tung cot mot, khong mot phep OR"
    );
}

/// 🔴 **Chỗ cắt đếm KÝ TỰ, không byte** — và một chỉ số hỏng không được giết tiến trình.
///
/// `panic = "abort"` biến mọi `panic!` thành cái chết của tiến trình: không unwind, không
/// `Drop`, không cơ hội flush WAL. Đây là chỗ **duy nhất** của story này nhận một chỉ số từ
/// webview, nên nó là chỗ duy nhất phải chịu được một số bất kỳ.
#[test]
fn splitting_counts_characters_not_bytes_and_refuses_a_cut_that_leaves_an_empty_piece() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{SegmentPart, split_at};

    // "他走了。" = 4 ký tự, **12 byte**. Một chỉ số byte ở đây rơi giữa một ký tự.
    let part = SegmentPart {
        source_text: "他走了。",
        target_text: "",
        flags: ParagraphFlags::mirrored(false),
        is_omitted: false,
        translation_origin: "",
    };
    assert_eq!(part.source_text.len(), 12, "tien de cua ca nay: 12 byte");
    assert_eq!(part.source_text.chars().count(), 4, "va 4 ky tu");

    let pieces = split_at(&part, &[2]).expect("cat sau ky tu thu hai");
    assert_eq!(pieces[0].source_text, "他走");
    assert_eq!(pieces[1].source_text, "了。");

    for cut in [0, 4, 5, 12, usize::MAX] {
        assert_eq!(
            split_at(&part, &[cut]),
            None,
            "cho cat {cut} de lai mot manh RONG (hoac nam ngoai chuoi) ⇒ phai tu choi. Mot \
             hang `segment` khong co van ban nguon la dung thu khong duong ma nao phia sau \
             biet xu ly"
        );
    }
}

/// 🔴 **`n` chỗ cắt cho `n + 1` mảnh, trong MỘT lượt** — AC7 vế *"nhiều mảnh"*, chữ ký của
/// Ice ngày 2026-08-17 sau code review.
///
/// Ca này khoá bốn mệnh đề mà bản hai-mảnh **không phát biểu được**:
/// ① số mảnh đi theo số chỗ cắt; ② mảnh **đầu** giữ trọn bản dịch và xuất xứ, **mọi** mảnh
/// sau rỗng cả hai *(không chỉ mảnh thứ hai)*; ③ AD-37 ca ③ áp cho `n` mảnh — chỉ mảnh
/// **cuối** giữ cặp cờ; ④ thứ tự bấm chuột của người dùng không phải thứ tự trong câu.
#[test]
fn splitting_at_many_cuts_makes_one_piece_more_than_the_cuts_in_a_single_pass() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{ORIGIN_NONE, SegmentPart, split_at};

    // 12 ky tu: 他走了。她来了。我看见。
    let part = SegmentPart {
        source_text: "他走了。她来了。我看见。",
        target_text: "Han di roi.",
        flags: ParagraphFlags {
            source: true,
            target: true,
        },
        is_omitted: false,
        translation_origin: "self",
    };
    assert_eq!(part.source_text.chars().count(), 12, "tien de cua ca nay");

    // 🔴 CO Y dua vao KHONG SAP XEP: nguoi dung bam cho thu hai TRUOC cho thu nhat, va
    //    khong luat nao buoc ho bam theo thu tu doc.
    let pieces = split_at(&part, &[8, 4]).expect("hai cho cat hop le phai ra BA manh");

    assert_eq!(pieces.len(), 3, "① hai cho cat ⇒ BA manh, khong hai");
    assert_eq!(pieces[0].source_text, "他走了。");
    assert_eq!(pieces[1].source_text, "她来了。");
    assert_eq!(pieces[2].source_text, "我看见。");

    // ② Manh DAU giu tron ban dich va xuat xu; MOI manh sau rong CA HAI.
    assert_eq!(pieces[0].target_text, "Han di roi.");
    assert_eq!(pieces[0].translation_origin, "self");
    for (i, m) in pieces.iter().enumerate().skip(1) {
        assert_eq!(m.target_text, "", "manh {i} khong duoc mang ban dich");
        assert_eq!(
            m.translation_origin, ORIGIN_NONE,
            "manh {i} khong co ban dich ⇒ khong co xuat xu de khai. Mot `self` o day la mot \
             hang TU MAU THUAN tren dia"
        );
    }

    // ③ AD-37 ca ③ voi n = 3: chi manh CUOI giu cap co.
    let tat = ParagraphFlags {
        source: false,
        target: false,
    };
    assert_eq!(pieces[0].flags, tat, "manh dau tat ca hai cot");
    assert_eq!(
        pieces[1].flags, tat,
        "manh GIUA cung tat -- ca nay chi ton tai tu n >= 3"
    );
    assert_eq!(
        pieces[2].flags,
        ParagraphFlags {
            source: true,
            target: true
        },
        "chi manh CUOI giu nguyen cap co"
    );

    // ④ Sap xep tai cho goi ⇒ dua vao da sap cho ket qua Y HET.
    assert_eq!(
        split_at(&part, &[4, 8]),
        split_at(&part, &[8, 4]),
        "thu tu bam chuot khong duoc doi ket qua"
    );
}

/// 🔴 **HAI chỗ cắt TRÙNG NHAU ⇒ từ chối** — một biên **chỉ tồn tại từ lượt đa-mảnh**.
///
/// Bản hai-mảnh không phát biểu được ca này: với một chỉ số duy nhất thì *"trùng"* vô nghĩa.
/// Hai chỗ cắt bằng nhau cho một mảnh giữa **rỗng** — cùng lớp *"rỗng im lặng"* mà ba ca biên
/// cũ (`0`, cuối chuỗi, ngoài chuỗi) đã chặn, chỉ khác đường vào.
///
/// ⚠️ Và `cuts` **rỗng** cũng bị từ chối: không có lượt tách nào được yêu cầu, nên trả một
/// mảnh duy nhất bằng chính segment cũ sẽ là **về hưu + tạo mới cho một thao tác rỗng** —
/// một `id` mới, lịch sử rỗng, không một ký tự nào đổi.
#[test]
fn splitting_refuses_duplicate_cuts_and_an_empty_cut_list() {
    use thoixao_lib::core::segment::paragraph::ParagraphFlags;
    use thoixao_lib::core::segment::regroup::{SegmentPart, split_at};

    let part = SegmentPart {
        source_text: "他走了。她来了。",
        target_text: "",
        flags: ParagraphFlags::mirrored(false),
        is_omitted: false,
        translation_origin: "",
    };

    assert_eq!(
        split_at(&part, &[]),
        None,
        "khong cho cat nao ⇒ khong mot luot tach nao duoc yeu cau. Ve huu + tao moi cho mot \
         thao tac RONG la mot `id` moi va mot lich su rong, khong mot ky tu nao doi"
    );
    assert_eq!(
        split_at(&part, &[4, 4]),
        None,
        "hai cho cat TRUNG NHAU ⇒ manh giua RONG ⇒ tu choi"
    );
    assert_eq!(
        split_at(&part, &[2, 6, 2]),
        None,
        "trung nhau o bat ky dau trong danh sach, ke ca khi chua sap xep"
    );
    // Doi chung: cung so luong cho cat, khong trung ⇒ di qua.
    assert!(
        split_at(&part, &[2, 6]).is_some(),
        "doi chung -- hai cho cat KHAC nhau thi hop le"
    );
}

/// 🔴 **Hai hằng xuất xứ ở `core::segment::regroup` phải khớp `commands::segment`.**
///
/// `core::**` không được phụ thuộc `commands::**` *(chiều đúng là commands → core, và
/// `tests/segment_boundary.rs` cưỡng chế)*, nên hai chuỗi `"other"` / `""` sống ở **hai**
/// chỗ và **không cổng nào** canh chúng khớp nhau. Ca này là cái canh đó.
#[test]
fn the_two_origin_constants_of_the_pure_layer_match_the_command_layer_verbatim() {
    use thoixao_lib::commands::segment::{TRANSLATION_ORIGIN_NONE, TRANSLATION_ORIGIN_OTHER};
    use thoixao_lib::core::segment::regroup::{ORIGIN_NONE, ORIGIN_OTHER};

    assert_eq!(
        ORIGIN_OTHER, TRANSLATION_ORIGIN_OTHER,
        "hai hang phai la CUNG mot chuoi -- mot lech giua chung cho ra mot gia tri xuat xu \
         khong nam trong danh muc dong cua AD-47, va khong cong nao do"
    );
    assert_eq!(
        ORIGIN_NONE, TRANSLATION_ORIGIN_NONE,
        "va cung the voi gia tri \"chua co ban dich\""
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// STORY 2.8 — ĐƯỜNG SQL THẬT: về hưu + tạo mới, trên một `project.db` thật
// ═════════════════════════════════════════════════════════════════════════════════

/// Đọc thẳng bảng `segment` — thứ mọi ca dưới đây dùng để nhìn **đĩa**, không nhìn qua một
/// lệnh đọc có thể tự lọc.
///
/// 🔴 Đọc **thô** có chủ ý: `read_open_chapter_segments` là một **đường đọc**, và một ca
/// canh đĩa mà đi qua nó sẽ xanh y nguyên vào ngày đường đọc đó bắt đầu lọc.
#[expect(
    clippy::type_complexity,
    reason = "fixture shape local to this test file"
)]
fn hang_tho(
    opened: &thoixao_lib::commands::project::OpenWork,
) -> Vec<(i64, i64, String, String, bool, bool, bool, String, bool)> {
    opened
        .store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, ord, source_text, target_text, is_paragraph_end, \
                 is_target_paragraph_end, is_omitted, status, retired_at \
                 FROM segment ORDER BY ord, id",
            )?;
            let rows = stmt.query_map([], |r| {
                let para: i64 = r.get(4)?;
                let tpara: i64 = r.get(5)?;
                let omit: i64 = r.get(6)?;
                let retired: Option<String> = r.get(8)?;
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    para != 0,
                    tpara != 0,
                    omit != 0,
                    r.get(7)?,
                    retired.is_some(),
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc tho bang segment")
}

/// **AC1 · AC3** — gộp hai câu: cả hai **về hưu**, một hàng mới ra đời **chưa xác nhận** với
/// **lịch sử rỗng**.
///
/// 🔴 Ca này cũng canh AD-31 §bảng máy trạng thái hàng *"Về hưu do gộp/tách ⇒ **không** tạo
/// `segment_version`"*. Bản năng khi đọc *"đừng để mất bản dịch"* là chụp một phiên bản
/// trước khi cho về hưu — và lượt chụp đó phá AC3 theo một cách đọc rất giống một tính năng.
#[test]
fn merging_retires_both_rows_and_creates_one_unconfirmed_row_with_an_empty_history() {
    use thoixao_lib::commands::segment::{
        SegmentTargetEdit, confirm_segment, merge_segments, save_segment_targets,
    };

    let root = temp_dir("2-8-merge");
    let opened = create_work_from_text(&root, "2.8 gop", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham");

    // Hai cau dau CO ban dich va DA XAC NHAN -- de ca nay canh duoc ca menh de "lich su rong"
    // (chung co lich su that truoc khi gop) lan menh de "hang moi CHUA xac nhan".
    for (id, text) in [(1i64, "Mot."), (2, "Hai.")] {
        save_segment_targets(
            Some(&opened),
            1,
            &[SegmentTargetEdit {
                id,
                target_text: text.to_owned(),
            }],
        )
        .expect("ghi ban dich");
        confirm_segment(Some(&opened), id).expect("xac nhan");
    }

    let out = merge_segments(Some(&opened), 2).expect("gop cau 2 voi cau lien tren no");
    let ve_huu_ids: Vec<i64> = out.retired.iter().map(|r| r.id).collect();
    assert_eq!(ve_huu_ids, vec![1, 2], "ca HAI hang cu ve huu (AC1)");
    assert!(
        out.retired.iter().all(|r| r.retired_at.is_some()),
        "hai hang tra ve phai MANG `retired_at` that -- webview ve vach `ornament` bang chinh \
         truong do, va mot danh sach `id` tran buoc no BIA ra mot moc thoi gian (AD-1)"
    );
    assert_eq!(out.new_segments.len(), 1, "va dung MOT hang moi ra doi");

    let moi = &out.new_segments[0];
    assert!(moi.id > 2, "hang moi mang mot `id` CHUA TUNG dung (AD-3)");
    assert_eq!(
        moi.status, "draft",
        "AC3 -- segment moi bat dau CHUA XAC NHAN, du ca hai cau cu deu da xac nhan"
    );
    assert_eq!(
        moi.source_text, "一。二。",
        "hai cau tieng Trung noi nhau KHONG khoang trang"
    );
    assert_eq!(
        moi.target_text, "Mot. Hai.",
        "hai ban dich noi bang dung mot khoang trang"
    );
    assert_eq!(moi.retired_at, None, "hang moi con song");

    // AC3, ve LICH SU RONG -- va no phai dung DU hai cau cu deu co `segment_version` that.
    let history = read_segment_history(Some(&opened), moi.id)
        .expect("doc lich su hang moi")
        .versions;
    assert!(
        history.is_empty(),
        "AC3 -- lich su cua segment moi phai RONG. Mot luot chup `segment_version` truoc khi \
         cho ve huu se pha dung menh de nay, va no doc rat giong mot tinh nang"
    );

    let tho = hang_tho(&opened);
    let ve_huu: Vec<i64> = tho.iter().filter(|r| r.8).map(|r| r.0).collect();
    assert_eq!(
        ve_huu,
        vec![1, 2],
        "dung hai hang mang `retired_at` khac NULL"
    );

    cleanup(&root);
}

/// 🔴 **AC4 trên một segment về hưu THẬT** — không một hàng dựng bằng SQL.
///
/// `deferred-work.md §*Deferred from: code review of 2-5b-luoi-hai-cot-doi-chieu (2026-08-15)*` ghi thẳng khoảng hở này: mọi ca AC4 trước story này bơm
/// `retired_at` bằng SQL trực tiếp, nên chúng canh *"đường đọc không hỏi `retired_at`"* chứ
/// **không** canh *"một lượt gộp thật để lại lịch sử tra được"*. Story 2.8 là lượt đầu tiên
/// đóng được vế đó, và đây là ca đóng nó.
#[test]
fn the_history_of_a_genuinely_retired_segment_still_reads_back_after_a_real_merge() {
    use thoixao_lib::commands::segment::{
        SegmentTargetEdit, confirm_segment, merge_segments, save_segment_targets,
    };

    let root = temp_dir("2-8-ac4");
    let opened = create_work_from_text(&root, "2.8 AC4", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham");

    save_segment_targets(
        Some(&opened),
        1,
        &[SegmentTargetEdit {
            id: 1,
            target_text: "Ban dich se song sot qua luot gop.".to_owned(),
        }],
    )
    .expect("ghi ban dich");
    confirm_segment(Some(&opened), 1).expect("xac nhan -- day la luot sinh ra hang lich su");

    let truoc = read_segment_history(Some(&opened), 1)
        .expect("doc lich su truoc khi gop")
        .versions;
    assert_eq!(
        truoc.len(),
        1,
        "tien de: cau 1 co dung mot phien ban truoc luot gop"
    );

    merge_segments(Some(&opened), 2).expect("gop -- cau 1 ve huu THAT sau lenh nay");

    let sau = read_segment_history(Some(&opened), 1)
        .expect("doc lich su SAU khi cau 1 ve huu")
        .versions;
    assert_eq!(
        sau, truoc,
        "AC4 -- lich su phien ban cua mot segment DA VE HUU van tra lai duoc, nguyen ven. \
         Duong DOC va duong GHI tu choi KHAC NHAU: bon lenh ghi tu choi mot segment ve huu, \
         duong doc thi khong duoc phep"
    );

    cleanup(&root);
}

/// **Chữ ký #7(a)** — `ord` đánh lại **liên tục 1..N** cho hàng còn sống; hàng về hưu đậu ở
/// `ord` của **hàng đầu nhóm**.
///
/// 🔴 Vế thứ hai không phải trang trí: AD-5 hứa *"chỗ đánh dấu khi đọc (FR119) trỏ tới
/// segment về hưu vẫn **mở được về đúng vị trí trong Chương**"*. Một hàng về hưu mang `ord`
/// cũ ở cuối dãy sẽ đáp xuống sai chỗ.
#[test]
fn merging_renumbers_the_living_rows_from_one_and_parks_the_retired_ones_at_the_group_head() {
    use thoixao_lib::commands::segment::merge_segments;

    let root = temp_dir("2-8-ord");
    let opened = create_work_from_text(&root, "2.8 ord", "zh", "", "一。二。三。四。".to_owned())
        .expect("tao tac pham");

    // Gop cau 3 voi cau 2 -- co y KHONG o dau day, de mot phep danh lai chi-tu-cho-cham
    // phan biet duoc voi mot phep danh lai ca Chuong.
    let out = merge_segments(Some(&opened), 3).expect("gop cau 3 voi cau 2");
    let moi_id = out.new_segments[0].id;

    let tho = hang_tho(&opened);
    let song: Vec<(i64, i64)> = tho.iter().filter(|r| !r.8).map(|r| (r.0, r.1)).collect();
    assert_eq!(
        song,
        vec![(1, 1), (moi_id, 2), (4, 3)],
        "ba hang con song mang `ord` 1..3 LIEN TUC, va hang moi dung dung cho nhom cu tung dung"
    );

    let ve_huu: Vec<(i64, i64)> = tho.iter().filter(|r| r.8).map(|r| (r.0, r.1)).collect();
    assert_eq!(
        ve_huu,
        vec![(2, 2), (3, 2)],
        "hai hang ve huu dau o `ord` cua HANG DAU NHOM (2) -- AD-5 hua mot cho danh dau tro \
         toi chung van mo duoc ve DUNG VI TRI trong Chuong"
    );

    cleanup(&root);
}

/// **AC2 · AC7** — tách một câu: câu cũ về hưu, hai mảnh mới ra đời **đúng thứ tự**, và cờ
/// kết đoạn theo **mảnh cuối** với mọi mảnh trước **tắt cả hai cột**.
#[test]
fn splitting_retires_the_source_row_and_creates_the_pieces_in_reading_order() {
    use thoixao_lib::commands::segment::{set_segment_paragraph_end, split_segment};

    let root = temp_dir("2-8-split");
    let opened = create_work_from_text(
        &root,
        "2.8 tach",
        "en",
        "",
        "Mr. Smith came. He left.".to_owned(),
    )
    .expect("tao tac pham");

    let truoc = hang_tho(&opened);
    // Bo tach cau tieng Anh cat o "Mr." -- dung ca ma AC ton tai de giai. Ta khong dua vao
    // so segment bo tach sinh ra; ta lay hang DAU va tach no bang tay.
    let dau = truoc[0].0;

    // Cho cau dau mot co dich BAT va co nguon TAT -- hai co LECH nhau, dung hinh dang ma mot
    // luot cai "co dich chac cung nhu co nguon" se lam hong.
    set_segment_paragraph_end(Some(&opened), dau, true).expect("bat co dich");

    let cut = truoc[0].2.chars().count() - 1;
    let out = split_segment(Some(&opened), dau, vec![cut]).expect("tach cau dau");
    assert_eq!(
        out.retired.iter().map(|r| r.id).collect::<Vec<_>>(),
        vec![dau],
        "dung MOT hang cu ve huu"
    );
    assert!(
        out.retired[0].retired_at.is_some(),
        "va no mang `retired_at` that"
    );
    assert_eq!(out.new_segments.len(), 2, "va HAI manh ra doi");

    let noi_lai = format!(
        "{}{}",
        out.new_segments[0].source_text, out.new_segments[1].source_text
    );
    assert_eq!(
        noi_lai, truoc[0].2,
        "hai manh noi lai phai bang DUNG van ban goc -- khong mot ky tu nao roi, khong mot \
         ky tu nao them"
    );
    assert!(
        out.new_segments[0].ord < out.new_segments[1].ord,
        "hai manh dung DUNG THU TU doc"
    );

    // AD-37 ca ③ -- manh CUOI giu cap co, manh truoc tat CA HAI cot.
    assert!(
        !out.new_segments[0].is_paragraph_end && !out.new_segments[0].is_target_paragraph_end,
        "manh TRUOC tat ca hai cot"
    );
    assert!(
        out.new_segments[1].is_target_paragraph_end,
        "manh CUOI giu co DICH cua cau goc -- mot luot cai chi chep co nguon se xoa mat no"
    );

    assert_eq!(out.new_segments[0].status, "draft");
    assert_eq!(out.new_segments[1].status, "draft");

    cleanup(&root);
}

/// **AD-37 ca ①** — gộp hai câu **CUỐI Chương**: cặp cờ của hàng mới **TẮT cả hai**, luôn luôn.
#[test]
fn merging_the_last_two_sentences_of_a_chapter_ends_no_paragraph_in_either_column() {
    use thoixao_lib::commands::segment::{merge_segments, set_segment_paragraph_end};

    let root = temp_dir("2-8-cuoi");
    let opened = create_work_from_text(&root, "2.8 cuoi", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham");

    // Bat co DICH cua cau cuoi bang SQL -- lenh san pham tu choi cau cuoi Chuong (dung the),
    // nen day la cach duy nhat dung mot hinh dang "co dich BAT o cau cuoi" de doi chung.
    opened
        .store
        .write(|tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET is_target_paragraph_end = 1, is_paragraph_end = 1 WHERE ord = 3",
                [],
            )?;
            Ok(())
        })
        .expect("bom co bang SQL");
    // Cau 2 thi dat bang duong san pham -- no khong phai cau cuoi.
    set_segment_paragraph_end(Some(&opened), 2, true).expect("bat co dich cau 2");

    let out = merge_segments(Some(&opened), 3).expect("gop hai cau CUOI Chuong");
    let moi = &out.new_segments[0];
    assert!(
        !moi.is_paragraph_end && !moi.is_target_paragraph_end,
        "AD-37 ca ① -- segment CUOI Chuong tat CA HAI co, LUON LUON, ke ca khi nguoi dung \
         da tu bat co dich. Mot doan khong the ket thuc sau cau cuoi cung"
    );

    cleanup(&root);
}

/// 🔴 **Mọi lượt từ chối của gộp/tách PHÂN BIỆT ĐƯỢC** — bốn nhánh, bốn `MessageKey`.
///
/// Cùng luật AC14 của Story 2.5 đã đặt cho `confirm_segment`: một câu chung chung gửi người
/// dùng đi sửa nhầm chỗ.
#[test]
fn every_refusal_of_merge_and_split_carries_its_own_message_key() {
    use thoixao_lib::commands::segment::{merge_segments, split_segment};

    let root = temp_dir("2-8-tu-choi");
    let opened = create_work_from_text(&root, "2.8 tu choi", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham");

    // ① Chua Tac pham nao mo.
    assert_eq!(
        merge_segments(None, 1).unwrap_err().code(),
        "work.none_open"
    );
    assert_eq!(
        split_segment(None, 1, vec![1]).unwrap_err().code(),
        "work.none_open"
    );

    // ② `segment_id` khong co.
    assert_eq!(
        merge_segments(Some(&opened), 9_999).unwrap_err().code(),
        "segment.not_found"
    );
    assert_eq!(
        split_segment(Some(&opened), 9_999, vec![1])
            .unwrap_err()
            .code(),
        "segment.not_found"
    );

    // ③ Cau DAU Chuong -- khong co cau nao lien tren no. Mot ca THUONG NHAT, khong mot ca bien.
    assert_eq!(
        merge_segments(Some(&opened), 1).unwrap_err().code(),
        "segment.no_previous",
        "gop o cau dau Chuong phai co mot cau NOI RIENG -- no khong phai \"khong tim thay\" \
         va cung khong phai \"da ve huu\""
    );

    // ④ Cho cat de lai mot manh RONG.
    for cut in [0usize, 2, 50] {
        assert_eq!(
            split_segment(Some(&opened), 1, vec![cut])
                .unwrap_err()
                .code(),
            "segment.cut_leaves_empty_piece",
            "cho cat {cut} de lai mot manh rong ⇒ tu choi"
        );
    }

    // ⑤ Segment DA VE HUU -- duong GHI tu choi. Dung mot hang ve huu THAT.
    let out = merge_segments(Some(&opened), 2).expect("gop de sinh ra hai hang ve huu that");
    for id in out.retired.iter().map(|r| r.id) {
        assert_eq!(
            merge_segments(Some(&opened), id).unwrap_err().code(),
            "segment.retired"
        );
        assert_eq!(
            split_segment(Some(&opened), id, vec![1])
                .unwrap_err()
                .code(),
            "segment.retired"
        );
    }

    cleanup(&root);
}

/// 🔴 **Không lượt gộp/tách nào ghi một hàng `segment_version`** — AD-31, và một lượt vi
/// phạm nó **không cổng nào đỏ**.
#[test]
fn neither_merge_nor_split_ever_writes_a_segment_version_row() {
    use thoixao_lib::commands::segment::{
        SegmentTargetEdit, confirm_segment, merge_segments, save_segment_targets, split_segment,
    };

    let root = temp_dir("2-8-khong-version");
    let opened = create_work_from_text(&root, "2.8 version", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham");

    save_segment_targets(
        Some(&opened),
        1,
        &[SegmentTargetEdit {
            id: 1,
            target_text: "Mot.".to_owned(),
        }],
    )
    .expect("ghi ban dich");
    confirm_segment(Some(&opened), 1).expect("xac nhan -- luot DUY NHAT duoc phep sinh version");

    let dem = |opened: &thoixao_lib::commands::project::OpenWork| -> i64 {
        opened
            .store
            .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment_version", [], |r| r.get(0)))
            .expect("dem segment_version")
    };
    let truoc = dem(&opened);
    assert_eq!(
        truoc, 1,
        "tien de: dung mot hang lich su ton tai truoc khi gop/tach"
    );

    let out = merge_segments(Some(&opened), 2).expect("gop");
    assert_eq!(
        dem(&opened),
        truoc,
        "mot luot GOP khong sinh them mot hang lich su nao"
    );

    split_segment(Some(&opened), out.new_segments[0].id, vec![2]).expect("tach");
    assert_eq!(dem(&opened), truoc, "va mot luot TACH cung khong");

    cleanup(&root);
}

/// 🔴 **Sau một lượt gộp/tách THẬT, lưới không còn thấy hàng cũ — nhưng ĐĨA thì còn.**
///
/// Ca này canh đúng thứ Ice gặp khi dùng thật ngày 2026-08-17: *"đã tách ra 2 câu, nhưng câu
/// cũ vẫn tồn tại và số thứ tự vẫn chiếm, gây rối nội dung"*. Nó là lượt **lật** chữ ký #6(b)
/// viết thành một phép khẳng định.
///
/// ⚠️ Ca 2.2 ở trên canh cùng mệnh đề nhưng trên một hàng về hưu **bơm bằng SQL**. Ca này đi
/// **đường sản phẩm** — và hai ca không thừa nhau: một cái canh bộ lọc, cái kia canh rằng
/// đường ghi thật sinh ra đúng thứ bộ lọc đang chờ.
#[test]
fn the_grid_stops_showing_a_row_the_moment_a_real_merge_or_split_retires_it() {
    use thoixao_lib::commands::segment::{merge_segments, split_segment};

    let root = temp_dir("2-8-loc-luoi");
    let opened = create_work_from_text(&root, "2.8 loc", "zh", "", "一。二。三。".to_owned())
        .expect("tao tac pham");

    let dem_tren_dia = || -> i64 {
        opened
            .store
            .read(|conn| conn.query_row("SELECT COUNT(*) FROM segment", [], |r| r.get(0)))
            .expect("dem hang tren dia")
    };

    assert_eq!(
        read_open_chapter_segments(Some(&opened))
            .unwrap()
            .segments
            .len(),
        3
    );
    assert_eq!(dem_tren_dia(), 3);

    // ── GOP: hai hang ve huu, mot hang moi ⇒ luoi 3 → 2, dia 3 → 4 ─────────────────
    let gop = merge_segments(Some(&opened), 2).expect("gop cau 2 voi cau lien tren");
    let sau_gop = read_open_chapter_segments(Some(&opened)).expect("nap lai");
    assert_eq!(
        sau_gop.segments.len(),
        2,
        "gop hai cau ⇒ luoi con HAI hang, khong BA. Mot con so 3 o day la trieu chung nguyen \
         van cua bao cao 2026-08-17: \"cau cu van ton tai va so thu tu van chiem\""
    );
    assert!(
        sau_gop.segments.iter().all(|s| s.retired_at.is_none()),
        "khong mot hang nao di ra luoi mang `retired_at`"
    );
    assert_eq!(
        dem_tren_dia(),
        4,
        "va DIA thi tang: hai hang cu O LAI (ve huu), mot hang moi them vao. Loc khoi LUOI \
         khong phai xoa khoi DIA -- xoa la mat lich su VINH VIEN (AD-5)"
    );

    // AC4 van dung tren chinh hang vua bi loc khoi luoi.
    for row in &gop.retired {
        assert!(row.retired_at.is_some());
        read_segment_history(Some(&opened), row.id)
            .expect("lich su cua mot segment DA VE HUU van tra lai duoc (AC4)");
    }

    // ── TACH: mot hang ve huu, hai manh moi ⇒ luoi 2 → 3, dia 4 → 6 ────────────────
    let id_moi = gop.new_segments[0].id;
    split_segment(Some(&opened), id_moi, vec![2]).expect("tach hang vua gop");
    let sau_tach = read_open_chapter_segments(Some(&opened)).expect("nap lai");
    assert_eq!(
        sau_tach.segments.len(),
        3,
        "tach mot cau ⇒ luoi co BA hang (hai manh + cau con lai), khong BON"
    );
    assert!(sau_tach.segments.iter().all(|s| s.retired_at.is_none()));
    assert_eq!(dem_tren_dia(), 6, "dia: 4 + 2 manh moi");

    // 🔴 Va `ord` cua nhung hang CON SONG lien tuc 1..N -- day la thu lam "so thu tu" dung
    // tro lai. Luoi danh so bang chi so mang, nhung mot `ord` thung lo tren dia se lo ra o
    // dung ngay dau tien co ai doc no.
    assert_eq!(
        sau_tach.segments.iter().map(|s| s.ord).collect::<Vec<_>>(),
        vec![1, 2, 3],
        "`ord` cua cac hang con song phai LIEN TUC 1..N sau moi luot gop/tach"
    );

    cleanup(&root);
}

// ═══════════════════════════════════════════════════════════════════════════════════
// 🔴 STORY 2.12 · AC6 — LƯỚI TRỌN HÀNG CHO ĐƯỜNG GHI **THỨ HAI**
// ═══════════════════════════════════════════════════════════════════════════════════

/// 🔴 **Mọi cột của một hàng `segment` MỚI do `write_regroup` sinh ra phải được đặt CÓ CHỦ Ý.**
///
/// ## Lỗ đã ĐO ĐƯỢC, không một khả năng lý thuyết
///
/// Bảng `segment` có **đúng hai** chỗ `INSERT` (`grep -rn "INSERT INTO segment" src-tauri/src`):
///   · `commands/segment.rs:132`  — đường **nhập**;
///   · `commands/segment.rs:2234` — `write_regroup`, tức **gộp/tách segment**.
///
/// Cổng-AC8 (`a_flush_touches_exactly_target_text_and_updated_at_and_nothing_else`) canh
/// đường **flush**, và chỉ đường đó. Tám ca `regroup` đã có trong tệp này chạy trên **hàm
/// thuần** `core::segment::regroup` — chúng **không chạm đĩa**, nên chúng không thấy câu
/// `INSERT` một lần nào. ⇒ Đường ghi thứ hai **không cổng nào đỏ** nếu nó thiếu một cột.
/// Ghi ở `2-8-gop-va-tach-segment-tuong-minh.md:508`, mở lại thành AC6 của Story 2.12.
///
/// ## Hình dạng hỏng, và vì sao nó im lặng
///
/// Câu `INSERT` ở `:2234` liệt kê **tên cột tường minh**. Một bước di trú thêm cột thứ mười
/// bốn mà không sửa câu đó vẫn **biên dịch sạch và chạy sạch** — SQLite điền `DEFAULT` cho
/// cột không được nêu. Hàng mới ra đời mang một giá trị **không ai quyết định**.
///
/// ⚠️ Và đó không phải một lo xa: cột `translation_origin` chính là ca ấy. Nếu nó rơi về
/// `DEFAULT` trên đường gộp, mọi câu sinh ra bởi một lượt gộp sẽ khai sai xuất xứ — Epic 7
/// gắn nhãn cặp TM theo cột đó, `RagInjector` xếp nó lên đầu, và **không lần ngược được**.
/// AD-47 gọi gộp/tách đích danh trong danh mục đóng *"phải đặt CẢ HAI: mốc so sánh VÀ cột
/// xuất xứ"*.
///
/// ## 🔴 Vì sao ca này KHÔNG THỂ mục lại — cùng cơ chế mà cổng-AC8 dùng
///
/// Nó dựng một `SegmentRow` **trọn hàng** rồi so bằng `assert_eq!`. Ngày cột thứ mười bốn ra
/// đời, `SegmentRow` **buộc phải** nhận một trường nữa *(ca tự kiểm
/// `the_raw_column_reader_sees_every_column_the_segment_table_actually_has` đỏ ngay lượt chạy
/// đầu nếu không)* — và lúc đó dòng dựng `SegmentRow(...)` dưới đây **không biên dịch được**.
///
/// ⇒ Người thêm cột **buộc phải trả lời** *"một hàng do gộp/tách sinh ra mang giá trị nào ở
/// cột này"*, ngay tại lượt di trú. Không ai phải nhớ gì cả. Đây đúng là thứ mà khuôn *"chữ
/// ký thi hành đúng MỘT NỬA"* — đã lặp **năm** lần trong Epic 2 — không cưỡng chế được bằng
/// một lời dặn trong chú thích.
///
/// 🔵 **CẬP NHẬT 2026-09-09 (Story 6.13) — "cột thứ mười bốn" không còn là một ví dụ giả
/// định.** Bước di trú 21 (`role`) chính là nó: `SegmentRow` nhận trường thứ mười bốn, và
/// dòng dựng `expected` ngay dưới trả lời câu hỏi đó bằng `None` — đúng AC "Gộp/tách một
/// segment vai": vai KHÔNG nhân bản, một hàng mới không thừa kế vai của câu cũ.
#[test]
fn a_row_born_from_regroup_has_every_column_set_on_purpose_not_by_default() {
    use thoixao_lib::commands::segment::{
        SegmentTargetEdit, TRANSLATION_ORIGIN_SELF, confirm_segment, merge_segments,
        save_segment_targets,
    };

    let root = temp_dir("2-12-regroup-cot");
    let opened = create_work_from_text(&root, "2.12 cot regroup", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham");

    // Hai cau dau co ban dich that VA da XAC NHAN, va ca hai ve deu bat buoc:
    //   · co ban dich  ⇒ `target_text` cua hang moi KHONG rong, tuc phep khang dinh duoi kia
    //     phan biet duoc "da ghep that" voi "roi ve DEFAULT chuoi rong";
    //   · da xac nhan  ⇒ `translation_origin` cua ca hai thanh `"self"` (AD-47: xuat xu duoc
    //     dat CUNG LUC voi chuyen tiep sang da xac nhan).
    //
    // 🔴 Ve thu hai la ve DUY NHAT phan biet duoc "cot duoc mang qua CO CHU Y" voi "cot roi
    // ve DEFAULT". Bo no di thi ca hai cau nguon deu mang xuat xu rong, `merged_origin` tra
    // ve chuoi rong, va mot cau `INSERT` da bo sot han cot nay cung cho DUNG chuoi rong ay --
    // ca xanh tren mot san pham dang hong. Do la mot bay DA CAN THAT o luot dung ca nay.
    for (id, text) in [(1i64, "Mot."), (2, "Hai.")] {
        save_segment_targets(
            Some(&opened),
            1,
            &[SegmentTargetEdit {
                id,
                target_text: text.to_owned(),
            }],
        )
        .expect("ghi ban dich");
        confirm_segment(Some(&opened), id).expect("xac nhan -- day la cho xuat xu duoc dat");
    }

    let out = merge_segments(Some(&opened), 2).expect("gop cau 2 voi cau lien tren no");
    assert_eq!(
        out.new_segments.len(),
        1,
        "mot luot gop sinh dung MOT hang moi"
    );
    let moi_id = out.new_segments[0].id;

    let rows = read_all_segment_rows(&opened);
    let moi = rows
        .iter()
        .find(|r| r.0 == moi_id)
        .expect("hang moi phai doc lai duoc bang chinh bo doc muoi ba cot");

    // ── LUOI TRON HANG ────────────────────────────────────────────────────────────
    //
    // Ba cot khong the doan truoc mot cach tat dinh, va CHI ba cot do duoc muon lai tu chinh
    // hang doc duoc: `id` (autoincrement) va hai moc thoi gian. Moi cot con lai viet TRAN.
    //
    // ⚠️ `created_at` va `updated_at` muon lai co chu y, va no KHONG lam phep kiem rong: ca
    // rieng ngay duoi khang dinh chung khac `null` va bang nhau -- mot hang VUA sinh chua the
    // co hai moc lech nhau.
    let expected = SegmentRow(
        moi.0,                  // id — autoincrement
        1,                      // chapter_id — cung Chuong
        1,                      // ord — nhom moi chiem `ord` cua cau DAU nhom
        "一。二。".to_owned(),  // source_text — hai cau goc noi lai, AD-4
        0,                      // is_paragraph_end — cau cuoi nhom khong ket doan
        None,                   // retired_at — hang MOI, chua ve huu
        moi.6.clone(),          // created_at
        moi.7.clone(),          // updated_at
        "Mot. Hai.".to_owned(), // target_text — hai ban dich ghep lai
        "draft".to_owned(),     // 🔴 status — AC3 cua 2.8: hang moi CHUA xac nhan,
        // KE CA khi ca hai cau nguon DA xac nhan
        0,                                  // is_omitted — khong cat bo
        0,                                  // is_target_paragraph_end
        TRANSLATION_ORIGIN_SELF.to_owned(), // 🔴 translation_origin — AD-47, KHONG roi ve DEFAULT
        None,                               // 🔴 role — Story 6.13: vai KHONG nhan ban tren mot
        // hang MOI (AD-5 ve huu + tao moi), du hang bi gop co
        // mang vai hay khong
        "Mot. Hai.".to_owned(), // baseline_target_text — AD-50: bang `target_text` moi
        TRANSLATION_ORIGIN_SELF.to_owned(), // baseline_translation_origin — bang `translation_origin`
    );
    assert_eq!(
        moi, &expected,
        "AC6: moi cot cua mot hang do `write_regroup` sinh ra phai duoc dat CO CHU Y.\n\
         Mot cot lech o day nghia la cau `INSERT` o `commands/segment.rs:2234` da bo sot no \
         va SQLite dien `DEFAULT` -- mot gia tri khong ai quyet dinh, khong mot loi nao duoc \
         nem, va khong mot cong nao khac do."
    );

    // Hai moc thoi gian: mot hang VUA sinh phai co ca hai, va chung phai bang nhau.
    assert!(
        !moi.6.is_empty(),
        "`created_at` rong -- cau INSERT bo sot no"
    );
    assert_eq!(
        moi.6, moi.7,
        "mot hang vua sinh khong the co `created_at` khac `updated_at` -- hai `strftime` cua \
         cung mot cau INSERT"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// Cùng lưới cột 14-cột-có-chủ-ý của
/// [`a_row_born_from_regroup_has_every_column_set_on_purpose_not_by_default`], nhưng phía
/// **TÁCH**: AC6 khoá phía đó cho `merge_segments`; cả hai lệnh đi qua CHUNG một
/// `write_regroup` (`commands/segment.rs`), nên khoảng hở là một ca test chưa viết, không
/// một dòng sản phẩm còn thiếu. Ca này khoá đúng vế mà `regroup::split_at`'s doc-comment
/// khai: mảnh ĐẦU giữ nguyên bản dịch VÀ xuất xứ của hàng gốc (AD-47 ④), mọi mảnh SAU mang
/// `target_text`/`translation_origin` RỖNG — không một cột nào rơi về `DEFAULT` ngoài ý muốn.
#[test]
fn a_row_born_from_split_has_every_column_set_on_purpose_not_by_default() {
    use thoixao_lib::commands::segment::TRANSLATION_ORIGIN_SELF;

    let root = temp_dir("split-cot-14-column");
    let opened = create_work_from_text(&root, "Cot split", "zh", "", "一二三四。".to_owned())
        .expect("tao tac pham");

    let id = read_all_segment_rows(&opened)[0].0;
    save_segment_targets(
        Some(&opened),
        1,
        &[SegmentTargetEdit {
            id,
            target_text: "Mot hai ba bon.".to_owned(),
        }],
    )
    .expect("ghi ban dich");
    confirm_segment(Some(&opened), id).expect("xac nhan -- day la cho xuat xu duoc dat");

    // Cat sau ky tu thu hai cua "一二三四。" (5 ky tu) -- mot lat bat ky nam GIUA nguon, khong
    // cham hai dau (`split_at` tu choi ca do).
    let out = split_segment(Some(&opened), id, vec![2]).expect("tach that bai");
    assert_eq!(
        out.new_segments.len(),
        2,
        "mot lat cat sinh dung HAI hang moi"
    );
    let (dau_id, sau_id) = (out.new_segments[0].id, out.new_segments[1].id);

    let rows = read_all_segment_rows(&opened);
    let dau = rows
        .iter()
        .find(|r| r.0 == dau_id)
        .expect("manh dau phai doc lai duoc");
    let sau = rows
        .iter()
        .find(|r| r.0 == sau_id)
        .expect("manh sau phai doc lai duoc");

    assert_eq!(
        (dau.8.as_str(), dau.12.as_str()),
        ("Mot hai ba bon.", TRANSLATION_ORIGIN_SELF),
        "manh DAU giu tron ban dich VA xuat xu cua hang goc (AD-47 ④, doc-comment split_at)"
    );
    assert_eq!(
        (sau.8.as_str(), sau.12.as_str()),
        ("", ""),
        "manh SAU khong co ban dich -- xuat xu phai RONG, khong roi ve gia tri cua hang goc \
         (mot xuat xu KHONG rong tren mot `target_text` rong la mot hang TU MAU THUAN)"
    );
    assert_eq!(
        dau.13, None,
        "vai KHONG nhan ban tren mot hang moi (Story 6.13)"
    );
    assert_eq!(
        sau.13, None,
        "vai KHONG nhan ban tren mot hang moi (Story 6.13)"
    );
    assert_eq!(
        dau.9, "draft",
        "AC3 cua 2.8: hang moi CHUA xac nhan, ke ca khi hang goc DA"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 5.7 — vị trí làm việc của Chương (`chapter_position`, AD-3). §I/O Matrix.
// ═════════════════════════════════════════════════════════════════════════════════

/// §I/O Matrix "Chương chưa từng mở" — không hàng `chapter_position` nào ⇒ `caret_segment_id`
/// là segment ĐẦU theo `(ord, id)` (AC5), và một lượt ĐỌC không tự ghi một hàng nào.
#[test]
fn a_chapter_never_worked_on_reports_the_first_segment_as_caret_without_writing_a_position_row() {
    let root = temp_dir("5-7-position-never-worked");
    let opened = create_work_from_text(
        &root,
        "5.7 chua tung mo",
        "zh",
        "",
        "Cau mot。Cau hai。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert_eq!(
        loaded.caret_segment_id,
        Some(loaded.segments[0].id),
        "AC5: Chuong chua tung mo phai roi caret vao segment DAU theo (ord, id)"
    );

    let rows: i64 = opened
        .store
        .read(|conn| {
            conn.query_row("SELECT COUNT(*) FROM chapter_position", [], |row| {
                row.get(0)
            })
        })
        .expect("dem hang chapter_position that bai");
    assert_eq!(
        rows, 0,
        "mot luot DOC khong duoc phep tu ghi mot hang chapter_position"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Ghi vị trí" + "Chương đã từng làm việc" — ghi rồi đọc lại TRONG CÙNG một
/// phiên phải khớp nguyên văn, và `save_chapter_position` là một UPSERT (ghi lần hai GHI ĐÈ,
/// không cộng dồn).
#[test]
fn a_saved_chapter_position_is_reported_back_as_caret_segment_id_and_a_second_save_overwrites_it() {
    let root = temp_dir("5-7-position-roundtrip");
    let opened = create_work_from_text(
        &root,
        "5.7 vi tri",
        "zh",
        "",
        "Cau mot。Cau hai。Cau ba。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    let second = loaded.segments[1].id;
    let third = loaded.segments[2].id;

    save_chapter_position(Some(&opened), loaded.chapter_id, second).expect("ghi vi tri that bai");
    let after_first_save =
        read_open_chapter_segments(Some(&opened)).expect("nap lai sau lan ghi dau");
    assert_eq!(
        after_first_save.caret_segment_id,
        Some(second),
        "vi tri da luu phai doc lai DUNG NGUYEN VAN"
    );

    // UPSERT — ghi lan hai GHI DE, khong cong don thanh hai hang.
    save_chapter_position(Some(&opened), loaded.chapter_id, third).expect("ghi vi tri lan hai");
    let after_second_save =
        read_open_chapter_segments(Some(&opened)).expect("nap lai sau lan ghi hai");
    assert_eq!(after_second_save.caret_segment_id, Some(third));

    let rows: i64 = opened
        .store
        .read(|conn| {
            conn.query_row("SELECT COUNT(*) FROM chapter_position", [], |row| {
                row.get(0)
            })
        })
        .expect("dem hang chapter_position that bai");
    assert_eq!(
        rows, 1,
        "UPSERT phai giu DUNG MOT hang cho moi Chuong, khong cong don"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Vị trí trỏ vào segment ĐÃ VỀ HƯU" — rơi về segment ĐẦU còn sống, kèm chẩn
/// đoán (không được trả một id mà lưới không dựng ô cho).
#[test]
fn a_position_pointing_at_a_retired_segment_falls_back_to_the_first_living_segment() {
    use thoixao_lib::commands::segment::split_segment;

    let root = temp_dir("5-7-position-retired");
    let opened = create_work_from_text(
        &root,
        "5.7 vi tri ve huu",
        "zh",
        "",
        "Cau dau tien that dai de con tach duoc。Cau hai。Cau ba。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    let first_id = loaded.segments[0].id;
    save_chapter_position(Some(&opened), loaded.chapter_id, first_id)
        .expect("ghi vi tri vao cau dau");

    // Tach cau DAU -- no VE HUU, hai manh moi ra doi o dau danh sach (ord nho nhat).
    let cut = loaded.segments[0].source_text.chars().count() / 2;
    let out = split_segment(Some(&opened), first_id, vec![cut]).expect("tach cau dau that bai");
    assert!(
        out.retired.iter().any(|r| r.id == first_id),
        "cau dau phai VE HUU sau lenh tach"
    );

    let after = read_open_chapter_segments(Some(&opened)).expect("nap lai sau khi tach");
    let first_living = after
        .segments
        .first()
        .expect("phai con it nhat mot segment song")
        .id;
    assert_eq!(
        after.caret_segment_id,
        Some(first_living),
        "vi tri tro vao mot segment DA VE HUU phai roi ve segment DAU CON SONG, khong tra ve \
         mot id ma luoi khong con dung o cho"
    );
    assert_ne!(
        after.caret_segment_id,
        Some(first_id),
        "segment da ve huu khong duoc tra ve nguyen id cua no"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Chương không có segment nào" — `caret_segment_id = None`, không một id bịa.
#[test]
fn an_empty_chapter_reports_no_caret_segment() {
    let root = temp_dir("5-7-position-empty-chapter");
    let opened = create_work_from_text(&root, "5.7 chuong rong", "en", "", "One.".to_owned())
        .expect("tao tac pham that bai");

    let chapter_id = opened.chapter_id.expect("open chapter");
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute("DELETE FROM segment WHERE chapter_id = ?1", [chapter_id])?;
            Ok(())
        })
        .expect("xoa segment that bai");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert!(loaded.segments.is_empty());
    assert_eq!(
        loaded.caret_segment_id, None,
        "Chuong khong con segment nao -- caret phai la None, khong mot id bia"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Ghi vị trí cho Chương không thuộc kho" — không hàng nào được ghi, lỗi CÓ TÊN
/// tái dùng (`segment.chapter_not_found`).
#[test]
fn saving_a_chapter_position_for_an_unknown_chapter_is_refused_and_writes_nothing() {
    let root = temp_dir("5-7-position-unknown-chapter");
    let opened = create_work_from_text(&root, "5.7 chuong la", "en", "", "One.".to_owned())
        .expect("tao tac pham that bai");

    let bogus_chapter_id = opened.chapter_id.expect("open chapter") + 999;
    let err = save_chapter_position(Some(&opened), bogus_chapter_id, 1)
        .expect_err("chapter_id la phai la mot loi");
    assert_eq!(err.code(), "segment.chapter_not_found");
    assert_eq!(err.message_key(), MessageKey::SegmentChapterNotFound);

    let rows: i64 = opened
        .store
        .read(|conn| {
            conn.query_row("SELECT COUNT(*) FROM chapter_position", [], |row| {
                row.get(0)
            })
        })
        .expect("dem hang chapter_position that bai");
    assert_eq!(rows, 0, "khong hang nao duoc ghi khi chapter_id sai");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// Chưa Tác phẩm nào mở ⇒ `save_chapter_position` trả `project.no_work_open` — cùng khoá
/// tái dùng với mọi lệnh Chương/segment khác.
#[test]
fn saving_a_chapter_position_without_an_open_work_reuses_the_named_error() {
    let err = save_chapter_position(None, 1, 1).expect_err("chua Tac pham nao mo phai la mot loi");
    assert_eq!(err.code(), "work.none_open");
    assert_eq!(err.message_key(), MessageKey::WorkNoneOpen);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 5.8 — đóng mục `deferred` #1 của Story 5.7: `save_chapter_position` nay kiểm CẶP
// `(chapter_id, segment_id)`, không chỉ `chapter_id` tồn tại.
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn saving_a_position_on_a_retired_segment_of_the_same_chapter_is_refused_and_keeps_the_old_position()
 {
    use thoixao_lib::commands::segment::split_segment;

    let root = temp_dir("6-position-retired-same-chapter");
    let opened = create_work_from_text(
        &root,
        "6 ve huu cung chuong",
        "zh",
        "",
        "Cau dau tien that dai de con tach duoc。Cau hai。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    let chapter_id = loaded.chapter_id;
    let first_id = loaded.segments[0].id;
    let second_id = loaded.segments[1].id;
    save_chapter_position(Some(&opened), chapter_id, second_id).expect("ghi vi tri hop le");
    let read_position = |open: &thoixao_lib::commands::project::OpenWork| -> (i64, String) {
        open.store
            .read(move |conn| {
                conn.query_row(
                    "SELECT segment_id, updated_at FROM chapter_position WHERE chapter_id = ?1",
                    [chapter_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
            })
            .expect("doc chapter_position that bai")
    };
    let before = read_position(&opened);

    let cut = loaded.segments[0].source_text.chars().count() / 2;
    split_segment(Some(&opened), first_id, vec![cut]).expect("tach cau dau that bai");

    let err = save_chapter_position(Some(&opened), chapter_id, first_id)
        .expect_err("cau ve huu phai bi tu choi");
    assert_eq!(err.code(), "segment.not_found");
    assert_eq!(read_position(&opened), before);

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Ghi vị trí lệch cặp" — `segment_id` tồn tại thật, nhưng thuộc một Chương
/// KHÁC `chapter_id` được chỉ ⇒ **0 hàng ghi**, `segment.not_found` (đóng mục `deferred` #1
/// của Story 5.7).
#[test]
fn saving_a_position_whose_segment_belongs_to_another_chapter_writes_nothing() {
    let root = temp_dir("5-8-position-cross-chapter");
    let opened = create_work_from_text(&root, "5.8 cap lech", "zh", "", "一。".to_owned())
        .expect("tao tac pham that bai");
    let chapter_a = opened.chapter_id.expect("open chapter");

    // Chương thứ hai, cùng khuôn `a_segment_id_from_another_chapter_is_refused_and_never_crosses_over`.
    let chapter_b: i64 = opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "INSERT INTO chapter (ord, title, source_text, status, created_at, updated_at) \
                 SELECT 2, 'Chuong hai', 'Nhi。', status, created_at, updated_at \
                 FROM chapter WHERE id = ?1",
                [chapter_a],
            )?;
            let other: i64 = tx.query_row("SELECT id FROM chapter WHERE ord = 2", [], |r| r.get(0))?;
            tx.execute(
                "INSERT INTO segment (chapter_id, ord, source_text, is_paragraph_end, created_at, updated_at) \
                 VALUES (?1, 1, 'Nhi。', 0, strftime('%Y-%m-%dT%H:%M:%fZ','now'), \
                 strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
                [other],
            )?;
            Ok(other)
        })
        .expect("bom Chuong thu hai that bai");

    let segment_of_b: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT id FROM segment WHERE chapter_id = ?1",
                [chapter_b],
                |r| r.get(0),
            )
        })
        .expect("doc segment cua Chuong B that bai");

    // `chapter_a` CÓ THẬT, `segment_of_b` CÓ THẬT -- nhưng chúng KHÔNG PHẢI một cặp: đúng
    // hình dạng cặp lệch mà lượt tách của Story 5.8 sinh ra được (segment ĐỔI `chapter_id`).
    let err = save_chapter_position(Some(&opened), chapter_a, segment_of_b)
        .expect_err("mot cap (chapter_id, segment_id) lech phai bi tu choi");
    assert_eq!(err.code(), "segment.not_found");
    assert_eq!(err.message_key(), MessageKey::SegmentNotFound);

    let rows: i64 = opened
        .store
        .read(|conn| {
            conn.query_row("SELECT COUNT(*) FROM chapter_position", [], |row| {
                row.get(0)
            })
        })
        .expect("dem hang chapter_position that bai");
    assert_eq!(
        rows, 0,
        "khong hang nao duoc ghi khi cap (chapter_id, segment_id) lech nhau"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Vị trí làm việc theo câu qua lượt tách" — `chapter_position(A) → s` và `s`
/// dời sang B ⇒ hàng vị trí dời THEO, cùng câu, đúng Chương. `save_chapter_position` trên cặp
/// CŨ `(A, s)` bị từ chối sau lượt tách vì `s` không còn thuộc A nữa.
#[test]
fn a_split_moves_the_remembered_position_row_to_the_new_chapter() {
    let root = temp_dir("5-8-split-moves-position");
    let mut opened = create_work_from_text(
        &root,
        "5.8 vi tri theo tach",
        "zh",
        "",
        "Cau mot。Cau hai。Cau ba。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_a = opened.chapter_id.expect("open chapter");

    let loaded = read_open_chapter_segments(Some(&opened)).expect("nap segment that bai");
    assert_eq!(loaded.segments.len(), 3, "fixture phai co dung ba cau");
    let third = loaded.segments[2].id;

    save_chapter_position(Some(&opened), chapter_a, third).expect("ghi vi tri vao cau ba");

    split_chapter_at_segment(Some(&mut opened), third).expect("tach that bai");

    // Chương MỚI B nhận câu 3 (điểm cắt) -- đọc lại chapter_id thật của nó.
    let chapter_b: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT chapter_id FROM segment WHERE id = ?1",
                [third],
                |r| r.get(0),
            )
        })
        .expect("doc lai chapter_id cua cau ba sau tach");
    assert_ne!(
        chapter_b, chapter_a,
        "cau ba la diem cat -- phai doi sang Chuong moi"
    );

    let (position_chapter, position_segment): (i64, i64) = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT chapter_id, segment_id FROM chapter_position",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
        })
        .expect("doc hang chapter_position that bai");
    assert_eq!(
        position_chapter, chapter_b,
        "hang vi tri phai doi theo sang Chuong moi"
    );
    assert_eq!(position_segment, third, "van cung mot cau");

    // Ghi lai tren CAP CU (A, cau ba) sau khi da tach phai bi TU CHOI -- cau ba khong con
    // thuoc A nua.
    let err = save_chapter_position(Some(&opened), chapter_a, third)
        .expect_err("cap CU (A, cau ba) sau lot tach phai bi tu choi");
    assert_eq!(err.code(), "segment.not_found");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

// ═════════════════════════════════════════════════════════════════════════════════
// 🔴 STORY 5.11/5.12 — `read_reading_run` VÀ `core::segment::reading::paragraphs_in_translation`
// ═════════════════════════════════════════════════════════════════════════════════
// 🔵 SỬA 2026-08-30 (Story 5.12) — khối này trước gọi `read_reading_chapter` (Story 5.11),
// đọc một Chương ĐƠN bất kể `chapter.status`. Đường đó nay là `read_reading_run`, đọc một
// LƯỢT ĐỌC chỉ gồm các Chương `Done` — mọi ca dưới đây SỬA TẠI CHỖ: mỗi fixture đặt Chương
// đang đọc thành `Done` (`set_chapter_status`) trước khi gọi, và đọc `run.chapters[0]` thay
// vì đọc thẳng một `ReadingChapter`. Khối ca MỚI (từ `a_continuous_run_stops_before_...`
// trở xuống) phủ trọn §I/O Matrix của Story 5.12 — mốc biên, giá trị lạ, `is_confirmed`,
// `segment_count`.
//
// Fixture chung cho nhóm gom đoạn: "一。二。\n三。四。\n五。" -- ba đoạn nguồn (2 câu, 2 câu,
// 1 câu), tách bằng `。` ở tầng CÂU và bằng `\n` ở tầng ĐOẠN (`core::segment::split`). AC2
// (Story 2.5d) đảm bảo cờ đích SOI GƯƠNG cờ nguồn lúc nhập, nên năm câu này ra khỏi
// `create_work_from_text` với `is_target_paragraph_end` = `[false, true, false, true, false]`
// -- đúng khuôn I/O Matrix của Story 5.11 ("câu 2 và 4 mang is_target_paragraph_end = 1").

/// Ids theo đúng thứ tự `(ord, id)` -- cùng thứ tự mà `read_reading_run` phải giữ.
fn ordered_ids(open: &thoixao_lib::commands::project::OpenWork) -> Vec<i64> {
    open.store
        .read(|conn| {
            let mut stmt = conn.prepare("SELECT id FROM segment ORDER BY ord, id")?;
            let rows = stmt.query_map([], |row| row.get::<_, i64>(0))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .expect("doc danh sach id segment that bai")
}

fn set_omitted(open: &thoixao_lib::commands::project::OpenWork, ids: &[i64]) {
    for &id in ids {
        open.store
            .write(move |tx: &Transaction<'_>| {
                tx.execute("UPDATE segment SET is_omitted = 1 WHERE id = ?1", [id])?;
                Ok(())
            })
            .expect("dat is_omitted = 1 that bai");
    }
}

/// **THÊM Story 5.12.** Chương ĐANG MỞ chỉ đi vào dãy đọc khi nó `Done` — mọi fixture của
/// nhóm gom đoạn (kế thừa từ Story 5.11) phải đặt trạng thái này TRƯỚC khi gọi
/// `read_reading_run`. Đi qua `set_chapter_status` — đường DUY NHẤT ghi `chapter.status`
/// (Code Map của story), không một `UPDATE` tay.
fn make_done(open: &mut thoixao_lib::commands::project::OpenWork, chapter_id: i64) {
    translate_every_segment(open);
    set_chapter_status(Some(open), chapter_id, "done").expect("dat trang thai done that bai");
}

/// Gives every segment still without a translation a non-empty `target_text`, so a grouping
/// fixture reads as paragraphs instead of an untranslated block.
fn translate_every_segment(open: &thoixao_lib::commands::project::OpenWork) {
    open.store
        .write(|tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = 'Dich ' || id WHERE trim(target_text) = ''",
                [],
            )
        })
        .expect("dien ban dich cho moi cau that bai");
}

fn set_target_directly(
    open: &thoixao_lib::commands::project::OpenWork,
    segment_id: i64,
    target: &str,
) {
    let target = target.to_owned();
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1 WHERE id = ?2",
                (target, segment_id),
            )
        })
        .expect("dat target_text truc tiep that bai");
}

/// The `Paragraph` blocks of a chapter, in order.
fn paragraph_blocks(
    chapter: &thoixao_lib::commands::segment::ReadingChapter,
) -> Vec<&Vec<thoixao_lib::commands::segment::ReadingSegment>> {
    chapter
        .blocks
        .iter()
        .filter_map(|block| match block {
            thoixao_lib::commands::segment::ReadingBlock::Paragraph { segments } => Some(segments),
            thoixao_lib::commands::segment::ReadingBlock::Untranslated { .. } => None,
        })
        .collect()
}

/// Every block as `P[index…]` or `U[index…]` (1-based positions in `ordered_ids`).
fn block_shapes(
    ids: &[i64],
    chapter: &thoixao_lib::commands::segment::ReadingChapter,
) -> Vec<(char, Vec<usize>)> {
    let pos = |id: i64| ids.iter().position(|&x| x == id).expect("id la thanh vien") + 1;
    chapter
        .blocks
        .iter()
        .map(|block| match block {
            thoixao_lib::commands::segment::ReadingBlock::Paragraph { segments } => {
                ('P', segments.iter().map(|s| pos(s.id)).collect())
            }
            thoixao_lib::commands::segment::ReadingBlock::Untranslated { segment_ids } => {
                ('U', segment_ids.iter().map(|&id| pos(id)).collect())
            }
        })
        .collect()
}

/// **THÊM Story 5.12.** Đặt `chapter.status` bằng SQL TRỰC TIẾP — dùng CHỈ cho ca "trạng
/// thái lạ" (một giá trị ngoài bốn giá trị của `LifecycleStatus`): `set_chapter_status` từ
/// chối một giá trị như vậy ở tầng Rust (§Always), nên không đường sản phẩm nào ghi được nó
/// — đúng cách bộ ca của Story 5.4 đã dựng ca tương tự ("Ca hợp đồng dựng trạng thái đó bằng
/// SQL trực tiếp").
fn set_chapter_status_raw(
    open: &thoixao_lib::commands::project::OpenWork,
    chapter_id: i64,
    status: &str,
) {
    let status = status.to_owned();
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE chapter SET status = ?1 WHERE id = ?2",
                (status, chapter_id),
            )
        })
        .expect("dat status Chuong bang SQL truc tiep that bai");
}

/// **THÊM Story 5.12.** Đặt `segment.status` bằng SQL TRỰC TIẾP — chỉ dùng để dựng fixture
/// "câu đã xác nhận"/"câu chưa xác nhận" mà không phải lo điều kiện `target_text` không rỗng
/// của `confirm_segment` (AC13/AC14 của Story 2.7, không liên quan gì tới story này).
fn set_segment_status_directly(
    open: &thoixao_lib::commands::project::OpenWork,
    segment_id: i64,
    status: &str,
) {
    let status = status.to_owned();
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET status = ?1 WHERE id = ?2",
                (status, segment_id),
            )
        })
        .expect("dat status segment truc tiep that bai");
}

/// **THÊM Story 5.12.** Xoá hẳn một hàng `chapter` bằng SQL TRỰC TIẾP — dựng ca "hàng Chương
/// biến mất" của §I/O Matrix; không đường sản phẩm nào xoá Chương hôm nay.
fn delete_chapter_row_directly(open: &thoixao_lib::commands::project::OpenWork, chapter_id: i64) {
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute("DELETE FROM chapter WHERE id = ?1", [chapter_id])
        })
        .expect("xoa hang chapter truc tiep that bai");
}

/// Rút gọn `paragraphs` của MỘT `ReadingChapter` về một dạng dễ so sánh: mỗi đoạn là danh
/// sách các CHỈ SỐ (1-based, theo `ordered_ids`) của các câu còn sống trong nó -- vị trí thật
/// của id, không giá trị `id` tuyệt đối (id là `AUTOINCREMENT`, khác nhau giữa các Tác phẩm).
fn paragraph_shapes(
    ids: &[i64],
    chapter: &thoixao_lib::commands::segment::ReadingChapter,
) -> Vec<Vec<usize>> {
    paragraph_blocks(chapter)
        .into_iter()
        .map(|segments| {
            segments
                .iter()
                .map(|s| {
                    ids.iter()
                        .position(|&id| id == s.id)
                        .expect("id la thanh vien")
                        + 1
                })
                .collect()
        })
        .collect()
}

/// **Ca thường nhất** — ba đoạn cắt đúng theo cờ ĐÍCH, không một câu nào bị cắt bỏ.
#[test]
fn a_chapter_with_no_omissions_groups_into_paragraphs_by_the_target_flag() {
    let root = temp_dir("5-11-basic-grouping");
    let mut opened = create_work_from_text(
        &root,
        "5.11 Co ban",
        "zh",
        "",
        "一。二。\n三。四。\n五。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    assert_eq!(ids.len(), 5, "fixture phai co dung nam cau");

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert_eq!(
        run.chapters.len(),
        1,
        "mot Tac pham mot Chuong done ⇒ dung mot Chuong trong day"
    );
    let chapter = &run.chapters[0];
    assert_eq!(chapter.chapter_id, opened.chapter_id.expect("open chapter"));
    assert_eq!(
        chapter.chapter_ord, 1,
        "Chuong duy nhat cua mot Tac pham moi tao mang ord = 1"
    );
    assert_eq!(
        paragraph_shapes(&ids, chapter),
        vec![vec![1, 2], vec![3, 4], vec![5]],
        "ba doan phai cat dung theo co dich, khop I/O Matrix cua story"
    );
    assert_eq!(
        run.frontier.kind,
        ReadingFrontierKind::EndOfWork,
        "mot Chuong duy nhat, da done ⇒ het Tac pham, khong Chuong nao chan"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// **Câu đã cắt bỏ vắng mặt hoàn toàn** — không chỗ trống, không `[…]`, không phần tử rỗng.
#[test]
fn an_omitted_sentence_leaves_no_trace_in_the_reading_paragraphs() {
    let root = temp_dir("5-11-omitted-leaves-no-trace");
    let mut opened = create_work_from_text(
        &root,
        "5.11 Cat bo",
        "zh",
        "",
        "一。二。\n三。四。\n五。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    // Cau thu ba: giua doan hai, KHONG mang co ket doan -- cat bo no khong dung cham toi
    // ranh gioi doan nao ca.
    set_omitted(&opened, &[ids[2]]);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let chapter = &run.chapters[0];
    assert_eq!(
        paragraph_shapes(&ids, chapter),
        vec![vec![1, 2], vec![4], vec![5]],
        "cau 3 phai bien mat hoan toan, khong doan rong nao lot ra day"
    );
    for segments in paragraph_blocks(chapter) {
        assert!(
            segments.iter().all(|s| s.id != ids[2]),
            "id cua cau da cat bo khong duoc xuat hien o bat ky doan nao"
        );
    }

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// **Cờ kết đoạn nằm TRÊN chính câu bị cắt bỏ vẫn giữ được ranh giới** — cờ chuyển cho câu
/// còn sống liền trước; hai đoạn không bị gộp làm một. Đây là ca biên trung tâm của Task 1.
#[test]
fn a_paragraph_end_flag_on_an_omitted_sentence_still_closes_the_paragraph() {
    let root = temp_dir("5-11-flag-transfers-on-omission");
    let mut opened = create_work_from_text(
        &root,
        "5.11 Co chuyen",
        "zh",
        "",
        "一。二。\n三。四。\n五。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    // Cau thu hai: mang co ket doan CUA CHINH NO (dong doan mot) -- cat bo no.
    set_omitted(&opened, &[ids[1]]);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let chapter = &run.chapters[0];
    assert_eq!(
        paragraph_shapes(&ids, chapter),
        vec![vec![1], vec![3, 4], vec![5]],
        "doan phai ket sau cau 1 -- co chuyen cho cau con song lien truoc, KHONG gop doan \
         mot va doan hai lam mot"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// **Cả một đoạn bị cắt bỏ** ⇒ đoạn đó biến mất trọn vẹn, không một đoạn rỗng nào lọt ra dây.
#[test]
fn an_entirely_omitted_paragraph_produces_no_empty_paragraph() {
    let root = temp_dir("5-11-whole-paragraph-omitted");
    let mut opened = create_work_from_text(
        &root,
        "5.11 Ca doan",
        "zh",
        "",
        "一。二。\n三。四。\n五。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    // Doan hai tron ven: cau ba VA cau bon.
    set_omitted(&opened, &[ids[2], ids[3]]);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let chapter = &run.chapters[0];
    assert_eq!(
        paragraph_shapes(&ids, chapter),
        vec![vec![1, 2], vec![5]],
        "doan giua phai bien mat TRON VEN -- khong mot doan rong nao dai dien cho no"
    );
    assert!(
        paragraph_blocks(chapter).iter().all(|p| !p.is_empty()),
        "khong doan nao duoc phep rong"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// **Chưa mở Tác phẩm nào** ⇒ `err.work.none_open` — cùng khoá mà `read_open_chapter_segments`
/// đã dùng, không một khoá thứ hai cho cùng một câu (§Design Notes của story: tái dùng
/// `no_work_open()`).
#[test]
fn reading_a_run_without_an_open_work_fails_with_work_none_open() {
    let err = read_reading_run(None).expect_err("khong Tac pham nao mo phai bi tu choi");
    assert_eq!(err.code(), "work.none_open");
}

/// Fixture: "一。二。\n三。四。\n五。" with a translation on every sentence except `blank`.
fn open_reading_fixture_with_blanks(
    tag: &str,
    blank: &[(usize, &str)],
) -> (thoixao_lib::commands::project::OpenWork, Vec<i64>) {
    let root = temp_dir(tag);
    let mut opened = create_work_from_text(
        &root,
        "5.19 Chua dich",
        "zh",
        "",
        "一。二。\n三。四。\n五。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id);
    let ids = ordered_ids(&opened);
    for &(index, target) in blank {
        set_target_directly(&opened, ids[index - 1], target);
    }
    (opened, ids)
}

fn finish_reading_fixture(opened: thoixao_lib::commands::project::OpenWork) {
    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

#[test]
fn a_trailing_untranslated_stretch_across_two_paragraphs_becomes_one_block_of_six_ids() {
    let root = temp_dir("5-19-trailing-run");
    let mut opened = create_work_from_text(
        &root,
        "5.19 Duoi",
        "zh",
        "",
        "一。二。三。四。五。\n六。七。八。九。十。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id);
    let ids = ordered_ids(&opened);
    assert_eq!(ids.len(), 10);
    for &id in &ids[4..] {
        set_target_directly(&opened, id, "");
    }

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let chapter = &run.chapters[0];
    assert_eq!(
        block_shapes(&ids, chapter),
        vec![('P', vec![1, 2, 3, 4]), ('U', vec![5, 6, 7, 8, 9, 10])],
        "sau bon cau da dich la mot khoi 6 id, gop qua bien doan; cau dau la cau thu 5"
    );
    assert_eq!(chapter.segment_count, 10);
    finish_reading_fixture(opened);
}

#[test]
fn an_omitted_sentence_inside_an_untranslated_stretch_neither_counts_nor_splits_it() {
    let (opened, ids) =
        open_reading_fixture_with_blanks("5-19-omitted-inside-run", &[(1, ""), (3, "")]);
    set_target_directly(&opened, ids[1], "");
    set_omitted(&opened, &[ids[1]]);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert_eq!(
        block_shapes(&ids, &run.chapters[0]),
        vec![('U', vec![1, 3]), ('P', vec![4]), ('P', vec![5])],
        "U, O, U gop thanh mot khoi hai id; cau cat bo khong co mat"
    );
    finish_reading_fixture(opened);
}

#[test]
fn reading_drops_the_line_breaks_at_either_end_of_a_translation_and_keeps_the_inner_one() {
    let (opened, _) = open_reading_fixture_with_blanks(
        "reading-edge-line-breaks",
        &[
            (1, "Mot.\n"),
            (2, "Hai.\n\n"),
            (3, "\nBa."),
            (4, "Bon\nnam."),
        ],
    );

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let texts: Vec<&str> = paragraph_blocks(&run.chapters[0])
        .into_iter()
        .flatten()
        .map(|s| s.target_text.as_str())
        .collect();
    assert_eq!(texts[..4], ["Mot.", "Hai.", "Ba.", "Bon\nnam."]);
    finish_reading_fixture(opened);
}

#[test]
fn a_paragraph_interrupted_by_an_untranslated_stretch_splits_into_two_paragraph_blocks() {
    let (opened, ids) = open_reading_fixture_with_blanks("5-19-split-paragraph", &[(4, "")]);
    set_target_directly(&opened, ids[1], " \n ");

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert_eq!(
        block_shapes(&ids, &run.chapters[0]),
        vec![
            ('P', vec![1]),
            ('U', vec![2]),
            ('P', vec![3]),
            ('U', vec![4]),
            ('P', vec![5]),
        ],
        "khoang trang la chua dich; mot doan bi chen giua tach thanh hai khoi doan"
    );
    finish_reading_fixture(opened);
}

#[test]
fn a_chapter_whose_every_sentence_is_untranslated_reads_as_a_single_untranslated_block() {
    let (opened, ids) = open_reading_fixture_with_blanks(
        "5-19-all-blank",
        &[(1, ""), (2, ""), (3, ""), (4, ""), (5, "")],
    );
    let chapter_id = opened.chapter_id.expect("open chapter");
    set_chapter_status_raw(&opened, chapter_id, "in_progress");

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert_eq!(
        block_shapes(&ids, &run.chapters[0]),
        vec![('U', vec![1, 2, 3, 4, 5])]
    );
    finish_reading_fixture(opened);
}

#[test]
fn the_serialized_run_never_carries_the_source_text_of_an_untranslated_sentence() {
    let (opened, ids) = open_reading_fixture_with_blanks("5-19-no-source", &[(2, ""), (3, "")]);
    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let json = serde_json::to_string(&run).expect("serialize ReadingRun");
    let source_of = |index: usize| -> String {
        let id = ids[index - 1];
        opened
            .store
            .read(move |conn| {
                conn.query_row("SELECT source_text FROM segment WHERE id = ?1", [id], |r| {
                    r.get::<_, String>(0)
                })
            })
            .expect("doc source_text")
    };
    for index in [2, 3] {
        let source = source_of(index);
        assert!(!source.is_empty());
        assert!(
            !json.contains(&source),
            "nguyen van {source:?} cua cau chua dich khong duoc nam tren day: {json}"
        );
    }
    assert!(
        json.contains(&source_of(1)),
        "cau da dich van mang nguyen van o hai dau"
    );
    finish_reading_fixture(opened);
}

// ═════════════════════════════════════════════════════════════════════════════════
// 🔴 STORY 5.12 — MỐC BIÊN (`ReadingFrontier`), GIÁ TRỊ LẠ, `is_confirmed`, `segment_count`
// ═════════════════════════════════════════════════════════════════════════════════
// Mỗi tên hàm dưới đây là MỘT hàng của §I/O & Edge-Case Matrix — xem tên hàng tương ứng
// trong doc-comment kèm theo.

/// §I/O Matrix "Đọc liên tục" — dãy BA Chương `done` liên tiếp, dừng TRƯỚC Chương thứ tư
/// `in_progress`; `frontier.kind = "next-not-done"`, `frontier.chapter` nêu đích danh Chương
/// thứ tư.
///
/// Dựng bốn Chương một-câu-mỗi-Chương bằng BA lượt `split_chapter_at_segment` liên tiếp,
/// dời con trỏ `opened.chapter_id.expect("open chapter")` sang nửa SAU sau mỗi lượt (`split_chapter_at_segment` GIỮ
/// NGUYÊN con trỏ ở nửa TRƯỚC — xem doc-comment của nó — nên phải tự dời để lượt tách kế tiếp
/// nhắm đúng Chương chứa segment cần cắt).
#[test]
fn a_continuous_run_stops_before_a_chapter_that_is_not_yet_done() {
    let root = temp_dir("5-12-continuous-run-stops-at-not-done");
    let mut opened = create_work_from_text(
        &root,
        "5.12 Lien tuc",
        "zh",
        "",
        "一。\n二。\n三。\n四。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_a = opened.chapter_id.expect("open chapter");

    let ids = ordered_ids(&opened);
    assert_eq!(
        ids.len(),
        4,
        "fixture phai co dung bon cau, mot cau mot Chuong sau khi tach"
    );

    let (id2, id3, id4) = (ids[1], ids[2], ids[3]);

    // Tach lan 1: A = [cau 1], moi = [cau 2, cau 3, cau 4].
    split_chapter_at_segment(Some(&mut opened), id2).expect("tach lan 1 that bai");
    let chapter_b: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row("SELECT chapter_id FROM segment WHERE id = ?1", [id2], |r| {
                r.get(0)
            })
        })
        .expect("doc chapter_id cua cau 2 sau tach lan 1");
    opened.chapter_id = Some(chapter_b);

    // Tach lan 2: B = [cau 2], moi = [cau 3, cau 4].
    split_chapter_at_segment(Some(&mut opened), id3).expect("tach lan 2 that bai");
    let chapter_c: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row("SELECT chapter_id FROM segment WHERE id = ?1", [id3], |r| {
                r.get(0)
            })
        })
        .expect("doc chapter_id cua cau 3 sau tach lan 2");
    opened.chapter_id = Some(chapter_c);

    // Tach lan 3: C = [cau 3], moi = [cau 4].
    split_chapter_at_segment(Some(&mut opened), id4).expect("tach lan 3 that bai");
    let chapter_d: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row("SELECT chapter_id FROM segment WHERE id = ?1", [id4], |r| {
                r.get(0)
            })
        })
        .expect("doc chapter_id cua cau 4 sau tach lan 3");

    make_done(&mut opened, chapter_a);
    make_done(&mut opened, chapter_b);
    make_done(&mut opened, chapter_c);
    set_chapter_status(Some(&mut opened), chapter_d, "not_started")
        .expect("dat not_started that bai");

    opened.chapter_id = Some(chapter_a);
    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");

    assert_eq!(
        run.chapters.len(),
        3,
        "dung ba Chuong done duoc dua vao day"
    );
    assert_eq!(
        run.chapters
            .iter()
            .map(|c| c.chapter_id)
            .collect::<Vec<_>>(),
        vec![chapter_a, chapter_b, chapter_c],
        "day phai theo dung thu tu (ord, id), bat dau TAI Chuong dang mo"
    );
    assert_eq!(run.frontier.kind, ReadingFrontierKind::NextUnreadable);
    let frontier_chapter = run
        .frontier
        .chapter
        .as_ref()
        .expect("kind == NextUnreadable ⇒ chapter phai Some");
    assert_eq!(
        frontier_chapter.chapter_id, chapter_d,
        "moc bien phai neu dich danh Chuong thu tu"
    );
    assert_eq!(frontier_chapter.status, "not_started");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Đọc qua" — Done, InProgress và Paused đều đọc được; mốc biên chỉ ở Chương
/// `not_started`.
#[test]
fn a_run_reads_through_done_in_progress_and_paused_chapters_and_stops_at_not_started() {
    let root = temp_dir("5-19-read-through");
    let mut opened = create_work_from_text(
        &root,
        "5.19 Doc qua",
        "zh",
        "",
        "一。\n二。\n三。\n四。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let ids = ordered_ids(&opened);
    let mut chapters = vec![opened.chapter_id.expect("open chapter")];
    for &id in &ids[1..] {
        split_chapter_at_segment(Some(&mut opened), id).expect("tach that bai");
        let next: i64 = opened
            .store
            .read(move |conn| {
                conn.query_row("SELECT chapter_id FROM segment WHERE id = ?1", [id], |r| {
                    r.get(0)
                })
            })
            .expect("doc chapter_id");
        opened.chapter_id = Some(next);
        chapters.push(next);
    }
    translate_every_segment(&opened);
    for (chapter, status) in chapters
        .iter()
        .zip(["done", "in_progress", "paused", "not_started"])
    {
        set_chapter_status(Some(&mut opened), *chapter, status).expect("dat trang thai");
    }
    opened.chapter_id = Some(chapters[0]);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert_eq!(
        run.chapters
            .iter()
            .map(|c| c.chapter_id)
            .collect::<Vec<_>>(),
        chapters[..3].to_vec()
    );
    assert_eq!(run.frontier.kind, ReadingFrontierKind::NextUnreadable);
    let frontier_chapter = run.frontier.chapter.as_ref().expect("chapter phai Some");
    assert_eq!(frontier_chapter.chapter_id, chapters[3]);
    assert_eq!(frontier_chapter.status, "not_started");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Chạm biên ngay" — Chương đang mở CHƯA `done` ⇒ `chapters` rỗng, mốc biên trỏ
/// vào CHÍNH Chương đang mở.
#[test]
fn opening_a_not_started_chapter_yields_an_empty_run_with_the_frontier_on_itself() {
    let root = temp_dir("5-12-frontier-on-self");
    let mut opened =
        create_work_from_text(&root, "5.12 Cham bien", "zh", "", "一。二。".to_owned())
            .expect("tao tac pham that bai");
    let chapter_id = opened.chapter_id.expect("open chapter");
    set_chapter_status(Some(&mut opened), chapter_id, "not_started")
        .expect("dat not_started that bai");

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert!(
        run.chapters.is_empty(),
        "Chuong dang mo chua bat dau ⇒ khong Chuong nao vao day"
    );
    assert_eq!(run.frontier.kind, ReadingFrontierKind::NextUnreadable);
    let frontier_chapter = run
        .frontier
        .chapter
        .as_ref()
        .expect("kind == NextUnreadable ⇒ chapter phai Some");
    assert_eq!(
        frontier_chapter.chapter_id, chapter_id,
        "moc bien phai tro vao CHINH Chuong dang mo"
    );
    assert_eq!(frontier_chapter.status, "not_started");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Hết Tác phẩm" — mọi Chương từ Chương đang mở tới cuối đều `done` ⇒
/// `frontier.kind = "end-of-work"`, `frontier.chapter = None`.
#[test]
fn every_remaining_chapter_being_done_yields_an_end_of_work_frontier() {
    let root = temp_dir("5-12-end-of-work");
    let mut opened = create_work_from_text(
        &root,
        "5.12 Het tac pham",
        "zh",
        "",
        "一。\n二。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_a = opened.chapter_id.expect("open chapter");

    let ids = ordered_ids(&opened);
    split_chapter_at_segment(Some(&mut opened), ids[1]).expect("tach that bai");
    let chapter_b: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT chapter_id FROM segment WHERE id = ?1",
                [ids[1]],
                |r| r.get(0),
            )
        })
        .expect("doc chapter_id cua cau 2 sau tach");

    make_done(&mut opened, chapter_a);
    make_done(&mut opened, chapter_b);
    opened.chapter_id = Some(chapter_a);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert_eq!(run.chapters.len(), 2, "ca hai Chuong done deu phai vao day");
    assert_eq!(run.frontier.kind, ReadingFrontierKind::EndOfWork);
    assert!(
        run.frontier.chapter.is_none(),
        "kind == EndOfWork ⇒ chapter phai None"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Trạng thái lạ" — Chương kế mang `status = "finished"` (ngoài bốn giá trị của
/// `LifecycleStatus`) ⇒ dãy DỪNG TRƯỚC nó, và `frontier.chapter.status` mang NGUYÊN VĂN giá
/// trị lạ đó — không đoán, không rơi vào một nhãn nào đó.
#[test]
fn an_unknown_status_value_blocks_the_run_and_travels_verbatim_on_the_frontier() {
    let root = temp_dir("5-12-unknown-status");
    let mut opened = create_work_from_text(
        &root,
        "5.12 Trang thai la",
        "zh",
        "",
        "一。\n二。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_a = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_a);

    let ids = ordered_ids(&opened);
    split_chapter_at_segment(Some(&mut opened), ids[1]).expect("tach that bai");
    let chapter_b: i64 = opened
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT chapter_id FROM segment WHERE id = ?1",
                [ids[1]],
                |r| r.get(0),
            )
        })
        .expect("doc chapter_id cua cau 2 sau tach");
    // "finished" NGOAI bon gia tri cua LifecycleStatus -- set_chapter_status se tu choi no,
    // nen day la ca DUY NHAT trong khoi nay phai dat status bang SQL truc tiep.
    set_chapter_status_raw(&opened, chapter_b, "finished");
    opened.chapter_id = Some(chapter_a);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    assert_eq!(
        run.chapters.len(),
        1,
        "day phai dung truoc Chuong mang gia tri la"
    );
    assert_eq!(run.frontier.kind, ReadingFrontierKind::NextUnreadable);
    let frontier_chapter = run
        .frontier
        .chapter
        .as_ref()
        .expect("kind == NextUnreadable ⇒ chapter phai Some");
    assert_eq!(frontier_chapter.chapter_id, chapter_b);
    assert_eq!(
        frontier_chapter.status, "finished",
        "mot gia tri la phai di ra day NGUYEN VAN, khong duoc doan thanh mot trang thai da biet"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Câu chưa xác nhận" — Chương `done`, ba câu `draft` (chưa xác nhận) giữa các
/// câu `confirmed` ⇒ đúng ba câu ấy mang `is_confirmed = false`, các câu còn lại
/// `is_confirmed = true` — dấu hiệu đến từ CHÍNH `segment.status`, không một phép đoán.
#[test]
fn unconfirmed_sentences_in_a_done_chapter_carry_is_confirmed_false() {
    let root = temp_dir("5-12-unconfirmed-sentences");
    let mut opened = create_work_from_text(
        &root,
        "5.12 Chua xac nhan",
        "zh",
        "",
        "一。二。三。四。五。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    assert_eq!(ids.len(), 5, "fixture phai co dung nam cau");
    // Cau 1, 3, 5 xac nhan; cau 2 va 4 (mac dinh 'draft' luc tao) giu nguyen CHUA xac nhan.
    set_segment_status_directly(&opened, ids[0], SEGMENT_STATUS_CONFIRMED);
    set_segment_status_directly(&opened, ids[2], SEGMENT_STATUS_CONFIRMED);
    set_segment_status_directly(&opened, ids[4], SEGMENT_STATUS_CONFIRMED);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let all_segments: Vec<_> = paragraph_blocks(&run.chapters[0])
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(all_segments.len(), 5);
    for segment in &all_segments {
        let should_be_confirmed =
            segment.id == ids[0] || segment.id == ids[2] || segment.id == ids[4];
        assert_eq!(
            segment.is_confirmed, should_be_confirmed,
            "segment id={} phai mang is_confirmed={should_be_confirmed}",
            segment.id
        );
    }

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// **THÊM (lượt rà 2026-08-30, Bản vá 10)** — hai bộ lọc chạy trên CÙNG một dãy segment
/// (`omit::segments_in_translation` cắt câu đã cắt bỏ; `is_confirmed` đánh dấu câu chưa ký)
/// nhưng trước ca này chỉ được kiểm RỜI NHAU, mỗi ca một fixture riêng. Ca này trộn cả hai
/// trong CÙNG một Chương `done`: câu đã cắt bỏ phải vắng mặt HOÀN TOÀN (đúng AC5/AC6 của
/// Story 5.11), và trong số câu CÒN SỐNG, câu chưa ký phải mang `is_confirmed = false` ĐÚNG
/// CHỖ của nó — không bị lệch vị trí bởi việc mấy câu kia đã biến mất.
#[test]
fn omitted_and_unconfirmed_sentences_coexist_correctly_in_the_same_done_chapter() {
    let root = temp_dir("5-12-omitted-and-unconfirmed-mixed");
    let mut opened = create_work_from_text(
        &root,
        "5.12 Tron",
        "zh",
        "",
        "一。二。三。四。五。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    assert_eq!(ids.len(), 5, "fixture phai co dung nam cau");
    // Cau 2 va cau 4: cat bo. Cau 1: xac nhan. Cau 3 va cau 5: giu nguyen 'draft' mac dinh.
    set_omitted(&opened, &[ids[1], ids[3]]);
    set_segment_status_directly(&opened, ids[0], SEGMENT_STATUS_CONFIRMED);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let chapter = &run.chapters[0];
    assert_eq!(
        chapter.segment_count, 5,
        "segment_count dem CA cau da cat bo"
    );

    let all_segments: Vec<_> = paragraph_blocks(chapter).into_iter().flatten().collect();
    let surviving_ids: Vec<i64> = all_segments.iter().map(|s| s.id).collect();
    assert_eq!(
        surviving_ids,
        vec![ids[0], ids[2], ids[4]],
        "cau da cat bo (2 va 4) phai VANG MAT HOAN TOAN, con lai dung ba cau theo dung thu tu"
    );

    let by_id = |id: i64| {
        all_segments
            .iter()
            .find(|s| s.id == id)
            .expect("segment con song phai co mat")
    };
    assert!(
        by_id(ids[0]).is_confirmed,
        "cau 1 da ky ⇒ is_confirmed = true"
    );
    assert!(
        !by_id(ids[2]).is_confirmed,
        "cau 3 van 'draft' ⇒ is_confirmed = false, DUNG CHO cua no"
    );
    assert!(
        !by_id(ids[4]).is_confirmed,
        "cau 5 van 'draft' ⇒ is_confirmed = false, DUNG CHO cua no"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Xong bằng tay" — Chương đặt `done` THỦ CÔNG trong khi còn ba câu `draft` ⇒
/// hành vi Y HỆT ca trên: không đường mã nào phân biệt *"đã xong bằng tay"* với *"đã xong"*
/// (không một cờ `manually_set` nào được đọc ở `read_reading_run`).
#[test]
fn manually_marking_a_chapter_done_behaves_identically_to_any_other_done_chapter() {
    let root = temp_dir("5-12-manual-done");
    let mut opened = create_work_from_text(
        &root,
        "5.12 Xong bang tay",
        "zh",
        "",
        "一。二。三。".to_owned(),
    )
    .expect("tao tac pham that bai");

    let ids = ordered_ids(&opened);
    assert_eq!(
        ids.len(),
        3,
        "fixture phai co dung ba cau, ca ba deu 'draft' mac dinh"
    );

    // Dat done THU CONG trong khi ca ba cau van 'draft' -- khong xac nhan cau nao truoc.
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let all_segments: Vec<_> = paragraph_blocks(&run.chapters[0])
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(
        all_segments.len(),
        3,
        "ca ba cau phai ra day -- 'done' khong xoa cau nao"
    );
    assert!(
        all_segments.iter().all(|s| !s.is_confirmed),
        "ca ba cau van 'draft' ⇒ ca ba mang is_confirmed = false, dung khuon ca tren"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Chương `done` rỗng" — Chương `done`, 0 segment còn sống ⇒ `paragraphs = []`
/// VÀ `segment_count = 0`.
#[test]
fn a_done_chapter_with_no_segments_reads_as_zero_paragraphs_and_zero_segment_count() {
    let root = temp_dir("5-12-empty-chapter");
    let mut opened = create_work_from_text(&root, "5.12 Rong", "zh", "", "   \n  ".to_owned())
        .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    assert!(ids.is_empty(), "fixture phai khong co segment nao");

    let run = read_reading_run(Some(&opened)).expect("Chuong rong khong duoc la mot loi");
    let chapter = &run.chapters[0];
    assert_eq!(chapter.chapter_id, opened.chapter_id.expect("open chapter"));
    assert!(chapter.blocks.is_empty(), "Chuong rong ⇒ blocks rong");
    assert_eq!(chapter.segment_count, 0, "Chuong rong ⇒ segment_count = 0");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Mọi câu cắt bỏ" — Chương `done`, mọi segment `is_omitted = 1` ⇒
/// `paragraphs = []` NHƯNG `segment_count > 0` — đây là dữ kiện phân biệt hai ca "rỗng" khác
/// nhau mà `readingState.ts` dùng, không một lệnh IPC phụ.
#[test]
fn a_chapter_where_every_sentence_is_omitted_reads_as_zero_paragraphs_but_positive_segment_count() {
    let root = temp_dir("5-12-all-omitted");
    let mut opened = create_work_from_text(
        &root,
        "5.12 Het cat bo",
        "zh",
        "",
        "一。二。\n三。四。".to_owned(),
    )
    .expect("tao tac pham that bai");
    let chapter_id_to_mark_done = opened.chapter_id.expect("open chapter");
    make_done(&mut opened, chapter_id_to_mark_done);

    let ids = ordered_ids(&opened);
    assert_eq!(ids.len(), 4, "fixture phai co dung bon cau");
    set_omitted(&opened, &ids);

    let run = read_reading_run(Some(&opened)).expect("doc luot doc that bai");
    let chapter = &run.chapters[0];
    assert!(
        chapter.blocks.is_empty(),
        "moi cau da cat bo ⇒ blocks rong, dung khuon Chuong rong nhung tu MOT du kien khac"
    );
    assert_eq!(
        chapter.segment_count, 4,
        "segment_count dem CA cau da cat bo -- day la dau hieu phan biet voi Chuong that su rong"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

/// §I/O Matrix "Hàng Chương biến mất" — `OpenWork.chapter_id` không còn trong bảng `chapter`
/// ⇒ `segment.chapter_not_found`, không một `store.read_failed` chung chung.
#[test]
fn a_vanished_open_chapter_row_fails_with_chapter_not_found() {
    let root = temp_dir("5-12-vanished-chapter");
    let opened = create_work_from_text(&root, "5.12 Bien mat", "zh", "", "一。".to_owned())
        .expect("tao tac pham that bai");
    let chapter_id = opened.chapter_id.expect("open chapter");
    delete_chapter_row_directly(&opened, chapter_id);

    let err = read_reading_run(Some(&opened)).expect_err("hang Chuong da bien mat phai bi tu choi");
    assert_eq!(err.code(), "segment.chapter_not_found");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
}

// ═════════════════════════════════════════════════════════════════════════════
// Bàn đo Story 5.14 — hai chi phí độc lập của `read_reading_run` ở 5.000 Chương.
// ═════════════════════════════════════════════════════════════════════════════
//
// 🔴 `#[ignore]` vì đây là số mã + máy, không phải cổng đúng/sai. Chạy release bằng:
//
//     cargo test --release --locked --test segment_contract \
//       bench_reading_run_over_five_thousand_chapters -- --ignored --nocapture
//
// Fixture có cùng hình dạng với bàn đo NFR3: một Work, 5.000 Chương, 10 segment/Chương.
// Pha frontier chạy TRƯỚC khi nạp segment để đo riêng lượt quét bảng Chương; pha full chạy
// SAU khi đủ 50.000 segment và mọi Chương `done`. Không lấy hiệu hai số để suy một số thứ
// ba: hai đường trả hình dạng output khác nhau và được công bố riêng.
#[test]
#[ignore = "bàn đo release chạy tay cho Story 5.14, không phải một cổng"]
fn bench_reading_run_over_five_thousand_chapters() {
    use std::time::Instant;

    const CHAPTERS: usize = 5_000;
    const SEGMENTS_PER_CHAPTER: usize = 10;
    const WARMUPS: usize = 10;
    const SAMPLES: usize = 30;

    fn nearest_rank(sorted: &[f64], quantile: f64) -> f64 {
        assert!(!sorted.is_empty(), "phân vị không có mẫu");
        let rank = (quantile * sorted.len() as f64).ceil() as usize;
        sorted[rank.saturating_sub(1).min(sorted.len() - 1)]
    }

    fn print_elapsed(name: &str, mut samples_ms: Vec<f64>) {
        samples_ms.sort_by(|a, b| a.partial_cmp(b).expect("mẫu không có NaN"));
        println!(
            "READING_RUN_CASE\t{}\twarmups={}\tsamples={}\tp50_ms={:.6}\tp95_ms={:.6}\tp99_ms={:.6}\tworst_ms={:.6}",
            name,
            WARMUPS,
            SAMPLES,
            nearest_rank(&samples_ms, 0.50),
            nearest_rank(&samples_ms, 0.95),
            nearest_rank(&samples_ms, 0.99),
            samples_ms.last().expect("đã có mẫu")
        );
    }

    let root = temp_dir("5-14-reading-run-bench");
    let opened = create_work_from_text(&root, "5.14 Fixture", "zh", "bench", "   ".to_owned())
        .expect("tạo Work fixture");
    let current_chapter_id = opened.chapter_id.expect("open chapter");

    // `create_work_from_text` đã dựng Chương thứ nhất. Thêm 4.999 Chương trong MỘT giao
    // dịch để thời gian dựng fixture không trộn vào elapsed cần đo.
    opened
        .store
        .write(|tx: &Transaction<'_>| {
            for ord in 2..=CHAPTERS {
                let title = format!("Chương {ord}");
                let source = format!("Nguồn Chương {ord}");
                tx.execute(
                    "INSERT INTO chapter (ord, title, source_text, status, created_at, updated_at) \
                     VALUES (?1, ?2, ?3, 'not_started', '2026-09-01T00:00:00.000Z', \
                             '2026-09-01T00:00:00.000Z')",
                    (ord as i64, &title, &source),
                )?;
            }
            Ok(())
        })
        .expect("nạp 5.000 Chương");

    let (chapter_count, segment_count): (i64, i64) = opened
        .store
        .read(|conn| {
            Ok((
                conn.query_row("SELECT COUNT(*) FROM chapter", [], |row| row.get(0))?,
                conn.query_row("SELECT COUNT(*) FROM segment", [], |row| row.get(0))?,
            ))
        })
        .expect("đếm fixture frontier");
    assert_eq!(
        chapter_count, CHAPTERS as i64,
        "frontier phải quét đúng 5.000 Chương"
    );
    assert_eq!(
        segment_count, 0,
        "frontier phải đứng trước lượt nạp segment để cô lập chi phí"
    );

    for _ in 0..WARMUPS {
        let run = read_reading_run(Some(&opened)).expect("đọc warm-up frontier");
        assert!(
            run.chapters.is_empty(),
            "Chương đầu chưa done ⇒ không nạp dãy segment"
        );
        assert_eq!(run.frontier.kind, ReadingFrontierKind::NextUnreadable);
        assert_eq!(
            run.frontier.chapter.as_ref().map(|c| c.chapter_id),
            Some(current_chapter_id)
        );
    }
    let mut frontier_samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let started = Instant::now();
        let run = read_reading_run(Some(&opened)).expect("đọc mẫu frontier");
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        assert!(
            run.chapters.is_empty(),
            "frontier không được lẫn output full-run"
        );
        assert_eq!(run.frontier.kind, ReadingFrontierKind::NextUnreadable);
        frontier_samples.push(elapsed_ms);
    }
    print_elapsed("frontier_5000_chapters_0_segments", frontier_samples);

    // Pha thứ hai chuyển ĐÚNG 5.000 Chương sang `done` và nạp ĐÚNG 50.000 segment. Mọi
    // trường người dùng không đồng ý đổi không liên quan: đây là CSDL tổng hợp chỉ sống trong
    // thư mục tạm của test; `translation_origin='self'` vẫn nói thật về target fixture.
    opened
        .store
        .write(|tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE chapter SET status = 'done', updated_at = '2026-09-01T00:00:00.000Z'",
                [],
            )?;
            let chapter_ids = {
                let mut stmt = tx.prepare("SELECT id, ord FROM chapter ORDER BY ord, id")?;
                stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?
                    .collect::<thoixao_lib::core::store::SqlResult<Vec<_>>>()?
            };
            assert_eq!(
                chapter_ids.len(),
                CHAPTERS,
                "danh sách nạp segment phải đủ 5.000 Chương"
            );
            for (chapter_id, chapter_ord) in chapter_ids {
                for segment_ord in 1..=SEGMENTS_PER_CHAPTER {
                    let source = format!("天下大势 Chương {chapter_ord} câu {segment_ord}");
                    let target = format!("Bản dịch Chương {chapter_ord} câu {segment_ord}");
                    let paragraph_end = i64::from(segment_ord == SEGMENTS_PER_CHAPTER);
                    tx.execute(
                        "INSERT INTO segment \
                         (chapter_id, ord, source_text, is_paragraph_end, created_at, updated_at, \
                          target_text, status, is_omitted, translation_origin) \
                         VALUES (?1, ?2, ?3, ?4, '2026-09-01T00:00:00.000Z', \
                                 '2026-09-01T00:00:00.000Z', ?5, 'confirmed', 0, 'self')",
                        (
                            chapter_id,
                            segment_ord as i64,
                            &source,
                            paragraph_end,
                            &target,
                        ),
                    )?;
                }
            }
            Ok(())
        })
        .expect("nạp 50.000 segment");

    let (chapter_count, segment_count): (i64, i64) = opened
        .store
        .read(|conn| {
            Ok((
                conn.query_row(
                    "SELECT COUNT(*) FROM chapter WHERE status = 'done'",
                    [],
                    |row| row.get(0),
                )?,
                conn.query_row(
                    "SELECT COUNT(*) FROM segment WHERE retired_at IS NULL",
                    [],
                    |row| row.get(0),
                )?,
            ))
        })
        .expect("đếm fixture full-run");
    assert_eq!(
        chapter_count, CHAPTERS as i64,
        "full-run phải có đúng 5.000 Chương done"
    );
    assert_eq!(
        segment_count,
        (CHAPTERS * SEGMENTS_PER_CHAPTER) as i64,
        "full-run phải có đúng 50.000 segment sống"
    );

    let rebuilt_meta = WorkMeta::rebuild_from_store(&opened.store).expect("dựng lại meta fixture");
    rebuilt_meta
        .write_atomic(&opened.dir)
        .expect("ghi meta fixture");

    for _ in 0..WARMUPS {
        let run = read_reading_run(Some(&opened)).expect("đọc warm-up full-run");
        assert_eq!(run.chapters.len(), CHAPTERS);
        assert_eq!(run.frontier.kind, ReadingFrontierKind::EndOfWork);
    }
    let mut full_samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let started = Instant::now();
        let run = read_reading_run(Some(&opened)).expect("đọc mẫu full-run");
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        let returned_segments: usize = run
            .chapters
            .iter()
            .flat_map(|chapter| &chapter.blocks)
            .map(|block| match block {
                thoixao_lib::commands::segment::ReadingBlock::Paragraph { segments } => {
                    segments.len()
                }
                thoixao_lib::commands::segment::ReadingBlock::Untranslated { segment_ids } => {
                    segment_ids.len()
                }
            })
            .sum();
        assert_eq!(run.chapters.len(), CHAPTERS, "full-run phải trả đủ Chương");
        assert_eq!(
            returned_segments,
            CHAPTERS * SEGMENTS_PER_CHAPTER,
            "full-run phải trả đủ segment"
        );
        assert_eq!(run.frontier.kind, ReadingFrontierKind::EndOfWork);
        full_samples.push(elapsed_ms);
    }
    print_elapsed("full_run_5000_chapters_50000_segments", full_samples);

    println!(
        "READING_RUN_SUMMARY\tworks=1\tchapters={CHAPTERS}\tsegments={}\tprofile=release\tverdict=so_bo",
        CHAPTERS * SEGMENTS_PER_CHAPTER
    );

    let work_dir = opened.dir.clone();
    drop(opened);

    // Harness release có thể xin giữ lại CHÍNH fixture vừa được assertions xác nhận. Hàng
    // rào tên thư mục + đích rỗng ngăn một biến môi trường gõ nhầm ghi đè dữ liệu thật.
    if let Some(export_root) = std::env::var_os("AURA_5_14_EXPORT_LIBRARY_ROOT").map(PathBuf::from)
    {
        let raw = export_root.to_string_lossy();
        assert!(
            raw.contains("thoixao-nfr-bench-"),
            "đích export phải là HOME nháp có marker thoixao-nfr-bench-, nhận {raw}"
        );
        if export_root.exists() {
            assert!(
                fs::read_dir(&export_root)
                    .expect("đọc đích export")
                    .next()
                    .is_none(),
                "đích export phải rỗng: {}",
                export_root.display()
            );
        } else {
            fs::create_dir_all(&export_root).expect("tạo đích export");
        }
        let folder_name = work_dir.file_name().expect("fixture có tên thư mục");
        fs::rename(&work_dir, export_root.join(folder_name))
            .expect("chuyển fixture sang HOME nháp");
        println!("READING_RUN_EXPORT\t{}", export_root.display());
    }

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.2 — pipeline nhập, thứ tự CỐ ĐỊNH dùng CHUNG mọi nguồn (AD-39)
// ═════════════════════════════════════════════════════════════════════════════════
//
// Hành vi LÚC CHẠY của `core::segment::pipeline` — không `Store`, không filesystem, đúng
// khuôn "hàm thuần" mà `import_text`/`split_source_text` đã có. Phép kiểm TĨNH trên cây
// nguồn (chỗ gọi, thứ tự khai báo) sống ở `segment_pipeline_boundary.rs`.

/// Văn bản GỐC (đã giải mã đúng) dùng chung cho cặp đối chứng thứ-tự-sai/thứ-tự-đúng của
/// AD-39. Mẫu "第一章" lặp lại BA lần — nếu bước tách Chương chạy TRÊN VĂN BẢN ĐÃ GIẢI MÃ,
/// mẫu khớp và cho ra BA Chương; nếu nó chạy trên byte CHƯA giải mã, mẫu (byte UTF-8) không
/// khớp gì trên byte GBK.
const AD_39_GBK_FIXTURE_TEXT: &str = "第一章 mot\n第一章 hai\n第一章 ba";

/// Mã hoá [`AD_39_GBK_FIXTURE_TEXT`] sang GBK — dùng CHUNG một nguồn cho cả hai vế của cặp
/// đối chứng (vòng rà đối kháng 2026-09-04, item 19: hai fixture GIỐNG HỆT từng bị chép đôi
/// ở hai test riêng — sửa một bên mà quên bên kia sẽ làm lệch chính cặp đối chứng mà AC5
/// của spec 6.2 dựa lên). §Design Notes "Vì sao ca đối chứng cần byte chưa giải mã" của spec
/// 6.2 giải thích vì sao fixture PHẢI là một bảng mã nhiều byte KHÁC UTF-8 (ở đây: GBK) —
/// UTF-8 giữ nguyên byte nên hai thứ tự cho cùng một kết quả trên đầu vào UTF-8, và ca test
/// sẽ xanh mà chẳng chứng minh gì.
fn ad_39_gbk_fixture_bytes() -> Vec<u8> {
    let (bytes, _, had_errors) = encoding_rs::GBK.encode(AD_39_GBK_FIXTURE_TEXT);
    assert!(
        !had_errors,
        "fixture phải mã hoá GBK sạch — không có gì để giả lập lỗi"
    );
    bytes.into_owned()
}

/// Đối chứng cho AD-39 (spine `:470`) — chính triệu chứng mà spec 6.2 tồn tại để chặn: đặt
/// bước tách Chương TRƯỚC bước giải mã.
#[test]
fn splitting_chapters_before_decoding_reproduces_the_ad_39_symptom_exactly_one_chapter_no_error() {
    let wrong_order: Vec<Step> = vec![
        Step::SplitChapters, // TRƯỚC giải mã — đúng khuyết tật AD-39 mô tả
        Step::DecodeEncoding,
        Step::ExtractMainContent,
        Step::CleanByRules,
        Step::NormalizeParagraphsAndWhitespace,
        Step::Preview,
        Step::SplitSegments,
    ];

    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::RawBytes {
            bytes: ad_39_gbk_fixture_bytes(),
            label: "gbk-fixture.txt".to_owned(),
        }),
        // Bảng mã ĐÃ KHAI đúng (GBK, khớp byte thật) — không có bộ dò nào tham gia ở story
        // này (§Design Notes "Bảng mã đã khai khác bộ dò bảng mã"). Nếu bước giải mã KHÔNG
        // chạy trước khi lỗi có cơ hội xảy ra, không lỗi nào được ném — đó CHÍNH LÀ khuyết
        // tật, không phải một sơ suất của fixture.
        encoding: encoding_rs::GBK,
        chapter_pattern: Some(ChapterPattern::literal("第一章")),
        source_lang: "zh".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import_with_order(&wrong_order, input)
        .expect("thứ tự SAI không được ném lỗi — đó CHÍNH LÀ khuyết tật AD-39 mô tả");

    assert_eq!(
        outcome.chapters.len(),
        1,
        "thứ tự SAI (tách Chương TRƯỚC giải mã) phải cho ĐÚNG 1 Chương — mẫu phân tách UTF-8 \
         chạy trên byte GBK chưa giải mã, không khớp gì, cả khối ra đúng một Chương"
    );
    // 🔵 SỬA 2026-09-04 (Story 6.4) — không còn so với `AD_39_GBK_FIXTURE_TEXT` NGUYÊN VĂN.
    // Trước story này, bước 4 (`NormalizeParagraphsAndWhitespace`) là no-op nên "giải mã
    // xong" và "văn bản cuối cùng" là MỘT: so trực tiếp với fixture gốc chứng minh được cả
    // hai. Nay bước 4 CÓ THÂN THẬT và vẫn chạy (`wrong_order` chỉ đảo `SplitChapters` lên
    // trước `DecodeEncoding`, không đụng vị trí bước 4) — ba dòng `"第一章 X"` của fixture
    // KHÔNG dòng nào kết thúc bằng dấu kết câu và KHÔNG có dòng trống ngăn cách, nên luật
    // gộp dòng của Story 6.4 nối cả ba thành MỘT dòng (nhánh zh, dấu nối rỗng) — đúng luật
    // đã tài liệu ở §Design Notes spec 6.4 "Luật gộp dòng, và cái nó KHÔNG cứu được". Mệnh
    // đề THẬT SỰ cần chứng minh ở đây — "giải mã ĐÚNG bảng mã đã khai" — giờ đối chứng bằng
    // cách so với bản đã CHUẨN HOÁ của chính fixture, không phải bản thô: nếu giải mã ra
    // SAI ký tự (bảng mã sai/lệch byte), bản chuẩn hoá cũng sẽ sai theo, nên phép so này
    // không mất khả năng bắt lỗi giải mã, chỉ đổi ĐIỂM SO cho khớp bước 4 đã có thân.
    assert_eq!(
        outcome.chapters[0].source_text, "第一章 mot第一章 hai第一章 ba",
        "Chương duy nhất phải mang văn bản gốc đã giải mã ĐÚNG rồi CHUẨN HOÁ (bước 4 chạy \
         thật, Story 6.4) — ba dòng không dấu kết câu, không dòng trống ngăn cách, bị nối \
         thành một dòng ở nhánh zh (dấu nối rỗng); giải mã SAI bảng mã sẽ cho ra một chuỗi \
         KHÁC ở đây, không phải chuỗi này"
    );
}

/// Đối chứng dương của ca trên: CÙNG fixture, thứ tự ĐÚNG (`PIPELINE_ORDER`) phải tìm thấy
/// mẫu và tách ra CẢ BA Chương — chứng minh khác biệt QUAN SÁT ĐƯỢC giữa hai thứ tự, không
/// phải một cơ chế luôn-trả-một-Chương bất kể thứ tự.
#[test]
fn splitting_chapters_after_decoding_finds_the_pattern_and_produces_n_chapters() {
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::RawBytes {
            bytes: ad_39_gbk_fixture_bytes(),
            label: "gbk-fixture.txt".to_owned(),
        }),
        encoding: encoding_rs::GBK,
        chapter_pattern: Some(ChapterPattern::literal("第一章")),
        source_lang: "zh".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome =
        run_import_with_order(&PIPELINE_ORDER, input).expect("thứ tự ĐÚNG không được ném lỗi");

    assert_eq!(
        outcome.chapters.len(),
        3,
        "thứ tự ĐÚNG (giải mã TRƯỚC tách Chương) phải tìm thấy CẢ BA lần khớp mẫu — đối \
         chứng cho AC2/AC5 của spec 6.2: thứ tự LÀ DỮ LIỆU, và nó THẬT SỰ tạo khác biệt"
    );
    // 🔵 THÊM (vòng rà đối kháng 2026-09-04, item 6) — bản trước chỉ đếm `len()` và
    // `!segments.is_empty()`; mất CHỮ (ví dụ do một lượt `trim()` xoá khoảng trắng đầu dòng
    // có chủ ý) là VÔ HÌNH với hai phép kiểm đó. Khẳng định VĂN BẢN từng Chương, NGUYÊN VĂN.
    // 🔵 SỬA 2026-09-05 (Story 6.6) — mảnh giữ lại KHÔNG còn " mot"/" hai"/" ba" (bản
    // `str::split` cũ XOÁ dấu phân tách khỏi mọi mảnh). Tách theo VỊ TRÍ giữ NGUYÊN dòng khớp
    // ở ĐẦU mỗi Chương mới — xem §Design Notes "Vì sao tách theo VỊ TRÍ" của spec 6.6.
    assert_eq!(outcome.chapters[0].source_text, "第一章 mot");
    assert_eq!(outcome.chapters[1].source_text, "第一章 hai");
    assert_eq!(outcome.chapters[2].source_text, "第一章 ba");
    // 🔴 SỬA 2026-09-06 (vòng rà đối kháng 3, mục 1) — bản TRƯỚC khẳng định `title =
    // Some("第一章 mot")` với lý do CHÍNH nó ghi ra: "ca này không còn dấu xuống dòng nào
    // sau bước 4 ⇒ title trùng hết cả nội dung Chương" — đó CHÍNH LÀ khuyết tật đã sửa
    // (`title_line_of` giờ đo SỐ DÒNG: một mảnh CHỈ MỘT dòng không có tiêu đề RIÊNG,
    // `title = None`, xem doc-comment `title_line_of`). `source_text` NGAY TRÊN không đổi —
    // chỉ cột `title` (một trường HIỂN THỊ RIÊNG, không đụng `source_text` đã lưu) đổi.
    for (i, chapter) in outcome.chapters.iter().enumerate() {
        assert_eq!(
            chapter.title, None,
            "Chuong {i}: manh CHI MOT dong (khong dau xuong dong sau buoc 4) khong co tieu de \
             RIENG -- title phai la None: {:?}",
            chapter.source_text
        );
    }
    for (i, chapter) in outcome.chapters.iter().enumerate() {
        assert!(
            !chapter.segments.is_empty(),
            "Chương {i} phải có segment — bước 7 của chuỗi (SplitSegments) đã chạy"
        );
    }
}

/// Hình dạng "tự khai bảng mã" (`.docx`, Story 6.12; cùng hình dạng cho văn bản dán tay) —
/// bước giải mã BỎ QUA vế transcode hoàn toàn, đúng bảng hình dạng AD-39 (spine `:486-491`,
/// `:500`).
#[test]
fn an_already_text_shape_skips_the_transcode_half_of_the_decode_step() {
    // Khai một bảng mã "SAI" (Big5) có chủ ý — nếu bước giải mã có chạm tới TRANSCODE thật
    // cho hình dạng này, một bảng mã sai khai ở đây sẽ làm hỏng/ném lỗi trên một chuỗi ĐÃ
    // là UTF-8 hợp lệ. Nó không được, vì hình dạng AlreadyText bỏ qua đúng vế đó.
    let text = "văn bản tiếng Việt có dấu, đã là chữ, không phải byte".to_owned();
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText(text.clone())),
        encoding: encoding_rs::BIG5,
        chapter_pattern: None,
        source_lang: "vi".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import(input).expect("hình dạng AlreadyText không được lỗi");
    assert_eq!(
        outcome.chapters[0].source_text, text,
        "bước giải mã phải BỎ QUA hoàn toàn vế transcode cho hình dạng AlreadyText — văn \
         bản đi qua KHÔNG ĐỔI"
    );
}

/// 🔵 THÊM (vòng rà đối kháng 2026-09-04, item 7) — hồi quy cho nhánh `Unit::Decoded` của
/// `decode_unit`: đối chứng "sửa nhánh đó thành trả nguyên `Unit::Decoded(t)` (bỏ
/// `strip_bom`) — cả bộ test vẫn xanh" đã đo được TRƯỚC ca này (ca BOM duy nhất trước đây,
/// `project_contract.rs::a_utf8_bom_is_stripped_but_line_endings_are_left_alone`, chỉ đi
/// qua nhánh BYTE). Dán tay là hình dạng `AlreadyText`/`Unit::Decoded` — phải đi qua ca RIÊNG.
#[test]
fn a_pasted_leading_bom_is_stripped_through_the_already_text_shape_too() {
    let input = PipelineInput::default_shaped(
        PipelineShape::Blob(ChapterInput::AlreadyText("\u{feff}CHUONG MOT".to_owned())),
        "en",
    );
    let outcome = run_import(input).expect("run_import không được lỗi");
    assert_eq!(
        outcome.chapters[0].source_text, "CHUONG MOT",
        "BOM dán đầu văn bản (hình dạng AlreadyText) phải bị cắt — cùng hành vi với đường đọc \
         tệp, xem doc-comment `decode_unit`"
    );
}

/// Hình dạng "đã chia Chương" (một link = một Chương, Story 6.7 sau này) — bước tách Chương
/// BỎ QUA, ra ĐÚNG số đơn vị vào, đúng bảng hình dạng AD-39.
#[test]
fn an_already_chapters_shape_skips_chapter_splitting_and_keeps_the_input_unit_count() {
    let input = PipelineInput {
        shape: PipelineShape::Chapters(vec![
            ChapterInput::AlreadyText("Chuong A".to_owned()),
            ChapterInput::AlreadyText("Chuong B".to_owned()),
            ChapterInput::AlreadyText("Chuong C".to_owned()),
        ]),
        encoding: encoding_rs::UTF_8,
        // Cố tình đặt MỘT mẫu — vẫn phải bị BỎ QUA, vì hình dạng đã là N đơn vị.
        chapter_pattern: Some(ChapterPattern::literal("Chuong")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import(input).expect("hình dạng đã-chia-Chương không được lỗi");
    assert_eq!(
        outcome.chapters.len(),
        3,
        "bước tách Chương phải BỎ QUA khi hình dạng đầu vào đã là N đơn vị — ra ĐÚNG số đơn \
         vị vào"
    );
    assert_eq!(outcome.chapters[0].source_text, "Chuong A");
    assert_eq!(outcome.chapters[1].source_text, "Chuong B");
    assert_eq!(outcome.chapters[2].source_text, "Chuong C");
}

/// 🔵 THÊM (vòng rà đối kháng 2026-09-04, item 5) — bản đầu rẽ nhánh bằng `units.len() != 1`,
/// mà một `PipelineShape::Chapters` với ĐÚNG MỘT phần tử (một danh sách URL Story 6.7 có
/// đúng một link) có CÙNG độ dài quan sát được với một `Blob` chưa tách. Ca trên (ba phần
/// tử) không phân biệt được hai lý do "bỏ qua"; ca NÀY buộc phải rẽ theo HÌNH DẠNG khai báo,
/// không theo độ dài — kể cả khi có sẵn một mẫu khớp được.
#[test]
fn a_single_element_chapters_shape_is_not_split_even_though_its_length_matches_a_blob() {
    let input = PipelineInput {
        shape: PipelineShape::Chapters(vec![ChapterInput::AlreadyText(
            "Chuong A co mau Chuong ben trong".to_owned(),
        )]),
        encoding: encoding_rs::UTF_8,
        // Mẫu THẬT SỰ khớp bên trong văn bản — nếu bước tách suy nhầm đây là một `Blob`
        // (vì độ dài quan sát được là 1), nó sẽ tách văn bản này làm hai.
        chapter_pattern: Some(ChapterPattern::literal("Chuong")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import(input).expect("hình dạng đã-chia-Chương (1 phần tử) không được lỗi");
    assert_eq!(
        outcome.chapters.len(),
        1,
        "một `PipelineShape::Chapters` với ĐÚNG MỘT phần tử vẫn là hình dạng ĐÃ CHIA Chương \
         — không được đem đi tách thêm dù mẫu khớp được bên trong"
    );
    assert_eq!(
        outcome.chapters[0].source_text,
        "Chuong A co mau Chuong ben trong"
    );
}

/// 🔵 THÊM (vòng rà đối kháng 2026-09-04, item 20) — nhánh `pattern.is_empty()` của
/// `split_on_literal` (`Unit::Decoded`) chưa từng bị chạm bởi ca nào.
#[test]
fn an_empty_chapter_pattern_is_a_no_op_for_decoded_text() {
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText("khong mau nao ca".to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::literal("")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };
    let outcome = run_import(input).expect("mẫu rỗng không được lỗi");
    assert_eq!(outcome.chapters.len(), 1);
    assert_eq!(outcome.chapters[0].source_text, "khong mau nao ca");
}

/// 🔵 THÊM (vòng rà đối kháng 2026-09-04, item 20) — nhánh `pattern.is_empty()` của
/// `split_on_literal_bytes` (`Unit::Undecoded`) chỉ chạm được qua một thứ tự SAI (`SplitChapters`
/// trước `DecodeEncoding`, cùng khuôn đối chứng AD-39) — đúng thứ tự thì lúc `SplitChapters`
/// chạy, đơn vị đã là `Unit::Decoded`.
#[test]
fn an_empty_chapter_pattern_is_a_no_op_for_raw_bytes_too() {
    let wrong_order: Vec<Step> = vec![
        Step::SplitChapters,
        Step::DecodeEncoding,
        Step::ExtractMainContent,
        Step::CleanByRules,
        Step::NormalizeParagraphsAndWhitespace,
        Step::Preview,
        Step::SplitSegments,
    ];
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::RawBytes {
            bytes: b"khong mau nao ca".to_vec(),
            label: "x.txt".to_owned(),
        }),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::literal("")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };
    let outcome = run_import_with_order(&wrong_order, input).expect("mẫu rỗng không được lỗi");
    assert_eq!(outcome.chapters.len(), 1);
    assert_eq!(outcome.chapters[0].source_text, "khong mau nao ca");
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.6 — mẫu phân tách Chương NGƯỜI DÙNG cấu hình được (FR14), tách theo VỊ TRÍ
// ═════════════════════════════════════════════════════════════════════════════════

/// Tách theo VỊ TRÍ giữ dòng tiêu đề Ở ĐẦU Chương mới — khác `str::split` (xoá dấu phân
/// tách). Ba dòng tiêu đề CÁCH NHAU bởi dòng trống — luật gộp dòng của Story 6.4 KHÔNG nối
/// chúng lại (khác đối chứng AD-39 dùng chung một fixture không dòng trống).
#[test]
fn splitting_by_position_keeps_the_matched_title_line_at_the_front_of_each_new_chapter() {
    let text =
        "Chuong 1: Mo Dau\n\nnoi dung chuong mot.\n\nChuong 2: Tiep Theo\n\nnoi dung chuong hai.";
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText(text.to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::regex(r"^Chuong \d+:.*$")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import(input).expect("mau regex hop le khong duoc loi");

    assert_eq!(
        outcome.chapters.len(),
        2,
        "hai lan khop mau phai cho ra hai Chuong"
    );
    assert!(
        outcome.chapters[0]
            .source_text
            .starts_with("Chuong 1: Mo Dau"),
        "Chuong moi phai BAT DAU bang dong tieu de, khong bi str::split xoa mat: {:?}",
        outcome.chapters[0].source_text
    );
    assert!(
        outcome.chapters[1]
            .source_text
            .starts_with("Chuong 2: Tiep Theo"),
        "Chuong thu hai cung phai giu dong tieu de o dau: {:?}",
        outcome.chapters[1].source_text
    );
    assert_eq!(
        outcome.chapters[0].title.as_deref(),
        Some("Chuong 1: Mo Dau"),
        "title phai doc dung tu CHINH dong khop, KHONG phai toan bo noi dung Chuong"
    );
    assert_eq!(
        outcome.chapters[1].title.as_deref(),
        Some("Chuong 2: Tiep Theo")
    );
}

/// Hàng "Mẫu literal khớp N chỗ" của I/O Matrix spec 6.6 — mẫu LITERAL (không regex) khớp
/// đúng ba lần, tiêu đề và thân TÁCH BIỆT rõ (khác đối chứng AD-39 nơi title trùng cả thân
/// vì fixture không có dòng trống).
#[test]
fn a_literal_pattern_matching_three_times_yields_three_chapters_each_starting_with_its_title_line()
{
    let text = "第一章\n\nnoi dung mot.\n\n第一章\n\nnoi dung hai.\n\n第一章\n\nnoi dung ba.";
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText(text.to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::literal("第一章")),
        source_lang: "zh".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import(input).expect("mau literal hop le khong duoc loi");

    assert_eq!(
        outcome.chapters.len(),
        3,
        "ba lan khop mau literal phai cho ra dung ba Chuong"
    );
    for (i, chapter) in outcome.chapters.iter().enumerate() {
        assert!(
            chapter.source_text.starts_with("第一章"),
            "Chuong {i} phai BAT DAU bang dong tieu de: {:?}",
            chapter.source_text
        );
        assert_eq!(
            chapter.title.as_deref(),
            Some("第一章"),
            "title phai la CHINH dong khop, tach biet voi than Chuong"
        );
        assert_ne!(
            chapter.source_text, "第一章",
            "source_text phai con NGUYEN VEN ca than Chuong, khong chi con dong tieu de"
        );
    }
}

/// Văn bản TRƯỚC khớp đầu tiên (lời tựa/mục lục) KHÔNG BAO GIỜ bị vứt — thành Chương `ord = 1`
/// với `title = None`, đúng §Always spec 6.6.
#[test]
fn text_before_the_first_match_becomes_its_own_untitled_chapter_instead_of_being_dropped() {
    let text = "Loi tua cua tac gia, khong co tieu de nao khop mau o day.\n\nChuong 1: Bat Dau\n\nnoi dung.";
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText(text.to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::regex(r"^Chuong \d+:.*$")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import(input).expect("mau regex hop le khong duoc loi");

    assert_eq!(
        outcome.chapters.len(),
        2,
        "mot lan khop + mot doan loi tua truoc no phai cho ra HAI Chuong (N+1), khong phai N"
    );
    assert_eq!(
        outcome.chapters[0].title, None,
        "Chuong loi tua khong co dong khop nao de lam tieu de"
    );
    assert!(
        outcome.chapters[0]
            .source_text
            .contains("Loi tua cua tac gia"),
        "noi dung loi tua phai con NGUYEN VEN, khong bi vut: {:?}",
        outcome.chapters[0].source_text
    );
    assert_eq!(
        outcome.chapters[1].title.as_deref(),
        Some("Chuong 1: Bat Dau")
    );
}

/// Hàng "Regex khớp độ dài 0" của I/O Matrix spec 6.6 — `x*` khớp chuỗi RỖNG ở mọi vị trí
/// không có `x`; lọc Ở NGUỒN (`ChapterPattern::match_starts`) ⇒ 0 chỗ khớp thật ⇒ MỘT
/// Chương, không tách thành N ký tự.
#[test]
fn a_zero_length_regex_chapter_pattern_is_filtered_at_the_source_and_yields_one_chapter() {
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText("abcd".to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::regex("x*")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };
    let outcome = run_import(input).expect("mau khop do dai 0 khong duoc la loi");
    assert_eq!(
        outcome.chapters.len(),
        1,
        "khop RONG phai bi loc o nguon -- khong duoc tach thanh N ky tu"
    );
    assert_eq!(outcome.chapters[0].source_text, "abcd");
}

/// Mẫu không khớp chỗ nào (sai chữ/sai bảng mã) ⇒ ĐÚNG MỘT Chương, `title = None`, KHÔNG lỗi
/// nào ném — cùng khuôn hàng "Mẫu không khớp chỗ nào" của I/O Matrix spec 6.6.
#[test]
fn a_pattern_matching_nothing_yields_exactly_one_untitled_chapter_not_an_error() {
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText("khong co gi khop ca".to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::literal("KHONG_TUNG_XUAT_HIEN")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };
    let outcome = run_import(input).expect("mau khong khop khong duoc la loi");
    assert_eq!(outcome.chapters.len(), 1);
    assert_eq!(outcome.chapters[0].title, None);
    assert_eq!(outcome.chapters[0].source_text, "khong co gi khop ca");
}

/// 🔴 SỬA 2026-09-06 (vòng rà đối kháng 3, mục 1) — một mảnh CHỈ CÓ ĐÚNG MỘT DÒNG không có
/// "dòng tiêu đề" tách biệt khỏi thân; `title_line_of` đo SỐ DÒNG (`piece.lines()`), KHÔNG
/// một ngưỡng độ dài nào (Ice cấm hằng số phù thuỷ 2026-09-05). Nguồn THẬT được đo:
/// `"Chuong 1 Mot\nnoi dung mot\nChuong 2 Hai\nnoi dung hai"` — KHÔNG một dòng trống nào ngăn
/// tiêu đề khỏi thân, nên bước 4 (chuẩn hoá, [`normalize::normalize`], đứng TRƯỚC bước 5 —
/// luật gộp "nối CHỈ KHI dòng kết thúc mà KHÔNG có dấu kết câu, VÀ hai dòng nằm trong CÙNG
/// một đoạn") gộp CẢ BỐN dòng gốc thành ĐÚNG HAI dòng (một dòng mỗi Chương, không dấu kết
/// câu nào chặn) TRƯỚC KHI bước 5 tách theo vị trí — bản trước dùng `.lines().next()` vô
/// điều kiện nên "tiêu đề" trở thành TOÀN BỘ thân đã gộp, một chuỗi có thể dài hàng nghìn ký
/// tự đi thẳng vào cột `chapter.title` của `project.db`.
#[test]
fn a_chapter_piece_collapsed_to_a_single_line_by_normalization_has_no_title() {
    let text = "Chuong 1 Mot\nnoi dung mot\nChuong 2 Hai\nnoi dung hai";
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText(text.to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::literal("Chuong ")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };
    let outcome = run_import(input).expect("mau literal hop le khong duoc loi");

    assert_eq!(
        outcome.chapters.len(),
        2,
        "hai lan khop mau literal phai cho ra dung hai Chuong"
    );
    for (i, chapter) in outcome.chapters.iter().enumerate() {
        assert_eq!(
            chapter.title, None,
            "Chuong {i}: mot manh CHI MOT dong khong co dong tieu de RIENG voi than -- title \
             phai la None, khong phai nuot ca than: {:?}",
            chapter.source_text
        );
    }
    // Bằng chứng bước 4 THẬT SỰ đã gộp — nếu còn `\n` thì ca này không còn đo đúng điều nó
    // định đo (bước 4 gộp dòng chưa chạy, hoặc chạy sai thứ tự).
    assert!(
        !outcome.chapters[0].source_text.contains('\n'),
        "gia dinh cua ca nay la buoc 4 gop MOI dong thanh mot -- neu con '\\n' o day thi day \
         khong con la doi chung cho khuyet tat dang sua: {:?}",
        outcome.chapters[0].source_text
    );
}

/// Đối chứng dương của ca ngay trên — CÙNG mẫu, nguồn CÓ dòng trống ngăn tiêu đề khỏi thân:
/// luật gộp của bước 4 "Một dòng trống LUÔN LUÔN là ranh giới đoạn — không bao giờ nối qua
/// nó" giữ nguyên hai dòng tách biệt, nên `title` vẫn đọc ĐÚNG dòng khớp — mảnh MỘT dòng
/// không phải là hình dạng nguồn DUY NHẤT ca trên phải phân biệt đúng.
#[test]
fn a_chapter_piece_with_a_blank_line_separator_keeps_its_title() {
    let text = "Chuong 1 Mot\n\nnoi dung mot\n\nChuong 2 Hai\n\nnoi dung hai";
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText(text.to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::literal("Chuong ")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };
    let outcome = run_import(input).expect("mau literal hop le khong duoc loi");

    assert_eq!(outcome.chapters.len(), 2);
    assert_eq!(
        outcome.chapters[0].title.as_deref(),
        Some("Chuong 1 Mot"),
        "co dong trong ngan cach -- tieu de PHAI con, khac han ca khong co dong trong ngay tren"
    );
    assert_eq!(outcome.chapters[1].title.as_deref(), Some("Chuong 2 Hai"));
}

/// Mẫu `kind = Regex` gặp nhánh `Unit::Undecoded` (thứ tự SAI, byte GBK chưa giải mã) ⇒ 0
/// khớp, CÙNG NGỮ NGHĨA với nhánh `Literal` không khớp — KHÔNG một regex engine nào được phép
/// chạy trên byte thô (§Always spec 6.6: phá đúng cặp đối chứng AD-39 nếu làm vậy).
#[test]
fn a_regex_chapter_pattern_never_runs_against_undecoded_bytes() {
    let wrong_order: Vec<Step> = vec![
        Step::SplitChapters,
        Step::DecodeEncoding,
        Step::ExtractMainContent,
        Step::CleanByRules,
        Step::NormalizeParagraphsAndWhitespace,
        Step::Preview,
        Step::SplitSegments,
    ];
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::RawBytes {
            bytes: ad_39_gbk_fixture_bytes(),
            label: "gbk-fixture.txt".to_owned(),
        }),
        encoding: encoding_rs::GBK,
        // `.` trong regex khớp GẦN NHƯ mọi byte hợp lệ UTF-8 — nếu nhánh Undecoded lỡ chạy
        // regex trên byte GBK thô, mẫu rộng này rất dễ "khớp" một cách tình cờ.
        chapter_pattern: Some(ChapterPattern::regex(".")),
        source_lang: "zh".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let outcome = run_import_with_order(&wrong_order, input)
        .expect("thu tu SAI khong duoc nem loi, dung cau spine :470");
    assert_eq!(
        outcome.chapters.len(),
        1,
        "mau Regex gap byte CHUA giai ma phai cho 0 khop, cung ngu nghia AD-39 voi Literal"
    );
}

/// 🔴 SỬA (vòng nghiệm thu 2026-09-06) — một mẫu regex KHÔNG BIÊN DỊCH ĐƯỢC đi qua thẳng
/// `run_import`/`run_import_with_order` (seam CÔNG KHAI, KHÔNG đi qua
/// `commands::project::resolve_chapter_pattern`) phải TRẢ VỀ LỖI — không được nuốt thành
/// "không khớp gì" rồi âm thầm trả một Chương trông như bình thường. Cùng khuôn
/// `Step::CleanByRules` (`core::cleanup::apply` lỗi ⇒ `ImportError::InvalidCleanupPattern`,
/// không nuốt).
#[test]
fn an_invalid_chapter_pattern_regex_propagates_an_error_instead_of_being_swallowed_as_no_match() {
    let input = PipelineInput {
        shape: PipelineShape::Blob(ChapterInput::AlreadyText("bat ky van ban nao".to_owned())),
        encoding: encoding_rs::UTF_8,
        chapter_pattern: Some(ChapterPattern::regex("[unclosed")),
        source_lang: "en".to_owned(),
        cleanup_rules: Vec::new(),
        extract_main_content: false,
        block_overrides: Vec::new(),
        bilingual_source_column: 0,
        bilingual_target_column: 1,
        bilingual_has_header: false,
        bilingual_regroupings: Vec::new(),
        bilingual_mismatched_rows:
            thoixao_lib::core::segment::bilingual::MismatchedRowPolicy::Refuse,
        bilingual_unit: thoixao_lib::core::segment::bilingual::BilingualUnit::Sentence,
    };

    let err = run_import(input).expect_err(
        "mau regex hong phai la Err -- khong duoc nuot thanh mot Chuong trong nhu binh thuong",
    );
    assert!(
        matches!(err, ImportError::InvalidChapterPattern { .. }),
        "loi phai la ImportError::InvalidChapterPattern, khong phai mot hang loi khac: {err:?}"
    );
}

/// Byte không hợp lệ với bảng mã đã khai — từ chối tường minh, đúng biến thể `ImportError`
/// đang có (không phải một hạng lỗi mới, không phải một ký tự thay thế `U+FFFD`).
#[test]
fn invalid_bytes_under_the_declared_encoding_are_rejected_not_replaced() {
    let input = PipelineInput::default_shaped(
        PipelineShape::Blob(ChapterInput::RawBytes {
            bytes: vec![0x66, 0x69, 0x6c, 0x65, 0x80, 0x81],
            label: "bad.txt".to_owned(),
        }),
        "en",
    );

    let err = run_import(input).expect_err("byte không hợp lệ với UTF-8 phải bị từ chối");
    assert!(
        matches!(err, ImportError::UndecodableBytes { .. }),
        // 🔵 SỬA (2026-09-04, Story 6.3) — `NotUtf8` đổi tên thành `UndecodableBytes`
        // (cộng trường `encoding`) cùng lượt bộ dò bảng mã ra đời — cùng byte, cùng nhánh.
        "phải là biến thể UndecodableBytes đang có, không phải một hạng lỗi mới: {err:?}"
    );
}

/// AC6 — bước thân rỗng vẫn phải NÓI ĐƯỢC là đã đi qua, không biến mất khỏi vết chạy chỉ vì
/// nó không làm gì. 🔵 **SỬA 2026-09-04 (Story 6.4)** — từ "bốn bước thân rỗng" xuống "ba":
/// `NormalizeParagraphsAndWhitespace` không còn no-op (`normalize::normalize`), nhưng vẫn
/// PHẢI nói ra trong `trace` y hệt lúc còn rỗng — mệnh đề AC6 áp cho MỌI bước, không chỉ ba
/// bước còn thân rỗng.
#[test]
fn every_step_of_pipeline_order_appears_in_the_trace_even_the_empty_bodied_ones() {
    let input = PipelineInput::default_shaped(
        PipelineShape::Blob(ChapterInput::AlreadyText("abc".to_owned())),
        "en",
    );
    let outcome = run_import(input).expect("run_import không được lỗi");
    assert_eq!(
        outcome.trace.as_slice(),
        PIPELINE_ORDER.as_slice(),
        "vết chạy phải liệt ĐỦ bảy bước, kể cả ba bước còn thân rỗng (bóc/làm sạch/xem \
         trước) — một bước thân rỗng không được biến mất khỏi vết chỉ vì nó không làm gì"
    );
}

// ─────────────────────────────────────────────────────────────────────────────────
// item 3 (vòng rà đối kháng 2026-09-04) — `order` phải là một HOÁN VỊ hợp lệ, kiểm TRƯỚC
// khi chạy bước nào. Bản đầu nhận `&[Step]` bất kỳ: một bước TRÙNG có thể chạy lại một biến
// đổi không idempotent, một bước THIẾU để lại trạng thái dở mà KHÔNG lỗi nào ném.
// ─────────────────────────────────────────────────────────────────────────────────

fn any_shaped_input() -> PipelineInput {
    PipelineInput::default_shaped(
        PipelineShape::Blob(ChapterInput::AlreadyText("abc".to_owned())),
        "en",
    )
}

#[test]
fn a_duplicated_step_in_the_order_is_rejected_before_any_step_runs() {
    let mut order: Vec<Step> = PIPELINE_ORDER.to_vec();
    order.push(Step::DecodeEncoding); // 8 bước — DecodeEncoding xuất hiện HAI lần
    let err = run_import_with_order(&order, any_shaped_input())
        .expect_err("một bước TRÙNG phải bị từ chối trước khi chạy bước nào");
    assert!(
        matches!(err, ImportError::InvalidPipelineOrder { .. }),
        "phải là biến thể InvalidPipelineOrder, nhận: {err:?}"
    );
}

#[test]
fn a_missing_step_in_the_order_is_rejected_before_any_step_runs() {
    let order: Vec<Step> = PIPELINE_ORDER
        .iter()
        .copied()
        .filter(|s| *s != Step::DecodeEncoding)
        .collect(); // 6 bước — DecodeEncoding vắng mặt
    let err = run_import_with_order(&order, any_shaped_input())
        .expect_err("một bước THIẾU phải bị từ chối trước khi chạy bước nào");
    assert!(
        matches!(err, ImportError::InvalidPipelineOrder { .. }),
        "phải là biến thể InvalidPipelineOrder, nhận: {err:?}"
    );
}

#[test]
fn an_empty_order_is_rejected() {
    let err = run_import_with_order(&[], any_shaped_input())
        .expect_err("một mảng RỖNG phải bị từ chối, không chạy trọn mà không làm gì");
    assert!(
        matches!(err, ImportError::InvalidPipelineOrder { .. }),
        "phải là biến thể InvalidPipelineOrder, nhận: {err:?}"
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.3 — bảng mã: phát hiện và dải đối chiếu năm bản dựng thật (FR126)
// ═════════════════════════════════════════════════════════════════════════════════
//
// Hành vi LÚC CHẠY của `commands::project::{preview_import_encoding,
// confirm_import_with_encoding, cancel_import_preview, stash_pending_import_source_for,
// create_work}` cộng `core::segment::encoding`. Phép kiểm TĨNH trên cây nguồn sống ở
// `segment_encoding_boundary.rs`.

fn fresh_pending_source() -> PendingImportSourceState {
    PendingImportSourceState::new(None)
}

fn read_chapter_source_text_6_3(
    opened: &thoixao_lib::commands::project::OpenWork,
    chapter_id: i64,
) -> String {
    opened
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT source_text FROM chapter WHERE id = ?1",
                [chapter_id],
                |row| row.get(0),
            )
        })
        .expect("doc source_text Chuong that bai")
}

// ── I/O Matrix: BOM ⇒ tự khai, dải KHÔNG MỞ MẶC ĐỊNH -- nhưng KHÔNG rỗng ─────────

/// 🔴 SỬA (vòng rà đối kháng 2, mục 7) — bản trước khẳng định `candidates.is_empty()` ở
/// đây, gộp "dải không mở MẶC ĐỊNH" (quyết định HIỂN THỊ, tầng frontend --
/// `importPreviewState.ts::importPreviewStripIsOpen`) với "dải RỖNG THẬT" (một MẤT MÁT DỮ
/// LIỆU). Một BOM đứng trước byte THẬT vẫn có đủ byte để dò -- xem doc-comment
/// `verdict_and_candidates` -- nên `candidates` phải đủ NĂM ô, y hệt ca tin cậy cao/thấp,
/// để `E` (`openImportPreviewCandidatePicker`) còn có gì mà mở nếu bảng mã BOM khai hoá ra
/// KHÔNG giải mã được thật.
#[test]
fn preview_of_a_utf8_bom_file_is_self_declared_but_still_carries_all_five_real_candidates() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice("Chương một".as_bytes());
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes,
        label: "bom.txt".to_owned(),
    });

    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(preview.confidence, ConfidenceWire::SelfDeclared);
    assert_eq!(
        preview.candidates.len(),
        5,
        "BOM co byte THAT dang sau -- dai phai du NAM o, khong phai mot 'cau hoi gia'"
    );
    let utf8_cell = preview
        .candidates
        .iter()
        .find(|c| c.label == "UTF-8")
        .unwrap();
    // ⚠️ `render_candidates` giải mã CẢ cửa sổ thô, kể cả ba byte BOM (`render_candidates`
    // không biết -- và không cần biết -- ca gọi nó là "tự khai" hay "đang đoán"): ba byte đó
    // giải mã UTF-8 ra ĐÚNG MỘT ký tự `U+FEFF` vô hình đứng trước chữ thật. `contains`,
    // không `==`, để không đối chứng nhầm vào một chi tiết KHÔNG phải điều test này canh.
    let rendered = utf8_cell.preview.as_deref().unwrap_or("");
    assert!(
        rendered.contains("Chương"),
        "o UTF-8 phai la ban dung THAT, khong phai None -- day la diem E dung de thoat, thay: {rendered:?}"
    );
}

// ── I/O Matrix: văn bản dán tay ⇒ tự khai ───────────────────────────────────────

#[test]
fn preview_of_pasted_text_is_self_declared_with_no_bytes_to_sniff() {
    let shape = PipelineShape::Blob(ChapterInput::AlreadyText("dan tay".to_owned()));

    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(preview.confidence, ConfidenceWire::SelfDeclared);
    assert!(preview.candidates.is_empty());
    // 🔴 Vá vòng rà 1, mục 1 — đường DÁN VĂN BẢN TAY (0 ứng viên) vẫn phải chở một bản
    // chuẩn hoá THẬT, dựng từ CHÍNH văn bản đã dán -- không phải một trường rỗng/vắng mặt.
    let normalized = preview
        .self_declared_normalized
        .as_ref()
        .expect("0 ung vien van phai co self_declared_normalized");
    assert_eq!(normalized.text, "dan tay");
    assert_eq!(normalized.joined_lines, 0);
    assert_eq!(normalized.blank_lines_removed, 0);
    assert!(!normalized.window_truncated);
}

// ── I/O Matrix: tệp thuần ASCII ⇒ tự đoán, tin cậy cao ──────────────────────────

#[test]
fn preview_of_pure_ascii_bytes_is_high_confidence_with_five_identical_candidates() {
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes: b"Chapter One: plain ascii content.".to_vec(),
        label: "ascii.txt".to_owned(),
    });

    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(preview.confidence, ConfidenceWire::High);
    // 🔵 SỬA (2026-09-04, vòng rà lại spec 6.3) — "candidates rỗng khi tin cậy cao" đã HẾT
    // ĐÚNG: I/O Matrix hàng ASCII nói nguyên văn "NĂM bản dựng cho CÙNG một chuỗi, không có
    // gì để chọn" — năm bản dựng LUÔN tồn tại (`ImportEncodingPreview::candidates`, xem
    // doc-comment); "dải không mở" là quyết định TẦNG HIỂN THỊ dựa trên `confidence`
    // (`src/importPreviewState.ts`), không phải Rust giấu dữ liệu.
    assert_eq!(
        preview.candidates.len(),
        5,
        "nam ban dung LUON co mat, bat ke tin cay"
    );
    // Bốn ứng viên BYTE-ĐƠN-VỊ (UTF-8/GB18030/GBK/Big5) phải giải ra CÙNG một chuỗi trên
    // ASCII thuần — ô "UTF-16" cố ý bị LOẠI (cùng lý do các ca khác của tệp này): giải mã
    // ASCII bằng UTF-16LE cho ra chữ ĐÔI, khác hẳn bốn ô kia một cách TỰ NHIÊN.
    let byte_candidates: Vec<_> = preview
        .candidates
        .iter()
        .filter(|c| c.label != "UTF-16")
        .collect();
    let first_preview = &byte_candidates[0].preview;
    for c in &byte_candidates {
        assert_eq!(
            &c.preview, first_preview,
            "ASCII thuan -- moi ung vien byte-don-vi phai giai ma ra CUNG mot chuoi (nhan {})",
            c.label
        );
    }
}

// ── I/O Matrix + ca DƯƠNG (c) vòng rà 1: tệp GBK mở đầu 12 ký tự ASCII ──────────
// ⇒ tin cậy THẤP, dải năm ô, GBK và GB18030 hiện chữ y hệt.

#[test]
fn preview_of_a_gbk_file_with_a_short_ascii_header_opens_the_strip_with_five_cells() {
    let (bytes, _, had_errors) =
        encoding_rs::GBK.encode("Chapter 01\r\n萧炎在东临村口的一处石壁上练习着最基础的吐纳法门。");
    assert!(!had_errors, "fixture phai ma hoa GBK sach");
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes: bytes.into_owned(),
        label: "gbk-header.txt".to_owned(),
    });

    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(
        preview.confidence,
        ConfidenceWire::Low,
        "tieu de ASCII ngan (12 ky tu) khong duoc che khuat sai lech o phan con lai"
    );
    assert_eq!(preview.candidates.len(), 5);
    assert_eq!(
        preview
            .candidates
            .iter()
            .map(|c| c.label.as_str())
            .collect::<Vec<_>>(),
        vec!["UTF-8", "GB18030", "GBK", "Big5", "UTF-16"]
    );
    let gb18030 = preview
        .candidates
        .iter()
        .find(|c| c.label == "GB18030")
        .expect("o GB18030");
    let gbk = preview
        .candidates
        .iter()
        .find(|c| c.label == "GBK")
        .expect("o GBK");
    assert_eq!(
        gb18030.preview, gbk.preview,
        "GBK va GB18030 phai hien chu Y HET"
    );
}

// ── I/O Matrix: một ứng viên không giải mã được ⇒ "không ra chữ", ô khác không đổi ──

#[test]
fn preview_marks_an_undecodable_candidate_without_touching_the_others() {
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        // 0xFF khong bao gio la mot lead byte hop le trong UTF-8/GBK/GB18030/Big5.
        bytes: vec![0xFF, 0xFF, 0xFF, 0xFF],
        label: "bad.bin".to_owned(),
    });

    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(preview.confidence, ConfidenceWire::Low);
    assert_eq!(preview.candidates.len(), 5);
    // Bốn ứng viên BYTE-ĐƠN-VỊ (UTF-8/GB18030/GBK/Big5) đều thất bại trên `0xFF 0xFF 0xFF
    // 0xFF` — ô "UTF-16" cố ý bị LOẠI khỏi khẳng định này: UTF-16 gần như luôn giải mã
    // được (mỗi cặp byte là một code unit hợp lệ, kể cả khi vô nghĩa) — đúng lý do nó bị
    // loại khỏi phép biểu quyết "cùng một chuỗi" (xem doc-comment đầu tệp
    // `core/segment/encoding.rs`).
    for c in preview.candidates.iter().filter(|c| c.label != "UTF-16") {
        assert!(
            c.preview.is_none(),
            "nhan {}: ky vong 'khong ra chu'",
            c.label
        );
    }
}

// ── Ca DƯƠNG bắt buộc (a), vòng rà 1: nhập với GBK đã chọn ⇒ đọc lại ĐÚNG chữ Hán ──

#[test]
fn confirming_with_gbk_chosen_writes_back_the_exact_source_chinese_text() {
    let root = temp_dir("6-3-confirm-gbk");
    const TEXT: &str = "萧炎在东临村口的一处石壁上练习着最基础的吐纳法门。";
    let (bytes, _, had_errors) = encoding_rs::GBK.encode(TEXT);
    assert!(!had_errors);
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes: bytes.into_owned(),
        label: "gbk.txt".to_owned(),
    });

    let pending = fresh_pending_source();
    stash_pending_import_source_for(&pending, shape, None, None);

    let opened = confirm_import_with_encoding(
        &root,
        &pending,
        "GBK Confirm",
        "zh",
        "",
        "GBK",
        Vec::new(),
        None,
        Vec::new(),
        Vec::new(),
        &std::sync::Mutex::new(Vec::new()),
    )
    .unwrap_or_else(|e| panic!("xac nhan GBK that bai: {e:?}"));

    let source_text =
        read_chapter_source_text_6_3(&opened, opened.chapter_id.expect("open chapter"));
    assert_eq!(source_text, TEXT, "van ban doc lai phai DUNG chu Han nguon");

    drop(opened.store);
    cleanup(&root);
}

// ── Vòng rà đối kháng 2, mục 14: hai lượt xác nhận CHỒNG NHAU trên CÙNG một nguồn ──

/// Trước bản vá mục 14: `confirm_import_with_encoding` thả khoá `PendingImportSourceState`
/// ngay sau khi đọc xong `shape`, rồi mới gọi `create_work` (không giữ khoá qua phần ghi
/// đĩa). Hai lời gọi CHỒNG NHAU trên CÙNG một nguồn đang chờ (mô phỏng ở đây bằng hai
/// luồng thật, không chỉ hai lời gọi tuần tự) đều đọc được `shape` TRƯỚC KHI bên kia dọn ô
/// — cả hai `create_work` đều chạy, sinh HAI Tác phẩm từ MỘT nguồn. Sau bản vá, khoá được
/// giữ xuyên suốt hàm: lượt thứ hai (dù luồng nào chạy trước) phải đợi lượt thứ nhất xong
/// rồi mới đọc `state`, thấy `None`, và bị từ chối sạch.
#[test]
fn two_concurrent_confirms_on_the_same_pending_source_produce_exactly_one_work_not_two() {
    let root = temp_dir("6-3-confirm-race");
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes: b"plain ascii race fixture".to_vec(),
        label: "race.txt".to_owned(),
    });

    let pending = fresh_pending_source();
    stash_pending_import_source_for(&pending, shape, None, None);

    let results = std::thread::scope(|scope| {
        let h1 = scope.spawn(|| {
            confirm_import_with_encoding(
                &root,
                &pending,
                "Race A",
                "en",
                "",
                "UTF-8",
                Vec::new(),
                None,
                Vec::new(),
                Vec::new(),
                &std::sync::Mutex::new(Vec::new()),
            )
        });
        let h2 = scope.spawn(|| {
            confirm_import_with_encoding(
                &root,
                &pending,
                "Race B",
                "en",
                "",
                "UTF-8",
                Vec::new(),
                None,
                Vec::new(),
                Vec::new(),
                &std::sync::Mutex::new(Vec::new()),
            )
        });
        [
            h1.join().expect("luong 1 panic"),
            h2.join().expect("luong 2 panic"),
        ]
    });

    let successes: Vec<_> = results.iter().filter(|r| r.is_ok()).collect();
    let failures: Vec<_> = results.iter().filter(|r| r.is_err()).collect();
    assert_eq!(
        successes.len(),
        1,
        "ky vong DUNG MOT lan xac nhan thanh cong tu MOT nguon dang cho, thay: {results:?}"
    );
    assert_eq!(
        failures.len(),
        1,
        "luot con lai phai bi tu choi (nguon dang cho da bi dọn)"
    );
    for err in &failures {
        let Err(e) = err else { unreachable!() };
        assert_eq!(
            e.code(),
            "import.no_pending_source",
            "luot thua phai bi tu choi vi HET nguon, khong phai vi mot ly do khac: {e:?}"
        );
    }

    for opened in results.into_iter().flatten() {
        drop(opened.store);
    }
    cleanup(&root);
}

// ── Ca DƯƠNG bắt buộc (b), vòng rà 1: tệp UTF-16BE có BOM trọn đường ────────────
// ⇒ văn bản lưu bằng văn bản nguồn — đối chứng defect #1: nhãn "UTF-16" gộp LE/BE,
// một lượt quay vòng bảng mã → nhãn → bảng mã cứng LE sẽ làm chữ đảo byte.

#[test]
fn a_utf16be_file_with_bom_round_trips_through_preview_and_confirm_without_byte_order_corruption() {
    let root = temp_dir("6-3-utf16be");
    const TEXT: &str = "Chương một: một đoạn văn bản.";
    // ⚠️ `encoding_rs::UTF_16BE.encode(..)` KHÔNG mã hoá sang UTF-16BE — doc-comment của
    // chính `Encoding::new_encoder`: "the output encoding of UTF-16BE, UTF-16LE, and
    // replacement is UTF-8. There is no encoder for UTF-16BE, UTF-16LE... themselves."
    // `.encode()` trên các bảng đó âm thầm trả byte UTF-8. Dựng tay bằng
    // `str::encode_utf16()` + big-endian cho ĐÚNG fixture.
    let mut bytes = vec![0xFE, 0xFF]; // BOM UTF-16BE
    for unit in TEXT.encode_utf16() {
        bytes.extend_from_slice(&unit.to_be_bytes());
    }
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes,
        label: "utf16be.txt".to_owned(),
    });

    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);
    assert_eq!(
        preview.confidence,
        ConfidenceWire::SelfDeclared,
        "BOM -- nguon tu khai"
    );
    assert_eq!(
        preview.selected_encoding, "UTF-16BE",
        "wire_id phai giu DUNG thu tu byte -- khong roi ve LE"
    );

    let pending = fresh_pending_source();
    stash_pending_import_source_for(&pending, shape, None, None);
    let opened = confirm_import_with_encoding(
        &root,
        &pending,
        "UTF-16BE",
        "en",
        "",
        &preview.selected_encoding,
        Vec::new(),
        None,
        Vec::new(),
        Vec::new(),
        &std::sync::Mutex::new(Vec::new()),
    )
    .unwrap_or_else(|e| panic!("xac nhan UTF-16BE that bai: {e:?}"));

    let source_text =
        read_chapter_source_text_6_3(&opened, opened.chapter_id.expect("open chapter"));
    assert_eq!(
        source_text, TEXT,
        "chu phai doc duoc, KHONG phai chu dao byte"
    );

    drop(opened.store);
    cleanup(&root);
}

// ── Ca DƯƠNG bắt buộc (d), vòng rà 1: huỷ rồi xác nhận ⇒ 0 Tác phẩm được tạo ────

#[test]
fn cancelling_then_confirming_creates_zero_works() {
    let root = temp_dir("6-3-cancel-then-confirm");
    let shape = PipelineShape::Blob(ChapterInput::AlreadyText("van ban dan tay".to_owned()));

    let pending = fresh_pending_source();
    stash_pending_import_source_for(&pending, shape, None, None);
    cancel_import_preview(&pending);

    let err = confirm_import_with_encoding(
        &root,
        &pending,
        "Huy Roi Xac Nhan",
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        Vec::new(),
        Vec::new(),
        &std::sync::Mutex::new(Vec::new()),
    )
    .expect_err("xac nhan sau khi huy phai bi tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportNoPendingSource);

    let entries: Vec<_> = fs::read_dir(&root).unwrap().collect();
    assert!(
        entries.is_empty(),
        "0 Tac pham nao duoc tao sau khi huy roi xac nhan"
    );

    cleanup(&root);
}

// ── I/O Matrix: xác nhận với bảng mã đã chọn, byte không giải mã được ───────────
// ⇒ từ chối tường minh, nêu đích danh bảng mã, VÀ ô đang chờ GIỮ NGUYÊN (chọn một
// ứng viên khác rồi xác nhận lại không đòi đọc nguồn lần hai).

#[test]
fn confirming_with_the_wrong_encoding_names_it_explicitly_and_keeps_the_pending_source_for_a_retry()
{
    let root = temp_dir("6-3-wrong-encoding-retry");
    const TEXT: &str = "萧炎登场";
    let (bytes, _, had_errors) = encoding_rs::GBK.encode(TEXT);
    assert!(!had_errors);
    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes: bytes.into_owned(),
        label: "gbk.txt".to_owned(),
    });

    let pending = fresh_pending_source();
    stash_pending_import_source_for(&pending, shape, None, None);

    // 1) chọn NHẦM UTF-8 -- ngữ pháp byte UTF-8 chặt, byte GBK cua chu Han hau nhu chac
    // chan vi pham no.
    let err = confirm_import_with_encoding(
        &root,
        &pending,
        "Sai Bang Ma",
        "zh",
        "",
        "UTF-8",
        Vec::new(),
        None,
        Vec::new(),
        Vec::new(),
        &std::sync::Mutex::new(Vec::new()),
    )
    .expect_err("byte GBK phai TU CHOI duoi UTF-8");
    assert_eq!(err.message_key(), MessageKey::ImportUndecodableBytes);
    assert_eq!(
        err.params().get("encoding").map(String::as_str),
        Some("UTF-8")
    );
    assert!(
        fs::read_dir(&root).unwrap().next().is_none(),
        "lan xac nhan SAI khong duoc tao gi ca"
    );

    // 2) chọn LẠI đúng GBK -- KHÔNG cần đọc nguồn lần hai, ô đang chờ vẫn còn từ (1).
    let opened = confirm_import_with_encoding(
        &root,
        &pending,
        "Sai Bang Ma",
        "zh",
        "",
        "GBK",
        Vec::new(),
        None,
        Vec::new(),
        Vec::new(),
        &std::sync::Mutex::new(Vec::new()),
    )
    .unwrap_or_else(|e| panic!("xac nhan lai voi GBK phai thanh cong: {e:?}"));
    let source_text =
        read_chapter_source_text_6_3(&opened, opened.chapter_id.expect("open chapter"));
    assert_eq!(source_text, TEXT);

    drop(opened.store);
    cleanup(&root);
}

// ── §Design Notes: nhãn không nhận ra ⇒ IpcError tường minh, KHÔNG rơi về UTF-8 ─

#[test]
fn confirming_with_an_unrecognized_encoding_wire_id_is_refused_explicitly() {
    let root = temp_dir("6-3-unrecognized-encoding");
    let shape = PipelineShape::Blob(ChapterInput::AlreadyText("abc".to_owned()));
    let pending = fresh_pending_source();
    stash_pending_import_source_for(&pending, shape, None, None);

    let err = confirm_import_with_encoding(
        &root,
        &pending,
        "Lang",
        "en",
        "",
        "not-a-real-encoding",
        Vec::new(),
        None,
        Vec::new(),
        Vec::new(),
        &std::sync::Mutex::new(Vec::new()),
    )
    .expect_err("nhan la khong nhan ra phai bi tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportUnrecognizedEncoding);
    assert!(fs::read_dir(&root).unwrap().next().is_none());

    cleanup(&root);
}

/// 🔴 Vòng rà đối kháng 2, mục 6 — `Shift_JIS` là một nhãn WHATWG HỢP LỆ (khác
/// "not-a-real-encoding" ở ca ngay trên, chuỗi đó sai cú pháp từ đầu) nhưng NGOÀI FR126.
/// Đối chứng cho đúng mệnh đề doc-comment `encoding_for_wire_id` tự khai.
#[test]
fn confirming_with_a_whatwg_valid_label_outside_fr126_is_refused_explicitly() {
    let root = temp_dir("6-3-shift-jis-outside-fr126");
    let shape = PipelineShape::Blob(ChapterInput::AlreadyText("abc".to_owned()));
    let pending = fresh_pending_source();
    stash_pending_import_source_for(&pending, shape, None, None);

    let err = confirm_import_with_encoding(
        &root,
        &pending,
        "Lang",
        "en",
        "",
        "Shift_JIS",
        Vec::new(),
        None,
        Vec::new(),
        Vec::new(),
        &std::sync::Mutex::new(Vec::new()),
    )
    .expect_err("Shift_JIS la nhan WHATWG hop le nhung NGOAI FR126 -- phai bi tu choi");
    assert_eq!(err.message_key(), MessageKey::ImportUnrecognizedEncoding);
    assert!(fs::read_dir(&root).unwrap().next().is_none());

    cleanup(&root);
}

// ── §Design Notes: dải đặt sai vị trí (`already_chaptered`) đọc thành tự khai UTF-8 ──
// Ca phòng thủ: `PipelineShape::Chapters` không có bề mặt sản phẩm nào dựng ở story này,
// nhưng `preview_import_encoding` phải khớp kiểu cạn hết mà không panic — 🔴 xác nhận
// hàm KHÔNG được tự tạo một đường ghi giả trên một hình dạng nó không thật sự thử.

#[test]
fn preview_of_an_already_chaptered_shape_with_no_units_is_self_declared_not_a_panic() {
    let shape = PipelineShape::Chapters(Vec::new());
    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);
    assert_eq!(preview.confidence, ConfidenceWire::SelfDeclared);
    assert!(preview.candidates.is_empty());
    // Không đơn vị nào ⇒ không văn bản nào để mà chuẩn hoá — RỖNG THẬT, nhưng trường vẫn
    // `Some(..)` (đồng bộ với mọi ca `candidates` rỗng khác), không `None`.
    let normalized = preview
        .self_declared_normalized
        .as_ref()
        .expect("van phai co truong nay");
    assert_eq!(normalized.text, "");
}

fn already_chaptered_flag_for(shape: PipelineShape) -> bool {
    let (_, chapters, _) = cleanup_and_chapters_preview_for(
        shape,
        encoding_rs::UTF_8,
        None,
        "",
        "en",
        &[],
        false,
        false,
        &[],
        0,
        0,
        &[],
    );
    chapters.already_chaptered
}

#[test]
fn the_chapter_split_preview_flags_a_url_shape_as_already_chaptered_even_when_the_pipeline_fails() {
    let ok_shape =
        PipelineShape::Chapters(vec![ChapterInput::AlreadyText("mot Chuong.".to_owned())]);
    assert!(already_chaptered_flag_for(ok_shape));

    let failing_shape = || {
        PipelineShape::Chapters(vec![ChapterInput::RawBytes {
            bytes: vec![0xFF, 0xFE, 0xFA, 0x80, 0x81],
            label: "https://example.com/hong".to_owned(),
        }])
    };
    assert!(
        run_import(PipelineInput::default_shaped(failing_shape(), "en")).is_err(),
        "tien de: hinh dang nay phai lam chuoi that bai"
    );
    assert!(already_chaptered_flag_for(failing_shape()));
}

#[test]
fn the_chapter_split_preview_does_not_flag_file_paste_multi_file_or_empty_shapes_as_already_chaptered()
 {
    let blob = || {
        PipelineShape::Blob(ChapterInput::AlreadyText(
            "Chuong 1\n\nnoi dung.".to_owned(),
        ))
    };
    assert!(!already_chaptered_flag_for(blob()));
    assert!(!already_chaptered_flag_for(PipelineShape::Files(vec![
        ChapterInput::AlreadyText("tep mot.".to_owned()),
        ChapterInput::AlreadyText("tep hai.".to_owned()),
    ])));
    assert!(!already_chaptered_flag_for(PipelineShape::Blob(
        ChapterInput::RawBytes {
            bytes: vec![0xFF, 0xFE, 0xFA, 0x80, 0x81],
            label: "a.txt".to_owned(),
        }
    )));

    let preview = preview_import_encoding(&blob(), "en", &[], None, &[], 0, &[]);
    assert!(
        preview
            .self_declared_chapters
            .as_ref()
            .is_some_and(|c| !c.already_chaptered)
    );
    let url_shape = PipelineShape::Chapters(vec![ChapterInput::RawBytes {
        bytes: "noi dung mot Chuong.".as_bytes().to_vec(),
        label: "https://example.com/a".to_owned(),
    }]);
    let url_preview = preview_import_encoding(&url_shape, "en", &[], None, &[], 0, &[]);
    assert!(!url_preview.candidates.is_empty());
    assert!(url_preview.candidates.iter().all(|c| {
        c.chapters
            .as_ref()
            .is_some_and(|chapters| chapters.already_chaptered)
    }));
}

// ── §Verification: `cargo tree` không đổi qua story này là bằng chứng thủ công, không
// một test Rust nào canh được số dòng `cargo tree` — bỏ qua ở đây có chủ ý.

/// `create_work` với tham số `encoding` mới — hành vi KHÔNG đổi khi truyền UTF-8, đúng
/// đường `create_work_from_text`/`create_work_from_file` cũ vẫn đi qua.
#[test]
fn create_work_with_utf8_encoding_behaves_identically_to_the_pre_story_default() {
    let root = temp_dir("6-3-create-work-utf8-unchanged");
    let shape = PipelineShape::Blob(ChapterInput::AlreadyText("khong doi hanh vi".to_owned()));

    let opened = create_work(
        &root,
        "UTF8 Khong Doi",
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
        &std::sync::Mutex::new(Vec::new()),
        None,
        &[],
    )
    .unwrap_or_else(|e| panic!("tao Tac pham UTF-8 that bai: {e:?}"));

    let source_text =
        read_chapter_source_text_6_3(&opened, opened.chapter_id.expect("open chapter"));
    assert_eq!(source_text, "khong doi hanh vi");

    drop(opened.store);
    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Vòng rà đối kháng 2, mục 2 — hình dạng JSON của `ImportEncodingPreview` không ca nào
// khẳng định. Đo (2026-09-04): thêm `#[serde(rename_all = "camelCase")]` lên struct đó →
// `cargo test` 0 ca đỏ VÀ `vitest` 792 xanh — `isImportEncodingPreview` (frontend) bác
// payload câm lặng, `UNKNOWN_IPC_ERROR`, tính năng chết sạch mà mọi cổng vẫn xanh. Khuôn
// `pinned_contract.rs::the_pinned_wire_shape_matches_what_the_frontend_reads`.
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn the_import_encoding_preview_wire_shape_keeps_snake_case_field_names() {
    let preview = ImportEncodingPreview {
        source_lang: "en".to_owned(),
        source_lang_auto: false,
        confidence: ConfidenceWire::Low,
        selected_encoding: "GBK".to_owned(),
        candidates: vec![
            EncodingCandidateWire {
                label: "UTF-8".to_owned(),
                encoding: "UTF-8".to_owned(),
                preview: None,
                normalized: None,
                cleanup: None,
                chapters: None,
                // 🔵 THÊM (Story 6.9) — khối tầng 2 (ranh giới bóc).
                blocks: None,
            },
            EncodingCandidateWire {
                label: "GBK".to_owned(),
                encoding: "GBK".to_owned(),
                preview: Some("萧炎".to_owned()),
                normalized: Some(NormalizedPreviewWire {
                    text: "萧炎".to_owned(),
                    joined_lines: 0,
                    blank_lines_removed: 0,
                    window_truncated: false,
                }),
                cleanup: None,
                chapters: None,
                blocks: None,
            },
        ],
        self_declared_normalized: None,
        // 🔵 THÊM (Story 6.5) — `EncodingCandidateWire`/`ImportEncodingPreview` thêm trường
        // (khối làm sạch, tầng 3), không thêm bảng — lý do sửa hai bộ khẳng định "hình dạng
        // dây" ngay dưới, đúng ngoại lệ mà AC spec 6.5 cho phép.
        self_declared_cleanup: None,
        // 🔵 THÊM (Story 6.6) — cùng lý do ngay trên, khối tách Chương (tầng 4).
        self_declared_chapters: None,
    };

    let json = serde_json::to_value(&preview).expect("serialize ImportEncodingPreview");
    let object = json
        .as_object()
        .expect("ImportEncodingPreview phai serialize thanh object");

    // Bon ten truong cap mot (Story 6.4 vong ra 1 them `self_declared_normalized`) --
    // `src/config/project.ts::ImportEncodingPreview` doc bon ten NGUYEN VAN nay.
    // `#[serde(rename_all = "camelCase")]` se doi `selected_encoding` thanh
    // `selectedEncoding` -- dung DIEM chet ma Ice do duoc.
    assert_eq!(
        object.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"source_lang".to_owned(),
            &"source_lang_auto".to_owned(),
            &"confidence".to_owned(),
            &"selected_encoding".to_owned(),
            &"candidates".to_owned(),
            &"self_declared_normalized".to_owned(),
            // 🔵 THÊM (Story 6.5) — khối làm sạch (tầng 3) cho nhánh tự khai.
            &"self_declared_cleanup".to_owned(),
            // 🔵 THÊM (Story 6.6) — khối tách Chương (tầng 4) cho nhánh tự khai.
            &"self_declared_chapters".to_owned(),
        ]),
        "ImportEncodingPreview phai serialize DUNG NAM ten truong snake_case nay, khong hon khong kem"
    );
    assert_eq!(
        object.get("self_declared_normalized"),
        Some(&serde_json::Value::Null),
        "self_declared_normalized=None (candidates khong rong) phai di ra `null` CO MAT"
    );
    assert_eq!(
        object.get("selected_encoding"),
        Some(&serde_json::Value::String("GBK".to_owned()))
    );

    // `Confidence::LowGuess` -> `ConfidenceWire::Low` -> tren day PHAI la chuoi "low" (khoa
    // `#[serde(rename_all = "snake_case")]` tren enum) -- frontend so sanh LITERAL voi
    // 'self_declared'/'high'/'low' (`src/config/project.ts::ImportConfidence`).
    assert_eq!(
        object.get("confidence"),
        Some(&serde_json::Value::String("low".to_owned()))
    );

    let candidates = object
        .get("candidates")
        .and_then(|v| v.as_array())
        .expect("candidates la mang");
    assert_eq!(candidates.len(), 2);

    let first = candidates[0].as_object().expect("candidate[0] la object");
    assert_eq!(
        first.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"label".to_owned(),
            &"encoding".to_owned(),
            &"preview".to_owned(),
            &"normalized".to_owned(),
            // 🔵 THÊM (Story 6.5) — khối làm sạch (tầng 3) của chính ứng viên này.
            &"cleanup".to_owned(),
            // 🔵 THÊM (Story 6.6) — khối tách Chương (tầng 4) của chính ứng viên này.
            &"chapters".to_owned(),
            // 🔵 THÊM (Story 6.9) — khối tầng 2 (ranh giới bóc) của chính ứng viên này.
            &"blocks".to_owned(),
        ]),
        "EncodingCandidateWire phai serialize DUNG NAM ten truong nay (Story 6.4 them \
         `normalized`, Story 6.5 them `cleanup`, Story 6.6 them `chapters`, Story 6.9 them \
         `blocks`)"
    );
    // 🔴 `preview: None`/`normalized: None` PHAI di ra la `null` CO MAT, khong mot truong bi
    // bo di -- mot truong VANG MAT doc ra `undefined` phia TypeScript, mot gia tri THU BA ma
    // `isImportEncodingPreview`/template khong nhanh nao xu.
    assert_eq!(
        first.get("preview"),
        Some(&serde_json::Value::Null),
        "preview=None phai di ra `null` CO MAT, khong bi bo qua khoi object JSON"
    );
    assert_eq!(
        first.get("normalized"),
        Some(&serde_json::Value::Null),
        "normalized=None phai di ra `null` CO MAT, khong bi bo qua khoi object JSON"
    );
    assert_eq!(
        first.get("cleanup"),
        Some(&serde_json::Value::Null),
        "cleanup=None (Story 6.5) phai di ra `null` CO MAT, khong bi bo qua khoi object JSON"
    );
    assert_eq!(
        first.get("blocks"),
        Some(&serde_json::Value::Null),
        "blocks=None (Story 6.9, extract_main_content == false) phai di ra `null` CO MAT"
    );

    let second = candidates[1].as_object().expect("candidate[1] la object");
    assert_eq!(
        second.get("label"),
        Some(&serde_json::Value::String("GBK".to_owned()))
    );
    assert_eq!(
        second.get("encoding"),
        Some(&serde_json::Value::String("GBK".to_owned()))
    );
    assert_eq!(
        second.get("preview"),
        Some(&serde_json::Value::String("萧炎".to_owned()))
    );
    let second_normalized = second
        .get("normalized")
        .and_then(|v| v.as_object())
        .expect("normalized la object khi Some");
    assert_eq!(
        second_normalized
            .keys()
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"text".to_owned(),
            &"joined_lines".to_owned(),
            &"blank_lines_removed".to_owned(),
            &"window_truncated".to_owned(),
        ]),
        "NormalizedPreviewWire phai serialize DUNG bon ten truong snake_case nay"
    );
    assert_eq!(
        second_normalized.get("text"),
        Some(&serde_json::Value::String("萧炎".to_owned()))
    );
}

/// **THÊM (Story 6.9)** — hình dạng dây của `ChapterBlocksPreviewWire`/`BlockWire`/
/// `BlockBodyWire`, VỚI DỮ LIỆU THẬT: cả BA nhánh thân (`paragraph`/`image`/`caption`) VÀ cả
/// BA vạch lề hiển thị (loại/giữ-máy-đoán/giữ-đã-xác-nhận). Task list spec 6.9: "vòng 1 chỉ
/// nối `blocks: None`, tức chưa một `BlockWire` nào đi qua serde" — ca này đóng đúng lỗ đó.
///
/// 🔴 Đây CŨNG là đối chứng đỏ ④ của §Verification spec 6.9: thêm
/// `#[serde(rename_all = "camelCase")]` lên `ChapterBlocksPreviewWire` (hoặc `BlockWire`)
/// phải làm các `assert_eq!` khoá TÊN dưới đây đỏ ngay — không cần một ca riêng để "chứng
/// minh nó đỏ được", phép so CHÍNH XÁC từng tên khoá literal đã tự làm việc đó.
#[test]
fn the_chapter_blocks_preview_wire_shape_carries_all_three_body_kinds_and_all_three_visible_states()
{
    let wire = ChapterBlocksPreviewWire {
        blocks: vec![
            // Vạch "Đã loại" — máy loại, người dùng chưa chạm.
            BlockWire {
                body: BlockBodyWire::Paragraph {
                    text: "Khung điều hướng, không phải bài viết".to_owned(),
                },
                kept: false,
                confirmed: false,
                cleanup_spans: Vec::new(),
            },
            // Vạch "Giữ · máy đoán" — máy giữ, người dùng chưa chạm.
            BlockWire {
                body: BlockBodyWire::Paragraph {
                    text: "Đoạn thân bài thật, máy giữ đúng".to_owned(),
                },
                kept: true,
                confirmed: false,
                cleanup_spans: Vec::new(),
            },
            // Vạch "Giữ" (đã xác nhận) — người dùng vừa bấm `Space` trên một khối máy loại.
            BlockWire {
                body: BlockBodyWire::Caption {
                    text: "Chú thích ảnh, người dùng vừa xác nhận giữ".to_owned(),
                },
                kept: true,
                confirmed: true,
                cleanup_spans: Vec::new(),
            },
            BlockWire {
                body: BlockBodyWire::Image {
                    src: Some("https://example.com/anh.jpg".to_owned()),
                    alt: Some("Mô tả ảnh".to_owned()),
                },
                kept: true,
                confirmed: false,
                cleanup_spans: Vec::new(),
            },
            BlockWire {
                body: BlockBodyWire::Image {
                    src: None,
                    alt: None,
                },
                kept: false,
                confirmed: false,
                cleanup_spans: Vec::new(),
            },
        ],
    };

    let json = serde_json::to_value(&wire).expect("serialize ChapterBlocksPreviewWire");
    let object = json
        .as_object()
        .expect("ChapterBlocksPreviewWire phai serialize thanh object");
    assert_eq!(
        object.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([&"blocks".to_owned()]),
        "ChapterBlocksPreviewWire chi mang DUNG mot truong `blocks`"
    );

    let blocks = object
        .get("blocks")
        .and_then(|v| v.as_array())
        .expect("blocks la mang");
    assert_eq!(blocks.len(), 5);

    for block in blocks {
        let obj = block.as_object().expect("moi khoi la object");
        assert_eq!(
            obj.keys().collect::<std::collections::BTreeSet<_>>(),
            std::collections::BTreeSet::from([
                &"body".to_owned(),
                &"kept".to_owned(),
                &"confirmed".to_owned(),
                &"cleanup_spans".to_owned()
            ]),
            "BlockWire phai serialize DUNG BON ten truong nay: body/kept/confirmed/cleanup_spans"
        );
    }

    // Khối 0 — "Đã loại".
    assert_eq!(blocks[0]["kept"], serde_json::Value::Bool(false));
    assert_eq!(blocks[0]["confirmed"], serde_json::Value::Bool(false));
    let body0 = blocks[0]["body"].as_object().expect("body la object");
    assert_eq!(
        body0.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([&"kind".to_owned(), &"text".to_owned()]),
        "BlockBodyWire::Paragraph phai serialize DUNG hai truong `kind`+`text` (the noi \
         internally-tagged cua serde, khong long duoi mot truong con)"
    );
    assert_eq!(
        body0["kind"],
        serde_json::Value::String("paragraph".to_owned())
    );
    assert_eq!(
        body0["text"],
        serde_json::Value::String("Khung điều hướng, không phải bài viết".to_owned())
    );

    // Khối 1 — "Giữ · máy đoán".
    assert_eq!(blocks[1]["kept"], serde_json::Value::Bool(true));
    assert_eq!(blocks[1]["confirmed"], serde_json::Value::Bool(false));

    // Khối 2 — "Giữ" đã xác nhận, thân `caption`.
    assert_eq!(blocks[2]["kept"], serde_json::Value::Bool(true));
    assert_eq!(blocks[2]["confirmed"], serde_json::Value::Bool(true));
    assert_eq!(
        blocks[2]["body"]["kind"],
        serde_json::Value::String("caption".to_owned())
    );
    assert_eq!(
        blocks[2]["body"]["text"],
        serde_json::Value::String("Chú thích ảnh, người dùng vừa xác nhận giữ".to_owned())
    );

    // Khối 3 — `image`, đủ `src`/`alt`.
    let body3 = blocks[3]["body"].as_object().expect("body la object");
    assert_eq!(
        body3.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"kind".to_owned(),
            &"src".to_owned(),
            &"alt".to_owned()
        ]),
        "BlockBodyWire::Image phai serialize DUNG ba truong `kind`+`src`+`alt`"
    );
    assert_eq!(body3["kind"], serde_json::Value::String("image".to_owned()));
    assert_eq!(
        body3["src"],
        serde_json::Value::String("https://example.com/anh.jpg".to_owned())
    );
    assert_eq!(
        body3["alt"],
        serde_json::Value::String("Mô tả ảnh".to_owned())
    );

    // Khối 4 — `image` voi `src`/`alt` deu `None` -- phai la `null` CO MAT, khong bi bo qua.
    assert_eq!(blocks[4]["body"]["src"], serde_json::Value::Null);
    assert_eq!(blocks[4]["body"]["alt"], serde_json::Value::Null);
}

/// **THÊM (Story 6.10a)** — hình dạng dây của `ChapterSplitPreviewWire`/`ChapterSplitPreviewEntryWire`,
/// VỚI DỮ LIỆU THẬT (≥ 2 mục, đủ trường tóm tắt). Đo 2026-09-08: KHÔNG ca nào trong kho từng
/// đọc `ChapterSplitPreviewWire.chapters[]` cho N > 1 Chương THẬT trước bản vá này — cả hai
/// fixture của `the_import_encoding_preview_wire_shape_keeps_snake_case_field_names` đặt
/// `chapters: None`. Ca này đóng đúng lỗ đó, và là đối chứng đỏ ③ của §Verification spec
/// 6.10a: đổi tên MỘT trường bằng `#[serde(rename = ...)]` (hoặc thêm
/// `rename_all = "camelCase")]` lên `ChapterSplitPreviewEntryWire`) phải làm phép so khoá
/// dưới đây ĐỎ ngay.
///
/// 🔵 **SỬA 2026-09-08 (Story 6.10) — `cleanup_match_count` đổi sang `Option<usize>`, cộng ba
/// trường mới (`joined_line_count_in_chapter`/`needs_review`/`review_causes`) — fixture VÀ
/// bảng khoá dưới đây đều sửa theo.** 🔴 Đối chứng đỏ ④ của §Verification spec 6.10: đặt
/// `#[serde(rename_all = "camelCase")]` lên `ChapterSplitPreviewEntryWire` rồi chạy lại phải
/// làm phép so khoá bên dưới ĐỎ (`needs_review`/`review_causes` là từ ghép, khác ghi chú
/// spec 6.9 nơi mọi trường là từ đơn).
#[test]
fn the_chapter_split_preview_wire_shape_carries_real_per_chapter_summary_numbers() {
    let wire = ChapterSplitPreviewWire {
        chapter_count: 3,
        clean_count: 1,
        needs_review_count: 2,
        broken_item_count: 0,
        any_signal_participated: true,
        already_chaptered: true,
        chapters: vec![
            ChapterSplitPreviewEntryWire {
                ord: 1,
                title: Some("Chương 1: Mở Đầu".to_owned()),
                length: 120,
                cleanup_match_count: Some(2),
                joined_line_count_in_chapter: Some(1),
                needs_review: true,
                review_causes: vec![ReviewCauseWire::HighCleanupMatches],
                chapter_origin: Default::default(),
                source_file: None,
            },
            ChapterSplitPreviewEntryWire {
                ord: 2,
                title: None,
                length: 340,
                cleanup_match_count: Some(0),
                joined_line_count_in_chapter: None,
                needs_review: true,
                review_causes: vec![ReviewCauseWire::NotMeasured],
                chapter_origin: Default::default(),
                source_file: None,
            },
            ChapterSplitPreviewEntryWire {
                ord: 3,
                title: Some("Chương 3: Kết".to_owned()),
                length: 58,
                cleanup_match_count: Some(5),
                joined_line_count_in_chapter: Some(0),
                needs_review: false,
                review_causes: vec![],
                chapter_origin: Default::default(),
                source_file: None,
            },
        ],
    };

    let json = serde_json::to_value(&wire).expect("serialize ChapterSplitPreviewWire");
    let object = json
        .as_object()
        .expect("ChapterSplitPreviewWire phai serialize thanh object");
    assert_eq!(
        object.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"chapter_count".to_owned(),
            &"chapters".to_owned(),
            &"clean_count".to_owned(),
            &"needs_review_count".to_owned(),
            &"broken_item_count".to_owned(),
            &"any_signal_participated".to_owned(),
            &"already_chaptered".to_owned(),
        ]),
        "ChapterSplitPreviewWire phai serialize DUNG sau ten truong snake_case nay (Story 6.10 \
         them bon truong tom tat cap lot nhap)"
    );
    assert_eq!(
        object.get("chapter_count"),
        Some(&serde_json::Value::Number(3.into()))
    );
    assert_eq!(
        object.get("clean_count"),
        Some(&serde_json::Value::Number(1.into()))
    );
    assert_eq!(
        object.get("needs_review_count"),
        Some(&serde_json::Value::Number(2.into()))
    );
    assert_eq!(
        object.get("broken_item_count"),
        Some(&serde_json::Value::Number(0.into()))
    );
    assert_eq!(
        object.get("any_signal_participated"),
        Some(&serde_json::Value::Bool(true))
    );
    assert_eq!(
        object.get("already_chaptered"),
        Some(&serde_json::Value::Bool(true))
    );

    let chapters = object
        .get("chapters")
        .and_then(|v| v.as_array())
        .expect("chapters la mang");
    assert_eq!(
        chapters.len(),
        3,
        "ca nay phai mang THAT SU nhieu Chuong, khong phai mot ca N=1"
    );

    let first = chapters[0].as_object().expect("chapters[0] la object");
    assert_eq!(
        first.keys().collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            &"ord".to_owned(),
            &"title".to_owned(),
            &"length".to_owned(),
            &"cleanup_match_count".to_owned(),
            // THÊM (Story 6.10) — hai truong FR125/phan quyet moi.
            &"joined_line_count_in_chapter".to_owned(),
            &"needs_review".to_owned(),
            &"review_causes".to_owned(),
            // 🔵 THEM (Story 6.15, 2026-09-10) — bon o xuat xu tai lieu cua CHINH Chuong nay
            // (FR128/AD-43), da ap override nguoi dung go de. Bay ten truong → TAM.
            &"chapter_origin".to_owned(),
            // 🔵 SUA 2026-09-15 (Story 6.6b) — them `source_file`: reason "widened return
            // type", KHONG mot loi long long ky vong — tam truong → TAM.
            &"source_file".to_owned(),
        ]),
        "ChapterSplitPreviewEntryWire phai serialize DUNG chin ten truong nay (Story 6.10 them \
         `joined_line_count_in_chapter`/`needs_review`/`review_causes`; Story 6.15 them \
         `origin`; Story 6.6b them `source_file`)"
    );
    assert_eq!(first.get("ord"), Some(&serde_json::Value::Number(1.into())));
    assert_eq!(
        first.get("title"),
        Some(&serde_json::Value::String("Chương 1: Mở Đầu".to_owned()))
    );
    assert_eq!(
        first.get("length"),
        Some(&serde_json::Value::Number(120.into()))
    );
    assert_eq!(
        first.get("cleanup_match_count"),
        Some(&serde_json::Value::Number(2.into()))
    );
    assert_eq!(
        first.get("needs_review"),
        Some(&serde_json::Value::Bool(true))
    );
    assert_eq!(
        first.get("review_causes"),
        Some(&serde_json::Value::Array(vec![serde_json::Value::String(
            "high_cleanup_matches".to_owned()
        )]))
    );

    // Chương giữa — `title: None` phải ra `null` CÓ MẶT; `cleanup_match_count: Some(0)` là
    // một SỐ THẬT (luật không khớp gì) — KHÁC HẲN `joined_line_count_in_chapter: None`
    // (không đo được cho Chương này), và `null` không bị lẫn với `Some(0)`.
    let second = chapters[1].as_object().expect("chapters[1] la object");
    assert_eq!(second.get("title"), Some(&serde_json::Value::Null));
    assert_eq!(
        second.get("cleanup_match_count"),
        Some(&serde_json::Value::Number(0.into()))
    );
    assert_eq!(
        second.get("joined_line_count_in_chapter"),
        Some(&serde_json::Value::Null)
    );
    assert_eq!(
        second.get("needs_review"),
        Some(&serde_json::Value::Bool(true))
    );
    assert_eq!(
        second.get("review_causes"),
        Some(&serde_json::Value::Array(vec![serde_json::Value::String(
            "not_measured".to_owned()
        )])),
        "gia tri null duoi mot hang rao la CAN XEM voi nguyen nhan NotMeasured, khong bao gio sach"
    );

    // Ba Chương phải mang BA bộ số RIÊNG — không phải ba lần cùng một fixture chép lại.
    let third = chapters[2].as_object().expect("chapters[2] la object");
    assert_eq!(
        third.get("needs_review"),
        Some(&serde_json::Value::Bool(false))
    );
    assert_eq!(
        third.get("review_causes"),
        Some(&serde_json::Value::Array(vec![]))
    );
    assert_ne!(first.get("length"), second.get("length"));
    assert_ne!(second.get("length"), third.get("length"));
    assert_ne!(
        first.get("cleanup_match_count"),
        third.get("cleanup_match_count")
    );
}

/// Ba giá trị `ConfidenceWire` — cả ba, không chỉ giá trị `Low` mà ca ngay trên đã canh.
#[test]
fn every_confidence_wire_variant_serializes_to_the_exact_snake_case_string_the_frontend_compares() {
    let cases: [(ConfidenceWire, &str); 3] = [
        (ConfidenceWire::SelfDeclared, "self_declared"),
        (ConfidenceWire::High, "high"),
        (ConfidenceWire::Low, "low"),
    ];
    for (variant, expected) in cases {
        assert_eq!(
            serde_json::to_value(variant).expect("serialize ConfidenceWire"),
            serde_json::Value::String(expected.to_owned()),
            "ConfidenceWire::{variant:?} phai serialize thanh chuoi {expected:?}"
        );
    }
}

// ═════════════════════════════════════════════════════════════════════════════════
// §Story 6.4 — chuẩn hoá xuống dòng và khoảng trắng (FR124/FR125, AD-39 bước 4). Ba ca
// DƯƠNG bắt buộc của Task list spec 6.4, cộng ca "chạy hai lần cho cùng chuỗi" (bất động).
// Phép kiểm TĨNH trên cây nguồn (ai gọi `normalize::`, `normalize.rs` không mang bảng kết
// câu) sống ở `segment_normalize_boundary.rs`.
// ═════════════════════════════════════════════════════════════════════════════════

/// Ca DƯƠNG bắt buộc (a) — `run_import` trên byte CRLF ⇒ `source_text` đọc lại từ
/// `project.db` **0 ký tự `\r`**. Đi qua `create_work` (đường sản phẩm THẬT, gọi
/// `run_import` một lần rồi ghi `chapter.source_text` — `commands/project/work_creation.rs::create_work`),
/// không gọi `run_import` trực tiếp, để đối chứng đúng cái AC4/AC5 khai: kết quả chuẩn hoá
/// LÀ thứ được lưu, không phải một lớp hiển thị đắp thêm.
#[test]
fn a_crlf_source_written_through_create_work_has_zero_carriage_returns_when_read_back() {
    let root = temp_dir("6-4-crlf-round-trip");
    let shape = PipelineShape::Blob(ChapterInput::AlreadyText(
        "Chuong mot.\r\nMot doan van thu hai.\r\n\r\nMot doan thu ba.\r\n".to_owned(),
    ));

    let opened = create_work(
        &root,
        "CRLF Round Trip",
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
        &std::sync::Mutex::new(Vec::new()),
        None,
        &[],
    )
    .unwrap_or_else(|e| panic!("tao Tac pham that bai: {e:?}"));

    let source_text =
        read_chapter_source_text_6_3(&opened, opened.chapter_id.expect("open chapter"));
    assert!(
        !source_text.contains('\r'),
        "chapter.source_text van con `\\r` sau khi doc lai tu project.db: {source_text:?}"
    );
    assert_eq!(
        source_text, "Chuong mot.\nMot doan van thu hai.\n\nMot doan thu ba.",
        "chuoi doc lai phai la ban da CHUAN HOA that su, khong chi thieu `\\r`"
    );

    drop(opened.store);
    cleanup(&root);
}

/// Ca DƯƠNG bắt buộc (b) — văn bản ngắt giữa câu ⇒ **một** segment, không hai. Ở TẦNG
/// PIPELINE (`run_import`, không phải tầng `split_source_text` mà `segment_contract.rs` đã
/// canh từ Story 2.1) — trước Story 6.4, cùng đầu vào này ra HAI segment, đúng thứ bug
/// report ở §Intent spec 6.4 mô tả.
#[test]
fn a_pipeline_run_joins_a_mid_sentence_break_into_one_segment_not_two() {
    let input = PipelineInput::default_shaped(
        PipelineShape::Blob(ChapterInput::AlreadyText(
            "Han nhin ve phia\nngon nui xa.".to_owned(),
        )),
        "en",
    );
    let outcome = run_import(input).expect("run_import khong duoc loi");

    assert_eq!(outcome.chapters.len(), 1);
    let segments = &outcome.chapters[0].segments;
    assert_eq!(
        segments.len(),
        1,
        "dong bi ngat GIUA CAU phai cho DUNG MOT segment o tang pipeline, thay {} segment: {:?}",
        segments.len(),
        segments.iter().map(|s| &s.text).collect::<Vec<_>>()
    );
    assert_eq!(segments[0].text, "Han nhin ve phia ngon nui xa.");
}

/// Ca DƯƠNG bắt buộc (c) — chạy `normalize` hai lần ⇒ cùng chuỗi (bất động/idempotent).
#[test]
fn running_normalize_twice_on_the_same_text_yields_the_same_string() {
    let text = "Doan mot khong co dau cham\ncau tiep theo.\n\nDoan hai.";
    let once = normalize::normalize(text, "en");
    let twice = normalize::normalize(&once.text, "en");
    assert_eq!(
        once.text, twice.text,
        "chuan hoa lan hai tren chinh ket qua lan dau phai cho lai Y HET"
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// Vá vòng rà 1, mục 4 — `.normalized` đi ra từ `render_candidates` THẬT (qua
// `preview_import_encoding`, chỗ gọi sản phẩm) phải có ca quan sát. Trước lượt vá này,
// `grep -rn '\.normalized' src-tauri/tests/` chỉ khớp một ca dựng `NormalizedPreviewWire`
// BẰNG TAY — dây nối thật (`render_candidates` → `normalize::normalize_window`) sống KHÔNG
// AI CANH.
// ═════════════════════════════════════════════════════════════════════════════════

/// Nguồn DÀI HƠN `EVIDENCE_WINDOW_BYTES` (4096 byte, hằng riêng của `encoding.rs`, không
/// import được — đo bằng độ dài `bytes` thật) ⇒ mỗi ứng viên phải khai `window_truncated ==
/// true`. Dùng ASCII thuần lặp lại để BỐN ứng viên byte-đơn-vị (UTF-8/GB18030/GBK/Big5)
/// cùng giải mã sạch — mệnh đề đang canh là CỜ `window_truncated`, không phải bảng mã nào
/// thắng.
#[test]
fn a_source_longer_than_the_evidence_window_marks_every_candidate_window_truncated() {
    // Moi dong "Cau so N." (khoang 11-13 byte) x nhieu lan -- vuot 4096 byte de chac chan
    // cat cua so, va moi dong KET THUC bang dau cham nen khong co gi de NOI (doi chung nay
    // chi do rieng co `window_truncated`, khong lan sang luat noi dong).
    let mut text = String::new();
    for i in 0..500 {
        text.push_str(&format!("Cau so {i}.\n"));
    }
    assert!(
        text.len() > 4096,
        "fixture phai vuot cua so bang chung that su: {} byte",
        text.len()
    );

    let shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes: text.clone().into_bytes(),
        label: "long.txt".to_owned(),
    });
    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(
        preview.candidates.len(),
        5,
        "nguon co byte de do -- du nam o"
    );
    for candidate in &preview.candidates {
        let Some(normalized) = &candidate.normalized else {
            // UTF-16 tren ASCII thuan gan nhu luon "khong ra chu" -- bo qua dung mot o do,
            // cung mien tru ma cac ca khac cua tep nay da dung (label != "UTF-16").
            assert_eq!(
                candidate.label, "UTF-16",
                "chi UTF-16 duoc phep khong co .normalized o day"
            );
            continue;
        };
        assert!(
            normalized.window_truncated,
            "nhan {}: nguon dai hon cua so bang chung phai khai window_truncated == true",
            candidate.label
        );
    }
}

/// CÙNG byte ngắt giữa câu (không dấu kết câu ở cuối dòng đầu), chạy `preview_import_encoding`
/// với `source_lang` `"en"` rồi `"zh"` ⇒ hai `.normalized.text` của CÙNG một ứng viên
/// (UTF-8) phải KHÁC NHAU đúng dấu nối (`" "` cho en, `""` cho zh) — dây nối
/// (`regroup::source_joiner`) phải THẬT SỰ tới được `render_candidates`, không chỉ tới
/// `pipeline.rs`.
#[test]
fn the_same_mid_sentence_bytes_normalize_differently_by_source_lang_through_render_candidates() {
    let bytes = b"Line one without a period\nLine two.".to_vec();
    let shape_for = || {
        PipelineShape::Blob(ChapterInput::RawBytes {
            bytes: bytes.clone(),
            label: "mid-sentence.txt".to_owned(),
        })
    };

    let preview_en = preview_import_encoding(&shape_for(), "en", &[], None, &[], 0, &[]);
    let preview_zh = preview_import_encoding(&shape_for(), "zh", &[], None, &[], 0, &[]);

    let utf8_en = preview_en
        .candidates
        .iter()
        .find(|c| c.label == "UTF-8")
        .and_then(|c| c.normalized.as_ref())
        .expect("UTF-8 phai ra chu va co .normalized");
    let utf8_zh = preview_zh
        .candidates
        .iter()
        .find(|c| c.label == "UTF-8")
        .and_then(|c| c.normalized.as_ref())
        .expect("UTF-8 phai ra chu va co .normalized");

    assert_eq!(
        utf8_en.text, "Line one without a period Line two.",
        "en: noi bang MOT dau cach"
    );
    assert_eq!(
        utf8_zh.text, "Line one without a periodLine two.",
        "zh: noi bang chuoi RONG"
    );
    assert_ne!(
        utf8_en.text, utf8_zh.text,
        "hai nhanh ngon ngu phai cho ra hai chuoi KHAC NHAU -- day noi phai that su chay toi day"
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.6b — nhập N tệp cùng lúc (FR14 mở rộng, `PipelineShape::Files`)
// ═════════════════════════════════════════════════════════════════════════════════
//
// Ba mệnh đề của I/O & Edge-Case Matrix spec 6.6b được thử ở tầng chuỗi/`import_files` tại
// đây (per-unit isolation cấp Chương sống ở `segment_files_boundary.rs`, khuôn "một tệp
// chưa tách" — `Files`/`Blob`/`import_files` N=1 — sống cạnh nhau vì chúng CÙNG một cơ chế
// nạp): "N text files, no pattern" · "N files + pattern" · "One file" (Blob, N = 1, không đổi).

fn cleanup_rule_matching(id: i64, pattern: &str) -> thoixao_lib::core::cleanup::CleanupRule {
    thoixao_lib::core::cleanup::CleanupRule {
        tier: thoixao_lib::core::cleanup::CleanupRuleTier::Global,
        id,
        pattern: pattern.to_owned(),
        kind: thoixao_lib::core::cleanup::CleanupRuleKind::Literal,
        enabled: true,
    }
}

/// **I/O Matrix spec 6.6b "N text files, no pattern"** — 3 tệp, không mẫu phân tách ⇒ 3
/// Chương, mỗi Chương mang báo cáo làm sạch VÀ số nối dòng CỦA CHÍNH tệp đó (không phải một
/// con số dùng chung/hoán đổi — mệnh đề đầy đủ nằm ở `segment_files_boundary.rs`; ca này khoá
/// thêm `title`/`source_file` mà tệp đó không canh).
#[test]
fn n_files_with_no_pattern_yield_n_chapters_each_with_its_own_report_and_source_file() {
    let units = vec![
        ChapterInput::RawBytes {
            bytes: b"noi dung tep mot, khong co gi de xoa.".to_vec(),
            label: "mot.txt".to_owned(),
        },
        ChapterInput::RawBytes {
            bytes: b"QC noi dung tep hai.".to_vec(),
            label: "hai.txt".to_owned(),
        },
        ChapterInput::RawBytes {
            bytes: b"noi dung tep ba, mot dong duy nhat.".to_vec(),
            label: "ba.txt".to_owned(),
        },
    ];
    let rules = vec![cleanup_rule_matching(1, "QC")];
    let input =
        PipelineInput::default_shaped(PipelineShape::Files(units), "en").with_cleanup_rules(rules);
    let outcome = run_import(input).expect("3 tep hop le phai chay qua duoc chuoi bay buoc");

    assert_eq!(
        outcome.chapters.len(),
        3,
        "3 tep, khong mau phan tach, phai cho ra dung 3 Chuong"
    );
    for (i, c) in outcome.chapters.iter().enumerate() {
        assert!(
            c.cleanup_report.is_some(),
            "moi Chuong (k == 1) phai mang bao cao CUA CHINH no, khong None -- chuong {i}"
        );
    }
    let matches: Vec<usize> = outcome
        .chapters
        .iter()
        .map(|c| {
            c.cleanup_report
                .as_ref()
                .map(|r| r.per_rule_counts.values().sum())
                .unwrap_or(0)
        })
        .collect();
    assert_eq!(
        matches,
        vec![0, 1, 0],
        "so khop luat lam sach phai la so THAT cua TUNG tep -- chi tep hai co \"QC\""
    );

    assert_eq!(
        outcome
            .chapters
            .iter()
            .map(|c| c.source_file.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("mot.txt"), Some("hai.txt"), Some("ba.txt")],
        "moi Chuong phai giu dung ten tep NGUON cua CHINH no, theo dung thu tu da nhap"
    );

    // "Một tệp một dòng" (I/O Matrix "A one-line file") — title = None qua title_line_of, vì
    // day KHONG di qua split_on_positions (khong mau), ma di qua nhanh whole-file cua
    // split_unit_for_files: title = title_line_of(&text), va mot van ban MOT dong luon None.
    for c in &outcome.chapters {
        assert_eq!(
            c.title, None,
            "khong mau phan tach: moi Chuong (k == 1) title = None (mot dong duy nhat)"
        );
    }
}

/// **THÊM 2026-09-16 (phản biện)** — `source_file` phải là `None` cho MỌI hình dạng KHÁC
/// `PipelineShape::Files`, kể cả khi `label` của đơn vị đó KHÔNG rỗng. Đo được TRƯỚC bản vá
/// này: `Blob(RawBytes{label: "/Users/.../chuong-001.txt"})` không mẫu trả
/// `source_file: Some("/Users/.../chuong-001.txt")`, và `Chapters` (đường URL) trả
/// `Some("https://example.com/...")` — cả hai đường này PHẢI giữ nguyên hành vi cũ (§Always:
/// N=1 unchanged; URL không thuộc phạm vi story 6.6b). Nguồn sự thật là HÌNH DẠNG khai báo
/// (`Flow::is_files`), không phải "nhãn có rỗng hay không".
#[test]
fn source_file_stays_none_on_blob_and_chapters_even_when_the_unit_carries_a_real_label() {
    let blob_shape = PipelineShape::Blob(ChapterInput::RawBytes {
        bytes: b"noi dung mot tep don, khong qua mau phan tach.".to_vec(),
        label: "/Users/ice/Documents/chuong-001.txt".to_owned(),
    });
    let blob_outcome = run_import(PipelineInput::default_shaped(blob_shape, "en"))
        .expect("Blob khong mau phai chay qua duoc chuoi bay buoc");
    assert_eq!(blob_outcome.chapters.len(), 1);
    assert_eq!(
        blob_outcome.chapters[0].source_file, None,
        "Blob (duong tep DON, khong qua import_files) khong duoc mang source_file, du label khong rong"
    );

    let chapters_shape = PipelineShape::Chapters(vec![ChapterInput::RawBytes {
        bytes: b"noi dung mot Chuong tu URL.".to_vec(),
        label: "https://example.com/bai-viet".to_owned(),
    }]);
    let chapters_outcome = run_import(PipelineInput::default_shaped(chapters_shape, "en"))
        .expect("Chapters phai chay qua duoc chuoi bay buoc");
    assert_eq!(chapters_outcome.chapters.len(), 1);
    assert_eq!(
        chapters_outcome.chapters[0].source_file, None,
        "Chapters (duong URL) khong duoc mang source_file -- URL khong phai pham vi story 6.6b"
    );
}

/// **I/O Matrix spec 6.6b "N files + pattern"** — 2 tệp, mỗi tệp khớp mẫu 3 lần ⇒ 6 Chương,
/// tiêu đề đến từ dòng khớp, báo cáo làm sạch chỉ gắn vào mảnh ĐẦU của MỖI tệp,
/// `joined_line_count` là `None` cho CẢ 6 (k > 1 ở CẢ hai tệp), và `source_file` giữ nguyên
/// cho MỌI mảnh của CÙNG một tệp.
#[test]
fn n_files_with_a_chapter_pattern_split_further_keep_titles_and_reset_joined_count_when_k_greater_than_one()
 {
    let unit_a = "Tep A - Phan 1: Mo Dau\n\nQC noi dung mot A.\n\nTep A - Phan 2: Giua\n\nnoi dung hai A.\n\nTep A - Phan 3: Ket\n\nnoi dung ba A.";
    let unit_b = "Tep B - Phan 1: Mo Dau\n\nnoi dung mot B. QC. QC.\n\nTep B - Phan 2: Giua\n\nnoi dung hai B.\n\nTep B - Phan 3: Ket\n\nnoi dung ba B.";
    let units = vec![
        ChapterInput::RawBytes {
            bytes: unit_a.as_bytes().to_vec(),
            label: "tep-a.txt".to_owned(),
        },
        ChapterInput::RawBytes {
            bytes: unit_b.as_bytes().to_vec(),
            label: "tep-b.txt".to_owned(),
        },
    ];
    let rules = vec![cleanup_rule_matching(1, "QC")];
    let pattern = ChapterPattern::regex(r"^Tep [AB] - Phan \d+:.*$");
    let input = PipelineInput::default_shaped(PipelineShape::Files(units), "en")
        .with_cleanup_rules(rules)
        .with_chapter_pattern(Some(pattern));
    let outcome = run_import(input).expect("2 tep, mau khop 3 lan moi tep, phai chay qua duoc");

    assert_eq!(outcome.chapters.len(), 6, "2 tep x 3 lan khop = 6 Chuong");

    let titles: Vec<Option<&str>> = outcome
        .chapters
        .iter()
        .map(|c| c.title.as_deref())
        .collect();
    assert_eq!(
        titles,
        vec![
            Some("Tep A - Phan 1: Mo Dau"),
            Some("Tep A - Phan 2: Giua"),
            Some("Tep A - Phan 3: Ket"),
            Some("Tep B - Phan 1: Mo Dau"),
            Some("Tep B - Phan 2: Giua"),
            Some("Tep B - Phan 3: Ket"),
        ],
        "tieu de phai la dong khop mau, DUNG THU TU: 3 mau cua tep A truoc, roi 3 mau cua tep B"
    );

    // joined_line_count: None cho CA 6 (k > 1 o CA hai don vi).
    for (i, c) in outcome.chapters.iter().enumerate() {
        assert_eq!(
            c.joined_line_count, None,
            "k > 1 (mau tach them) phai cho joined_line_count = None -- chuong {i}"
        );
    }

    // cleanup_report: CHI mang o mang DAU cua MOI don vi (chuong 0 va chuong 3), None o bon
    // mang con lai -- khong bao gio bi hoan doi giua hai don vi.
    let report_counts: Vec<Option<usize>> = outcome
        .chapters
        .iter()
        .map(|c| {
            c.cleanup_report
                .as_ref()
                .map(|r| r.per_rule_counts.values().sum::<usize>())
        })
        .collect();
    assert_eq!(
        report_counts,
        vec![Some(1), None, None, Some(2), None, None],
        "bao cao lam sach chi gan vao manh DAU cua MOI don vi (chuong 0 cua tep A: 1 lan \"QC\"; \
         chuong 3 cua tep B: 2 lan \"QC\") -- bon manh con lai phai None, khong lap lai so cua manh dau"
    );

    // source_file: moi manh cua CUNG mot tep phai giu DUNG ten tep do -- khong bi xoa ve rong
    // (khac `Blob`) va khong bi tron sang tep khac.
    let source_files: Vec<Option<&str>> = outcome
        .chapters
        .iter()
        .map(|c| c.source_file.as_deref())
        .collect();
    assert_eq!(
        source_files,
        vec![
            Some("tep-a.txt"),
            Some("tep-a.txt"),
            Some("tep-a.txt"),
            Some("tep-b.txt"),
            Some("tep-b.txt"),
            Some("tep-b.txt"),
        ],
        "ca ba manh cua tep-a.txt phai giu DUNG ten tep-a.txt, ca ba manh cua tep-b.txt phai giu DUNG ten tep-b.txt"
    );
}

/// **I/O Matrix spec 6.6b "One file"** — `import_files` với ĐÚNG MỘT đường dẫn `.txt` phải xây
/// `PipelineShape::Blob` giống HỆT [`import_file`] gọi trực tiếp. Ca `.docx` (giữ
/// `DocxSidecar`) là một I/O Matrix RIÊNG — xem
/// [`import_files_with_exactly_one_path_keeps_the_docx_sidecar_when_the_one_file_is_docx`]
/// ngay dưới; hai định dạng đi qua hai nhánh khác nhau của `import_file`
/// (`RawBytes`/`AlreadyText`), nên một ca `.txt` không CHỨNG MINH được ca `.docx`.
#[test]
fn import_files_with_exactly_one_path_builds_the_same_blob_as_import_file() {
    let root = temp_dir("import-files-n1");
    let path = root.join("mot-tep.txt");
    fs::write(&path, "noi dung mot tep duy nhat.")
        .unwrap_or_else(|e| panic!("ghi {}: {e}", path.display()));

    let direct = import_file(&path).expect("import_file phai thanh cong");
    let via_files =
        import_files(&[path.display().to_string()]).expect("import_files N=1 phai thanh cong");

    assert_eq!(
        via_files.shape, direct.0,
        "N = 1 phai xay DUNG Blob giong HET import_file truc tiep"
    );
    assert_eq!(
        via_files.docx_sidecar, direct.1,
        "N = 1 phai giu DOCX sidecar giong HET import_file truc tiep"
    );
    assert_eq!(via_files.items.len(), 1);
    assert!(
        via_files.items[0].error.is_none(),
        "tep doc duoc phai la mot muc OK"
    );
    assert_eq!(via_files.items[0].path, path.display().to_string());

    cleanup(&root);
}

/// **I/O Matrix spec 6.6b "Single `.docx` or single `.csv`" — vế `.docx`.** `import_files` với
/// ĐÚNG MỘT đường dẫn `.docx` THẬT (dựng bằng `fixtures_docx::plain()`, cùng khuôn
/// `docx_contract.rs` — không dựng tay một `ChapterInput::AlreadyText`) phải xây
/// `PipelineShape::Blob(ChapterInput::AlreadyText(..))` VÀ giữ `DocxSidecar` giống HỆT
/// [`import_file`] gọi trực tiếp — đúng hành trình mà dây tệp (`wire::preview_import_encoding_from_file`)
/// nay đi qua CHO MỌI N, kể cả N = 1 (§Always: "the file wire's envelope returns the per-item
/// batch shape for every N, N = 1 included"). Ca này đóng đúng lỗ mà một lượt sửa sau có thể
/// mở lại ÂM THẦM nếu chính sách `.txt`/`.md`-only của batch N > 1 lỡ bị áp nhầm cho N = 1.
#[test]
fn import_files_with_exactly_one_path_keeps_the_docx_sidecar_when_the_one_file_is_docx() {
    let root = temp_dir("import-files-n1-docx");
    let path = root.join("mot-tep.docx");
    fs::write(&path, fixtures_docx::plain())
        .unwrap_or_else(|e| panic!("ghi {}: {e}", path.display()));

    let direct = import_file(&path).expect("import_file phai thanh cong tren .docx hop le");
    assert!(
        matches!(direct.0, PipelineShape::Blob(ChapterInput::AlreadyText(_))),
        "tien de phep do: import_file phai xay AlreadyText cho .docx, khong RawBytes"
    );
    assert!(
        direct.1.is_some(),
        "tien de phep do: .docx phai mang mot DocxSidecar THAT"
    );

    let via_files = import_files(&[path.display().to_string()])
        .expect("import_files N=1 tren .docx phai thanh cong");

    assert_eq!(
        via_files.shape, direct.0,
        "N = 1 tren .docx phai xay DUNG Blob(AlreadyText) giong HET import_file truc tiep"
    );
    assert_eq!(
        via_files.docx_sidecar, direct.1,
        "N = 1 tren .docx phai giu DOCX sidecar giong HET import_file truc tiep -- day la dung \
         hanh vi ma §Always \"Single-file .docx ... untouched\" hua"
    );
    assert_eq!(via_files.items.len(), 1);
    assert!(
        via_files.items[0].error.is_none(),
        "tep .docx doc duoc phai la mot muc OK"
    );

    cleanup(&root);
}

/// **I/O Matrix spec 6.6b "Empty list"** — `paths = []` bị từ chối TRƯỚC KHI mở bất kỳ tệp
/// nào, bằng một lỗi CÓ KIỂU, không panic.
#[test]
fn import_files_refuses_an_empty_list_before_opening_any_file() {
    let err = import_files(&[]).expect_err("danh sach rong phai bi tu choi");
    assert_eq!(err, ImportError::EmptyFileList);
}

/// **I/O Matrix spec 6.6b "A file cannot be read"** + **"`.docx`/`.csv`/`.tsv` inside a
/// batch"** — trong một batch N > 1, một tệp KHÔNG tồn tại (đọc trượt) và một tệp `.docx`
/// (định dạng chỉ được nhận cho N = 1) đều trở thành một MỤC LỖI riêng, giữ đúng vị trí, còn
/// hai tệp `.txt` còn lại VẪN nằm trong hình dạng `Files` xây được -- một mục hỏng KHÔNG BAO
/// GIỜ làm cả lượt trượt thành `Err` (khác N = 1).
#[test]
fn import_files_keeps_unreadable_and_batch_unsupported_items_in_place_without_failing_the_whole_batch()
 {
    let root = temp_dir("import-files-batch-errors");
    let ok_a = root.join("ok-a.txt");
    let ok_b = root.join("ok-b.md");
    let docx_path = root.join("mot-tep.docx");
    let missing_path = root.join("khong-ton-tai.txt");
    fs::write(&ok_a, "noi dung a").unwrap_or_else(|e| panic!("ghi {}: {e}", ok_a.display()));
    fs::write(&ok_b, "noi dung b").unwrap_or_else(|e| panic!("ghi {}: {e}", ok_b.display()));
    // 0 byte hop le cua mot .docx that -- chi can ton tai tren dia de vuot qua buoc reject
    // theo DUOI truoc khi cham noi dung; batch tu choi no vi DUOI, khong doc no.
    fs::write(&docx_path, b"khong quan trong noi dung")
        .unwrap_or_else(|e| panic!("ghi {}: {e}", docx_path.display()));

    let paths = vec![
        ok_a.display().to_string(),
        missing_path.display().to_string(),
        docx_path.display().to_string(),
        ok_b.display().to_string(),
    ];
    let outcome =
        import_files(&paths).expect("mot muc hong khong duoc lam ca luot import_files tra Err");

    assert_eq!(
        outcome.items.len(),
        4,
        "items phai giu DUNG vi tri cho CA BON duong dan da gui"
    );
    assert!(
        outcome.items[0].error.is_none(),
        "ok-a.txt phai la mot muc OK"
    );
    assert!(
        outcome.items[1].error.is_some(),
        "duong dan khong ton tai phai la mot muc LOI"
    );
    assert!(
        outcome.items[2].error.is_some(),
        "mot tep .docx trong batch N > 1 phai la mot muc LOI"
    );
    assert_eq!(
        outcome.items[2]
            .error
            .as_ref()
            .map(|e| matches!(e, ImportError::BatchUnsupportedFormat { .. })),
        Some(true),
        ".docx trong batch phai tu choi bang ImportError::BatchUnsupportedFormat, khong mot hang loi khac"
    );
    assert!(
        outcome.items[3].error.is_none(),
        "ok-b.md phai la mot muc OK"
    );

    match outcome.shape {
        PipelineShape::Files(units) => {
            assert_eq!(
                units.len(),
                2,
                "chi hai muc OK (ok-a.txt, ok-b.md) duoc dua vao hinh dang Files"
            );
        }
        other => panic!("N > 1 phai xay PipelineShape::Files, khong {other:?}"),
    }
    assert_eq!(
        outcome.docx_sidecar, None,
        "batch N > 1 khong bao gio mang mot DocxSidecar (chi N = 1 moi co)"
    );

    cleanup(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.6b — ĐO, ĐỪNG KHAI: một lượt xem trước cho một batch 200 tệp
// ═════════════════════════════════════════════════════════════════════════════════

/// **ĐO, đừng khai (§Tasks spec 6.6b).** Mốc TRƯỚC story (Story 6.6, `cleanup_contract.rs::perf_probe_chapter_split_preview_on_two_thousand_chapters`,
/// đo 2026-09-05): 6 lượt `run_pipeline` trên MỘT Chương 440 KB, ~13-17 ms/lượt. Ca này đo
/// đường MỚI của story 6.6b — MỘT lượt `preview_import_encoding` (đúng hàm mà
/// `wire::preview_import_encoding_from_file` gọi ở lượt xem trước THẬT) trên
/// `PipelineShape::Files` với 200 tệp thật (I/O Matrix "Confirm a large batch" dùng cùng N).
///
/// 🔴 **Đo LÚC nào, đo GÌ — ghi rõ để không ai đọc nhầm con số:** build debug
/// (`cargo test`, không `--release`), CPU cộng dồn (không loại phần "máy đứng yên" —
/// AGENTS.md ghi macOS của Ice tốn ~204 ms/spawn tiến trình KHÔNG-ký, nhưng đây là MỘT lượt
/// gọi hàm THUẦN trong CÙNG một tiến trình test, không spawn gì — khuyết tật đó không áp ở
/// đây). Batch: 200 tệp `RawBytes`, mỗi tệp ~2,18 KB văn bản tiếng Anh lặp lại (tổng đo được
/// ~437 KB — CÙNG cỡ batch với Chương đơn 440 KB của mốc cũ, để so được; xem `total_bytes` in
/// ra ngay trong `eprintln!` bên dưới, KHÔNG một con số khai tay), cộng MỘT luật làm sạch
/// literal khớp một lần mỗi tệp (đường thật KHÔNG BAO GIỜ nhập 0 luật đã lưu).
#[test]
fn perf_probe_file_batch_preview_on_two_hundred_files() {
    let rules = vec![cleanup_rule_matching(1, "QC")];

    const FILE_COUNT: usize = 200;
    let mut unit_text = String::new();
    // 24 dòng/tệp × 200 tệp — probe tự in `total_bytes` thật ngay dưới (`eprintln!`), không
    // con số khai tay ở đây: lượt đo 2026-09-16 in ra 436.600 B, cùng cỡ mốc cũ 440 KB để so
    // được (bản trước, 20 dòng/tệp, chỉ ra 364.600 B — thấp hơn mốc cũ gần 17%, xem SỬA ở
    // doc-comment ngay trên).
    for i in 0..24 {
        unit_text.push_str(&format!(
            "Dong noi dung so {i} cua tep, du dai de mo phong mot doan van ban that su, khong qua ngan."
        ));
        unit_text.push('\n');
    }
    unit_text.push_str("QC ghi chu quang cao o cuoi tep.\n");

    let units: Vec<ChapterInput> = (0..FILE_COUNT)
        .map(|i| ChapterInput::RawBytes {
            bytes: unit_text.as_bytes().to_vec(),
            label: format!("tep-{i}.txt"),
        })
        .collect();
    let total_bytes: usize = units
        .iter()
        .map(|u| match u {
            ChapterInput::RawBytes { bytes, .. } => bytes.len(),
            ChapterInput::AlreadyText(t) => t.len(),
        })
        .sum();
    let shape = PipelineShape::Files(units);

    let started = std::time::Instant::now();
    let preview = preview_import_encoding(&shape, "en", &rules, None, &[], 0, &[]);
    let elapsed = started.elapsed();

    // Tiền đề của phép đo: batch phải THẬT SỰ chạy hết 200 Chương qua chuỗi (không rơi về
    // nhánh rỗng/ngắn mạch nào) -- nếu không, con số đo được là của một đường KHÁC.
    let chapter_count = preview
        .candidates
        .first()
        .and_then(|c| c.chapters.as_ref())
        .map(|c| c.chapter_count)
        .unwrap_or(0);
    assert_eq!(
        chapter_count, FILE_COUNT,
        "tien de phep do: ca 200 Chuong phai xuat hien trong ung vien dau"
    );

    eprintln!(
        "[perf-probe 2026-09-16] preview_import_encoding trên PipelineShape::Files, {FILE_COUNT} tệp \
         (~{total_bytes} byte tổng, build debug, cargo test): {elapsed:?}"
    );
}

/// **I/O Matrix spec 6.6b "Files disagree on detected encoding"** — một tệp ASCII thuần (dò
/// ra UTF-8) đứng cạnh một tệp GBK thật (dò ra GBK) trong CÙNG một batch phải làm phán quyết
/// tin cậy của CẢ BATCH rơi về `Low` — mở dải năm ứng viên — dù dải năm ô vẫn dựng từ ĐÚNG một
/// tệp đại diện (tệp đầu, §Always: "one encoding for the whole batch"). Không bao giờ âm thầm
/// chọn bảng mã của tệp #1 mà không cho người dùng biết các tệp còn lại bất đồng.
#[test]
fn a_files_batch_whose_units_detect_different_encodings_reports_low_confidence() {
    let ascii_unit = ChapterInput::RawBytes {
        bytes: b"Chapter One. This is a plain ascii paragraph with enough real content to look like a genuine chapter file, not a two-word fixture."
            .to_vec(),
        label: "ascii.txt".to_owned(),
    };
    let (gbk_bytes, _, had_errors) = encoding_rs::GBK.encode(
        "第一章 起源\n萧炎在东临村口的一处石壁上练习着最基础的吐纳法门，神情专注，气息悠长。",
    );
    assert!(!had_errors, "fixture phai ma hoa GBK sach");
    let gbk_unit = ChapterInput::RawBytes {
        bytes: gbk_bytes.into_owned(),
        label: "gbk.txt".to_owned(),
    };

    // Tien de: hai don vi phai THAT SU do ra hai bang ma khac nhau, khong thi ca nay khong
    // kiem duoc gi ca.
    let ChapterInput::RawBytes {
        bytes: ascii_bytes_ref,
        ..
    } = &ascii_unit
    else {
        unreachable!()
    };
    let ChapterInput::RawBytes {
        bytes: gbk_bytes_ref,
        ..
    } = &gbk_unit
    else {
        unreachable!()
    };
    let ascii_verdict = thoixao_lib::core::segment::encoding::detect(ascii_bytes_ref);
    let gbk_verdict = thoixao_lib::core::segment::encoding::detect(gbk_bytes_ref);
    assert_ne!(
        ascii_verdict.encoding, gbk_verdict.encoding,
        "tien de phep do: hai tep phai do ra hai bang ma THAT SU khac nhau"
    );

    let shape = PipelineShape::Files(vec![ascii_unit, gbk_unit]);
    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(
        preview.confidence,
        ConfidenceWire::Low,
        "hai tep bat dong ve bang ma phai ep phan quyet CA BATCH ve Low, du tep dau tu no tin cay cao"
    );
    assert_eq!(
        preview.candidates.len(),
        5,
        "dai nam o van dung tu DUNG mot tep dai dien (tep dau)"
    );
}

/// **Vòng rà đối kháng 2026-09-16, mục 5** — tệp ĐẦU 0 byte không còn kéo cả preview vào
/// nhánh "0 ứng viên" (tự khai) như thể CẢ BATCH tự khai — đại diện phải là đơn vị ĐẦU TIÊN
/// thật sự CÓ byte, không phải `units.first()` theo nghĩa đen. Đo: batch 3 tệp, tệp #0 rỗng,
/// tệp #1 và #2 có chữ ASCII thật — preview vẫn phải chở đủ NĂM ứng viên (dò trên tệp #1),
/// và tầng 4 (`candidates.first().chapters.chapter_count`) phải đếm đủ BA Chương — một cho
/// mỗi tệp, kể cả tệp #0 rỗng — không phải MỘT Chương như khi cả batch bị coi là tự khai.
#[test]
fn a_files_batch_whose_first_file_is_empty_still_detects_on_the_first_nonempty_file() {
    let empty_unit = ChapterInput::RawBytes {
        bytes: Vec::new(),
        label: "empty.txt".to_owned(),
    };
    let ascii_unit_1 = ChapterInput::RawBytes {
        bytes: b"Chapter One. Plain ascii content, long enough to detect with confidence.".to_vec(),
        label: "one.txt".to_owned(),
    };
    let ascii_unit_2 = ChapterInput::RawBytes {
        bytes: b"Chapter Two. More plain ascii content for the second real file.".to_vec(),
        label: "two.txt".to_owned(),
    };
    let shape = PipelineShape::Files(vec![empty_unit, ascii_unit_1, ascii_unit_2]);

    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(
        preview.candidates.len(),
        5,
        "tep #0 rong khong duoc keo ca batch ve nhanh tu khai (0 ung vien) -- dai phai du NAM o, do tren tep #1"
    );
    assert_ne!(
        preview.confidence,
        ConfidenceWire::SelfDeclared,
        "dai dien phai la tep #1 (co byte that), khong phai tep #0 rong"
    );
    let chapter_count = preview
        .candidates
        .first()
        .and_then(|c| c.chapters.as_ref())
        .map(|c| c.chapter_count)
        .unwrap_or(0);
    assert_eq!(
        chapter_count, 3,
        "tang 4 phai dem du BA Chuong -- mot cho moi tep, ke ca tep #0 rong"
    );
}

/// **Vòng rà đối kháng 2026-09-16, mục 7** — vòng lặp bất đồng giờ chỉ hỏi `encoding::detect`
/// trên các đơn vị KHÁC đại diện, không hỏi lại đúng câu `verdict_and_candidates` vừa trả lời
/// trên CHÍNH đơn vị đại diện lần thứ hai. Đo bằng ca DƯƠNG: một batch mà MỌI tệp thật sự dò
/// ra CÙNG một bảng mã (không có bất đồng) phải giữ nguyên tin cậy THẬT của tệp đại diện
/// (không bị ép xuống `Low` bởi một phép so sánh dư thừa với chính nó).
#[test]
fn a_files_batch_whose_units_all_agree_on_encoding_keeps_its_real_confidence() {
    let unit_1 = ChapterInput::RawBytes {
        bytes: b"Chapter One. Plain ascii content, long enough to detect with confidence.".to_vec(),
        label: "one.txt".to_owned(),
    };
    let unit_2 = ChapterInput::RawBytes {
        bytes: b"Chapter Two. More plain ascii content for the second real file, same encoding."
            .to_vec(),
        label: "two.txt".to_owned(),
    };
    let unit_3 = ChapterInput::RawBytes {
        bytes: b"Chapter Three. A third plain ascii file, still the same encoding as the rest."
            .to_vec(),
        label: "three.txt".to_owned(),
    };

    // Tien de: ca ba tep phai THAT SU do ra CUNG mot bang ma, khong thi ca nay khong kiem
    // duoc gi ca.
    let ChapterInput::RawBytes { bytes: b1, .. } = &unit_1 else {
        unreachable!()
    };
    let ChapterInput::RawBytes { bytes: b2, .. } = &unit_2 else {
        unreachable!()
    };
    let ChapterInput::RawBytes { bytes: b3, .. } = &unit_3 else {
        unreachable!()
    };
    let v1 = thoixao_lib::core::segment::encoding::detect(b1);
    let v2 = thoixao_lib::core::segment::encoding::detect(b2);
    let v3 = thoixao_lib::core::segment::encoding::detect(b3);
    assert_eq!(
        v1.encoding, v2.encoding,
        "tien de phep do: ba tep phai dong thuan bang ma"
    );
    assert_eq!(
        v1.encoding, v3.encoding,
        "tien de phep do: ba tep phai dong thuan bang ma"
    );

    let shape = PipelineShape::Files(vec![unit_1, unit_2, unit_3]);
    let preview = preview_import_encoding(&shape, "en", &[], None, &[], 0, &[]);

    assert_eq!(
        preview.confidence,
        ConfidenceWire::High,
        "ba tep dong thuan bang ma khong duoc ep xuong Low boi mot phep so sanh voi CHINH tep dai dien"
    );
    assert_eq!(
        preview.candidates.len(),
        5,
        "dai nam o van dung tu tep dai dien"
    );
}

fn read_target_and_status(
    open: &thoixao_lib::commands::project::OpenWork,
    id: i64,
) -> (String, String) {
    open.store
        .read(move |conn| {
            conn.query_row(
                "SELECT target_text, status FROM segment WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
        .expect("doc van ban va trang thai that bai")
}

fn set_target_and_origin(
    open: &thoixao_lib::commands::project::OpenWork,
    id: i64,
    text: &'static str,
    pair_origin: &'static str,
) {
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = ?1, translation_origin = ?2, baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                (text, pair_origin, id),
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");
}

fn retire_segment(open: &thoixao_lib::commands::project::OpenWork, id: i64) {
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET retired_at = '2026-08-12T00:00:00.000Z' WHERE id = ?1",
                [id],
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");
}

/// Nhánh GIỮ của `confirm_segment` (văn bản y hệt mốc, mốc xuất xứ khác rỗng) là nhánh duy
/// nhất ghi mốc xuất xứ xuống `translation_origin`; ca "đã ký" ở trên không tới được nó. Một
/// mốc ngoài danh mục phải bị từ chối, không ghi gì, và việc mở lại Tác phẩm bị chặn đúng như
/// với cột `translation_origin` (AD-50 rule 1).
#[test]
fn confirming_with_an_origin_outside_the_catalogue_on_the_keep_branch_is_refused_and_the_work_is_refused_at_open()
 {
    let root = temp_dir("confirm-unknown-origin");
    let opened = create_work_from_text(&root, "Moc La", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let id = read_all_segment_rows(&opened)[0].0;
    set_target_and_origin(&opened, id, "X", TRANSLATION_ORIGIN_OTHER);
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET baseline_translation_origin = 'bogus' WHERE id = ?1",
                [id],
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");
    assert_eq!(
        read_target_and_status(&opened, id),
        ("X".to_owned(), "draft".to_owned()),
        "tien de: van ban y het moc, moc xuat xu ngoai danh muc ⇒ nhanh GIU"
    );

    let err = confirm_segment(Some(&opened), id)
        .expect_err("mot moc ngoai danh muc tren nhanh giu PHAI bi tu choi");
    assert_eq!(err.code(), "segment.unknown_translation_origin");
    assert_eq!(
        err.message_key(),
        MessageKey::SegmentUnknownTranslationOrigin
    );

    assert_eq!(
        read_origin(&opened, id),
        TRANSLATION_ORIGIN_OTHER,
        "khong ghi gi xuong dia"
    );
    assert_eq!(read_state(&opened, id), ("draft".to_owned(), 0));

    let indexed = thoixao_lib::core::library::indexer::IndexedWork {
        work_id: opened.meta.work_id.clone(),
        atproj_path: opened.dir.clone(),
        name: opened.meta.name.clone(),
        source_lang: opened.meta.source_lang.clone(),
        genre: opened.meta.genre.clone(),
        created_at: opened.meta.created_at.clone(),
        updated_at: opened.meta.updated_at.clone(),
        chapter_count: opened.meta.chapter_count,
        status: opened.meta.status.clone(),
        status_is_override: opened.meta.status_is_override,
        chapter_done_count: opened.meta.chapter_done_count,
    };
    let dir = opened.dir.clone();
    drop(opened);
    let reopened = thoixao_lib::commands::project::open_work(&indexed.work_id, Some(&indexed))
        .expect_err("mot moc xuat xu ngoai danh muc tren dia chan viec mo Tac pham (AD-50 rule 1)");
    assert_eq!(reopened.code(), "store.unknown_translation_origin");

    cleanup(&dir);
    cleanup(&root);
}

/// Gộp một câu nguồn mà mốc xuất xứ ngoài danh mục (đặt giữa phiên) bị từ chối, không retire
/// và không tạo hàng nào.
#[test]
fn merging_a_source_whose_baseline_origin_is_outside_the_catalogue_is_refused_and_changes_no_row() {
    let root = temp_dir("merge-unknown-origin");
    let opened = create_work_from_text(&root, "Gop Moc La", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let rows = read_all_segment_rows(&opened);
    let (first, second) = (rows[0].0, rows[1].0);
    set_target_and_origin(&opened, first, "Mot.", TRANSLATION_ORIGIN_OTHER);
    set_target_and_origin(&opened, second, "Hai.", TRANSLATION_ORIGIN_OTHER);
    opened
        .store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET baseline_translation_origin = 'bogus' WHERE id = ?1",
                [first],
            )?;
            Ok(())
        })
        .expect("dung fixture that bai");
    let before = read_all_segment_rows(&opened);

    let err =
        merge_segments(Some(&opened), second).expect_err("mot moc ngoai danh muc PHAI bi tu choi");
    assert_eq!(err.code(), "segment.unknown_translation_origin");

    assert_eq!(
        read_all_segment_rows(&opened),
        before,
        "khong hang nao bi retire hay tao moi"
    );
    let retired: i64 = opened
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM segment WHERE retired_at IS NOT NULL",
                [],
                |r| r.get(0),
            )
        })
        .expect("dem hang nghi huu");
    assert_eq!(retired, 0);

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// Đối chứng dương của ca trên: cùng nhánh giữ, mốc TRONG danh mục thì ký được và giữ nguyên
/// xuất xứ, nên ca trên chỉ đỏ được vì chính phép kiểm danh mục.
#[test]
fn confirming_with_a_catalogue_origin_on_the_keep_branch_keeps_the_disk_origin() {
    let root = temp_dir("confirm-known-origin");
    let opened = create_work_from_text(&root, "Moc Dung", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let id = read_all_segment_rows(&opened)[0].0;
    set_target_and_origin(&opened, id, "X", TRANSLATION_ORIGIN_OTHER);

    confirm_segment(Some(&opened), id).expect("ky that bai");
    assert_eq!(read_origin(&opened, id), TRANSLATION_ORIGIN_OTHER);
    assert_eq!(read_state(&opened, id).0, "confirmed");

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

fn work_with_one_live_and_one_retired_segment(
    tag: &str,
) -> (
    PathBuf,
    thoixao_lib::commands::project::OpenWork,
    i64,
    i64,
    i64,
) {
    let root = temp_dir(tag);
    let opened = create_work_from_text(&root, "Lo Co Bia", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let rows = read_all_segment_rows(&opened);
    assert!(
        rows.len() >= 2,
        "fixture can hai segment song, co {}",
        rows.len()
    );
    let (live, retired, chapter_id) = (rows[0].0, rows[1].0, rows[0].1);
    retire_segment(&opened, retired);
    (root, opened, chapter_id, live, retired)
}

/// Một id đã nghỉ hưu trong lô bị đếm là "không thuộc Chương", nên cả lô bị từ chối
/// (`segment.unknown_ids`) và segment sống giữ nguyên văn bản.
#[test]
fn saving_a_batch_holding_a_retired_segment_is_rejected_whole_and_the_live_one_keeps_its_text() {
    let (root, opened, chapter_id, live, retired) =
        work_with_one_live_and_one_retired_segment("save-retired");
    set_target_and_origin(&opened, live, "Goc.", TRANSLATION_ORIGIN_OTHER);

    let err = save_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(live, "Sua."), edit(retired, "Sua bia mo.")],
    )
    .expect_err("lo mang mot segment da nghi huu PHAI bi tu choi tron lo");
    assert_eq!(err.code(), "segment.unknown_ids");
    assert_eq!(err.message_key(), MessageKey::SegmentUnknownIds);
    assert_eq!(read_target_and_status(&opened, live).0, "Goc.");
    assert_eq!(
        read_target_and_status(&opened, retired).0,
        "",
        "bia mo khong duoc ghi"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

/// Nửa hạ-trạng-thái của cùng lỗ hổng: đường sản phẩm là `flush_segment_targets`
/// (`unconfirm_edited_segments` rồi `save_segment_targets`); nếu phép đếm thành viên không
/// loại id đã nghỉ hưu thì câu sống bị hạ về nháp rồi lô mới bị từ chối.
#[test]
fn flushing_a_batch_holding_a_retired_segment_leaves_the_live_confirmed_segment_confirmed() {
    let (root, opened, chapter_id, live, retired) =
        work_with_one_live_and_one_retired_segment("flush-retired");
    set_target_and_origin(&opened, live, "Goc.", TRANSLATION_ORIGIN_OTHER);
    confirm_segment(Some(&opened), live).expect("ky that bai");
    assert_eq!(
        read_target_and_status(&opened, live),
        ("Goc.".to_owned(), "confirmed".to_owned())
    );

    let err = flush_segment_targets(
        Some(&opened),
        chapter_id,
        &[edit(live, "Da sua."), edit(retired, "Sua bia mo.")],
    )
    .expect_err("lo mang mot segment da nghi huu PHAI bi tu choi tron lo");
    assert_eq!(err.code(), "segment.unknown_ids");
    assert_eq!(
        read_target_and_status(&opened, live),
        ("Goc.".to_owned(), "confirmed".to_owned()),
        "cau song van giu van ban va trang thai da ky"
    );

    let dir = opened.dir.clone();
    drop(opened);
    cleanup(&dir);
    cleanup(&root);
}

#[test]
fn restoring_a_version_starts_a_not_started_chapter() {
    let root = temp_dir("restore-starts");
    let opened = create_work_from_text(&root, "Khoi Phuc Bat Dau", "zh", "", "一。二。".to_owned())
        .expect("tao tac pham that bai");
    let (id, _) = sign_repeatedly(&opened, &["Ban mot.", "Ban hai."]);
    let versions = read_segment_history(Some(&opened), id)
        .expect("lich su")
        .versions;
    let oldest = versions.last().expect("phien ban cu nhat");
    opened
        .store
        .write(|tx: &thoixao_lib::core::store::Transaction<'_>| {
            tx.execute("UPDATE chapter SET status = 'not_started'", [])
        })
        .expect("dat Chuong ve Chua bat dau");

    let outcome =
        restore_segment_version(Some(&opened), id, oldest.id, false).expect("khoi phuc that bai");

    assert!(outcome.restored && outcome.chapter_started);
    let status: String = opened
        .store
        .read(|conn| conn.query_row("SELECT status FROM chapter LIMIT 1", [], |r| r.get(0)))
        .expect("doc trang thai");
    assert_eq!(status, "in_progress");
    drop(opened);
    let _ = fs::remove_dir_all(root);
}
