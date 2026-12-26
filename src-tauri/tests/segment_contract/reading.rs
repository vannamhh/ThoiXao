//! Reading Mode: the reading run, its frontier and the reading marks.

use super::*;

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
