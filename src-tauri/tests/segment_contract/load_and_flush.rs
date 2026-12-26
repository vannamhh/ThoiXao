//! Import writes segments; loading the open Chapter and the flush path of AD-35.

use super::*;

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
