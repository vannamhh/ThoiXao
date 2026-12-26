//! Version history: reading it and restoring a version.

use super::*;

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
