//! Translation origin (AD-47), and the write guards against retired segments.

use super::*;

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
