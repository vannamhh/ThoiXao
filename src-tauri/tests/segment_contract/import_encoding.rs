//! Encoding detection, the import preview, and whitespace normalisation.

use super::*;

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
