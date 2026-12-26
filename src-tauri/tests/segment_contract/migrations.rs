//! Migrations of `project.db`: each step, the refused numbers and the DDL they reach.

use super::*;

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
