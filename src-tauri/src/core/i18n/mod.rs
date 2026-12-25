//! DANH MỤC `message_key` mà Rust được phép phát ra (AD-21).
//!
//! **KHÔNG chứa văn bản hiển thị.** AD-21 nguyên văn: *"Rust không bao giờ trả về
//! văn bản hiển thị"*. Toàn bộ chuỗi giao diện sống ở `src/i18n/vi.json` và chỉ ở đó
//! (NFR16). Ở đây chỉ có khoá.
//!
//! Vì sao cần một danh mục tập trung: hình dạng lỗi qua IPC là
//! `{ code, message_key, params, retryable }`. Không có danh mục thì mỗi module tự
//! gõ khoá của mình, và một khoá gõ sai chỉ lộ ra khi người dùng gặp đúng lỗi đó —
//! frontend không phân giải được, hiện ra khoá trần hoặc chuỗi rỗng. Cùng hình dạng
//! hỏng im lặng mà `CommandRegistry` (AD-34) tồn tại để chặn.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! HÌNH DẠNG ĐÃ CHỐT (Story 1.5): **enum, khai qua một `macro_rules!`, KHÔNG sinh mã
//! lúc build.** Ba đường mà bản scaffold để ngỏ, và vì sao hai đường kia bị loại:
//!
//! - **Sinh mã từ `vi.json` lúc build** ⇒ thêm một `build.rs` và biến `vi.json` thành
//!   đầu vào biên dịch Rust. Nghĩa là sửa một dấu phẩy trong một chuỗi giao diện làm
//!   biên dịch lại nửa cây Rust, mỗi lần, trên cả hai nền tảng CI. Giá đó trả cho một
//!   thứ mà **một test đọc file lúc chạy** bắt được y hệt —
//!   `tests/ipc_contract.rs::every_message_key_exists_in_vi_json`.
//! - **Hằng viết tay** ⇒ `ALL` và `as_str()` là hai bản chép phải khớp nhau bằng kỷ
//!   luật, mà test đồng bộ với `vi.json` chạy TRÊN `ALL`. Thêm một biến thể rồi quên
//!   thêm vào `ALL` cho ra một test xanh giả và một khoá thiếu chỉ lộ ở tay người dùng.
//!
//! Macro giải đúng vế đó: **một khai báo, ba thứ sinh ra** (`enum` · `ALL` · `as_str`),
//! nên chúng không trôi khỏi nhau được.
//!
//! Bốn trường của `IpcError` là hợp đồng nguyên văn của AD-21 và bị
//! `tests/ipc_contract.rs` khoá lại — đọc doc-comment của struct trước khi đổi bất cứ
//! gì ở đó. Cổng `npm run check:i18n` canh nửa còn lại: không chuỗi hiển thị nào ở vị
//! trí mã, và mọi khoá của `MessageKey` có mặt trong `vi.json`.

use std::collections::BTreeMap;

use serde::{Serialize, Serializer};

/// Khai MỘT CHỖ DUY NHẤT, sinh ra ba thứ phải khớp nhau: `enum MessageKey`,
/// `MessageKey::ALL` và `MessageKey::as_str()`.
///
/// ⚠️ Vì sao macro chứ không viết tay hai chỗ: test `every_message_key_exists_in_vi_json`
/// chạy TRÊN `ALL`. Thêm một biến thể mà quên thêm vào `ALL` ⇒ test vẫn xanh, khoá vẫn
/// thiếu trong `vi.json`, và nó chỉ lộ ra ở tay người dùng thật. Một danh sách kiểm
/// tự rút gọn để cho xanh là đúng thứ phép kiểm tồn tại để chặn.
///
/// ⚠️ `$(#[$meta:meta])*` không phải trang trí: doc-comment nở ra thành `#[doc = "…"]`,
/// nên một macro không khai chỗ nhận attribute sẽ từ chối biên dịch ngay khi ai đó viết
/// một dòng `///` cho biến thể đầu tiên. Danh mục này tồn tại để được chú thích.
/// 🔴 Bảng THAM SỐ BẮT BUỘC nằm trong CÙNG khai báo, và đó là điểm của cả macro này.
///
/// Lỗ hổng nó đóng: `message_key` có kiểu nên một khoá ngoài danh mục không biên dịch
/// được — nhưng `params` là một `BTreeMap` tự do, và **không gì** nối nó với các
/// placeholder mà chuỗi trong `vi.json` đòi. Một chỗ gọi viết
/// `IpcError { message_key: MessageKey::IoReadFailed, params: BTreeMap::new(), .. }`
/// biên dịch sạch, qua `every_message_key_exists_in_vi_json` (khoá CÓ mặt), qua Kiểm C
/// của cổng (placeholder ĐÚNG hình dạng) — rồi người dùng đọc được nguyên văn
/// *"Không đọc được tệp tại {path} — nội dung chưa được nạp."*
///
/// Khai tham số cạnh khoá thì `required_params()` không trôi khỏi `as_str()` được, đúng
/// cùng lý lẽ đã chọn macro cho `ALL`. `check_message_key_params_match_vi_json` đối
/// chiếu bảng này với placeholder bóc từ `vi.json` theo **cả hai chiều**.
macro_rules! message_keys {
    ($($(#[$meta:meta])* $variant:ident => $key:literal [$($param:literal),* $(,)?]),+ $(,)?) => {
        /// Mọi khoá mà Rust được phép phát ra. Không mang văn bản hiển thị.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum MessageKey {
            $($(#[$meta])* $variant),+
        }

        impl MessageKey {
            /// Mọi biến thể. Sinh từ CÙNG khai báo với `as_str` nên không trôi được.
            pub const ALL: &'static [MessageKey] = &[$(MessageKey::$variant),+];

            /// Khoá chấm nguyên văn — thứ đi trên dây và thứ tra trong `vi.json`.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(MessageKey::$variant => $key),+
                }
            }

            /// Tên các tham số mà chuỗi của khoá này BẮT BUỘC phải nhận đủ.
            ///
            /// Nguồn duy nhất cho `IpcError::new` và cho phép kiểm đối chiếu với `vi.json`.
            pub const fn required_params(self) -> &'static [&'static str] {
                match self {
                    $(MessageKey::$variant => &[$($param),*]),+
                }
            }
        }
    };
}

// ─────────────────────────────────────────────────────────────────────────────
// BỘ KHOÁ MỒI — đúng hai, và đó là một quyết định, không phải một chỗ chưa làm xong.
//
// Story 1.5 sở hữu CƠ CHẾ, không sở hữu TỪ VỰNG. Mỗi story sau tự thêm khoá của nó
// cùng lúc với tính năng cần nó. Một danh mục 200 khoá dựng sẵn cho panel chưa ai
// dựng là 200 chuỗi không ai nghiệm thu được, và chúng sẽ sai.
// ─────────────────────────────────────────────────────────────────────────────
message_keys! {
    /// Khoá dự phòng cuối cùng của AD-21: mọi lỗi chưa phân loại được rơi vào đây
    /// thay vì rơi vào một chuỗi viết tay ở chỗ ném.
    ///
    /// ⚠️ KHÔNG tham số — và đó là điều kiện để nó làm được việc dự phòng: `IpcError::new`
    /// rơi về đây khi tham số thiếu, nên chuỗi của nó không được đòi tham số nào.
    Unknown => "err.unknown" [],
    /// Mang tham số `path`. Tồn tại để chứng minh đường nội suy tham số chạy thật
    /// từ Rust qua dây tới `createResolver` phía frontend.
    IoReadFailed => "err.io.read_failed" ["path"],

    // ─────────────────────────────────────────────────────────────────────────
    // TẦNG GHI DỮ LIỆU — Story 1.7 (AD-11 · AD-12 · AD-30)
    //
    // Năm khoá, và đúng năm: mỗi cái ứng với một cách `core::store::StoreError` hỏng
    // thật ở story này. Không khoá nào cho một tính năng chưa tồn tại — `project.db`
    // (Story 1.15) và `library-index.db` (Epic 5) sẽ tự mang khoá của chúng, cùng lúc
    // với mã cần chúng.
    //
    // ⚠️ `params` mang DỮ LIỆU: tên kho (`global`), phiên bản lược đồ, chế độ journal
    // đọc được về. Không mang câu — xem doc-comment của `IpcError`.
    // ─────────────────────────────────────────────────────────────────────────
    /// Database mang phiên bản lược đồ **mới hơn** bản ứng dụng đang chạy (AD-30, AC7).
    /// Ứng dụng từ chối mở và không ghi vào nó một byte nào.
    StoreSchemaTooNew => "err.store.schema_too_new" ["store", "found", "supported"],
    /// Không mở được kho — tệp hỏng, không có quyền, hoặc một bước di trú gãy.
    StoreOpenFailed => "err.store.open_failed" ["store"],
    /// `PRAGMA journal_mode = WAL` đọc lại ra chế độ khác. `mode` là chế độ ĐỌC ĐƯỢC VỀ.
    /// Không có WAL thì NFR2 và NFR18 mất bảo đảm, nên đây là lỗi chứ không phải cảnh báo.
    StoreWalUnavailable => "err.store.wal_unavailable" ["store", "mode"],
    /// Một job ghi trượt ⇒ giao dịch đã rollback, không có nửa ghi nào trên đĩa.
    StoreWriteFailed => "err.store.write_failed" ["store"],
    /// A business rule refused the write (e.g. deciding an already-decided candidate) —
    /// distinct from [`MessageKey::StoreWriteFailed`] (I/O failure): retrying won't help here.
    StoreConflict => "err.store.conflict" ["store"],
    /// Một job đọc trượt.
    StoreReadFailed => "err.store.read_failed" ["store"],
    /// `segment.translation_origin` mang một giá trị NGOÀI [`TRANSLATION_ORIGINS`]
    /// — một `.atproj` do một bản tương lai/hỏng ghi ra. Ứng dụng từ
    /// chối mở, cùng mức nghiêm trọng và cùng lý do với [`MessageKey::StoreSchemaTooNew`]:
    /// mở một kho mang một giá trị lược đồ không hiểu được là mở một cánh cửa mà lượt ghi
    /// tiếp theo không lường được hậu quả.
    ///
    /// [`TRANSLATION_ORIGINS`]: crate::commands::segment::TRANSLATION_ORIGINS
    StoreUnknownTranslationOrigin => "err.store.unknown_translation_origin" ["store", "value"],
    /// `glossary_entry` lost `pending_confirmed_at` or a lifecycle trigger (AD-54): store refuses to open.
    StoreGlossaryLifecycleMissing => "err.store.glossary_lifecycle_missing" ["store", "missing"],
    /// Asked for the licence text of a `dict_source.code` that no attached dictionary file carries.
    DictUnknownSourceCode => "err.dict.unknown_source_code" ["code"],

    // ─────────────────────────────────────────────────────────────────────────
    // TẦNG TÁC PHẨM + ĐƯỜNG NHẬP — Story 1.15 (AD-9 · AD-33 · AD-39)
    //
    // 🔵 SỬA (2026-09-04, Story 6.3) — "Bốn khoá, và đúng bốn" đã HẾT ĐÚNG cho danh sách
    // NGUYÊN VĂN: `ImportNotUtf8` CHUYỂN xuống khối glossary (Story 3.3) — khoá đó dùng
    // CHUNG với `GlossaryError::ImportNotUtf8` (epic 3), và di chuyển nó tới đây (khối chủ
    // ĐÚNG của nó, đứng cạnh khối vẫn dùng nó) làm rõ điều đó thay vì để nó "mượn ngầm" một
    // khối không còn liên quan (§Spec Change Log, vòng rà 1, spec 6.3). Bốn khoá bên dưới
    // vẫn đúng bốn, chỉ đổi MỘT: `ImportUndecodableBytes` thay `ImportNotUtf8` (đổi tên +
    // thêm tham số `encoding`) — một định dạng chưa nhận (🔵 SỬA 2026-09-09, Story 6.12:
    // `.docx` không còn ví dụ, nó được nhận — ví dụ nay là `.pdf`)/bảng mã lạ bị từ chối
    // TRƯỚC khi chạm đĩa (AC8) là lỗi ĐƯỜNG NHẬP, không phải lỗi kho — `StoreError` không có
    // biến thể nào mô tả đúng "định dạng chưa nhận". `meta.json` mang số phiên bản RIÊNG của
    // chính nó (AC7), độc lập với `PRAGMA user_version` của `project.db`.
    // ─────────────────────────────────────────────────────────────────────────
    /// Định dạng tệp đưa vào chưa được nhận ở phiên bản hiện tại (`.pdf`, v.v. — 🔵 SỬA
    /// 2026-09-09, Story 6.12: `.docx` không còn một ví dụ, nó được nhận từ `core::docx`) —
    /// AC8. `format` là phần mở rộng đọc được, dữ liệu chứ không phải câu.
    ImportUnsupportedFormat => "err.import.unsupported_format" ["format"],
    /// 🔵 **ĐỔI TÊN 2026-09-04 (Story 6.3)** — trước đây `ImportNotUtf8`, khoá cứng UTF-8
    /// (Quyết định #6). Từ story này bảng mã ĐÃ CHỌN có thể là bất kỳ nhãn nào trong FR126
    /// (`core::segment::encoding`) — `path` VÀ `encoding` (tên WHATWG của bảng mã đã chọn,
    /// "nêu đích danh bảng mã đã chọn", I/O Matrix spec 6.3) đều bắt buộc.
    ImportUndecodableBytes => "err.import.undecodable_bytes" ["path", "encoding"],
    /// **THÊM 2026-09-04 (Story 6.3)** — `wire_id` gửi lên ở lượt xác nhận bảng mã không
    /// giải ngược được thành một `&'static encoding_rs::Encoding`
    /// (`core::segment::encoding::encoding_for_wire_id`). Không đường sản phẩm nào lái tới
    /// nhánh này hôm nay (webview chỉ gửi lại một `wire_id` mà chính Rust vừa cấp) — có mặt
    /// để "không nhận ra ⇒ IpcError tường minh, KHÔNG âm thầm rơi về UTF-8" là một hợp đồng
    /// KIỂU, không một lời hứa bằng chữ.
    ImportUnrecognizedEncoding => "err.import.unrecognized_encoding" ["encoding"],
    /// **THÊM 2026-09-04 (Story 6.3)** — `confirm_import_with_encoding` gọi khi
    /// `PendingImportSourceState` rỗng: lượt xem trước đã bị dọn (một lượt xem trước KHÁC
    /// ghi đè, hoặc tiến trình khởi động lại) trước khi lượt xác nhận này tới nơi. Cùng
    /// khuôn `GlossaryNoPendingImport` (Story 3.10b).
    ImportNoPendingSource => "err.import.no_pending_source" [],
    /// Tệp đưa vào không có phần mở rộng nào — hạng RIÊNG, không phải
    /// `ImportUnsupportedFormat` với `format` rỗng (nó cho ra một câu vỡ). Code review
    /// 2026-08-06.
    ImportMissingExtension => "err.import.missing_extension" ["path"],
    /// **THÊM 2026-09-15 (Story 6.6b)** — `import_files` nhận một danh sách RỖNG — hàng ma
    /// trận I/O "Empty list": từ chối TRƯỚC khi mở bất kỳ tệp nào. Frontend không bao giờ gửi
    /// một danh sách rỗng (§I/O Matrix) — nhánh này là lưới an toàn tầng Rust, cùng lớp
    /// "không panic, không rỗng-im-lặng" mà `ImportError::InvalidPipelineOrder` đã theo, khác
    /// ở chỗ nhánh NÀY có thể chạm được từ một chỗ gọi Rust khác bỏ qua frontend (`tests/**`),
    /// nên nó có khoá THẬT, không `Unknown`.
    ImportEmptyFileList => "err.import.empty_file_list" [],
    /// **THÊM 2026-09-15 (Story 6.6b)** — một tệp bên trong một đợt nhập NHIỀU tệp (N > 1)
    /// không phải `.txt`/`.md` (§Decisions: "A batch is .txt/.md only" — `.docx`/`.csv`/`.tsv`
    /// đều rơi vào đây, cùng một lý do: mỗi định dạng đó đòi một cơ chế riêng — sidecar ảnh
    /// cho `.docx`, bảng hai cột cho `.csv`/`.tsv` — mà một đợt N tệp không có chỗ chở). Mục
    /// này vẫn giữ CHỖ trong danh sách kèm lý do riêng; đợt nhập MỘT tệp (N = 1) không đi qua
    /// nhánh này (`.docx`/`.csv`/`.tsv` đơn tệp không đổi hành vi — §Always). `format` là phần
    /// mở rộng đọc được, dữ liệu chứ không phải câu (AD-21).
    ImportBatchUnsupportedFormat => "err.import.batch_unsupported_format" ["format"],
    /// Tệp vượt trần kích thước nhập (100 MB — Ice chốt 2026-08-06). `limit` là **số byte
    /// thô**: dữ liệu, không phải câu (AD-21).
    ImportTooLarge => "err.import.too_large" ["limit"],
    /// **THÊM 2026-09-09 (Story 6.12)** — `.docx` không đọc được (không phải zip hợp lệ,
    /// zip cắt cụt, `word/document.xml` hỏng XML). `path` là tệp đưa vào.
    DocxUnreadable => "err.docx.unreadable" ["path"],
    /// **THÊM 2026-09-09 (Story 6.12)** — `.docx` đọc được nhưng 0 đoạn có chữ.
    DocxEmptyText => "err.docx.empty_text" ["path"],
    /// Không dựng được `<Tên>.atproj/` trên đĩa (AC2, AC8).
    WorkCreateFailed => "err.work.create_failed" [],
    /// Đường đọc Chương gọi trước khi có Tác phẩm nào mở (Story 1.16, AC8) —
    /// `OpenWorkState` rỗng, không phải một lỗi kho.
    WorkNoneOpen => "err.work.none_open" [],

    // ─────────────────────────────────────────────────────────────────────────
    // TẦNG SEGMENT — Story 2.1 (AD-3 · AD-4 · AD-5 · AD-21 · AD-37)
    //
    // Hai khoá, và đúng hai: lệnh tách tường minh có đúng hai cách từ chối RIÊNG của
    // nó. *"Chưa mở Tác phẩm nào"* tái dùng `WorkNoneOpen` — cùng câu, cùng
    // nghĩa, và một khoá thứ hai cho nó là hai chuỗi phải giữ khớp nhau bằng kỷ luật.
    //
    // **KHÔNG** khoá nào cho "tái tách một Chương đã có segment": thao tác đó là
    // Story 2.8 (nó cần ngữ nghĩa VỀ HƯU của AD-5, mà hôm nay chưa có `SegmentVersion`
    // để giữ lại). Một khoá cho một tính năng chưa tồn tại là đúng thứ Story 1.7
    // §Completion Notes #3 cấm.
    // ─────────────────────────────────────────────────────────────────────────
    /// `chapter_id` đưa vào không có trong `project.db` của Tác phẩm đang mở.
    SegmentChapterNotFound => "err.segment.chapter_not_found" ["chapter_id"],
    /// Chương đã có segment ⇒ lệnh tách **từ chối**, không ghi đè. AD-4 đóng băng ranh
    /// giới vĩnh viễn; một lượt ghi đè im lặng là một lượt cho về hưu im lặng.
    /// `count` là số segment hiện có — dữ liệu, không phải câu.
    SegmentAlreadySplit => "err.segment.already_split" ["chapter_id", "count"],

    // ── Story 2.3 (AD-35 · AD-31 · FR100) — MỘT khoá, và đúng một ────────────────
    //
    // Lệnh ghi bản dịch tái dùng `SegmentChapterNotFound` cho ca *"Chương không thuộc
    // Tác phẩm đang mở"* và `WorkNoneOpen` cho ca *"chưa mở Tác phẩm nào"* — cùng
    // câu, cùng nghĩa, và một khoá thứ hai cho chúng là hai chuỗi phải giữ khớp bằng
    // kỷ luật. Chỉ ca dưới đây là RIÊNG của nó.
    //
    // **KHÔNG** khoá nào cho *"segment đã về hưu, không ghi được"*: `retired_at` chưa có
    // đường nào đặt (Story 2.8). Một khoá cho một nhánh không chỗ gọi nào đi qua là
    // đúng thứ Story 1.7 §Completion Notes #3 cấm.
    /// Một `segment.id` trong lô ghi không thuộc Chương được chỉ — lô bị **từ chối trọn**,
    /// không ghi một phần. `count` là số id lạ; `chapter_id` là Chương đã chỉ.
    ///
    /// 🔴 Vì sao từ chối trọn lô chứ không bỏ qua id lạ: một lô ghi **một phần** để lại
    /// đúng trạng thái mà không ai quan sát được — người dùng thấy chữ trên màn hình,
    /// đĩa giữ một phần, và không dấu hiệu nào báo. AD-35 nói flush *"chỉ được coi là
    /// xong sau khi đã ghi vào WAL"*; một lô nửa vời không thoả mệnh đề đó cho nửa còn lại.
    SegmentUnknownIds => "err.segment.unknown_ids" ["chapter_id", "count"],

    // ── Story 2.5 (AD-31 · AD-5 · FR24 · FR56 · FR101) — BA khoá, và đúng ba ────────
    //
    // Lệnh xác nhận tái dùng `WorkNoneOpen` cho ca *"chưa mở Tác phẩm nào"*. Ba ca
    // dưới đây là RIÊNG của nó, và AC14 đòi cả ba **phân biệt được**: *"không trả 'đã
    // xong' cho một lượt không ghi gì"*.
    //
    // ⚠️ `SegmentNotFound` KHÔNG gộp được vào `SegmentUnknownIds`: cái kia nói về một **lô**
    // và mang `chapter_id` + số id lạ; cái này nói về **một** segment được chỉ đích danh.
    // Mượn chung sẽ cho ra một câu nói về một lô mà người dùng vừa bấm một phím.
    /// `segment_id` không có trong `project.db` của Tác phẩm đang mở.
    SegmentNotFound => "err.segment.not_found" ["segment_id"],
    /// Segment đã **về hưu** (AD-5) ⇒ không xác nhận được. Một câu đã về hưu không còn là
    /// câu người dùng đang làm việc trên đó.
    ///
    /// 🔴 **HÀNG RÀO VIẾT TRƯỚC, và đó là một ngoại lệ CÓ CHỮ KÝ.** Luật của kho là *"không
    /// khoá nào cho một nhánh không chỗ gọi nào đi qua"* (Story 1.7 §CN #3), và hôm nay
    /// **chưa đường sản phẩm nào cho segment về hưu** — `retired_at` chỉ đặt được bằng SQL
    /// trực tiếp, chủ là **Story 2.8**. Ngoại lệ này do AC14 của Story 2.5 đòi bằng chữ, và
    /// nó có lưới thật: `segment_contract.rs::every_refusal_of_confirm_carries_its_own_...`
    /// dựng trạng thái về hưu bằng SQL trong fixture, nên nhánh **được chạy**, không chỉ
    /// được biên dịch.
    SegmentRetired => "err.segment.retired" ["segment_id"],
    SegmentNotInOpenChapter => "err.segment.not_in_open_chapter" ["segment_id", "chapter_id"],
    SegmentSourceChanged => "err.segment.source_changed" ["segment_id"],
    SegmentPromoteSiblingsInvalid => "err.segment.promote_siblings_invalid" ["segment_id"],
    /// Xác nhận một câu **chưa dịch** (`target_text` rỗng) ⇒ từ chối — Quyết định #7,
    /// Ice ký 2026-08-14.
    ///
    /// 🔴 Vì sao từ chối chứ không cho qua: một `SegmentVersion` mang chuỗi rỗng đi vào
    /// lịch sử FR101 *(người dùng khôi phục về "không có gì")*, và ở Epic 7 FR56 ghi **một
    /// cặp TM có vế đích rỗng**. Cặp đó sẽ khớp 100% ở một Chương sau rồi **điền sẵn một
    /// bản dịch rỗng** (FR58). Dữ liệu hỏng **vĩnh viễn** trong một kho dùng chung, sinh ra
    /// bởi một thao tác trông vô hại.
    SegmentNothingToConfirm => "err.segment.nothing_to_confirm" ["segment_id"],
    /// `confirm_segment` received a load-time origin outside `TRANSLATION_ORIGINS` on the
    /// keep branch. Refused with no write: storing it would make `open_work` refuse the Work.
    SegmentUnknownTranslationOrigin => "err.segment.unknown_translation_origin" ["segment_id", "value"],

    // ── Story 2.5d (AD-46 · AD-37 · FR134) — MỘT khoá, và đúng một ──────────────────
    //
    // Lệnh đổi cờ kết đoạn của bản dịch tái dùng `WorkNoneOpen` · `SegmentNotFound` ·
    // `SegmentRetired` cho ba ca đầu — cùng câu, cùng nghĩa. Chỉ ca dưới đây là RIÊNG.
    //
    // 🔴 **Vì sao một khoá THỨ BA chứ không mượn `SegmentRetired`** — code review
    // 2026-08-16, Ice ký đường (a). Hai khoá cũ nói *"câu không tồn tại"* và *"câu đã về
    // hưu"*; khoá này nói một sự thật **khác hẳn**: câu **tồn tại**, **còn sống**, và vẫn
    // không mang cờ được. Mượn một trong hai câu kia là nói dối về trạng thái của segment
    // — đúng thứ AC14 của Story 2.5 cấm khi nó đòi mọi lượt từ chối **phân biệt được**.
    /// Segment là câu **cuối Chương** ⇒ không đặt được cờ kết đoạn cho bản dịch — AC3 của
    /// Story 2.5d, ca ① của AD-37: *"segment cuối Chương → tắt, LUÔN LUÔN"*.
    ///
    /// 🔴 *"Luôn luôn"* nghĩa là **kể cả khi người dùng bấm phím tường minh**: một đoạn
    /// không thể kết thúc sau câu cuối cùng, vì không có gì đứng sau nó để tách khỏi.
    /// Ca này là ca biên duy nhất **không** hỏi cờ cũ — xem
    /// [`crate::core::segment::paragraph::at_end_of_chapter`], hàm thuần phát biểu nó.
    SegmentEndsChapter => "err.segment.ends_chapter" ["segment_id"],

    // ── Story 2.8 (FR78 · AD-5) — HAI khoá, và cùng một phép thử cho cả hai ─────────
    //
    // Lệnh gộp và lệnh tách tái dùng `WorkNoneOpen` · `SegmentNotFound` ·
    // `SegmentRetired` cho ba ca đầu — cùng câu, cùng nghĩa. Hai khoá dưới đây là RIÊNG vì
    // cả hai nói một sự thật **không khoá nào đang có nói được**: câu **tồn tại**, **còn
    // sống**, và thao tác vẫn không chạy được. Cùng phép thử đã dựng khoá thứ ba ở 2.5d.
    /// Gộp mà segment đang chọn là câu **ĐẦU** Chương ⇒ không có câu nào liền trên nó.
    ///
    /// ⚠️ Chữ ký #1(a) của Ice (2026-08-17) chốt *"gộp đúng hai — câu đang có caret và câu
    /// **liền trên** nó"*, nên *"không có câu liền trên"* là một ca **thường nhật**, không
    /// một ca biên: nó xảy ra mỗi lần người dùng bấm `⌘M` ở câu đầu Chương.
    SegmentNoPrevious => "err.segment.no_previous" ["segment_id"],
    SegmentHasRole => "err.segment.has_role" ["segment_id"],
    /// Chỗ cắt để lại một mảnh **rỗng**, hoặc nằm ngoài `source_text`.
    ///
    /// 🔴 Một hàng `segment` không có văn bản nguồn là *"rỗng im lặng"* ở dạng tệ nhất —
    /// không đường mã nào phía sau biết xử lý nó, và nó nằm trên đĩa vĩnh viễn. Chặn ở
    /// tầng thuần ([`crate::core::segment::regroup::split_at`]) và nói ra ở đây.
    SegmentCutLeavesEmptyPiece => "err.segment.cut_leaves_empty_piece" ["segment_id"],
    /// `assets_dir` (`<Tác phẩm>.atproj/assets/`) không phải UTF-8 hợp lệ — trả lỗi phân
    /// biệt được thay vì để `to_string_lossy()` âm thầm thay byte lạ bằng U+FFFD, hỏng đường
    /// dẫn `asset://` mà không một dòng nào nói vì sao.
    SegmentAssetsDirNotUtf8 => "err.segment.assets_dir_not_utf8" [],

    // **KHÔNG có `WorkMetaTooNew` ở đây, và đó là một quyết định** (Ice, code review
    // 2026-08-06). Cơ chế từ chối một `meta.json` mới hơn vẫn còn nguyên và vẫn có test
    // (`MetaError::SchemaTooNew` + `WorkMeta::read`), nhưng không đường sản phẩm nào
    // gọi `WorkMeta::read` — story này không dựng màn hình "mở lại một `.atproj`".
    // Một khoá cho một tính năng chưa tồn tại là đúng thứ Story 1.7 §CN #3 cấm. 🔴 Story
    // nào dựng đường mở lại (ứng viên: Epic 5) thêm lại khoá này CÙNG LƯỢT với màn hình.

    // ── Story 3.3 (FR48 · AD-18 · AD-36) — BA khoá, và đúng ba ─────────────────────
    //
    // Bề mặt IPC ĐẦU TIÊN của `core/glossary/**` (`commands::glossary`, dải "Thêm thuật
    // ngữ"). Lệnh đọc/ghi tái dùng khoá kho hiện có (`StoreOpenFailed`/`StoreWriteFailed`/
    // `StoreReadFailed`) qua `impl From<GlossaryError> for IpcError` — ba khoá dưới đây chỉ
    // cho ba ca RIÊNG của module Glossary mà không khoá kho nào diễn đạt được.
    /// Sửa một mục Glossary bằng `(tier, id)` mà `id` không khớp hàng nào — mục đã bị xoá
    /// giữa chừng (đua với Story 3.9, hoặc một `id` cũ còn kẹt ở webview).
    GlossaryEntryMissing => "err.glossary.entry_missing" [],
    /// Unconfirm refused: the entry's translation changed since the confirm.
    GlossaryTranslationChanged => "err.glossary.translation_changed" [],
    /// Unconfirm refused: the entry was not left confirmed by the confirm the caller holds.
    GlossaryNotUnconfirmable => "err.glossary.not_unconfirmable" [],
    /// Chọn tầng Tác phẩm cho thêm/sửa một mục Glossary khi chưa có Tác phẩm nào đang mở.
    GlossaryWorkTierUnavailable => "err.glossary.work_tier_unavailable" [],
    /// `ScopeResolver::apply_override` từ chối bên trong `core::glossary::GlossaryError::
    /// Scope` — lỗi LẬP TRÌNH, không nên xảy ra trên đường gọi đúng (xem doc-comment của
    /// `core::scope::ScopeError` và `core::glossary::store::GlossaryError`).
    ///
    /// ⚠️ KHÔNG tham số, cùng lý do `Unknown`: `Display` của `ScopeError` là một câu chẩn
    /// đoán, và tham số `IpcError` phải mang DỮ LIỆU chứ không mang CÂU (AD-21).
    GlossaryScopeError => "err.glossary.scope_error" [],

    // ── Story 3.9 (FR49 · AD-18 · AD-36) — MỘT khoá, và đúng một ────────────────────
    //
    // Màn hình "Quản lý Glossary" tái dùng `GlossaryEntryMissing` (Xoá/Sửa một `id` đã biến
    // mất) và `WorkNoneOpen` (đẩy tầng khi chưa mở Tác phẩm nào). Chỉ ca dưới đây là
    // RIÊNG của thao tác "đẩy một mục lên tầng Toàn cục" — không khoá lỗi nào hiện có nói
    // đúng "đích đã có `source_term` này rồi, 0 lượt ghi".
    /// Đẩy một mục tầng Tác phẩm lên tầng Toàn cục mà `source_term` đã tồn tại sẵn ở
    /// `global.db` — **0 lượt ghi**, cả hai mục giữ nguyên. Không tham số: `source_term` là
    /// dữ liệu người dùng vừa gõ/thấy trên màn hình, không cần lặp lại qua `params`.
    GlossaryGlobalTermExists => "err.glossary.global_term_exists" [],

    // ── Story 3.10 (FR49 · NFR9) — MƯỜI khoá, và đúng mười ──────────────────────────
    //
    // 🔵 **CẬP NHẬT 2026-08-25 (vòng rà ba lớp, cụm B) — "TÁM khoá, và đúng tám" HẾT ĐÚNG.**
    // Hai biến thể `ParseIssue` mới (mục ②, ⑤ của cụm B) thêm hai khoá PHÂN TÍCH nữa: từ
    // bảy lên CHÍN. Tổng vẫn cộng thêm đúng một khoá GHI như trước ⇒ tám thành mười.
    //
    // Chín khoá đầu là lỗi PHÂN TÍCH (`core::glossary::exchange::ParseIssue`, trước khi có
    // Store nào được chạm tới) — mỗi cái ứng với đúng một hàng "0 lượt ghi" của §I/O Matrix.
    // Khoá cuối là lỗi GHI (`core::glossary::store::GlossaryError::ImportUniqueConflict`) —
    // hàng "Va UNIQUE giữa chừng". `params` mang DỮ LIỆU (số dòng, tên cột, giá trị đọc
    // được), không mang CÂU (AD-21).
    //
    // 🔴 Cặp `ParseIssue` (chín biến thể) ↔ chín khoá đầu ở đây ĐƯỢC CANH bằng
    // `glossary_exchange_contract.rs::every_parse_issue_variant_maps_to_a_declared_message_key`
    // (P7, vòng rà ba lớp 2026-08-25) — `ipc_contract.rs` chỉ canh `MessageKey` ↔ `vi.json`,
    // KHÔNG canh `ParseIssue` ↔ `MessageKey`; ba danh sách lệch nhau không cổng nào đỏ trước
    // khi cổng đó có mặt.
    /// Hàng tiêu đề chứa CẢ hai dấu phân cách (`,` và TAB) hoặc KHÔNG cái nào.
    GlossaryImportDelimiterUnresolved => "err.glossary.import_delimiter_unresolved" [],
    /// Hàng tiêu đề thiếu cột bắt buộc. `column` là tên cột — dữ liệu, không phải câu.
    GlossaryImportMissingColumn => "err.glossary.import_missing_column" ["column"],
    /// Một hàng dữ liệu có số ô khác số cột của hàng tiêu đề.
    GlossaryImportCellCountMismatch =>
        "err.glossary.import_cell_count_mismatch" ["line", "expected", "found"],
    /// `category` của một hàng không khớp bốn giá trị đã biết.
    GlossaryImportUnknownCategory => "err.glossary.import_unknown_category" ["line", "value"],
    /// `source_term` của một hàng rỗng hoặc chỉ toàn khoảng trắng sau khi cắt.
    GlossaryImportBlankSourceTerm => "err.glossary.import_blank_source_term" ["line"],
    /// Cùng `source_term` xuất hiện ở hai hàng dữ liệu trong CHÍNH tệp — không "dòng sau
    /// thắng" im lặng.
    GlossaryImportDuplicateSourceTerm =>
        "err.glossary.import_duplicate_source_term" ["first_line", "second_line"],
    /// 🔵 **THÊM 2026-08-25 (vòng rà ba lớp, P3).** Cột `created_at` có mặt, không rỗng,
    /// nhưng không khớp hình dạng ISO-8601 UTC — cột này không phải văn bản tự do.
    GlossaryImportInvalidCreatedAt => "err.glossary.import_invalid_created_at" ["line", "value"],
    /// 🔵 **THÊM 2026-08-25 (vòng rà ba lớp, cụm B, mục ②).** Một ô mở dấu ngoặc kép nhưng
    /// không bao giờ đóng — trước bản vá, phần còn lại của tệp bị nuốt vào MỘT hàng, và lỗi
    /// nổi lên là `CellCountMismatch` ở dòng CUỐI tệp, trỏ sai chỗ.
    GlossaryImportUnterminatedQuotedField =>
        "err.glossary.import_unterminated_quoted_field" ["line"],
    /// 🔵 **THÊM 2026-08-25 (vòng rà ba lớp, cụm B, mục ⑤).** Hàng tiêu đề mang hai cột
    /// cùng một tên ĐÃ BIẾT — trước bản vá, cột thứ hai (và giá trị của nó) mất im lặng.
    GlossaryImportDuplicateColumn => "err.glossary.import_duplicate_column" ["column"],
    /// Một hàng phân loại *mới* lúc `classify()` nhưng `source_term` đã bị một lượt ghi
    /// KHÁC chèn vào tầng đích trước khi giao dịch nhập kịp mở — giao dịch rollback trọn.
    /// 🔵 **SỬA 2026-08-25 (P6)** — `value` nay có thể mang NHIỀU thuật ngữ, nối bằng `", "`
    /// (xem `GlossaryError::ImportUniqueConflict::source_terms`, một `Vec` chứ không một
    /// `String` — hàm ý chỗ gọi TƯƠNG LAI dựng UI tách lại bằng `", "` nếu cần liệt riêng
    /// từng thuật ngữ; hôm nay chưa vỏ IPC nào tiêu thụ khoá này).
    GlossaryImportUniqueConflict => "err.glossary.import_unique_conflict" ["value"],

    // ── Story 3.10b (AD-48 · FR49/NFR9) — BỐN khoá MỚI, ba tái dùng ─────────────────
    //
    // Hộp thoại chọn tệp nối vào xuất/nhập Glossary. Ba ca I/O mượn khoá CHUNG với
    // `core::segment::import` (khoá thứ hai của bộ ba, `ImportNotUtf8`, chuyển hẳn XUỐNG
    // ĐÂY 2026-09-04 — xem doc-comment nó) vì câu ĐÚNG là câu chung, không câu riêng của
    // Glossary: `ImportTooLarge` (["limit"], `core::glossary::store::GlossaryError::
    // ImportFileTooLarge` dùng trần 16 MiB thay vì 100 MiB — cùng khoá, hai con số
    // khác), `ImportNotUtf8` (["path"], `GlossaryError::ImportNotUtf8`), `IoReadFailed`
    // (["path"], `GlossaryError::ImportReadFailed` — lỗi mở/đọc tệp KHÁC hai ca trên,
    // ví dụ quyền truy cập). Bốn khoá dưới đây RIÊNG vì không khoá nào hiện có nói đúng
    // bốn sự thật này.
    /// 🔵 **CHUYỂN XUỐNG ĐÂY 2026-09-04 (Story 6.3, vòng rà 1).** Trước story này khoá này
    /// khai ở khối "Story 1.15" (`core::segment::import::ImportError::NotUtf8`) — chỉ thị
    /// gốc của Story 6.3 định GỠ nó với tiền đề *"khoá này chỉ thuộc `core::segment`"*,
    /// nhưng tiền đề đó SAI: `GlossaryError::ImportNotUtf8` (`core/glossary/store.rs:522`,
    /// Story 3.10b) dùng CHUNG khoá này cho lỗi hộp thoại chọn tệp nhập CSV/TSV — mượn
    /// ngầm từ một khối vừa đổi ý nghĩa. `core::segment::import::ImportError` giờ dùng
    /// [`MessageKey::ImportUndecodableBytes`] (khoá RIÊNG, thêm tham số `encoding`); khoá
    /// NÀY ở lại — khai lại TẠI ĐÂY, cạnh chủ THẬT của nó — cho một tệp Glossary không giải
    /// mã được bằng UTF-8 (`String::from_utf8`, KHÔNG `_lossy`) — Glossary KHÔNG dò bảng mã
    /// (dò bảng mã là phạm vi `core::segment`/Epic 6, không mở rộng sang Glossary ở story
    /// này).
    ImportNotUtf8 => "err.import.not_utf8" ["path"],
    /// Ghi tệp xuất thất bại (hệ điều hành từ chối, hết dung lượng, …) — §Ask First của
    /// spec: "ghi nguyên tử bị hệ điều hành từ chối ở một thư mục người dùng chọn".
    /// `path` là đường dẫn người dùng vừa chọn — dữ liệu, không phải câu.
    GlossaryExportWriteFailed => "err.glossary.export_write_failed" ["path"],
    /// `FilePath::into_path()` của `tauri-plugin-dialog` trả lỗi (`InvalidPathUrl`) —
    /// hộp thoại trả về một giá trị không quy đổi được thành `PathBuf`. Không tham số:
    /// không có dữ liệu người dùng đọc được nào để mang theo, chỉ một chẩn đoán nội bộ.
    GlossaryDialogPathInvalid => "err.glossary.dialog_path_invalid" [],
    /// Bản đồ quyết định (nhịp hai) mang một khoá `source_term` KHÔNG có trong lô đã
    /// phân tích ở nhịp một — §Always: "một quyết định trỏ tới `source_term` không có
    /// trong lô là một lỗi tường minh". `value` là thuật ngữ lạ đó.
    GlossaryImportDecisionUnknownTerm => "err.glossary.import_decision_unknown_term" ["value"],
    /// Xác nhận lượt nhập (nhịp hai) khi chưa qua nhịp một, hoặc lô đã bị dọn (huỷ, đổi
    /// tệp, đóng Tác phẩm ở tầng Work) — §I/O Matrix "Xác nhận khi không có lô nào".
    GlossaryNoPendingImport => "err.glossary.no_pending_import" [],

    // ── Cụm C (`spec-epic-3-review-cum-c-dong-thoi-duong-commit-nhap.md`, C1) — MỘT khoá ────
    //
    // `TakeTheirs` của `import_into_tier` nay so LẠC QUAN với giá trị người dùng đã thấy ở
    // nhịp preview; một lượt ghi khác chen vào giữa hai nhịp làm phép so đó trượt.
    /// Bản dịch của một hàng *bất đồng* đã bị đổi ở nơi khác trong lúc người dùng xem trước
    /// (hoặc, cho một mục *chờ chốt*, đã bị người khác chốt) — §I/O Matrix ①/③b. `value` là
    /// mọi thuật ngữ va, nối bằng `", "` — cùng hình dạng `GlossaryImportUniqueConflict`.
    GlossaryImportStaleConflict => "err.glossary.import_stale_conflict" ["value"],

    // ── Story 5.3 (AD-8 · FR99) — ĐÚNG HAI khoá ─────────────────────────────────────
    //
    // Bề mặt IPC "Quét lại thư mục". Danh mục ĐÓNG: `IndexError::Io` tái dùng
    // `IoReadFailed` thay vì đúc một khoá thứ ba (xem `commands::library`/
    // `core::library::indexer::IndexError`), và `Indexer` chưa được quản lý tái dùng
    // `StoreOpenFailed` (params `{"store": "library_index"}`) thay vì một khoá thứ ba nữa —
    // `commands/library.rs` KHÔNG được nhắc `StoreKind::LibraryIndex` (cổng ranh giới
    // `library_index_boundary.rs`), nên nó dựng `IpcError` bằng khoá CHUNG này, không bằng
    // một `StoreError::OpenFailed { store: StoreKind::LibraryIndex, .. }` thật.
    /// [`crate::core::library::indexer::Indexer::forget_orphan`] gọi trên một `work_id`
    /// không tồn tại, hoặc tồn tại nhưng đang SỐNG (`orphaned = 0`) — cùng một câu cho cả
    /// hai ca (§I/O Matrix: không im lặng thành công, không mập mờ giữa hai lý do).
    ///
    /// 🔵 **THÊM tham số `name` (2026-08-27, vòng rà THỨ HAI P9).** `work_id` một mình là
    /// một UUID trần — không phải thứ người dùng NHẬN RA. `name` của mục mồ côi đã có sẵn
    /// ở CHỖ GỌI (`LibraryMode.vue` đang hiển thị nó ngay lúc người dùng bấm "Gỡ khỏi chỉ
    /// mục"), nên `commands::library::forget_orphan` nhận nó qua tham số và tự dựng
    /// `IpcError` cho ca này thay vì đi qua `From<IndexError>` chung (`Indexer` không biết
    /// "tên mà người dùng đang thấy" — đó là dữ liệu của TẦNG GỌI, không phải của chỉ mục).
    LibraryNotOrphaned => "err.library.not_orphaned" ["work_id", "name"],
    /// Thư mục gốc người dùng chọn qua hộp thoại không dùng được (ví dụ: một tệp thường,
    /// không phải thư mục). Không tham số: đường dẫn cụ thể không phải dữ liệu cần thiết cho
    /// câu này, và hộp thoại chọn thư mục của hệ điều hành đã tự lọc phần lớn ca sai hình
    /// dạng trước khi trả về.
    LibraryRootInvalid => "err.library.root_invalid" [],
    LibraryRelocateMismatch => "err.library.relocate_mismatch" ["name"],
    LibraryRelocateOutsideRoot => "err.library.relocate_outside_root" ["name"],
    LibraryWorkNotFound => "err.library.work_not_found" ["work_id"],
    LibraryOpenFolderFailed => "err.library.open_folder_failed" ["name"],
    // ── Story 5.9 (FR8) / 5.10 (FR9) — danh mục ĐÓNG nay có HAI khoá ──────────────────
    //
    // Bề mặt IPC "Tìm kiếm full-text xuyên Library" (5.9) + "Hai chế độ dấu" (5.10). Danh mục
    // ĐÓNG: `commands::library::search_library` gọi trên `indexer = None` ("chưa mở chỉ mục")
    // tái dùng ĐÚNG khoá `StoreOpenFailed` mà `list_works`/`rescan` đã dùng (qua
    // `indexer_is_missing()`, params `{"store": "library_index"}`) — không một biến thể thứ ba
    // cho cùng một sự thật "Indexer chưa được quản lý".
    // 🔵 SỬA (2026-08-29, Story 5.10) — bốn ca RỖNG của §I/O Matrix Story 5.9 nay là BẢY ca
    // trạng thái (chưa gõ gì · đang tìm · chỉ mục chưa có dòng nào · truy vấn dưới 3 ký tự ·
    // không khớp · không khớp SAU KHI ĐÃ NỚI · có kết quả SAU KHI ĐÃ NỚI — hai ca cuối là của
    // Story 5.10). KHÔNG một khoá nào ở đây cho BẢY ca đó: chúng là TRẠNG THÁI trong
    // `SearchReport` (`indexed_segments`/`short_query`/`hits`/`widened`/`effective_mode` rỗng
    // hoặc không), không phải lỗi — mọi câu hiển thị của chúng sống trong `mode.library.search_*`
    // (`vi.json`), phía Rust chỉ trả DỮ LIỆU (AD-21).
    /// **THÊM (2026-08-28, Story 5.6)** — khoá sắp xếp ngoài danh mục hai giá trị đóng của
    /// [`crate::core::library::indexer::WorkSortKey`] — đi qua `commands::library::list_works`
    /// trên dây (`sort`). Không một lượt SQL nào chạy trước khi lỗi này được trả (§Always: "một
    /// khoá lạ trên dây ⇒ IpcError, không im lặng rơi về mặc định").
    LibraryUnknownSort => "err.library.unknown_sort" ["sort"],
    LibraryUnknownSearchScope => "err.library.unknown_search_scope" ["scope"],

    // ── Story 5.4 (FR5/FR6) — ĐÚNG MỘT khoá ─────────────────────────────────────────
    //
    // Bề mặt IPC "Bốn trạng thái vòng đời". Danh mục ĐÓNG: ca "chưa Tác phẩm nào mở" tái
    // dùng `WorkNoneOpen`, ca "chapter_id không tồn tại" tái dùng `SegmentChapterNotFound`
    // — cả hai đã có ở trên, không đúc khoá thứ hai/ba cho cùng câu.
    /// Giá trị trạng thái vòng đời ngoài danh mục bốn giá trị đóng của
    /// [`crate::core::lifecycle::LifecycleStatus`] — đi qua `set_chapter_status` hoặc
    /// `set_work_status_override`. Không một lượt ghi nào chạy trước khi lỗi này được trả.
    LifecycleUnknownStatus => "err.lifecycle.unknown_status" ["status"],

    // ── Story 5.7 (FR12) — mở lại `.atproj` + danh sách Chương ───────────────────────
    //
    // Bề mặt IPC "Mở Tác phẩm" + "Danh sách Chương" + "Mở Chương". Danh mục ĐÓNG: ca
    // "chưa Tác phẩm nào mở" tái dùng `WorkNoneOpen`, ca "chapter_id không tồn tại" tái
    // dùng `SegmentChapterNotFound` — cả hai đã có ở trên, không đúc khoá thứ hai/ba cho
    // cùng câu. `store.schema_too_new` (đã có, `StoreSchemaTooNew`) phủ nhánh `project.db`
    // mới hơn ứng dụng; ba khoá dưới đây phủ phần còn lại.
    /// `meta.json` của một `.atproj` đang mở lại mang `meta_schema_version` mới hơn bản
    /// ứng dụng hiểu — [`crate::core::library::WorkError::MetaTooNew`]. Không một byte nào
    /// trong `.atproj` bị ghi trước khi lỗi này được trả (AC8).
    WorkMetaTooNew => "err.work.meta_too_new" ["found", "supported"],
    /// Mở lại một `.atproj` đã có trên đĩa thất bại vì một lý do KHÁC `meta.json` quá mới
    /// (thư mục biến mất, quyền đọc, …) — [`crate::core::library::WorkError::OpenFailed`].
    WorkOpenFailed => "err.work.open_failed" ["name"],
    /// Deleting the `.atproj` folder of a Work whose last Chapter was just deleted failed; the
    /// Work stays closed and on disk.
    WorkDeleteFailed => "err.work.delete_failed" ["name"],
    /// Deleting a Work's `.atproj` folder from the Library failed; the Work stays on disk and, if
    /// it was open, is already closed.
    WorkLibraryDeleteFailed => "err.work.library_delete_failed" ["name"],
    /// Deleting a Work was refused because a Chapter append is still writing into it.
    WorkDeleteAppendInProgress => "err.work.delete_append_in_progress" ["name"],
    /// `open_work` nhận một `work_id` không có hàng trong `library-index.db`
    /// (`Indexer::find_work` trả `None`). `OpenWorkState` không đổi.
    LibraryWorkNotIndexed => "err.library.work_not_indexed" ["work_id"],

    // ── Story 5.8 (FR15 · AD-32) — ĐÚNG BA khoá mới ─────────────────────────────────
    //
    // Bề mặt IPC "Tổ chức lại Chương": đổi tên · dời lên/xuống · gộp vào Chương liền trước ·
    // tách tại câu đang có caret. Danh mục ĐÓNG: ca "chưa Tác phẩm nào mở" tái dùng
    // `WorkNoneOpen`, ca "`chapter_id` không tồn tại" tái dùng `SegmentChapterNotFound`, ca
    // "segment_id lạ / cặp lệch" tái dùng `SegmentNotFound` — cả ba đã có ở trên, không đúc
    // khoá thứ hai/ba/tư cho cùng câu. Ba khoá dưới đây phủ đúng ba sự thật KHÔNG khoá nào
    // hiện có nói được: đã ở biên khi dời/gộp, và một lượt tách sẽ để lại một Chương rỗng.
    /// Dời một Chương LÊN khi nó đã ở vị trí ĐẦU, hoặc gộp một Chương khi không có Chương nào
    /// liền trước nó — cả hai đều là *"không có hàng liền trước theo `(ord, id)`"*, cùng một
    /// sự thật cho hai lệnh khác nhau. `chapter_id` là Chương vừa được chỉ. **0 hàng bị chạm.**
    ChapterAtFirst => "err.chapter.at_first" [],
    /// Dời một Chương XUỐNG khi nó đã ở vị trí CUỐI — không có hàng liền sau theo `(ord, id)`.
    /// **0 hàng bị chạm.**
    ChapterAtLast => "err.chapter.at_last" [],
    /// Tách tại một câu là câu ĐẦU Chương (hoặc không còn hàng SỐNG nào đứng trước nó) ⇒
    /// Chương mới sẽ RỖNG — một kết quả không có nghĩa, bị từ chối trước khi chạm SQL ghi nào.
    /// `chapter_id` là Chương sẽ bị để rỗng (Chương đang mở, phía trước điểm cắt).
    ChapterSplitLeavesEmpty => "err.chapter.split_leaves_empty" [],
    /// Gộp nhiều Chương với dưới hai Chương, hoặc các Chương không liền nhau theo `(ord, id)`.
    /// **0 hàng bị chạm.**
    ChapterMergeNotContiguous => "err.chapter.merge_not_contiguous" [],
    /// Deleting a Chapter whose `chapter_id` is no longer a `chapter` row. **0 rows touched.**
    ChapterNotFound => "err.chapter.not_found" ["chapter_id"],

    // ── Story 6.5 (FR124 · AD-18) — bốn khoá, luật làm sạch lúc nhập ────────────────
    //
    // Bề mặt IPC `commands::cleanup` (liệt · thêm · sửa · xoá · bật/tắt). Danh mục ĐÓNG:
    // `store.open_failed`/`store.write_failed` (đã có) phủ mọi lỗi KHO thô; bốn khoá dưới
    // đây phủ đúng bốn sự thật không khoá kho nào nói được.
    /// Mẫu rỗng/chỉ khoảng trắng sau khi trim — thêm/sửa một luật bị từ chối TRƯỚC khi mở
    /// giao dịch, bảng không đổi một hàng.
    CleanupEmptyPattern => "err.cleanup.empty_pattern" [],
    /// Mẫu `kind = 'regex'` không biên dịch được (crate `regex::Regex::new`) — thêm/sửa bị
    /// từ chối TRƯỚC khi mở giao dịch, cùng lý do [`MessageKey::CleanupEmptyPattern`].
    CleanupInvalidRegex => "err.cleanup.invalid_regex" [],
    /// Sửa/bật-tắt một luật bằng `(tier, id)` mà `id` không khớp hàng nào trong tầng đó —
    /// luật đã bị xoá giữa chừng, hoặc một `id` cũ còn kẹt ở webview.
    CleanupRuleMissing => "err.cleanup.rule_missing" [],
    /// Chọn tầng Tác phẩm cho một luật khi chưa có Tác phẩm nào đang mở.
    CleanupWorkTierUnavailable => "err.cleanup.work_tier_unavailable" [],
    /// `ScopeResolver::apply_merge` từ chối bên trong `core::cleanup::store::CleanupStoreError::
    /// Scope` — lỗi LẬP TRÌNH, không nên xảy ra trên đường gọi đúng (xem doc-comment của
    /// `core::scope::ScopeError`). KHÔNG tham số, cùng lý do `GlossaryScopeError`.
    CleanupScopeError => "err.cleanup.scope_error" [],

    // ── Story 6.6 (FR14 · AD-39 bước 5) — MỘT khoá, và đúng một ─────────────────────
    //
    // Mẫu phân tách Chương là một tham số MỖI LƯỢT NHẬP (không một bảng, không lệnh
    // riêng) — chỉ MỘT sự thật không khoá nào hiện có nói được: mẫu `kind = "regex"`
    // không biên dịch được. KHÔNG tham số — cùng lý do `CleanupInvalidRegex`: câu hiển
    // thị không cần lặp lại chẩn đoán cú pháp regex thô của crate `regex` cho người dùng.
    /// Mẫu phân tách Chương `kind = "regex"` không biên dịch được
    /// (`core::segment::chapterpattern::compile`) — màn xem trước GIỮ NGUYÊN kết quả CŨ,
    /// hiện thông báo này thay vì chạy chuỗi trên một mẫu hỏng.
    ImportInvalidChapterPattern => "err.import.invalid_chapter_pattern" [],

    // ── Story 6.7 (AD-15 · AD-40 · AD-41 · FR122) — TÁM khoá, và đúng tám ───────────
    //
    // Bề mặt IPC "Nhập từ URL bằng danh sách link". Một MỤC hỏng giữ vị trí, mang MỘT trong
    // tám lý do này (I/O Matrix spec 6.7) — ánh xạ DUY NHẤT ở
    // `core::segment::import::web_import_item_failure_ipc_error`, dùng chung cho cả bảy lý
    // do xảy ra Ở TẦNG `commands::project` (trước khi có gì để chạy pipeline) LẪN lý do thứ
    // tám (`ExtractionEmpty`) ném TỪ TRONG chuỗi (`ImportError::WebImportItemFailed`).
    /// Dòng dán vào không phải một URL tuyệt đối hợp lệ — **0 lời gọi mạng** cho dòng đó.
    ImportWebInvalidUrl => "err.import.web_invalid_url" ["url"],
    /// Máy chủ trả một mã lỗi HTTP (4xx/5xx). `status` là mã số đọc được — dữ liệu, không
    /// phải câu (AD-21).
    ImportWebHttpStatus => "err.import.web_http_status" ["url", "status"],
    /// Hết thời gian chờ (`reqwest::Error::is_timeout()`).
    ImportWebTimeout => "err.import.web_timeout" ["url"],
    /// Không kết nối được — DNS, bị từ chối, … (`reqwest::Error::is_connect()`).
    ImportWebConnectFailed => "err.import.web_connect_failed" ["url"],
    /// Một chuyển hướng sang host KHÁC bị chặn tại chặng (AD-41) — máy chủ đích **0** kết nối.
    ImportWebRedirectBlocked => "err.import.web_redirect_blocked" ["url"],
    /// Thân trả về vượt trần byte một phản hồi (`core::webimport::MAX_RESPONSE_BYTES`).
    ImportWebTooLarge => "err.import.web_too_large" ["url"],
    /// `content-type` của phản hồi không phải HTML — `Extractor` KHÔNG được gọi trên byte
    /// đó (§Always spec 6.7).
    ImportWebNotHtml => "err.import.web_not_html" ["url"],
    /// `Extractor` chạy nhưng không bóc được nội dung chính (rỗng/quá ngắn) — KHÔNG rơi về
    /// HTML thô, đó là rỗng im lặng đổi hình dạng (§Design Notes spec 6.7).
    ImportWebExtractionEmpty => "err.import.web_extraction_empty" ["url"],

    // ── Story 6.11 (FR127 · AD-16 · AD-41) — MỘT khoá ───────────────────────────────
    //
    // Một ẢNH trượt tải (host bị chặn, MIME sai, quá lớn, mạng lỗi, …) KHÔNG làm trượt cả
    // lượt nhập (§Design Notes spec 6.11: "huỷ trọn lượt nhập vì một ảnh 404 là đánh đổi sai
    // chiều") — những lý do đó KHÔNG đi qua `IpcError` (chúng chỉ đếm vào `images_failed` +
    // nhật ký domain, xem `commands::project::prepare_chapter_images`). Khoá DUY NHẤT dưới
    // đây phủ ca CÒN LẠI, cái duy nhất làm TRỌN lượt nhập trượt: ghi BYTE ảnh xuống
    // `assets/` thất bại giữa chừng (đĩa đầy, quyền ghi, …) — I/O Matrix spec 6.11 hàng "Ghi
    // tệp trượt giữa chừng".
    /// Ghi byte ảnh xuống `assets/` thất bại — khác lỗi tạo Tác phẩm (`WorkCreateFailed`) ở
    /// chỗ đây LUÔN xảy ra SAU khi thư mục + `project.db` đã dựng xong; câu báo riêng nói
    /// đúng PHA nào của lượt nhập vừa trượt.
    AssetWriteFailed => "err.asset.write_failed" [],

    // ── Story 6.16 (FR115 · AD-39/AD-47) — nhập tài liệu song ngữ hai cột ────────────
    //
    // Bốn khoá — ba lỗi TỪ CHỐI TRỌN (0 hàng ghi) cộng một khoá cho lượt xác nhận bị khoá
    // vì còn hàng lệch cặp (§Boundaries: "confirm refused while mismatches > 0, Rust-side").
    /// Một ô mở dấu ngoặc kép nhưng không bao giờ đóng — cùng lớp lỗi
    /// [`MessageKey::CleanupInvalidRegex`]'s sibling ở Glossary, nhưng đây LÀ một đường lỗi
    /// người dùng thật (một tệp `.csv`/`.tsv` họ tự chọn), không phải lỗi lập trình.
    ImportBilingualUnterminatedQuotedField => "err.import.bilingual_unterminated_quoted_field" ["row"],
    /// Tệp có ít hơn hai cột — không có cột thứ hai để mà chọn vai nguồn/đích.
    ImportBilingualTooFewColumns => "err.import.bilingual_too_few_columns" ["found"],
    /// Xác nhận bị từ chối vì còn ít nhất một hàng lệch cặp (số câu nguồn khác số câu đích) —
    /// khoá NÀY là phần Rust-side của "confirm bị khoá", không chỉ vô hiệu hoá nút ở webview
    /// (§Design Notes spec 6.16: "vì sao xác nhận bị từ chối ở Rust, không chỉ ở nút").
    ImportBilingualMismatchedRows => "err.import.bilingual_mismatched_rows" ["count"],
    /// Đuôi tệp không phải `.csv`/`.tsv` — chế độ song ngữ chỉ nhận hai đuôi này (§Boundaries:
    /// "Scope: .csv và .tsv only").
    ImportBilingualUnsupportedFormat => "err.import.bilingual_unsupported_format" ["format"],

    // ── Story 6.17 (FR116) — khớp câu trong từng cặp hàng lệch, trước khi ghi ──────────
    /// Webview gửi "Bỏ qua hàng này" cho một hàng mà cả hai phía đều có câu — vi phạm hợp
    /// đồng, không một trạng thái người dùng tạo ra được qua đường sản phẩm (§Never: "No skip
    /// on a row whose two sides both have at least one sentence").
    ImportBilingualSkipNotAllowed => "err.import.bilingual_skip_not_allowed" ["row"],
    /// Cột nguồn và cột đích cùng trỏ vào một cột — mỗi câu vừa là nguồn vừa là đích của
    /// chính nó, và mọi tổng đếm hai tín hiệu đếm gấp đôi cùng một hàng.
    ImportBilingualSameColumn => "err.import.bilingual_same_column" ["column"],

    ImportBilingualNoTable => "err.import.bilingual_no_table" [],
    /// `index` param is 1-based for display; the error field is 0-based.
    ImportBilingualTableOutOfRange => "err.import.bilingual_table_out_of_range" ["index", "count"],
    ImportBilingualTableNotChosen => "err.import.bilingual_table_not_chosen" ["count"],

    /// `source_lang` ngoài `zh`/`en` ở đường tạo/thêm Chương. Không hàng nào được ghi khi
    /// khoá này ném ra.
    ImportUnsupportedSourceLang => "err.import.unsupported_source_lang" ["source_lang"],

    ImportBilingualNeedsSourceLang => "err.import.bilingual_needs_source_lang" [],

    ImportSourceLangUndetectable => "err.import.source_lang_undetectable" [],

    /// Phím `Space`/`[`/`]` (sửa tầng 2 khối bóc) bị khoá khi con trỏ đứng ở một Chương khác
    /// Chương đầu — `Tier2BlockOverridesState` chỉ mang cấu trúc khối của Chương đầu, và
    /// không tách theo từng Chương (có chủ).
    ImportTier2EditLockedToFirstChapter => "err.import.tier2_edit_locked_to_first_chapter" [],
    /// Số link đã dán (sau khi cắt/lọc dòng rỗng) vượt trần mỗi lượt — NGUYÊN danh sách bị
    /// từ chối, không một URL nào được tải, không bao giờ âm thầm cắt bớt.
    ImportTooManyUrls => "err.import.too_many_urls" ["count", "limit"],

    // ── Story 4.2 (FR68, AD-18) — ba khoá, cấu hình nhà cung cấp AI ─────────────────
    //
    // Bề mặt IPC `commands::aiconfig` (đọc hai tầng đã phân giải · ghi một trường · trả một
    // trường về kế thừa). `store.open_failed`/`store.write_failed` (đã có) phủ mọi lỗi KHO
    // thô; ba khoá dưới đây phủ đúng ba sự thật không khoá kho nào nói được.
    /// Một trường không qua được kiểm tra của chính nó (khoảng nhiệt độ, số nguyên dương, URL
    /// tuyệt đối) — từ chối TRƯỚC khi mở bất kỳ giao dịch nào. `field` là tên trường
    /// (`AiConfigField::as_str()`) — dữ liệu, không phải câu.
    AiConfigInvalidValue => "err.ai_config.invalid_value" ["field"],
    /// Ghi (hoặc trả về kế thừa) một trường ở tầng Tác phẩm khi chưa có Tác phẩm nào đang mở.
    AiConfigWorkTierUnavailable => "err.ai_config.work_tier_unavailable" [],
    /// `ScopeResolver::apply_override` từ chối bên trong
    /// `core::aiconfig::store::AiConfigStoreError::Scope` — lỗi LẬP TRÌNH, không nên xảy ra
    /// trên đường gọi đúng. KHÔNG tham số, cùng lý do `CleanupScopeError`/`GlossaryScopeError`.
    AiConfigScopeError => "err.ai_config.scope_error" [],
    AttributionScopeError => "err.attribution.scope_error" [],

    // ── Story 4.3 (FR65/FR67/NFR11, AD-29) — ba khoá, bí mật khoá API trong keychain ──
    //
    // Bề mặt riêng của khoá (`core::aiconfig::keychain` + `core::aiconfig::store::AiConfigKeyError`),
    // KHÔNG chung ba khoá ở trên: khoá không đi qua bảng `ai_config`, không có hai tầng, và
    // không biến thể nào dưới đây được phép mang giá trị khoá hay một phần của nó
    // (§Always spec 4.3).
    /// Giá trị khoá rỗng hoặc chỉ khoảng trắng — từ chối TRƯỚC khi chạm keychain. KHÔNG
    /// tham số: không có gì an toàn để nói về một giá trị bị từ chối ngoài "nó không hợp
    /// lệ" (khác `AiConfigInvalidValue`, không mang tên trường vì khoá không phải một biến
    /// thể của `AiConfigField`).
    AiConfigKeyInvalidValue => "err.ai_config.key_invalid_value" [],
    /// Keychain hệ điều hành từ chối trả lời (khoá, quyền bị chặn, không có kho nền tảng) —
    /// hành động thất bại, màn hình cấu hình vẫn dùng được (I/O Matrix spec 4.3 "Keychain
    /// refuses").
    AiConfigKeychainUnavailable => "err.ai_config.keychain_unavailable" [],
    /// Một yêu cầu khoá API ở tầng Tác phẩm — khoá CHỈ tồn tại ở tầng Global (§Always spec
    /// 4.3: "the key is stored and read at the Global tier only"); bị chặn TẠI TẦNG LỆNH,
    /// không chỉ ẩn ở UI.
    AiConfigKeyIsGlobal => "err.ai_config.key_is_global" [],
    /// The stored key belongs to another provider than the one being called.
    AiConfigKeyProviderMismatch => "err.ai_config.key_provider_mismatch" ["key_provider", "provider"],
    /// A key stored before provider records existed: its provider is unknown.
    AiConfigKeyProviderUnknown => "err.ai_config.key_provider_unknown" ["provider"],
    /// Connection check: the provider answered 401 or 403 to the saved key.
    AiConfigTestKeyRejected => "err.ai_config.test_key_rejected" [],
    /// Connection check: the provider answered 404 to the model-list request.
    AiConfigTestEndpointNotFound => "err.ai_config.test_endpoint_not_found" [],
    /// Connection check: the server is reachable but does not list the saved model.
    AiConfigTestModelMissing => "err.ai_config.test_model_missing" ["model"],
    /// Connection check: no answer from the server (DNS, refused, timeout).
    AiConfigTestUnreachable => "err.ai_config.test_unreachable" [],
    /// Connection check: the provider answered 402.
    AiConfigTestPaymentRequired => "err.ai_config.test_payment_required" ["status"],
    /// Connection check: the provider answered 429.
    AiConfigTestRateLimited => "err.ai_config.test_rate_limited" ["status"],
    /// Connection check: the provider answered 5xx.
    AiConfigTestServerError => "err.ai_config.test_server_error" ["status"],
    /// Connection check: any other non-2xx status.
    AiConfigTestRefused => "err.ai_config.test_refused" ["status"],
    /// Connection check: a 2xx answer that is not a model list.
    AiConfigTestReplyUnreadable => "err.ai_config.test_reply_unreadable" [],
    /// Update check refused because the switch is off; no connection was opened.
    UpdateDisabled => "err.update.disabled" [],
    /// Update check, download or install failed; `detail` is the updater's own text.
    UpdateFailed => "err.update.failed" ["detail"],
    /// Release page: the version is not `X.Y.Z`.
    UpdateInvalidVersion => "err.update.invalid_version" [],
    /// Release page: the system browser could not be started.
    UpdateOpenFailed => "err.update.open_failed" [],
    /// Shortcut file: larger than the import cap.
    ShortcutsFileTooLarge => "err.shortcuts.file_too_large" [],
    /// Shortcut file: could not be read, or is not UTF-8 text.
    ShortcutsFileUnreadable => "err.shortcuts.file_unreadable" [],
    /// Shortcut file: could not be written.
    ShortcutsFileWriteFailed => "err.shortcuts.file_write_failed" [],

    // ── Story 4.4 (FR69, AD-18) — năm khoá, bộ prompt theo thể loại ─────────────────
    //
    // Bề mặt IPC `commands::promptset` (liệt kê hai tầng đã phân giải · tạo/đổi tên/sửa
    // thân/xoá một bộ ở một tầng). `store.open_failed`/`store.write_failed` (đã có) phủ mọi
    // lỗi KHO thô; năm khoá dưới đây phủ đúng năm sự thật `core::promptset::PromptSetError`
    // mang mà không khoá kho nào nói được. Không khoá cảnh báo dấu ngoặc nào ở đây: Quyết
    // định #3 nói `scan_markers` không bao giờ trả lỗi, nên hai cảnh báo của nó đi trên dây
    // như DỮ LIỆU (`MarkerWarnings`), không như một `IpcError`.
    /// Tên rỗng/toàn khoảng trắng (25 điểm mã `White_Space`) — từ chối TRƯỚC khi mở bất kỳ
    /// giao dịch nào. KHÔNG tham số: giá trị bị từ chối không có gì an toàn để nói ngoài
    /// "nó không hợp lệ", cùng lý do `AiConfigKeyInvalidValue`.
    PromptSetInvalidName => "err.prompt_set.invalid_name" [],
    /// Tạo/đổi tên/sửa thân/xoá một bộ ở tầng Tác phẩm khi chưa có Tác phẩm nào đang mở.
    PromptSetWorkTierUnavailable => "err.prompt_set.work_tier_unavailable" [],
    /// `name` đã tồn tại Ở CÙNG TẦNG đang ghi (tạo mới hoặc đổi tên) — hàng đang có KHÔNG bị
    /// đụng tới. `name` là dữ liệu người dùng đã gõ, không phải câu.
    PromptSetNameTaken => "err.prompt_set.name_taken" ["name"],
    /// `(tier, id)` không khớp hàng nào — mục đã bị xoá/đổi tầng ở nơi khác giữa chừng.
    PromptSetNotFound => "err.prompt_set.not_found" [],
    /// `ScopeResolver::apply_override` từ chối bên trong
    /// `core::promptset::store::PromptSetError::Scope` — lỗi LẬP TRÌNH, không nên xảy ra
    /// trên đường gọi đúng. KHÔNG tham số, cùng lý do `AiConfigScopeError`/`GlossaryScopeError`.
    PromptSetScopeError => "err.prompt_set.scope_error" [],

    /// Genre name empty after trimming.
    GenreNameEmpty => "err.genre.name_empty" [],
    /// Genre name equals another genre's name, ignoring Unicode case.
    GenreNameTaken => "err.genre.name_taken" ["name"],
    /// Genre still carried by `count` Works.
    GenreInUse => "err.genre.in_use" ["count"],
    /// No genre row has this id.
    GenreNotFound => "err.genre.not_found" [],

    // ── Story 4.5 (FR79, NFR9, AD-48) — tám khoá MỚI, ba tái dùng ────────────────────
    //
    // Hộp thoại chọn tệp nối vào xuất/nhập bộ prompt (`.prompt.md`) — cùng khuôn Story
    // 3.10b của Glossary. Ba ca I/O mượn khoá CHUNG với `core::segment::import`/
    // `core::glossary` (`ImportTooLarge`/`ImportNotUtf8`/`IoReadFailed`) vì câu ĐÚNG là câu
    // chung, không câu riêng của domain này.
    /// Dòng 1 của tệp `.prompt.md` không đúng `---` — `core::promptset::exchange::ParseIssue::
    /// MissingOpeningDelimiter`. `line` luôn `"1"`.
    PromptSetImportMissingOpeningDelimiter =>
        "err.prompt_set.import_missing_opening_delimiter" ["line"],
    /// Dòng 2 không bắt đầu bằng `name:` — `ParseIssue::MissingNameField`. `line` luôn `"2"`.
    PromptSetImportMissingNameField => "err.prompt_set.import_missing_name_field" ["line"],
    /// Dòng 2 mang `name:` nhưng giá trị rỗng/toàn khoảng trắng — `ParseIssue::BlankName`.
    /// `line` luôn `"2"`.
    PromptSetImportBlankName => "err.prompt_set.import_blank_name" ["line"],
    /// Closing `---` missing — `ParseIssue::MissingClosingDelimiter` (`line` `"3"`) or
    /// `MissingProofreadClosingDelimiter` (`line` `"4"`).
    PromptSetImportMissingClosingDelimiter =>
        "err.prompt_set.import_missing_closing_delimiter" ["line"],
    /// Line 3 starts with `kind:` but is not `kind: proofread` (`line` is `"3"`).
    PromptSetImportUnknownKind => "err.prompt_set.import_unknown_kind" ["line"],
    /// **SỬA khi kiểm chứng AC4 (2026-09-17)**: tệp hỏng ở NHIỀU HƠN MỘT trong ba dòng đầu —
    /// AC4 spec 4.5 đòi "every problem is reported with its line number", nên `lines` liệt kê
    /// TOÀN BỘ số dòng hỏng (sắp tăng dần, nối bằng ", "), không chỉ dòng đầu tiên tìm được.
    /// Đúng MỘT issue vẫn dùng khoá RIÊNG của issue đó ở trên — khoá này chỉ dùng khi
    /// `issues.len() > 1` (`commands::promptset::issues_to_ipc_error`).
    PromptSetImportMalformed => "err.prompt_set.import_malformed" ["lines"],
    /// Ghi tệp xuất thất bại (hệ điều hành từ chối, hết dung lượng, …). `path` là đường dẫn
    /// người dùng vừa chọn — dữ liệu, không phải câu.
    PromptSetExportWriteFailed => "err.prompt_set.export_write_failed" ["path"],
    /// `FilePath::into_path()` của `tauri-plugin-dialog` trả lỗi — hộp thoại trả về một giá
    /// trị không quy đổi được thành `PathBuf`. Không tham số.
    PromptSetDialogPathInvalid => "err.prompt_set.dialog_path_invalid" [],
    /// Xác nhận lượt nhập (nhịp hai) khi chưa qua nhịp một, hoặc lô đã bị dọn.
    PromptSetNoPendingImport => "err.prompt_set.no_pending_import" [],
    /// `TakeTheirs` so lạc quan trượt — thân của hàng đích đã đổi (hoặc chính hàng đã biến
    /// mất, hoặc `name` vừa bị một lượt ghi khác chiếm ở nhánh `New`) giữa nhịp xem trước và
    /// nhịp xác nhận. `name` là tên bộ đang nhập — dữ liệu, không phải câu.
    PromptSetImportStaleConflict => "err.prompt_set.import_stale_conflict" ["name"],

    // ── Story 4.7 (FR71, AD-14, Decision 1) — HAI khoá MỚI, một ca tái dùng ─────────
    //
    // Bề mặt IPC `commands::aiprompt` (lắp ráp + ghi bản ghi DUY NHẤT của phiên · đọc lại bản
    // ghi đó). `store.open_failed`/`store.read_failed` (đã có) phủ lỗi KHO thô;
    // `work.none_open` (đã có, tái dùng qua `commands::chapter::no_work_open` — I/O Matrix
    // "chưa có Tác phẩm nào đang mở") phủ MỘT trong hai nguyên nhân của hàng "No Work, or an
    // id the chapter does not hold" — hai khoá dưới đây phủ đúng hai sự thật RIÊNG mà không
    // khoá nào ở trên nói được, và chúng PHẢI tách nhau (spec: "the two causes are distinct
    // keys" cho hàng đó, cộng hàng "No set selected" riêng của nó).
    /// Không có bộ prompt hiệu lực nào cho lượt lắp ráp — webview không gửi tên bộ nào (chưa
    /// chọn), hoặc tên gửi lên không khớp bộ nào đã phân giải hai tầng. I/O Matrix "No set
    /// selected — No effective prompt set". KHÔNG tham số: tên đã gửi (nếu có) là dữ liệu
    /// người dùng vừa thấy trên webview, không cần lặp lại qua `params`.
    AiPromptNoSetSelected => "err.ai_prompt.no_set_selected" [],
    /// `segment_id` được chỉ không có trong Chương đang mở — I/O Matrix "an id the chapter
    /// does not hold". KHÁC `WorkNoneOpen`: Tác phẩm ĐANG MỞ, Chương ĐỌC ĐƯỢC, chỉ riêng id
    /// này lạ — cùng luật "hai sự thật khác nhau, hai khoá khác nhau" mà `SegmentEndsChapter`
    /// đã ghi khi nó không mượn `SegmentRetired`.
    AiPromptSegmentNotInChapter => "err.ai_prompt.segment_not_in_chapter" ["segment_id", "chapter_id"],

    // ── Story 4.8 (FR72/FR74, AD-22) — hai ca tái dùng ─────────────────────────────
    //
    // Bề mặt IPC `commands::aitranslate` (dịch một segment với kết quả chảy dần). Ba trong năm
    // hàng từ chối của I/O Matrix spec 4.8 tái dùng khoá ĐÃ CÓ: "No Work, or an id the chapter
    // does not hold" ⇒ `work.none_open`/`ai_prompt.segment_not_in_chapter` (tái dùng ĐÚNG hàm
    // `commands::aiprompt::segment_not_in_chapter`, không một khoá thứ hai cho cùng câu);
    // "Keychain refuses to answer" ⇒ `ai_config.keychain_unavailable` (Story 4.3). Khoá dưới
    // đây phủ đúng một sự thật RIÊNG mà không khoá nào ở trên nói được.
    /// Segment mang `is_omitted == true` — bị từ chối TRƯỚC khi request được dựng (§Always
    /// spec 4.8: "never sent to a provider, checked before the request is built").
    AiTranslateSegmentOmitted => "err.ai_translate.segment_omitted" ["segment_id"],
    AiTranslateNoPromptToResend => "err.ai_translate.no_prompt_to_resend" [],

    // ── Story 4.10 (FR75, Quyết định 2) — SÁU khoá HỌ NGUYÊN NHÂN, thay cho MỘT khoá gộp ──
    //
    // 🔵 SỬA 2026-09-22 — `AiTranslateProviderCallFailed` (Story 4.8) và `AiTranslateBatchStopped`
    // (Story 4.9) từng là hai NHÃN che cả bảy biến thể của `OpenAiClientError` thành đúng một
    // câu mỗi bên (single-run/batch); doc-comment của `AiTranslateProviderCallFailed` đã tự ghi
    // "Story 4.10 sở hữu văn bản/nút thử lại riêng cho từng nguyên nhân" — đây là bản đó. Hai
    // khoá cũ bị GỠ khỏi danh mục này (không còn `impl From<OpenAiClientError> for IpcError`
    // hay `batch_stopped_error` nào dựng chúng nữa).
    //
    // 🔵 SỬA 2026-09-22 (Phase 3) — đoạn ngay trên (Phase 1) từng ghi hai dòng `vi.json` cũ
    // (`err.ai_translate.provider_call_failed`/`err.ai_translate.batch_stopped`) "được GIỮ
    // NGUYÊN, mồ côi có chủ ý", vì Phase 1's ranh giới chỉ cho phép THÊM sáu câu nguyên nhân vào
    // `vi.json`, không xoá. Cả hai dòng đó đã bị XOÁ khỏi `vi.json` ở Phase 3 (thứ tự: xoá trước
    // — đối chứng `npx vitest run` phải ĐỎ ở `tests/frontend/aiTranslate.test.ts`/
    // `aiTranslateBatch.test.ts` khi chưa sửa fixture — rồi mới sửa hai fixture đó sang khoá
    // HỌ thật; xem `## Phase notes` §"Phase 3" của spec 4.10). Không còn mồ côi nào trong
    // `vi.json` cho hai câu này nữa.
    //
    // Sáu khoá dưới đây dùng CHUNG cho cả lượt dịch MỘT segment (`impl From<OpenAiClientError>
    // for IpcError`) LẪN lượt dừng GIỮA một lô (`batch_stopped_error`) — Quyết định 2: "One
    // `IpcError` carries exactly one `message_key`, so the key carries the CAUSE ... No per-path
    // duplicate of the family." `segment_id` (batch) và `status` (non-2xx, cả hai đường) vẫn đi
    // kèm trong `params` như trước — xem doc-comment từng khoá.
    /// Provider không TỚI ĐƯỢC — rớt kết nối trước khi có phản hồi hoặc đọc thân phản hồi lỗi
    /// GIỮA CHỪNG (`OpenAiClientError::RequestFailed`/`ReadFailed`). Retryable.
    AiTranslateProviderUnreachable => "err.ai_translate.provider_unreachable" [],
    /// Provider TỪ CHỐI yêu cầu bằng một mã KHÔNG phải 2xx (`OpenAiClientError::
    /// NonSuccessStatus`) — KHÔNG retryable, câu nêu tên sự từ chối cộng `status`.
    AiTranslateProviderRefused => "err.ai_translate.provider_refused" ["status"],
    /// Provider answered 401 or 403 (AD-59 Rule 5).
    AiTranslateProviderKeyRejected => "err.ai_translate.provider_key_rejected" ["status"],
    /// Provider answered 402 (AD-59 Rule 5).
    AiTranslateProviderPaymentRequired => "err.ai_translate.provider_payment_required" ["status"],
    /// Provider answered 404 (AD-59 Rule 5).
    AiTranslateProviderEndpointNotFound => "err.ai_translate.provider_endpoint_not_found" ["status"],
    /// Provider answered 429 (AD-59 Rule 5).
    AiTranslateProviderRateLimited => "err.ai_translate.provider_rate_limited" ["status"],
    /// Provider answered 5xx (AD-59 Rule 5).
    AiTranslateProviderServerError => "err.ai_translate.provider_server_error" ["status"],
    /// Luồng ĐÓNG trước khi thấy khung `[DONE]` (`OpenAiClientError::StreamEndedWithoutDone`) —
    /// lỗi tường minh, token đã nhận vẫn ở lại màn hình (AD-22). Retryable.
    AiTranslateStreamEndedWithoutDone => "err.ai_translate.stream_ended_without_done" [],
    /// Phản hồi của provider KHÔNG ĐỌC ĐƯỢC — một khung `data:` không phải JSON hợp lệ hoặc bộ
    /// đệm SSE tích luỹ vượt trần mà chưa thấy dấu phân cách nào
    /// (`OpenAiClientError::MalformedEvent`/`BufferOverflow`). KHÔNG retryable — thử lại cùng
    /// một endpoint hỏng hình cho cùng một kết quả.
    AiTranslateReplyUnreadable => "err.ai_translate.reply_unreadable" [],
    /// Luồng kết thúc sạch nhưng không có chữ nào (`OpenAiClientError::EmptyReply`), nhà cung cấp
    /// không nêu lý do dừng. KHÔNG retryable.
    AiTranslateReplyEmpty => "err.ai_translate.reply_empty" [],
    /// Như `AiTranslateReplyEmpty`, kèm `finish_reason` nguyên văn của nhà cung cấp.
    AiTranslateReplyEmptyWithReason => "err.ai_translate.reply_empty_with_reason" ["finish_reason"],
    /// MÁY NÀY không dựng được client HTTP (`OpenAiClientError::ClientBuildFailed`) — câu nêu
    /// tên máy này, không phải provider (§Always spec 4.10: "Copy names the provider or this
    /// machine, never the user"). KHÔNG retryable.
    AiTranslateClientBuildFailed => "err.ai_translate.client_build_failed" [],
    /// Khoá API đã lưu KHÔNG vào được giá trị header HTTP
    /// (`OpenAiClientError::ApiKeyHeaderInvalid`, tách khỏi `RequestFailed` ở Task 1 spec 4.10)
    /// — câu chỉ vào khoá đã lưu, không đọc được. KHÔNG retryable — thất bại giống hệt mỗi lần.
    AiTranslateApiKeyHeaderInvalid => "err.ai_translate.api_key_header_invalid" [],
    /// The model answered, but the one-sentence reply held no usable block 1. Not retryable by
    /// itself; the user retries.
    AiTranslateResultMissing => "err.ai_translate.result_missing" [],
    AiTranslateInternalFailure => "err.ai_translate.internal_failure" [],
    /// `quick_translation_*` was given a number of days below 1.
    QuickTranslationInvalidDays => "err.quick_translation.invalid_days" [],
    /// The scan reply was not the JSON array the prompt asked for. Retryable: a second sample
    /// from the same model usually parses.
    AiProofreadReplyMalformed => "err.ai_proofread.reply_malformed" [],
    AiProofreadTextChanged => "err.ai_proofread.text_changed" ["segment_id"],
    AiProofreadRangeInvalid => "err.ai_proofread.range_invalid" ["segment_id"],
    AiProofreadTextWouldBeEmpty => "err.ai_proofread.text_would_be_empty" ["segment_id"],
    AiProofreadDecisionMissing => "err.ai_proofread.decision_missing" ["decision_id"],
    AiProofreadScanRecordRejected => "err.ai_proofread.scan_record_rejected" [],
    AiProofreadInstructionMissing => "err.ai_proofread.instruction_missing" ["name", "tier"],
    ConventionEmptyAvoidPhrase => "err.convention.empty_avoid_phrase" [],
    ConventionDuplicateAvoidPhrase => "err.convention.duplicate_avoid_phrase" [],
    ConventionTextChanged => "err.convention.text_changed" ["segment_id"],
    ConventionRangeInvalid => "err.convention.range_invalid" ["segment_id"],
    ConventionRuleUnavailable => "err.convention.rule_unavailable" [],
    ConventionTextWouldBeEmpty => "err.convention.text_would_be_empty" ["segment_id"],
    ConventionChapterChanged => "err.convention.chapter_changed" ["segment_ids"],
    ConventionRuleChanged => "err.convention.rule_changed" [],
    ConventionRuleMissing => "err.convention.rule_missing" [],
    ConventionWorkTierUnavailable => "err.convention.work_tier_unavailable" [],
    ConventionEmptyResult => "err.convention.empty_result" ["segment_id"],
    ConventionImportDelimiterUnresolved => "err.convention.import_delimiter_unresolved" [],
    ConventionImportMissingColumn => "err.convention.import_missing_column" ["column"],
    ConventionImportDuplicateColumn => "err.convention.import_duplicate_column" ["column"],
    ConventionImportCellCountMismatch =>
        "err.convention.import_cell_count_mismatch" ["line", "expected", "found"],
    ConventionImportBlankAvoidPhrase => "err.convention.import_blank_avoid_phrase" ["line"],
    ConventionImportDuplicateAvoid =>
        "err.convention.import_duplicate_avoid" ["first_line", "second_line"],
    ConventionImportUnterminatedQuotedField =>
        "err.convention.import_unterminated_quoted_field" ["line"],
    ConventionImportDecisionUnknownRule =>
        "err.convention.import_decision_unknown_rule" ["value"],
    ConventionImportStale => "err.convention.import_stale" [],
    ConventionNoPendingImport => "err.convention.no_pending_import" [],
    ConventionExportWriteFailed => "err.convention.export_write_failed" ["path"],
    ConventionDialogPathInvalid => "err.convention.dialog_path_invalid" [],

    // ── Story 4.11 (FR, Quyết định Ice 2026-09-22) — dòng token + ước tính chi phí ──
    //
    // ⚠️ Chín khoá dưới đây KHÔNG BAO GIỜ đi qua `IpcError` — không "chưa có usage" lẫn "mô
    // hình chưa có giá" là một lỗi (§Always spec 4.11: "this is not rendered as an error
    // state"). Chúng đăng ký ở ĐÂY (thay vì chỉ sống trần trong `vi.json`, khuôn `ai.prompt.*`
    // của Story 4.7 đã dùng) để mượn ĐÚNG hai phép kiểm `ipc_contract.rs` đã có sẵn cho MỌI
    // khoá trong `MessageKey::ALL`, không phân biệt khoá đó có bao giờ đúc một `IpcError` hay
    // không: khoá có mặt trong `vi.json` (`every_message_key_exists_in_vi_json`), và tham số
    // khai ở đây khớp CHÍNH XÁC placeholder trong câu (`every_message_key_declares_the_params_
    // its_string_needs`) — chín câu này không có cơ chế sync nào khác ngoài đọc-mắt nếu đứng
    // ngoài danh mục. `AiTranslationPanel.vue`'s pure function chọn MỘT trong chín khoá này
    // theo dữ liệu `usage` nhận được qua wire, tự tay đánh vần lại chuỗi khoá — không `import`
    // `MessageKey` (TS không thấy kiểu Rust); giữ hai chuỗi đúng nhau là kỷ luật, cùng cách
    // `panel.ai_translation.*`/`command.*` đã sống từ trước khi `message_keys!` tồn tại.
    /// Usage đã tới VÀ mô hình có hàng trong bảng giá (`core::ai::pricing`) — dòng đầy đủ số
    /// + tiền, ví dụ `"412 token · ước tính ~0,004 USD"` (spec 4.11: "written as numbers ...
    /// never hidden behind a click").
    AiTranslateUsageWithCost => "ai.translate.usage_with_cost" ["token_count", "cost_usd"],
    /// Usage đã tới nhưng mô hình KHÔNG có hàng trong bảng giá (mô hình cục bộ, hoặc một id
    /// bảng giá chưa được dạy) — chỉ số token, không một số tiền nào, và KHÔNG đọc như lỗi.
    AiTranslateUsageNoPrice => "ai.translate.usage_no_price" ["token_count"],
    /// Provider chưa từng gửi một khung `usage` nào cho lượt gọi này — dòng nói RÕ không có số
    /// liệu, không `0`, không ký hiệu tiền tệ nào (§Always spec 4.11).
    AiTranslateUsageUnavailable => "ai.translate.usage_unavailable" [],
    /// Tổng token của MỘT LÔ, khi MỌI câu đã dịch (không bị cắt) đều đã báo số liệu NHƯNG mô
    /// hình của lô KHÔNG có giá — tổng cộng dồn ở webview (`aiTranslateBatchState.ts`) trên
    /// các `usage` mà từng khung `AiTranslateBatchEventWire::Done` mang.
    AiTranslateBatchUsageTotal => "ai.translate.batch_usage_total" ["token_count", "sentence_count"],
    /// 🔵 **THÊM (rà soát coordinator) — FR76's AC ký: *"hiển thị tổng token VÀ
    /// tổng ước tính của cả lô"*.** Cùng hàng `AiTranslateBatchUsageTotal` (mọi câu đã dịch đều
    /// báo số liệu) nhưng mô hình của lô CÓ giá — tổng tiền CỘNG DỒN từ `cost_usd` của từng
    /// hàng đã báo (`aiTranslateBatchUsageSummary`, `aiTranslateBatchState.ts`), không phải
    /// một phép tính lại ở đây.
    AiTranslateBatchUsageTotalWithCost => "ai.translate.batch_usage_total_with_cost" ["token_count", "cost_usd", "sentence_count"],
    /// Tổng token của MỘT LÔ khi chỉ MỘT PHẦN số câu đã dịch báo số liệu VÀ mô hình của lô
    /// KHÔNG có giá — câu nêu rõ nó phủ bao nhiêu câu, không trình bày một tổng riêng phần như
    /// thể nó là tổng đầy đủ (§Always spec 4.11: "never silently sum a subset as if whole").
    AiTranslateBatchUsagePartial => "ai.translate.batch_usage_partial" ["token_count", "reported_count", "sentence_count"],
    /// 🔵 **THÊM (rà soát coordinator).** Cùng hàng `AiTranslateBatchUsagePartial` nhưng mô
    /// hình của lô CÓ giá — tổng tiền chỉ CỘNG những hàng đã báo, đúng cùng kỷ luật "never
    /// silently sum a subset as if whole" áp cho cả số token lẫn số tiền.
    AiTranslateBatchUsagePartialWithCost => "ai.translate.batch_usage_partial_with_cost" ["token_count", "cost_usd", "reported_count", "sentence_count"],
    /// Phạm vi xuất không có Chương nào (chưa chọn Chương, hoặc Tác phẩm không có Chương).
    ExportScopeEmpty => "err.export.scope_empty" [],
    /// The `.md`/`.txt` scope has no translated sentence and no image it can write.
    ExportNothingToWrite => "err.export.nothing_to_write" [],
    /// Thư mục đích vừa chọn không dùng được (đường dẫn không đọc được thành văn bản).
    ExportFolderInvalid => "err.export.folder_invalid" [],
    /// Không ghi được tệp xuất vào thư mục đích (thư mục không ghi được, hết chỗ, …).
    ExportWriteFailed => "err.export.write_failed" [],
    /// Chế độ "theo file ảnh": tệp của một ảnh không còn trong `assets/` của Tác phẩm.
    ExportImageFileMissing => "err.export.image_file_missing" ["chapter_ord", "file_name"],
    /// Tệp `.docx` một khối dành cho đăng bài: không nhập lại được.
    ExportPublishCopyNotReimportable => "err.export.publish_copy_not_reimportable" [],
    /// Tệp xuất có số câu hoặc dấu chưa xác nhận: không nhập lại được.
    ExportAnnotatedCopyNotReimportable => "err.export.annotated_copy_not_reimportable" [],
    /// Dấu câu chưa xác nhận chỉ có ở bản `.docx` hai cột.
    ExportMarkTwoColumnOnly => "err.export.mark_two_column_only" [],
    /// Tệp reviewer không khớp Chương nào của Tác phẩm đang mở.
    ExportReviewerWrongWork => "err.export.reviewer_import_wrong_work" ["work_name"],
    /// Tệp reviewer không đọc được hoặc không đúng hình dạng bản xuất hai cột / `.md`.
    ExportReviewerUnreadable => "err.export.reviewer_import_unreadable" [],
    /// Tập Chương khớp lúc xác nhận khác lúc xem trước.
    ExportReviewerPreviewStale => "err.export.reviewer_import_preview_stale" [],
    /// The reviewer copy was imported but harvesting terms from it failed.
    ExportHarvestFailed => "err.export.harvest_failed" [],
    /// Xác nhận khi không có bản xem trước nào đang treo.
    ExportReviewerNoPending => "err.export.reviewer_import_no_pending" [],
    /// Chương chưa có bản reviewer nào được nhập để khớp.
    ExportAlignmentNotImported => "err.export.alignment_not_imported" [],
    /// Chương đã gộp hoặc tách sau khi nhập bản reviewer nên không còn khớp được.
    ExportAlignmentStale => "err.export.alignment_stale" [],
    /// Lựa chọn nối/bỏ qua/tách có id lạ, đã thuộc nhóm khác, trống hoặc lặp.
    ExportAlignmentInvalidSelection => "err.export.alignment_invalid_selection" [],
    /// Nhóm không phải 1:1 với một segment, hoặc không còn gì để chấp nhận.
    ReviewChangeNotAcceptable => "err.review.change_not_acceptable" [],
    /// Bản dịch của segment đã đổi sau khi diff được tính.
    ReviewChangeTextChanged => "err.review.change_text_changed" [],
}

/// 🔴 `Serialize` VIẾT TAY, và đây là chỗ dễ hỏng im lặng nhất của cả story.
///
/// `#[derive(Serialize)]` trần trên một unit variant cho ra **TÊN BIẾN THỂ**:
/// `MessageKey::IoReadFailed` → `"IoReadFailed"`. Đó là một chuỗi, JSON hợp lệ,
/// không lỗi nào được ném, `cargo build` sạch. Frontend tra `"IoReadFailed"` trong
/// `vi.json`, không thấy, và theo đúng AC4 nó **hiện khoá nguyên văn rồi ghi cảnh
/// báo** — nghĩa là hỏng đúng kiểu *"trông như đang chạy"*.
///
/// Đừng thay bằng `#[derive(Serialize)]` + `#[serde(rename = "…")]` trên từng
/// biến thể: khoá khi đó có hai nguồn (`rename` và `as_str`) và chúng sẽ trôi khỏi
/// nhau. Một nguồn duy nhất là `message_keys!`.
impl Serialize for MessageKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

/// Hình dạng lỗi vượt ranh giới IPC — AD-21, **hợp đồng nguyên văn bốn trường**.
///
/// **KHÔNG đặt `#[serde(rename_all = "camelCase")]` lên struct này.** Thói quen
/// viết Tauri là đặt nó lên mọi struct qua IPC cho hợp phong cách JS; ở đây nó biến
/// `message_key` thành `messageKey`. Rust biên dịch sạch, không test nào đỏ trừ khi
/// test so ĐÚNG CHÍNH TẢ KHOÁ, và mọi chỗ đọc theo AD-21 nhận `undefined` rồi hiển
/// thị chuỗi rỗng. Bốn tên trường là DÂY, không phải sở thích — `tests/ipc_contract.rs`
/// khoá chúng lại.
///
/// Hai điều kiện nữa, cả hai đều có lý do đo được:
///
/// - `params` là `BTreeMap`, **không phải `HashMap`**: thứ tự khoá ổn định thì test
///   so JSON mới ổn định qua từng lượt chạy.
/// - Giá trị của `params` là `String`, **kể cả số**. Định dạng số và ngày giờ chỉ ở
///   frontend (cùng nguyên tắc với *"lưu ISO-8601 UTC, định dạng hiển thị chỉ ở
///   frontend"* của Consistency Conventions).
///
/// **`params` cũng không được mang văn bản hiển thị**, ngoại lệ DUY NHẤT có tên là tham số
/// không bắt buộc `provider_message` của các khoá `AiTranslateProvider*` và `AiConfigTest*`
/// theo mã trạng thái (AD-59): lời nhà cung cấp đã che khoá, hiện nguyên văn. Một
/// `params: {"reason": "Nhà cung cấp không phản hồi"}` là AD-21 bị thủng qua cửa sau.
/// Tham số mang **dữ liệu** (đường dẫn, số đếm, tên nhà cung cấp), không mang **câu**.
///
/// **TRƯỜNG RIÊNG TƯ, dựng CHỈ qua [`IpcError::new`].** Không phải để giấu dữ liệu —
/// bốn trường vẫn đọc được qua bốn accessor và vẫn đi nguyên vẹn trên dây. Lý do là
/// `new` là chỗ DUY NHẤT nối `message_key` với `params`, và một struct literal đi vòng
/// qua nó (`IpcError { params: BTreeMap::new(), .. }`) biên dịch sạch, qua mọi phép
/// kiểm hiện có, rồi đặt nguyên văn `{path}` lên màn hình người dùng.
/// ⚠️ `#[non_exhaustive]` KHÔNG làm được việc này: nó chỉ chặn struct literal từ crate
/// KHÁC, mà các `#[tauri::command]` của Story 1.6 nằm trong CÙNG crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IpcError {
    /// Định danh máy đọc, ổn định qua mọi lần sửa lời văn — frontend **rẽ nhánh** trên
    /// trường này.
    ///
    /// ⚠️ `code` và `message_key` được phép 1:1 hôm nay (chưa nhánh nào cần rẽ), nhưng
    /// chúng là HAI trường chứ không phải một trường hai tên, và được phép rời nhau về
    /// sau mà không phải đổi hợp đồng. không `code` không bao giờ được đưa ra màn hình.
    code: String,

    /// Khoá tra trong `vi.json`. Kiểu là `MessageKey` chứ không phải `String`, nên một
    /// khoá không có trong danh mục không biên dịch được — thay vì lộ ra lúc chạy.
    message_key: MessageKey,

    /// Tham số nội suy cho chuỗi. Dữ liệu, không phải câu. Xem doc-comment của struct.
    params: BTreeMap<String, String>,

    /// **Chỉ là quyền hiển thị một nút thử lại.**
    ///
    /// Không mã nào được tự thử lại khi thấy `true`: AD-22 cấm auto-retry, và với
    /// BYOK (người dùng trả tiền API của chính họ) một lượt tự thử lại là tính tiền
    /// hai lần cho một thao tác họ chưa yêu cầu lần thứ hai.
    retryable: bool,
}

impl IpcError {
    /// Chỗ DUY NHẤT dựng được một `IpcError` — và chỗ duy nhất `message_key` gặp `params`.
    ///
    /// # Thiếu tham số thì sao
    ///
    /// Một khoá đòi `["path"]` mà `params` không có `path` là **lỗi lập trình**, và nó
    /// được xử theo hai chế độ khác nhau vì hai hoàn cảnh khác nhau:
    ///
    /// - **Debug và `cargo test`** ⇒ `debug_assert!` nổ ngay, nêu đích danh khoá và tham
    ///   số thiếu. Đây là nơi lỗi phải chết: sớm, ồn, cạnh chỗ gây ra nó.
    /// - **Release** ⇒ KHÔNG panic. `Cargo.toml` đặt `panic = "abort"`, nên một panic
    ///   trong đường **báo lỗi** giết luôn tiến trình và cuốn theo cả `core::store`
    ///   (AD-11/AD-12, xem `deferred-work.md`). Thay vào đó khoá rơi về
    ///   [`MessageKey::Unknown`] — người dùng đọc một câu hoàn chỉnh thay vì một
    ///   placeholder thô, `code` giữ nguyên nên chẩn đoán không mất, và hành vi này
    ///   không bao giờ tệ hơn hôm nay.
    ///
    /// ⚠️ Tham số THỪA được giữ nguyên, có chủ ý: chúng vô hại lúc hiển thị
    /// (`resolve.ts` chỉ thay placeholder nó gặp) và hữu ích lúc chẩn đoán.
    pub fn new(
        code: impl Into<String>,
        message_key: MessageKey,
        params: BTreeMap<String, String>,
        retryable: bool,
    ) -> Self {
        let missing: Vec<&str> = message_key
            .required_params()
            .iter()
            .copied()
            .filter(|p| !params.contains_key(*p))
            .collect();

        if missing.is_empty() {
            return Self {
                code: code.into(),
                message_key,
                params,
                retryable,
            };
        }

        // ⚠️ Thông báo viết KHÔNG DẤU, và đó không phải một lựa chọn thẩm mỹ: `src/**` nằm
        // trong phạm vi Kiểm A của `npm run check:i18n`, và một chuỗi tiếng Việt có dấu ở
        // vị trí mã là vi phạm AC2 — kể cả khi nó chỉ tồn tại ở profile debug. Lời văn
        // đầy đủ nằm ở doc-comment của hàm này; chỗ này chỉ mang DỮ LIỆU.
        // (Cổng đã bắt đúng ca này một lần trong lượt review 2026-08-04.)
        debug_assert!(
            missing.is_empty(),
            "IpcError::new -- message_key={} required={:?} missing={:?} \
             -- see the IpcError::new doc-comment",
            message_key.as_str(),
            message_key.required_params(),
            missing,
        );

        Self {
            code: code.into(),
            message_key: MessageKey::Unknown,
            params,
            retryable,
        }
    }

    /// Định danh máy đọc để frontend rẽ nhánh. Không bao giờ đưa ra màn hình.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Khoá tra trong `vi.json`.
    pub fn message_key(&self) -> MessageKey {
        self.message_key
    }

    /// Tham số nội suy. Dữ liệu, không phải câu.
    pub fn params(&self) -> &BTreeMap<String, String> {
        &self.params
    }

    /// Quyền hiển thị một nút thử lại. Không phải lệnh tự thử lại (AD-22).
    pub fn retryable(&self) -> bool {
        self.retryable
    }
}

/// Lives here, not in the AI command layer: non-AI features need it too, and AD-13 forbids a
/// module outside `core/ai/` from depending on that layer — `pre-push` does not run that check.
pub(crate) fn state_missing(tag: &str, state_name: &str, code: &'static str) -> IpcError {
    eprintln!("{code} [{tag}] {state_name} chua duoc quan ly -- loi cau hinh setup()");
    IpcError::new(code, MessageKey::Unknown, BTreeMap::new(), false)
}
