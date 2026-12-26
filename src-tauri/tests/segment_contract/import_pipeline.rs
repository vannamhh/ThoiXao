//! The fixed step order of the import pipeline and user-defined Chapter patterns.

use super::*;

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
