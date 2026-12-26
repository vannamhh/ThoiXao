//! Omitting a sentence from the translation, and the edge cases of the paragraph flags.

use super::*;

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
