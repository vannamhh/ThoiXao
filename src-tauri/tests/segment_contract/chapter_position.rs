//! The saved working position of a Chapter.

use super::*;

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
