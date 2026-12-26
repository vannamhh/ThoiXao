//! The status machine of AD-31: confirming a segment and lowering it on edit.

use super::*;

// ═════════════════════════════════════════════════════════════════════════════
// Story 2.5 — MÁY TRẠNG THÁI AD-31: xác nhận segment
//
// 🔴 Sáu ca dưới đây phủ **từng hàng** của bảng AD-31 mà story này chạm tới, cộng ba
//    lối từ chối của AC14/Quyết định #7. Bất biến #1 của story (*"bảng AD-31 đúng từng
//    hàng"*) là bất biến **vi phạm được mà không cổng nào đỏ** — đây là lý do chúng tồn tại.
// ═════════════════════════════════════════════════════════════════════════════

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
