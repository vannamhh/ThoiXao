//! Chuỗi pipeline nhập — BẢY BƯỚC, thứ tự CỐ ĐỊNH, dùng CHUNG mọi nguồn (AD-39, Story 6.2).
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 THỨ TỰ LÀ DỮ LIỆU, KHÔNG PHẢI HÌNH DẠNG MỘT HÀM — đây là toàn bộ điểm của module này
//! ─────────────────────────────────────────────────────────────────────────────
//! AD-39 khai bảy bước theo một thứ tự cố định (spine `:473-482`):
//!
//! ```text
//! 1. giải mã bảng mã
//! 2. bóc nội dung chính
//! 3. làm sạch theo luật
//! 4. chuẩn hoá đoạn & khoảng trắng
//! 5. tách Chương theo mẫu phân tách
//! 6. xem trước + sửa tay
//! 7. tách segment + cờ kết đoạn
//! ```
//!
//! (Bước 8 — ghi `.atproj` — đứng NGOÀI hằng [`PIPELINE_ORDER`] và mọi mảnh mã của module
//! này; xem §Design Notes "Vì sao chuỗi dừng ở bước 7" của spec 6.2.)
//!
//! Nếu thứ tự này nằm cứng trong thân một hàm (`decode(...); extract(...); clean(...); …`),
//! *"đặt sai thứ tự"* không biểu diễn được lúc chạy — đối chứng cho một thứ tự sai chỉ còn là
//! một phép quét CHỮ trên mã nguồn. [`PIPELINE_ORDER`] là một GIÁ TRỊ (`[Step; 7]`), và
//! [`run_import_with_order`] tiêu thụ CHÍNH giá trị đó — nên một test dựng tay một hoán vị
//! khác rồi cho chạy qua ĐÚNG bộ chạy sản phẩm là chuyện làm được ngay hôm nay, không cần chờ
//! Story 6.3 (dò bảng mã) hay Story 6.6 (mẫu phân tách người dùng cấu hình được).
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔵 SỬA (vòng rà đối kháng 2026-09-04) — `order` giờ được KIỂM là một hoán vị hợp lệ
//! ─────────────────────────────────────────────────────────────────────────────
//! Bản đầu nhận `&[Step]` bất kỳ mà không kiểm gì: một bước TRÙNG chạy hai lần (vô hại cho
//! `DecodeEncoding`/BOM — idempotent — nhưng KHÔNG vô hại nói chung), một bước THIẾU để lại
//! trạng thái dở (thiếu `DecodeEncoding` ⇒ văn bản hỏng cộng 0 segment mà KHÔNG lỗi nào ném
//! — đúng lớp lỗi "rỗng/hỏng im lặng" mà AGENTS.md gọi tên là trung tâm của dự án), và một
//! mảng RỖNG chạy trọn mà không làm gì. [`validate_order`] chạy TRƯỚC bước nào, một lần, ở
//! đầu [`run_import_with_order`] — xem doc-comment của nó.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 HAI BƯỚC THÂN RỖNG — CÓ CHỦ Ý, MỖI BƯỚC MỘT STORY CHỦ (§Never của spec 6.2)
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔵 **SỬA 2026-09-04 (Story 6.4)** — từ "BỐN bước" xuống "BA bước": [`Step::NormalizeParagraphsAndWhitespace`]
//! không còn no-op, xem nhánh `match` của nó ngay dưới ([`normalize::normalize`]).
//! 🔵 **SỬA 2026-09-05 (Story 6.5)** — từ "BA bước" xuống "HAI bước":
//! [`Step::CleanByRules`] cũng không còn no-op, xem nhánh `match` của nó ngay dưới
//! ([`crate::core::cleanup::apply`]).
//! 🔵 **SỬA 2026-09-06 (Story 6.7) — từ "HAI bước" xuống "MỘT bước".** [`Step::ExtractMainContent`]
//! không còn no-op — mệnh đề "Story 6.9" ngay dưới đây từng đúng, ĐÃ HẾT ĐÚNG từ Story 6.7:
//! AD-16 buộc kéo thuật toán bóc lên trước màn xem trước bắt buộc (§Design Notes spec 6.7),
//! sớm hơn một story so với dự kiến ban đầu của `epics.md`. Story 6.9 (tiếp) đổi chữ ký
//! `extract` từ trả `String` phẳng sang trả `Vec<webimport::Block>` (mô hình khối giữ/loại) —
//! xem [`join_kept_blocks`]/[`effective_kept_for_blocks`] ngay dưới bước 5 — nhưng đó là một
//! thay đổi HÌNH DẠNG của một bước ĐÃ có thân, không phải bước đó CHUYỂN từ rỗng sang có thân.
//! [`Step::Preview`] (Story 6.9) — bước CÒN LẠI là no-op trong `match` của
//! [`run_import_with_order`]. Nó CÓ MẶT trong [`PIPELINE_ORDER`] và trong
//! [`PipelineOutput::trace`] của MỌI lượt chạy — một bước thân rỗng vẫn phải NÓI ĐƯỢC là đã
//! đi qua, không được biến mất khỏi vết chạy chỉ vì nó không làm gì (AC6 của spec 6.2). Vết
//! chạy được ghi TỪ BÊN TRONG mỗi nhánh `match`, không phải một `trace.push` chung sau vòng
//! lặp — một `trace.push` chung phản ánh đúng `order` truyền vào, không phản ánh việc handler
//! có thật sự chạy hay không.
//!
//! [`Step::SplitChapters`] KHÔNG nằm trong bốn bước trên — xem doc-comment của nó.
//! 🔵 **SỬA 2026-09-05 (Story 6.6) — "KHÔNG PHẢI mẫu người dùng cấu hình được" đã HẾT
//! ĐÚNG.** Bản Story 6.2 chỉ so khớp chuỗi con literal và không có bề mặt nào đưa một mẫu
//! vào ([`PipelineInput::chapter_pattern`] luôn `None` trên đường sản phẩm). Từ Story 6.6,
//! màn xem trước nhập cấu hình được cả literal LẪN regex, và bước này tách theo VỊ TRÍ khớp
//! (giữ tiêu đề ở đầu Chương mới) — xem doc-comment [`split_chapters_step`] cho cơ chế thật.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 CHỈ MỘT WRITER — KHÔNG `Store`/`Transaction` Ở ĐÂY
//! ─────────────────────────────────────────────────────────────────────────────
//! Module này thuần: không I/O, không SQL. `commands::project::create_work` chạy toàn bộ
//! [`run_import`] TRƯỚC khi mở giao dịch ghi — cùng lý do Quyết định #3 cũ của Story 1.15
//! (AD-11 giữ MỘT writer duy nhất nối tiếp; CPU trong closure ghi chặn MỌI lượt ghi khác).

use super::bilingual::{
    BilingualMismatch, BilingualPreviewRow, BilingualPreviewStatus, BilingualRegrouping,
    BilingualRow, BilingualSegment, BilingualUnit, MismatchedRowPolicy,
};
use super::chapterpattern::ChapterPattern;
use super::import::{ImportError, ImportedChapter};
use super::normalize;
use super::split::{SplitSegment, split_source_text};
use crate::core::webimport::{Block, BlockBody};

// ═════════════════════════════════════════════════════════════════════════════════
// Bước — enum trần, và thứ tự là DỮ LIỆU (xem doc-comment đầu tệp)
// ═════════════════════════════════════════════════════════════════════════════════

/// Một bước trong chuỗi bảy bước của AD-39 (spine `:473-482`).
///
/// ⚠️ Bước 8 (ghi `.atproj`) KHÔNG có mặt ở đây — nó sống ở `commands::project`, canh bằng
/// một cổng ("không bước nào của chuỗi chạy SAU nó"), không bằng vị trí tệp. Xem §Design
/// Notes "Vì sao chuỗi dừng ở bước 7" của spec 6.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Bước 1 — giải mã bảng mã ĐÃ KHAI (mặc định UTF-8; dò bảng mã là Story 6.3).
    DecodeEncoding,
    /// Bước 2 — bóc nội dung chính (`dom_smoothie`, Story 6.7). 🔵 **SỬA 2026-09-07 (Story
    /// 6.9)** — "THÂN RỖNG" hết đúng từ Story 6.7; từ story này thân trả về mô hình khối
    /// giữ/loại (`webimport::Block`), không còn một `String` phẳng.
    ExtractMainContent,
    /// Bước 3 — làm sạch theo luật ([`crate::core::cleanup::apply`], Story 6.5, FR124).
    /// 🔵 SỬA 2026-09-05 — KHÔNG còn thân rỗng.
    CleanByRules,
    /// Bước 4 — chuẩn hoá đoạn & khoảng trắng ([`normalize::normalize`], Story 6.4,
    /// FR124/FR125). 🔵 SỬA 2026-09-04 — KHÔNG còn thân rỗng.
    NormalizeParagraphsAndWhitespace,
    /// Bước 5 — tách Chương theo mẫu phân tách. 🔵 SỬA 2026-09-05 (Story 6.6) — mẫu NGƯỜI
    /// DÙNG cấu hình được (literal hoặc regex), tách theo VỊ TRÍ khớp — xem doc-comment
    /// [`split_chapters_step`].
    SplitChapters,
    /// Bước 6 — xem trước + sửa tay. THÂN RỖNG (Story 6.5/6.9).
    Preview,
    /// Bước 7 — tách segment + cờ kết đoạn. GỌI [`split_source_text`] đã có (AD-4, AD-37),
    /// không viết lại.
    SplitSegments,
}

/// Thứ tự SẢN PHẨM — khớp từng bước AD-39 (spine `:473-482`), theo ĐÚNG thứ tự đó.
///
/// 🔴 Đây là hằng số MÀ MỌI THỨ trong module này tiêu thụ như một GIÁ TRỊ, không phải một
/// chuỗi lệnh gọi lần lượt trong thân [`run_import`] — xem doc-comment đầu tệp. `tests/**`
/// dựng một `[Step; 7]` KHÁC (một hoán vị của cùng bảy biến thể) và gọi thẳng
/// [`run_import_with_order`] với nó để dựng đối chứng đỏ cho AD-39 — không sửa hằng này.
pub const PIPELINE_ORDER: [Step; 7] = [
    Step::DecodeEncoding,
    Step::ExtractMainContent,
    Step::CleanByRules,
    Step::NormalizeParagraphsAndWhitespace,
    Step::SplitChapters,
    Step::Preview,
    Step::SplitSegments,
];

/// `order` phải là một HOÁN VỊ của bảy biến thể [`Step`] — không thiếu, không thừa, không
/// trùng. Chạy TRƯỚC khi bất kỳ bước nào thực thi (vòng rà đối kháng 2026-09-04): một bước
/// TRÙNG có thể chạy lại một biến đổi không idempotent, một bước THIẾU để lại trạng thái dở
/// mà không lỗi nào ném — đúng hai lớp lỗi mà chính chuỗi bảy bước gốc tồn tại để chặn,
/// không thể để hở lại nó ở cổng vào của seam đã mở cho `tests/**`.
fn validate_order(order: &[Step]) -> Result<(), ImportError> {
    if order.len() != PIPELINE_ORDER.len() {
        return Err(ImportError::InvalidPipelineOrder {
            detail: format!(
                "do dai {} != {} (thieu hoac thua buoc)",
                order.len(),
                PIPELINE_ORDER.len()
            ),
        });
    }
    for step in PIPELINE_ORDER {
        let count = order.iter().filter(|&&s| s == step).count();
        if count != 1 {
            return Err(ImportError::InvalidPipelineOrder {
                detail: format!("buoc {step:?} xuat hien {count} lan, can dung 1"),
            });
        }
    }
    Ok(())
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hình dạng đầu vào — bước 0, do module NGUỒN cung cấp (AD-39 :498)
// ═════════════════════════════════════════════════════════════════════════════════

/// Hình dạng của MỘT đơn vị nội dung ở bước đầu vào — do module nguồn cung cấp:
/// `core::segment::import` cho file (`.txt`/`.md`/`.docx`, qua `core::docx` cho định dạng
/// cuối — Story 6.12)/dán tay; `webimport` cho URL. 🔵 **SỬA 2026-09-09 (Story 6.12)** —
/// câu cũ dự đoán bước 0 của `.docx` sẽ sống ở `webimport`/`export`; nó sống ở
/// `core::segment::import` (gọi `core::docx::read_docx`), module RIÊNG không phải hai module
/// đó (AD-39 `:498` — "chỉ cung cấp bước đầu vào, không giữ bản sao của các bước dùng
/// chung").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChapterInput {
    /// Byte thô, chưa giải mã — nguồn KHÔNG tự khai bảng mã (`.txt`, `.md`, phản hồi HTTP).
    RawBytes {
        /// Byte đúng như đọc được từ nguồn — CHƯA cắt BOM, CHƯA giải mã. Cả hai việc đó là
        /// [`Step::DecodeEncoding`] (bước 1 của chuỗi), không phải việc của bước đầu vào.
        bytes: Vec<u8>,
        /// Tên/đường dẫn nguồn, CHỈ để chẩn đoán khi [`Step::DecodeEncoding`] trượt
        /// (`ImportError::UndecodableBytes::path`, đổi tên 2026-09-04 Story 6.3 — xem
        /// doc-comment biến thể đó). Rỗng là hợp lệ khi nguồn không có một cái tên có
        /// nghĩa (nhánh này chỉ thật sự được đọc trên đường LỖI).
        label: String,
    },
    /// Đã LÀ văn bản — hình dạng "tự khai bảng mã" (`.docx`, Story 6.12) HOẶC văn bản dán
    /// tay (không có bảng mã nào để mà giải — nó đã là `String` từ lúc rời webview). Bước
    /// giải mã BỎ QUA vế transcode cho hình dạng này (xem doc-comment `decode_unit`).
    AlreadyText(String),
}

/// Đầu vào của TOÀN chuỗi — một khối chưa tách Chương, hoặc N đơn vị đã sẵn.
///
/// Bảng hình dạng của AD-39 (spine `:486-491`): điều kiện áp bước tách Chương phát biểu theo
/// HÌNH DẠNG đầu vào, không theo danh sách đường nhập — danh sách sẽ sai ngay khi có đường
/// thứ tư (URL, song ngữ, …), hình dạng thì đúng mãi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipelineShape {
    /// Một khối chưa tách Chương — [`Step::SplitChapters`] CHẠY. File `.txt`/`.md`/`.docx`,
    /// văn bản dán tay, tài liệu song ngữ (mẫu áp lên cột nguồn) đều rơi vào đây.
    Blob(ChapterInput),
    /// Đã LÀ N đơn vị Chương — [`Step::SplitChapters`] BỎ QUA. Mỗi link trong danh sách URL
    /// (Story 6.7) là một ví dụ: một link đã là một Chương — KỂ CẢ khi danh sách chỉ có
    /// ĐÚNG MỘT link (xem [`Flow::already_chaptered`], vòng rà đối kháng 2026-09-04: bỏ qua
    /// hay không là quyết định của HÌNH DẠNG này, không phải của độ dài quan sát được).
    Chapters(Vec<ChapterInput>),
    /// **THÊM 2026-09-11 (Story 6.16, FR115)** — tài liệu song ngữ hai cột (`.csv`/`.tsv`).
    /// MỘT đơn vị đầu vào, cùng khuôn `Blob` — nhưng [`Step::SplitChapters`] nhóm theo HÀNG
    /// (mẫu phân tách áp lên cột nguồn của từng hàng), không tách theo VỊ TRÍ trên văn bản.
    /// `delimiter` chốt từ đuôi tệp lúc đọc (`.csv` ⇒ dấu phẩy, `.tsv` ⇒ Tab — §Always
    /// "Delimiter from the extension") và không đổi qua các bước; cột nguồn/đích và cờ tiêu
    /// đề là tham số MỖI LƯỢT xem trước/xác nhận, cùng khuôn `chapter_pattern` — xem
    /// [`PipelineInput::bilingual_source_column`]/[`PipelineInput::bilingual_target_column`]/
    /// [`PipelineInput::bilingual_has_header`].
    Bilingual {
        input: ChapterInput,
        delimiter: crate::core::glossary::exchange::Delimiter,
    },
    /// Only stashed; `select_bilingual_table` must turn it into `BilingualRows` before `run_import`.
    BilingualTables {
        label: String,
        tables: Vec<Vec<BilingualRow>>,
    },
    BilingualRows {
        label: String,
        rows: Vec<BilingualRow>,
    },
    /// **THÊM 2026-09-15 (Story 6.6b, FR14 mở rộng)** — N tệp `.txt`/`.md` rời, mỗi tệp một
    /// đơn vị NGAY TỪ ĐẦU — khác [`PipelineShape::Chapters`] (đã chia Chương, [`Step::SplitChapters`]
    /// BỎ QUA hoàn toàn): ở đây bước 5 VẪN CHẠY, chỉ chạy TRÊN TỪNG đơn vị riêng thay vì trên
    /// một khối gộp — mỗi tệp có thể bị mẫu phân tách tách tiếp thành nhiều Chương con
    /// (`split_chapters_step_files`).
    ///
    /// 🔵 **SỬA 2026-09-16 (phản biện) — "N = 1 KHÔNG đi qua nhánh này" đã HẾT ĐÚNG, đây là**
    /// **một câu về CHỖ GỌI, không về KIỂU.** `Vec<ChapterInput>` không cấm 0 hay 1 phần tử —
    /// `core::segment::import::import_files`, chỗ xây DUY NHẤT (`segment_files_boundary.rs`),
    /// lọc mục HỎNG khỏi batch N > 1 TRƯỚC khi xây `Files` (§Decisions: một mục hỏng không làm
    /// TRƯỢT cả batch), nên `Files(vec![])` (mọi mục đều hỏng) và `Files(vec![một đơn vị])`
    /// (N-1 mục hỏng, đúng một mục OK) là hai giá trị THẬT mà chính `import_files` tạo ra trên
    /// đường sản phẩm — `Files` giữ N ĐƠN VỊ CÒN LẠI sau khi lọc, không phải N ĐƯỜNG DẪN đã
    /// gửi. Bất biến "N = 1 ĐƯỜNG DẪN ⇒ `Blob`" (§Always spec 6.6b) là một quyết định của
    /// `import_files` khi `paths.len() == 1` — nó SỐNG ở đó, không phải một ràng buộc của kiểu
    /// này hay của bộ chạy tiêu thụ nó.
    Files(Vec<ChapterInput>),
}

impl PipelineShape {
    /// Whether step 5 (Chapter splitting) is skipped because the input already is N Chapters.
    pub fn is_already_chaptered(&self) -> bool {
        matches!(self, PipelineShape::Chapters(_))
    }
}

/// Đầu vào ĐẦY ĐỦ của [`run_import`]/[`run_import_with_order`] — hình dạng cộng những gì
/// bước 1 và bước 5 cần biết để chạy.
pub struct PipelineInput {
    pub shape: PipelineShape,
    /// Bảng mã ĐÃ KHAI cho [`Step::DecodeEncoding`].
    ///
    /// 🔵 **SỬA 2026-09-04 (Story 6.3) — "KHÔNG dò" đã HẾT ĐÚNG.** Bản Story 6.2 khai cứng
    /// UTF-8 trên mọi đường sản phẩm; `core::segment::encoding::detect` (mới, Story 6.3)
    /// giờ dò thật, và `commands::project::preview_import_encoding` +
    /// [`PipelineInput::with_encoding`] là đường sản phẩm khai một bảng mã KHÁC UTF-8.
    /// [`PipelineInput::default_shaped`] VẪN khai UTF-8 cứng — nó ở lại cho hai chỗ gọi
    /// KHÔNG đi qua xem trước bảng mã: `commands::project::create_work_from_text`/
    /// `create_work_from_file` (hai hàm thuần cũ, vẫn được `tests/**` gọi trực tiếp rất
    /// nhiều nơi) và mọi ca `tests/**` dựng đối chứng AD-39 cần byte THẬT SỰ đổi hình dạng
    /// qua bước giải mã (§Design Notes "Vì sao ca đối chứng cần byte chưa giải mã" của spec
    /// 6.2) mà không cần dò gì cả.
    ///
    /// 🔵 **SỬA 2026-09-07 (Story 6.7) — trường này là MỘT bảng mã cho **CẢ** danh sách, và
    /// điều đó là một QUYẾT ĐỊNH, không phải một chỗ chưa làm.** Với
    /// [`PipelineShape::Chapters`] mang N đơn vị (đường nhập URL, N link ⇒ N Chương),
    /// `Step::DecodeEncoding` gọi `decode_unit(u, encoding)` với **cùng một** giá trị này cho
    /// **mọi** đơn vị; bảng mã ấy được chốt từ đơn vị **ĐẦU TIÊN** ở tầng lệnh
    /// (`commands::project::preview_import_encoding`, nhánh `PipelineShape::Chapters` dò trên
    /// `chapters.first()`). Ice chốt 2026-09-06, đường ② của mục nợ *"`PipelineShape::Chapters`
    /// chọn MỘT bảng mã"* trong `deferred-work.md`.
    ///
    /// ⚠️ **Ca còn hở, ghi ra thay vì để người sau tưởng đã xét:** link A trả GBK còn link B
    /// trả UTF-8 thì B bị giải mã bằng bảng mã của A — hoặc ra chữ rác một cách lặng lẽ (nếu
    /// byte của B vẫn giải mã được qua GBK, không `Malformed`), hoặc trượt
    /// [`ImportError::UndecodableBytes`] với một lý do **không nói đúng nguyên nhân** (bảng mã
    /// SAI cho đúng đơn vị đó, không phải "byte hỏng"). Đổi lại: 0 dòng mã pipeline đổi, đường
    /// [`PipelineShape::Blob`] không bị chạm, và một dải năm ứng viên duy nhất đúng như mockup
    /// vẽ. Đường ① (dò ĐỘC LẬP từng đơn vị, mỗi đơn vị một dải ứng viên và một bảng mã riêng)
    /// vẫn MỞ cho một story sau — nó là một thay đổi hình dạng của trường này, không phải một
    /// bản vá tại chỗ.
    pub encoding: &'static encoding_rs::Encoding,
    /// Mẫu phân tách của [`Step::SplitChapters`] — literal HOẶC regex, tham số MỖI LƯỢT
    /// NHẬP (Story 6.6, FR14). `None` ⇒ bước 5 là no-op, giữ N = 1.
    ///
    /// 🔵 **SỬA 2026-09-05 (Story 6.6) — kiểu đổi từ `Option<String>` sang
    /// `Option<ChapterPattern>`.** Bản Story 6.2 chỉ khai được chuỗi con literal; từ story
    /// này người dùng cấu hình được cả hình dạng regex ngay trên màn xem trước nhập — xem
    /// [`super::chapterpattern::ChapterPattern`].
    pub chapter_pattern: Option<ChapterPattern>,
    /// `work.source_lang` — bước 7 ([`split_source_text`]) rẽ nhánh Trung/Anh theo trường
    /// này (AD-18: không đoán từ nội dung).
    pub source_lang: String,
    /// **THÊM 2026-09-05 (Story 6.5)** — luật làm sạch ĐÃ PHÂN GIẢI (hai tầng đã hợp nhất
    /// qua `ScopeResolver::apply_merge` ở chỗ gọi, xem
    /// `core::cleanup::store::resolve_two_tiers`) cho [`Step::CleanByRules`] (bước 3).
    /// Rỗng ⇒ bước 3 là no-op thật (không luật nào để mà áp — khác "thân rỗng theo thiết
    /// kế" của bản Story 6.2, đây là "0 luật vì người dùng chưa soạn", Ice chốt xuất xưởng
    /// 0 luật mặc định, spec 6.5 §Intent).
    pub cleanup_rules: Vec<crate::core::cleanup::CleanupRule>,
    /// **THÊM 2026-09-06 (Story 6.7)** — cờ MỘT chiều cho [`Step::ExtractMainContent`] (bước
    /// 2). `false` (mặc định — [`Self::default_shaped`]/[`Self::with_encoding`] đều đặt
    /// `false`) ⇒ bước 2 GIỮ NGUYÊN thân rỗng như mọi story trước (đường tệp/dán tay KHÔNG
    /// bị `dom_smoothie` chạm tới — §Always spec 6.7: "đường tệp/dán tay không bị bóc").
    /// `true` (chỉ đường nhập URL, qua [`Self::with_extract_main_content`]) ⇒ bước 2 gọi
    /// xuống [`crate::core::webimport::extract`] cho từng đơn vị `Unit::Decoded`, dùng
    /// `label` của CHÍNH đơn vị đó (xem [`Flow::labels`]) làm URL để `dom_smoothie` phân
    /// giải đường dẫn tương đối bên trong tài liệu.
    pub extract_main_content: bool,
    /// **THÊM 2026-09-07 (Story 6.9)** — trạng thái giữ/loại người dùng đã ĐẶT BẰNG TAY cho
    /// khối của Chương ĐẦU TIÊN (`units[0]`, giới hạn `tier2_url_first_note` — §Never spec
    /// 6.9), theo INDEX trong `Vec<webimport::Block>` mà [`Step::ExtractMainContent`] vừa
    /// dựng cho đơn vị đó. `overrides[i] == Some(v)` ⇒ khối `i` GIỮ (`v == true`) hay LOẠI
    /// (`v == false`) bất kể `Block::machine_kept` nói gì; `None`/ngoài phạm vi ⇒ dùng
    /// `machine_kept`. RỖNG (mặc định, [`Self::default_shaped`]/[`Self::with_encoding`]) ⇒
    /// mọi khối dùng nguyên `machine_kept` — đúng hành vi "chưa ai sửa gì".
    ///
    /// 🔴 Chỉ `units[0]` đọc trường này (`Step::ExtractMainContent` áp nó cho phần tử ĐẦU
    /// TIÊN của `old_units`, các phần tử sau dùng nguyên `machine_kept`) — hai lý do: ①
    /// `Tier2BlockOverridesState` phía `commands::project` dùng CHUNG một vector cho cả năm
    /// ứng viên bảng mã (Quyết định #2, §Spec Change Log spec 6.9), không tách theo Chương;
    /// ② tầng 2 chưa mở rộng ra ngoài Chương đầu tiên (§Never spec 6.9).
    pub block_overrides: Vec<Option<bool>>,
    /// **THÊM 2026-09-11 (Story 6.16, FR115)** — chỉ số cột (0-based) mang văn bản NGUỒN
    /// trên hình dạng [`PipelineShape::Bilingual`]. Tham số MỖI LƯỢT xem trước/xác nhận,
    /// KHÔNG một state thứ ba — cùng khuôn `chapter_pattern` (Code Map spec 6.16: "Column
    /// roles + header travel the way `chapter_pattern` does"). Vô nghĩa (không đọc) cho
    /// `Blob`/`Chapters`. Mặc định `0`.
    pub bilingual_source_column: usize,
    /// Xem [`Self::bilingual_source_column`]. Mặc định `1`.
    pub bilingual_target_column: usize,
    /// **THÊM 2026-09-11 (Story 6.16)** — hàng 1 có phải hàng tiêu đề hay không. `true` ⇒
    /// hàng 1 bị bỏ TRƯỚC khi tách Chương (§Always: "row 1 is dropped before the chapter
    /// split"). Mặc định `false`.
    pub bilingual_has_header: bool,
    /// **THÊM 2026-09-12 (Story 6.17, FR116)** — quyết định quy nhóm người dùng đã làm cho các
    /// hàng lệch cặp, tham số MỖI LƯỢT xem trước/xác nhận — CÙNG khuôn `bilingual_source_column`
    /// (§Never: "regroupings travel as a per-call param, like chapter_pattern"), KHÔNG một
    /// `Mutex` override thứ ba. [`split_segments_step`] đọc trường này bằng `row_number`; một
    /// mục không khớp hàng nào (hàng đã cặp được, hay số hàng không tồn tại) đơn giản không
    /// bao giờ được đọc tới. Rỗng ⇒ hành vi CŨ y hệt (mọi hàng lệch cặp ở lại danh sách).
    pub bilingual_regroupings: Vec<BilingualRegrouping>,
    pub bilingual_mismatched_rows: MismatchedRowPolicy,
    pub bilingual_unit: BilingualUnit,
}

impl PipelineInput {
    /// Cấu hình MẶC ĐỊNH của đường sản phẩm hôm nay — UTF-8, không mẫu phân tách, không
    /// luật làm sạch. Xem doc-comment các trường `encoding`/`chapter_pattern` ở trên cho
    /// lý do.
    pub fn default_shaped(shape: PipelineShape, source_lang: impl Into<String>) -> Self {
        PipelineInput {
            shape,
            encoding: encoding_rs::UTF_8,
            chapter_pattern: None,
            source_lang: source_lang.into(),
            cleanup_rules: Vec::new(),
            extract_main_content: false,
            block_overrides: Vec::new(),
            bilingual_source_column: 0,
            bilingual_target_column: 1,
            bilingual_has_header: false,
            bilingual_regroupings: Vec::new(),
            bilingual_mismatched_rows: MismatchedRowPolicy::Refuse,
            bilingual_unit: BilingualUnit::Sentence,
        }
    }

    /// **THÊM 2026-09-04 (Story 6.3)** — cấu hình mang một bảng mã ĐÃ CHỌN, đứng CẠNH
    /// [`PipelineInput::default_shaped`] (§Always spec 6.3: không sửa/xoá constructor cũ).
    /// Đường sản phẩm dùng hàm này khi người dùng đã xác nhận một ứng viên ở màn xem trước
    /// bảng mã (`commands::project::confirm_import_with_encoding`) — `chapter_pattern` vẫn
    /// `None` (Never clause của spec 6.2/6.3: mẫu phân tách người dùng cấu hình được là
    /// Story 6.6, không thuộc phạm vi này). `cleanup_rules` rỗng — dùng
    /// [`PipelineInput::with_cleanup_rules`] để đính luật vào SAU khi dựng.
    pub fn with_encoding(
        shape: PipelineShape,
        encoding: &'static encoding_rs::Encoding,
        source_lang: impl Into<String>,
    ) -> Self {
        PipelineInput {
            shape,
            encoding,
            chapter_pattern: None,
            source_lang: source_lang.into(),
            cleanup_rules: Vec::new(),
            extract_main_content: false,
            block_overrides: Vec::new(),
            bilingual_source_column: 0,
            bilingual_target_column: 1,
            bilingual_has_header: false,
            bilingual_regroupings: Vec::new(),
            bilingual_mismatched_rows: MismatchedRowPolicy::Refuse,
            bilingual_unit: BilingualUnit::Sentence,
        }
    }

    /// **THÊM 2026-09-05 (Story 6.5)** — builder đính `cleanup_rules` vào một cấu hình đã
    /// dựng, đứng CẠNH hai constructor trên (không sửa/xoá chúng — §Always spec 6.5 lặp lại
    /// đúng luật mà Story 6.3 đã theo cho `with_encoding`).
    #[must_use]
    pub fn with_cleanup_rules(mut self, rules: Vec<crate::core::cleanup::CleanupRule>) -> Self {
        self.cleanup_rules = rules;
        self
    }

    /// **THÊM 2026-09-05 (Story 6.6)** — builder đính `chapter_pattern` vào một cấu hình đã
    /// dựng, cùng khuôn [`Self::with_cleanup_rules`] (không sửa/xoá hai constructor cũ —
    /// §Always spec 6.6 lặp lại đúng luật mà Story 6.3/6.5 đã theo).
    #[must_use]
    pub fn with_chapter_pattern(mut self, pattern: Option<ChapterPattern>) -> Self {
        self.chapter_pattern = pattern;
        self
    }

    /// **THÊM 2026-09-06 (Story 6.7)** — builder đính `extract_main_content` vào một cấu
    /// hình đã dựng, cùng khuôn [`Self::with_cleanup_rules`]/[`Self::with_chapter_pattern`]
    /// (không sửa/xoá hai constructor cũ). Chỉ đường nhập URL (`commands::project`) gọi hàm
    /// này với `true`; mọi chỗ gọi khác (kể cả `tests/**` không cố ý dựng đối chứng cho bước
    /// 2) giữ mặc định `false`.
    #[must_use]
    pub fn with_extract_main_content(mut self, extract: bool) -> Self {
        self.extract_main_content = extract;
        self
    }

    /// **THÊM 2026-09-07 (Story 6.9)** — builder đính `block_overrides` vào một cấu hình đã
    /// dựng, cùng khuôn ba builder trên (không sửa/xoá constructor cũ). Chỉ `units[0]` đọc
    /// trường này — xem doc-comment [`Self::block_overrides`].
    #[must_use]
    pub fn with_block_overrides(mut self, overrides: Vec<Option<bool>>) -> Self {
        self.block_overrides = overrides;
        self
    }

    /// **THÊM 2026-09-11 (Story 6.16)** — builder đính vai cột + cờ tiêu đề của đường nhập
    /// song ngữ, cùng khuôn bốn builder trên (không sửa/xoá constructor cũ). Chỉ có ý nghĩa
    /// khi `shape` là [`PipelineShape::Bilingual`]; mọi chỗ gọi khác giữ mặc định (0, 1,
    /// false) và không bao giờ đọc tới ba trường này.
    #[must_use]
    pub fn with_bilingual_columns(
        mut self,
        source_column: usize,
        target_column: usize,
        has_header: bool,
    ) -> Self {
        self.bilingual_source_column = source_column;
        self.bilingual_target_column = target_column;
        self.bilingual_has_header = has_header;
        self
    }

    /// **THÊM 2026-09-12 (Story 6.17, FR116)** — builder đính quy nhóm câu đích của đường
    /// song ngữ, cùng khuôn năm builder trên (không sửa/xoá constructor cũ). Chỉ có ý nghĩa
    /// khi `shape` là [`PipelineShape::Bilingual`]; mọi chỗ gọi khác giữ mặc định rỗng.
    #[must_use]
    pub fn with_bilingual_regroupings(mut self, regroupings: Vec<BilingualRegrouping>) -> Self {
        self.bilingual_regroupings = regroupings;
        self
    }

    #[must_use]
    pub fn with_bilingual_unit(mut self, unit: BilingualUnit) -> Self {
        self.bilingual_unit = unit;
        self
    }

    #[must_use]
    pub fn with_bilingual_mismatched_rows(mut self, policy: MismatchedRowPolicy) -> Self {
        self.bilingual_mismatched_rows = policy;
        self
    }
}

/// Thủ công vì `encoding_rs::Encoding` không tự `Debug` — in TÊN NHÃN WHATWG
/// (`Encoding::name()`) thay vì cố in kiểu Rust của nó. Ba kiểu công khai khác của module
/// này ([`ChapterInput`]/[`PipelineShape`]/[`PipelineOutput`]) đều `#[derive(Debug)]`; kiểu
/// này lẽ ra cũng vậy nếu không vướng đúng một trường (vòng rà đối kháng 2026-09-04).
impl std::fmt::Debug for PipelineInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PipelineInput")
            .field("shape", &self.shape)
            .field("encoding", &self.encoding.name())
            .field("chapter_pattern", &self.chapter_pattern)
            .field("source_lang", &self.source_lang)
            .field("cleanup_rules", &self.cleanup_rules)
            .field("extract_main_content", &self.extract_main_content)
            .field("block_overrides", &self.block_overrides)
            .field("bilingual_source_column", &self.bilingual_source_column)
            .field("bilingual_target_column", &self.bilingual_target_column)
            .field("bilingual_has_header", &self.bilingual_has_header)
            .field("bilingual_regroupings", &self.bilingual_regroupings)
            .field("bilingual_mismatched_rows", &self.bilingual_mismatched_rows)
            .field("bilingual_unit", &self.bilingual_unit)
            .finish()
    }
}

/// Kết quả một lượt chạy chuỗi — N Chương (N = 1 khi không có mẫu phân tách; 🔵 SỬA
/// 2026-09-05, Story 6.6 — N > 1 là một kết quả THẬT trên đường sản phẩm khi
/// `chapter_pattern` khớp được nhiều lần), cộng vết chạy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineOutput {
    pub chapters: Vec<ImportedChapter>,
    /// Đúng các bước ĐÃ thực thi, theo thứ tự — kể cả bước thân rỗng (AC6 spec 6.2: "bước
    /// rỗng vẫn có mặt trong vết chạy", không nuốt im lặng). Ghi TỪ BÊN TRONG mỗi nhánh xử
    /// lý, không phải một `trace.push` chung sau vòng lặp — xem doc-comment đầu tệp.
    pub trace: Vec<Step>,
    /// **THÊM 2026-09-11 (Story 6.16)** — hàng lệch cặp (số câu nguồn khác số câu đích) trên
    /// đường nhập song ngữ, RỖNG cho mọi hình dạng khác [`PipelineShape::Bilingual`]. Preview
    /// hiện danh sách này; `commands::project::confirm_bilingual_import` từ chối viết bất cứ
    /// gì khi nó không rỗng (Rust-side, §Boundaries).
    pub bilingual_mismatches: Vec<BilingualMismatch>,
    /// **THÊM 2026-09-11 (Story 6.16)** — tổng số hàng table-parse được qua TOÀN lượt nhập
    /// (mọi Chương cộng lại), KỂ CẢ hàng lệch cặp VÀ hàng cả hai ô rỗng (0 đóng góp segment,
    /// không phải mismatch — §Always: "A row with both chosen cells empty yields no
    /// segment"). `0` cho mọi hình dạng khác [`PipelineShape::Bilingual`]. Không suy được từ
    /// `bilingual_segments.len() + bilingual_mismatches.len()` — vế "cả hai ô rỗng" sẽ bị bỏ
    /// sót khỏi cả hai số đó.
    pub bilingual_row_count: usize,
    /// **THÊM 2026-09-11 (Story 6.16)** — tối đa [`BILINGUAL_SAMPLE_ROW_CAP`] hàng ĐẦU TIÊN
    /// của Chương đầu tiên, MỌI cột (không riêng nguồn/đích) — nguyên liệu cho bảng chọn cột
    /// ở webview (người dùng cần thấy nội dung TRƯỚC khi chọn cột nào là nguồn/đích). `[]`
    /// cho mọi hình dạng khác [`PipelineShape::Bilingual`].
    pub bilingual_sample_rows: Vec<Vec<String>>,
    /// **THÊM (vòng rà đối kháng, Story 6.17, FR116)** — tổng số câu đích của mọi hàng đã
    /// giải quyết bằng "Bỏ qua hàng này" (nguồn rỗng) trong CHÍNH lượt chạy này — con số "sẽ
    /// bị bỏ nếu xác nhận ngay bây giờ" mà §I/O Matrix "Skip blank source" đòi ("count shown
    /// in preview"). 🔴 **SỐNG SÓT qua chính hàng đã cặp/bị bỏ** — khác
    /// [`BilingualMismatch::target_sentence_count`], vốn chỉ tồn tại trên hàng CÒN lệch cặp
    /// và biến mất cùng hàng đó ngay khi nó được giải quyết. `0` cho mọi hình dạng khác
    /// [`PipelineShape::Bilingual`].
    pub bilingual_skipped_target_sentence_count: usize,
    /// Every row with content, in file order across all Chapters, with the pairs the import
    /// will write. Empty for every shape other than [`PipelineShape::Bilingual`].
    pub bilingual_preview_rows: Vec<BilingualPreviewRow>,
}

/// Xem [`PipelineOutput::bilingual_sample_rows`].
pub const BILINGUAL_SAMPLE_ROW_CAP: usize = 20;

// ═════════════════════════════════════════════════════════════════════════════════
// Trạng thái chảy trong chuỗi
// ═════════════════════════════════════════════════════════════════════════════════

/// Một đơn vị đang chảy trong chuỗi — byte thô (trước bước giải mã) hoặc văn bản.
#[derive(Debug, Clone)]
enum Unit {
    Undecoded { bytes: Vec<u8>, label: String },
    Decoded(String),
}

impl From<ChapterInput> for Unit {
    fn from(v: ChapterInput) -> Unit {
        match v {
            ChapterInput::RawBytes { bytes, label } => Unit::Undecoded { bytes, label },
            ChapterInput::AlreadyText(t) => Unit::Decoded(t),
        }
    }
}

enum BilingualSource {
    Delimited(crate::core::glossary::exchange::Delimiter),
    Rows(Vec<BilingualRow>),
}

/// Trạng thái đầy đủ chảy qua từng bước.
struct Flow {
    units: Vec<Unit>,
    /// Segment đã tách cho từng phần tử `units`, SONG SONG theo INDEX. `None` = chưa tách.
    ///
    /// ⚠️ Trên MỌI thứ tự HỢP LỆ (đã qua [`validate_order`]) mà spec 6.2 đòi hỏi (thứ tự
    /// sản phẩm, và hoán vị decode/split-chapters của đối chứng AD-39), [`Step::SplitSegments`]
    /// luôn chạy SAU CÙNG khi `units` đã ổn định — trường này chỉ còn `None` khi một thứ tự
    /// (vẫn HỢP LỆ về mặt tập hợp bảy bước) đặt `SplitSegments` trước khi Chương được giải
    /// mã hoặc tách xong; xem `split_segments_step` cho cách nó không panic trên ca đó.
    segments: Vec<Option<Vec<SplitSegment>>>,
    /// Hình dạng đầu vào GỐC — `true` khi [`PipelineShape::Chapters`], `false` khi
    /// [`PipelineShape::Blob`]. [`split_chapters_step`] rẽ theo TRƯỜNG NÀY, không suy từ
    /// `units.len()` (vòng rà đối kháng 2026-09-04: một danh sách URL có ĐÚNG MỘT link vẫn
    /// là hình dạng "đã chia Chương" và không được đem đi tách lại, dù độ dài quan sát được
    /// trùng với độ dài của một `Blob` chưa tách).
    already_chaptered: bool,
    /// **THÊM 2026-09-15 (Story 6.6b)** — `true` khi hình dạng đầu vào GỐC là
    /// [`PipelineShape::Files`] — [`split_chapters_step`] rẽ theo TRƯỜNG NÀY để chọn nhánh
    /// per-unit ([`split_chapters_step_files`]) thay vì nhánh whole-blob của `Blob`, cùng khuôn
    /// `already_chaptered` (HÌNH DẠNG khai báo, không suy từ `units.len()`). `already_chaptered`
    /// vẫn `false` cho hình dạng này — bước 5 CHẠY (không bị bỏ qua như `Chapters`), chỉ chạy
    /// khác cách.
    is_files: bool,
    /// **THÊM 2026-09-05 (Story 6.5)** — báo cáo [`Step::CleanByRules`] cho từng phần tử
    /// `units`, SONG SONG theo INDEX — cùng khuôn `segments`. `None` = chưa có báo cáo (bước
    /// 3 chưa chạy, hoặc đơn vị này là `Unit::Undecoded` khi bước 3 chạy). Reset về
    /// `vec![None; n]` khi [`split_chapters_step`] THẬT SỰ đổi số phần tử — cùng lý do
    /// `segments` reset ở đó: một báo cáo tính cho ĐƠN VỊ TRƯỚC khi tách không còn khớp
    /// INDEX nào có nghĩa sau khi tách.
    cleanup_reports: Vec<Option<crate::core::cleanup::CleanupReport>>,
    /// **THÊM 2026-09-05 (Story 6.6)** — tiêu đề của từng phần tử `units`, SONG SONG theo
    /// INDEX — cùng khuôn `segments`/`cleanup_reports`. `None` = không có tiêu đề (Chương
    /// lời tựa trước khớp đầu tiên, hoặc mẫu không khớp gì/không được cấu hình). Reset về
    /// `vec![None; n]` khi [`split_chapters_step`] THẬT SỰ đổi số phần tử — cùng lý do
    /// `segments`/`cleanup_reports` reset ở đó.
    chapter_titles: Vec<Option<String>>,
    /// **THÊM 2026-09-06 (Story 6.7)** — nhãn (URL, cho đơn vị đến từ danh sách nhập URL;
    /// rỗng cho mọi nguồn khác) của từng phần tử `units`, SONG SONG theo INDEX — cùng khuôn
    /// `segments`/`cleanup_reports`/`chapter_titles`. [`Step::ExtractMainContent`] đọc
    /// trường này để biết URL nào truyền cho `dom_smoothie` phân giải đường dẫn tương đối.
    /// Reset về `vec![String::new(); n]` khi [`split_chapters_step`] THẬT SỰ đổi số phần tử
    /// — cùng lý do ba trường kia reset ở đó (một nhãn tính cho ĐƠN VỊ TRƯỚC khi tách không
    /// còn khớp INDEX nào có nghĩa sau khi tách). Trong thực tế điều này không xảy ra trên
    /// đường sản phẩm: `extract_main_content = true` chỉ đi cùng `PipelineShape::Chapters`
    /// (đã chia Chương, bước 5 bỏ qua — xem `Flow::already_chaptered`), nên `labels` không
    /// bao giờ bị reset trên đường đó; giữ đúng khuôn cho MỌI thứ tự hợp lệ mà `tests/**`
    /// dựng được (kể cả một hoán vị đặt `SplitChapters` chạy trên `Blob`).
    labels: Vec<String>,
    /// **THÊM 2026-09-07 (Story 6.9)** — mô hình khối CẢ TRANG mà [`Step::ExtractMainContent`]
    /// vừa dựng cho từng phần tử `units`, SONG SONG theo INDEX — cùng khuôn `labels`. `None` =
    /// bước 2 không chạy cho đơn vị này (`extract_main_content == false`, đường tệp/dán tay).
    /// Đây là dữ liệu THÔ (`Block::machine_kept`, chưa áp `PipelineInput::block_overrides`) —
    /// `commands::project` tự áp lại overrides khi dựng dây, dùng ĐÚNG hàm
    /// [`effective_kept_for_blocks`] mà chính bước này gọi để GHÉP văn bản, để hai nơi không
    /// lệch nhau. Reset về `vec![None; n]` khi [`split_chapters_step`] THẬT SỰ đổi số phần tử
    /// — cùng lý do `labels` reset ở đó (không xảy ra trên đường sản phẩm, cùng lý lẽ).
    blocks: Vec<Option<Vec<crate::core::webimport::Block>>>,
    /// **THÊM 2026-09-08 (Story 6.10)** — số LẦN [`normalize::normalize`] đã NỐI hai dòng làm
    /// một cho từng phần tử `units`, SONG SONG theo INDEX — cùng khuôn `cleanup_reports`.
    /// Được GÁN tại [`Step::NormalizeParagraphsAndWhitespace`] (bước 4), đọc từ
    /// [`normalize::Normalized::joined_lines`] mà bước đó ĐÃ TÍNH RỒI VỨT trước bản sửa này
    /// (`pipeline.rs:644` trước đây chỉ giữ `.text`) — xem doc-comment `Step::NormalizeParagraphsAndWhitespace`
    /// nhánh `match` ngay dưới cho cách con số này được gán.
    ///
    /// 🔴 **RESET VỀ `None` TOÀN BỘ khi [`split_chapters_step`] THẬT SỰ đổi số phần tử — KHÁC
    /// `cleanup_reports`, KHÔNG gắn báo cáo của toàn blob vào Chương ĐẦU.** Trên đường `Blob`,
    /// bước 4 (chuẩn hoá) chạy TRƯỚC bước 5 (tách Chương) trong [`PIPELINE_ORDER`] — lúc bước 4
    /// chạy chỉ có MỘT đơn vị là TOÀN TÀI LIỆU, nên con số nối dòng đo được thuộc về TÀI LIỆU,
    /// không thuộc về Chương nào. Gán nó cho Chương 1 (như `cleanup_reports` làm) sẽ cho Chương
    /// 1 một số cao vô lý — nó gánh cả N-1 Chương kia — và đẩy chính nó qua hàng rào Tukey một
    /// cách oan uổng (§Design Notes spec 6.10 "Vì sao `Blob` không cho `ord = 1` con số FR125,
    /// trong khi `cleanup` thì có"). Trên [`PipelineShape::Chapters`] (đã chia Chương từ đầu,
    /// `already_chaptered = true`, [`split_chapters_step`] return sớm, KHÔNG đụng trường này),
    /// con số của mỗi Chương là THẬT (bước 4 chạy trên TỪNG đơn vị riêng).
    joined_line_counts: Vec<Option<usize>>,
    /// **THÊM 2026-09-10 (Story 6.15)** — xuất xứ tài liệu (FR128/AD-43) mà
    /// [`Step::ExtractMainContent`] vừa bóc cho từng phần tử `units`, SONG SONG theo INDEX —
    /// cùng khuôn `labels`/`blocks`. `None` = bước 2 không chạy cho đơn vị này
    /// (`extract_main_content == false`, đường tệp/dán tay).
    ///
    /// 🔴 **KHÁC `labels`/`blocks` ở cách [`split_chapters_step`] xử lý khi nó THẬT SỰ tách một
    /// đơn vị thành N.** Xuất xứ mô tả CẢ TRANG (không một khối/đoạn cụ thể nào), nên khi một
    /// `Blob` bị tách thành N Chương, phần tử DUY NHẤT đang có (dù `Some` hay `None`) được
    /// BROADCAST ra cả N — không reset về `vec![None; n]` như `labels`/`blocks` (những trường
    /// đó mất Ý NGHĨA per-block sau khi tách; xuất xứ thì không, nó vẫn đúng cho mọi mảnh của
    /// CÙNG một trang). Đây là cơ chế cho hàng I/O Matrix "Một trang tách thành nhiều Chương":
    /// *"Cả 3 Chương nhận CÙNG bộ bốn trường của trang đó"*.
    chapter_origins: Vec<Option<crate::core::webimport::ChapterOrigin>>,
    /// **THÊM 2026-09-11 (Story 6.16)** — hàng của tệp song ngữ, table-parse NGAY SAU khi
    /// [`Step::DecodeEncoding`] giải mã xong `units[0]` (AD-39: "table parsing happens right
    /// after decode, inside the chain"). `None` cho MỌI hình dạng khác
    /// [`PipelineShape::Bilingual`], và VẪN `None` cho chính hình dạng đó trước khi bước 1
    /// chạy. `units`/`segments`/… giữ nguyên placeholder rỗng cho hình dạng này — không đường
    /// nào đọc chúng nữa sau bước 1, dữ liệu THẬT sống ở đây và ở `bilingual_chapters`.
    bilingual_rows: Option<Vec<BilingualRow>>,
    /// **THÊM 2026-09-11 (Story 6.16)** — một nhóm mỗi Chương, gán bởi
    /// [`split_chapters_step`] khi `bilingual_rows` có mặt (thay thế hoàn toàn vai trò của
    /// `units`/`chapter_titles`/… cho hình dạng này), rồi được [`split_segments_step`] điền
    /// `segments`/`mismatches` tại chỗ. `None` trước khi bước 5 chạy, hoặc cho mọi hình dạng
    /// khác.
    bilingual_chapters: Option<Vec<BilingualChapterGroup>>,
    /// **THÊM 2026-09-11 (Story 6.16)** — hàng lệch cặp tích luỹ bởi [`split_segments_step`],
    /// RỖNG suốt sáu bước đầu (kể cả cho hình dạng `Bilingual` — chỉ bước 7 mới tách được
    /// câu để đếm) và cho MỌI hình dạng khác. Đọc ở cuối [`run_import_with_order`] để lắp
    /// [`PipelineOutput::bilingual_mismatches`].
    bilingual_mismatches: Vec<BilingualMismatch>,
    /// **THÊM (Story 6.16b)** — báo cáo làm sạch của MỖI HÀNG của `bilingual_rows`, SONG SONG
    /// theo INDEX (kích thước gán tại [`Step::DecodeEncoding`] ngay sau khi `bilingual_rows`
    /// ổn định, cùng lúc trường đó được gán) — rỗng cho MỌI hình dạng khác
    /// [`PipelineShape::Bilingual`]. Gán tại [`Step::CleanByRules`]: `per_rule_counts` của HAI
    /// cột nguồn/đích đã chọn CỘNG DỒN vào MỘT báo cáo (Story 6.16b, Decision 2 — "summed over
    /// both columns"), dùng THẬT `core::cleanup::apply` trên từng ô, không bịa số. `None` ở một
    /// hàng ⇔ hàng đó THIẾU ÍT NHẤT MỘT trong hai cột đã chọn (hàng cụt cột — một tổng "cả hai
    /// cột" không thể tự xưng đầy đủ khi một nửa không tồn tại để mà đo) — KHÁC `Some(report)`
    /// với `per_rule_counts` rỗng (đo được TRỌN, không luật nào khớp).
    bilingual_row_cleanup_reports: Vec<Option<crate::core::cleanup::CleanupReport>>,
    /// **THÊM (Story 6.16b)** — cùng khuôn `bilingual_row_cleanup_reports`, cho số LẦN
    /// [`normalize::normalize`] đã NỐI hai dòng làm một của MỖI HÀNG, cộng dồn qua HAI cột đã
    /// chọn. Gán tại [`Step::NormalizeParagraphsAndWhitespace`]. `None` cùng điều kiện trên
    /// (thiếu ít nhất một trong hai cột).
    bilingual_row_joined_line_counts: Vec<Option<usize>>,
}

/// Một Chương của đường nhập song ngữ — bookkeeping NỘI BỘ của [`Flow`], không lộ ra ngoài
/// module này (khác [`ImportedChapter`], hình dạng CÔNG KHAI mà `run_import_with_order` lắp
/// từ đây ở cuối hàm).
#[derive(Debug, Clone)]
struct BilingualChapterGroup {
    /// Trimmed source cell của hàng khớp mẫu phân tách — `None` cho Chương lời tựa (trước
    /// khớp đầu tiên) hoặc khi không có mẫu (§Always, cùng khuôn `ImportedChapter::title`).
    title: Option<String>,
    rows: Vec<BilingualRow>,
    /// Điền bởi [`split_segments_step`] — chỉ mang hàng CẶP ĐƯỢC, theo đúng thứ tự hàng.
    segments: Vec<BilingualSegment>,
    preview_rows: Vec<BilingualPreviewRow>,
    /// **THÊM (Story 6.16b)** — báo cáo làm sạch CỦA CHÍNH Chương này, gộp từ
    /// `Flow::bilingual_row_cleanup_reports` của mọi hàng thuộc nhóm (cùng lý lẽ Decision 2:
    /// tổng qua HAI cột, không phân theo cột). `None` khi nhóm 0 hàng, HOẶC khi ÍT NHẤT một
    /// hàng của nhóm không đo được (§tầng ② doc-comment `core::segment::review` — một Chương
    /// không thể tự xưng "đã đo trọn" khi một phần của nó chưa ai đo).
    cleanup_report: Option<crate::core::cleanup::CleanupReport>,
    /// Cùng khuôn `cleanup_report`, cho số lần NỐI dòng — gộp từ
    /// `Flow::bilingual_row_joined_line_counts`.
    joined_line_count: Option<usize>,
}

/// Nhãn chẩn đoán của một [`ChapterInput`] — `RawBytes::label` nếu có (byte thô CHƯA giải
/// mã, dấu hiệu THẬT của "đến từ mạng"), chuỗi rỗng cho `AlreadyText` (không có nhãn để mà
/// giữ, `Unit::Decoded` không giữ lại nó).
///
/// 🔵 **NÂNG LÊN module-scope, `pub(crate)` (vòng rà đối kháng 2, mục F1).** Trước đây hàm
/// này SỐNG BÊN TRONG `run_import_with_order` (một closure lồng, riêng tư), và
/// `commands::project::chapter_input_page_url` giữ một BẢN CHÉP TAY 4 dòng y hệt (không mở
/// được một chỗ gọi vào một hàm lồng riêng tư của module khác) — một cổng test riêng
/// (`chapter_page_url_drift_boundary.rs`) phải canh hai bản đó không trôi khỏi nhau. Nâng
/// hàm này lên `pub(crate)` xoá bản chép, xoá cổng canh trôi, và xoá luôn CHÍNH nguy cơ trôi
/// (một nguồn sự thật duy nhất) — rẻ hơn hẳn việc canh hai bản đồng bộ mãi mãi.
pub(crate) fn label_of(c: &ChapterInput) -> String {
    match c {
        ChapterInput::RawBytes { label, .. } => label.clone(),
        ChapterInput::AlreadyText(_) => String::new(),
    }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Bộ chạy
// ═════════════════════════════════════════════════════════════════════════════════

/// Bộ chạy nhận THỨ TỰ TUỲ Ý — công khai để `tests/**` gọi được, dựng đối chứng đỏ cho AD-39
/// bằng cách đảo thứ tự rồi cho chạy qua ĐÚNG bộ chạy sản phẩm.
///
/// 🔴 Đúng MỘT chỗ gọi sản phẩm của bộ chạy NÀY: [`run_import`] ngay dưới — nó KHÔNG được
/// gọi trực tiếp từ `commands/**` (`segment_pipeline_boundary.rs` canh mệnh đề đó, cho CẢ
/// hai tên `run_import`/`run_import_with_order`). Nếu không, cái seam mở cho test sẽ thành
/// một đường tắt cho một story sau: một chỗ gọi sản phẩm thứ hai có thể âm thầm truyền một
/// thứ tự KHÁC `PIPELINE_ORDER` mà không ai ký.
pub fn run_import_with_order(
    order: &[Step],
    input: PipelineInput,
) -> Result<PipelineOutput, ImportError> {
    validate_order(order)?;

    let PipelineInput {
        shape,
        encoding,
        chapter_pattern,
        source_lang,
        cleanup_rules,
        extract_main_content,
        block_overrides,
        bilingual_source_column,
        bilingual_target_column,
        bilingual_has_header,
        bilingual_regroupings,
        bilingual_mismatched_rows,
        bilingual_unit,
    } = input;

    // `labels` phải được đọc TRƯỚC khi `ChapterInput` bị `Unit::from` tiêu thụ —
    // `Unit::Decoded` (nhánh `AlreadyText`) không giữ lại nhãn, nên đây là nơi DUY NHẤT còn
    // thấy nó cho cả hai hình dạng đơn vị.
    // `bilingual_delimiter` — biến cục bộ, KHÔNG một trường `Flow` (cùng khuôn `source_lang`/
    // `cleanup_rules`/`chapter_pattern`: không đổi qua các bước, nên bắt trong closure của
    // vòng lặp là đủ, không cần thêm một chỗ để mà destructure/tái dựng mỗi nhánh `match`).
    let already_chaptered = shape.is_already_chaptered();
    let (initial_units, initial_labels, is_files, bilingual_source): (
        Vec<Unit>,
        Vec<String>,
        bool,
        Option<BilingualSource>,
    ) = match shape {
        PipelineShape::Blob(c) => {
            let label = label_of(&c);
            (vec![Unit::from(c)], vec![label], false, None)
        }
        PipelineShape::Chapters(cs) => {
            let labels: Vec<String> = cs.iter().map(label_of).collect();
            (
                cs.into_iter().map(Unit::from).collect(),
                labels,
                false,
                None,
            )
        }
        PipelineShape::Bilingual { input, delimiter } => {
            let label = label_of(&input);
            (
                vec![Unit::from(input)],
                vec![label],
                false,
                Some(BilingualSource::Delimited(delimiter)),
            )
        }
        PipelineShape::BilingualRows { label, rows } => (
            vec![Unit::Decoded(String::new())],
            vec![label],
            false,
            Some(BilingualSource::Rows(rows)),
        ),
        PipelineShape::BilingualTables { .. } => {
            return Err(ImportError::InvalidPipelineOrder {
                detail: "bang .docx phai duoc chon truoc khi vao chuoi".to_owned(),
            });
        }
        // **THÊM 2026-09-15 (Story 6.6b)** — N tệp, mỗi tệp một đơn vị NGAY TỪ ĐẦU, nhãn GIỮ
        // NGUYÊN (khác `Blob`, nơi bước 5 xoá nhãn về rỗng) — pieces phía sau kế thừa nhãn của
        // ĐÚNG đơn vị đã sinh ra chúng (§Always spec 6.6b).
        PipelineShape::Files(cs) => {
            let labels: Vec<String> = cs.iter().map(label_of).collect();
            (cs.into_iter().map(Unit::from).collect(), labels, true, None)
        }
    };
    let n = initial_units.len();
    let mut flow = Flow {
        units: initial_units,
        segments: vec![None; n],
        already_chaptered,
        is_files,
        cleanup_reports: vec![None; n],
        chapter_titles: vec![None; n],
        labels: initial_labels,
        blocks: vec![None; n],
        joined_line_counts: vec![None; n],
        chapter_origins: vec![None; n],
        bilingual_rows: None,
        bilingual_chapters: None,
        bilingual_mismatches: Vec::new(),
        bilingual_row_cleanup_reports: Vec::new(),
        bilingual_row_joined_line_counts: Vec::new(),
    };

    let mut trace: Vec<Step> = Vec::with_capacity(order.len());
    // **THÊM (vòng rà đối kháng, Story 6.17)** — tổng số câu đích của mọi hàng
    // [`Step::SplitSegments`] vừa giải quyết bằng Skip (nguồn rỗng). Biến CỤC BỘ, KHÔNG một
    // trường `Flow` — cùng khuôn `bilingual_delimiter` ngay trên: chỉ bước 7 (bước CUỐI) từng
    // gán nó, nên không có lý do bắt MỌI nhánh `match` khác destructure/tái dựng thêm một
    // trường mà chúng không đọc. Đọc lại SAU vòng lặp, lúc lắp `PipelineOutput`.
    let mut bilingual_skipped_target_sentence_count = 0usize;
    let mut bilingual_source = bilingual_source;
    for &step in order {
        flow = match step {
            Step::DecodeEncoding => {
                let Flow {
                    units: old_units,
                    segments,
                    already_chaptered,
                    is_files,
                    cleanup_reports,
                    chapter_titles,
                    labels,
                    blocks,
                    joined_line_counts,
                    chapter_origins,
                    bilingual_rows: _,
                    bilingual_chapters,
                    bilingual_mismatches,
                    bilingual_row_cleanup_reports: _,
                    bilingual_row_joined_line_counts: _,
                } = flow;
                let mut units = Vec::with_capacity(old_units.len());
                for u in old_units {
                    units.push(decode_unit(u, encoding)?);
                }
                // 🔴 Story 6.16, AD-39 — table-parse chạy NGAY TRONG bước giải mã: "table
                // parsing happens right after decode, inside the chain, and re-runs on every
                // encoding candidate". Chỉ `bilingual_delimiter.is_some()` (hình dạng
                // `PipelineShape::Bilingual`, ĐÚNG MỘT đơn vị) đi nhánh này.
                let bilingual_rows = match bilingual_source.take() {
                    Some(source) => {
                        let mut rows = match source {
                            BilingualSource::Delimited(delimiter) => {
                                let Some(Unit::Decoded(text)) = units.first() else {
                                    return Err(ImportError::InvalidPipelineOrder {
                                        detail: "buoc bang phai chay sau khi giai ma xong"
                                            .to_owned(),
                                    });
                                };
                                super::bilingual::parse_rows(text, delimiter).map_err(|issue| match issue {
                                    super::bilingual::BilingualParseIssue::UnterminatedQuotedField { row } => {
                                        ImportError::BilingualUnterminatedQuotedField { row }
                                    }
                                    super::bilingual::BilingualParseIssue::TooFewColumns { found } => {
                                        ImportError::BilingualTooFewColumns { found }
                                    }
                                    super::bilingual::BilingualParseIssue::UnexpectedTokenizerIssue { detail } => {
                                        ImportError::InvalidPipelineOrder { detail: format!("bilingual tokenizer: {detail}") }
                                    }
                                })?
                            }
                            BilingualSource::Rows(rows) => rows,
                        };
                        let found = super::bilingual::widest_row_column_count(&rows);
                        if found < 2 {
                            return Err(ImportError::BilingualTooFewColumns { found });
                        }
                        if bilingual_has_header && !rows.is_empty() {
                            rows.remove(0);
                        }
                        Some(rows)
                    }
                    None => None,
                };
                // **THÊM (Story 6.16b)** — kích thước gán NGAY khi `bilingual_rows` ổn định
                // (sau khi bỏ tiêu đề, nếu có) — hai bước sau (3, 4) chỉ GÁN vào các ô đã có
                // sẵn, không đẩy thêm phần tử.
                let (bilingual_row_cleanup_reports, bilingual_row_joined_line_counts) =
                    match &bilingual_rows {
                        Some(rows) => (vec![None; rows.len()], vec![None; rows.len()]),
                        None => (Vec::new(), Vec::new()),
                    };
                trace.push(step);
                Flow {
                    units,
                    segments,
                    already_chaptered,
                    is_files,
                    cleanup_reports,
                    chapter_titles,
                    labels,
                    blocks,
                    joined_line_counts,
                    chapter_origins,
                    bilingual_rows,
                    bilingual_chapters,
                    bilingual_mismatches,
                    bilingual_row_cleanup_reports,
                    bilingual_row_joined_line_counts,
                }
            }
            // 🔴 THÂN THẬT — Story 6.7 (bóc), Story 6.9 (mô hình khối + trạng thái sửa tay),
            // AD-39 bước 2. `extract_main_content == false` (đường tệp/dán tay — §Always spec
            // 6.7) GIỮ NGUYÊN thân rỗng như mọi story trước; chỉ `true` (đường URL) mới GỌI
            // XUỐNG `webimport::extract`, không viết lại nội tuyến (cùng luật "gọi xuống, đừng
            // chép lại" của bước 3/bước 4). `trace.push` Ở LẠI BÊN TRONG nhánh (AC6 spec 6.2,
            // doc-comment đầu tệp).
            //
            // 🔴 **SỬA 2026-09-07 (Story 6.9) — `extract` nay trả `Vec<Block>`, không `String`
            // phẳng.** Văn bản ghi xuống là kết quả GHÉP các khối ĐANG GIỮ (xem
            // [`join_kept_blocks`]) — "giữ" là `Block::machine_kept`, TRỪ khi
            // [`PipelineInput::block_overrides`] ghi đè cho ĐÚNG đơn vị ĐẦU TIÊN (`index ==
            // 0` — giới hạn "chỉ Chương đầu tiên", §Never spec 6.9; xem doc-comment trường
            // đó). Mô hình khối THÔ (chưa áp override) được giữ lại ở `Flow::blocks` để
            // `commands::project` dựng lại dây tầng 2 — CÙNG hàm [`effective_kept_for_blocks`]
            // áp override ở CẢ HAI nơi, để văn bản ghi xuống và dây hiển thị không lệch nhau.
            Step::ExtractMainContent => {
                if !extract_main_content {
                    trace.push(step);
                    flow
                } else {
                    let Flow {
                        units: old_units,
                        segments,
                        already_chaptered,
                        is_files,
                        cleanup_reports,
                        chapter_titles,
                        labels,
                        blocks: _,
                        joined_line_counts,
                        chapter_origins: _,
                        bilingual_rows,
                        bilingual_chapters,
                        bilingual_mismatches,
                        bilingual_row_cleanup_reports,
                        bilingual_row_joined_line_counts,
                    } = flow;
                    let mut units = Vec::with_capacity(old_units.len());
                    let mut blocks: Vec<Option<Vec<crate::core::webimport::Block>>> =
                        Vec::with_capacity(old_units.len());
                    let mut chapter_origins: Vec<Option<crate::core::webimport::ChapterOrigin>> =
                        Vec::with_capacity(old_units.len());
                    for (index, (u, label)) in old_units.into_iter().zip(labels.iter()).enumerate()
                    {
                        match u {
                            Unit::Decoded(html) => {
                                let page_blocks = crate::core::webimport::extract(&html, label)
                                    .map_err(|e| ImportError::WebImportItemFailed {
                                        url: label.clone(),
                                        reason:
                                            crate::core::webimport::WebImportItemFailureReason::ExtractionEmpty,
                                        detail: e.detail,
                                    })?;
                                // Chỉ đơn vị ĐẦU TIÊN đọc `block_overrides` — xem doc-comment
                                // `PipelineInput::block_overrides`.
                                let overrides_for_unit: &[Option<bool>] =
                                    if index == 0 { &block_overrides } else { &[] };
                                let effective_kept =
                                    effective_kept_for_blocks(&page_blocks, overrides_for_unit);
                                let joined = join_kept_blocks(&page_blocks, &effective_kept);
                                units.push(Unit::Decoded(joined));
                                blocks.push(Some(page_blocks));
                                // 🔴 THÊM 2026-09-10 (Story 6.15) — bóc xuất xứ NGAY tại đây,
                                // dùng ĐÚNG `label` (URL yêu cầu) mà bước bóc nội dung vừa
                                // dùng. `Extractor` không chạm mạng — xem doc-comment
                                // `core::webimport::chapter_origin`.
                                chapter_origins.push(Some(crate::core::webimport::extract_origin(
                                    &html, label,
                                )));
                            }
                            // Bất khả trên mọi thứ tự HỢP LỆ (bước 1 luôn đứng trước bước 2)
                            // — giữ nguyên là phòng thủ cho một thứ tự SAI, cùng khuôn các
                            // nhánh `Unit::Undecoded` khác trong hàm này.
                            other @ Unit::Undecoded { .. } => {
                                units.push(other);
                                blocks.push(None);
                                chapter_origins.push(None);
                            }
                        }
                    }
                    trace.push(step);
                    Flow {
                        units,
                        segments,
                        already_chaptered,
                        is_files,
                        cleanup_reports,
                        chapter_titles,
                        labels,
                        blocks,
                        joined_line_counts,
                        chapter_origins,
                        bilingual_rows,
                        bilingual_chapters,
                        bilingual_mismatches,
                        bilingual_row_cleanup_reports,
                        bilingual_row_joined_line_counts,
                    }
                }
            }
            // 🔴 THÂN THẬT — Story 6.5, FR124, AD-39 bước 3. GỌI `core::cleanup::apply`,
            // không viết lại nội tuyến (cùng luật "gọi xuống, đừng chép lại" mà bước 4 —
            // Story 6.4 — đã theo cho `normalize::normalize`). `trace.push` Ở LẠI BÊN TRONG
            // nhánh (AC6 spec 6.2, doc-comment đầu tệp).
            Step::CleanByRules => {
                let Flow {
                    units: old_units,
                    segments,
                    already_chaptered,
                    is_files,
                    cleanup_reports: _,
                    chapter_titles,
                    labels,
                    blocks,
                    joined_line_counts,
                    chapter_origins,
                    bilingual_rows,
                    bilingual_chapters,
                    bilingual_mismatches,
                    mut bilingual_row_cleanup_reports,
                    bilingual_row_joined_line_counts,
                } = flow;
                let mut units = Vec::with_capacity(old_units.len());
                let mut cleanup_reports = Vec::with_capacity(old_units.len());
                for u in old_units {
                    match u {
                        Unit::Decoded(text) => {
                            let cleaned = crate::core::cleanup::apply(&text, &cleanup_rules)
                                .map_err(|e| ImportError::InvalidCleanupPattern {
                                    detail: e.to_string(),
                                })?;
                            cleanup_reports.push(Some(crate::core::cleanup::CleanupReport {
                                matches: cleaned.matches,
                                per_rule_counts: cleaned.per_rule_counts,
                            }));
                            units.push(Unit::Decoded(cleaned.text));
                        }
                        // `Unit::Undecoded` ở bước này là BẤT KHẢ trên mọi thứ tự HỢP LỆ
                        // (bước 1 luôn đứng trước bước 3) — giữ nguyên là phòng thủ cho một
                        // thứ tự SAI, cùng khuôn `NormalizeParagraphsAndWhitespace` ngay dưới.
                        other @ Unit::Undecoded { .. } => {
                            cleanup_reports.push(None);
                            units.push(other);
                        }
                    }
                }
                // 🔴 Story 6.16, §Always — "Cleanup and normalize run per cell, both
                // columns, never across rows." CHỈ hai cột đã chọn (nguồn/đích) được chạm —
                // một cột khác chưa từng được chọn không đi tới đâu cả, giữ nguyên đúng như
                // đọc từ đĩa.
                //
                // 🔴 **THÊM (Story 6.16b)** — báo cáo của MỖI hàng (`bilingual_row_cleanup_reports[i]`)
                // được GÁN ngay tại đây, KHÔNG còn vứt (§Always spec 6.16b, Decision 2: "summed
                // over both columns" — `per_rule_counts` của cả hai ô CỘNG DỒN vào một báo cáo).
                // `None` ⇔ hàng đó THIẾU ÍT NHẤT MỘT trong hai cột đã chọn (hàng cụt cột) —
                // tổng "cả hai cột" không thể tự xưng đầy đủ khi một nửa của nó không tồn tại
                // để mà đo (§tầng ② doc-comment `core::segment::review`); ô nào CÓ mặt vẫn được
                // làm sạch bình thường (không đổi byte ghi xuống lúc xác nhận), chỉ KHÔNG được
                // tính vào tổng của hàng. KHÁC `Some(report)` với `per_rule_counts` rỗng (đo
                // được TRỌN, không luật nào khớp).
                let bilingual_rows = match bilingual_rows {
                    Some(mut rows) => {
                        for (i, row) in rows.iter_mut().enumerate() {
                            let both_present = row.cells.get(bilingual_source_column).is_some()
                                && row.cells.get(bilingual_target_column).is_some();
                            let mut merged: Option<crate::core::cleanup::CleanupReport> = None;
                            for &col in &[bilingual_source_column, bilingual_target_column] {
                                if let Some(cell) = row.cells.get_mut(col) {
                                    let cleaned = crate::core::cleanup::apply(cell, &cleanup_rules)
                                        .map_err(|e| ImportError::InvalidCleanupPattern {
                                            detail: e.to_string(),
                                        })?;
                                    let report = merged.get_or_insert_with(|| {
                                        crate::core::cleanup::CleanupReport {
                                            matches: Vec::new(),
                                            per_rule_counts: std::collections::BTreeMap::new(),
                                        }
                                    });
                                    for (key, count) in cleaned.per_rule_counts {
                                        *report.per_rule_counts.entry(key).or_insert(0) += count;
                                    }
                                    *cell = cleaned.text;
                                }
                            }
                            bilingual_row_cleanup_reports[i] =
                                if both_present { merged } else { None };
                        }
                        Some(rows)
                    }
                    None => None,
                };
                trace.push(step);
                Flow {
                    units,
                    segments,
                    already_chaptered,
                    is_files,
                    cleanup_reports,
                    chapter_titles,
                    labels,
                    blocks,
                    joined_line_counts,
                    chapter_origins,
                    bilingual_rows,
                    bilingual_chapters,
                    bilingual_mismatches,
                    bilingual_row_cleanup_reports,
                    bilingual_row_joined_line_counts,
                }
            }
            // 🔴 THÂN THẬT — Story 6.4, FR124/FR125, AD-39 bước 4. GỌI `normalize::normalize`,
            // không viết lại nội tuyến (Task list spec 6.4) — mọi luật (bảng kết câu, bảng
            // nối theo ngôn ngữ) sống ở `split.rs`/`regroup.rs`, module này chỉ GỌI chúng.
            // `trace.push` Ở LẠI BÊN TRONG nhánh (AC6 spec 6.2, doc-comment đầu tệp) —
            // KHÔNG gộp vào một `trace.push` chung sau vòng lặp.
            //
            // 🔴 **SỬA 2026-09-08 (Story 6.10) — `joined_lines` KHÔNG còn bị VỨT.** Bản trước
            // chỉ giữ `.text` của [`normalize::Normalized`], ném thẳng `.joined_lines` — số
            // FR125 đã tính RỒI trên chính TOÀN VĂN từng đơn vị, tại đúng chỗ này. Nay số đó
            // được GÁN vào `Flow::joined_line_counts` cùng INDEX — xem doc-comment trường đó
            // cho lý do đây là con số THẬT trên [`PipelineShape::Chapters`] nhưng KHÔNG quy về
            // được Chương nào trên `Blob` (bị [`split_chapters_step`] reset về `None` ngay sau).
            Step::NormalizeParagraphsAndWhitespace => {
                let Flow {
                    units: old_units,
                    segments,
                    already_chaptered,
                    is_files,
                    cleanup_reports,
                    chapter_titles,
                    labels,
                    blocks,
                    joined_line_counts: _,
                    chapter_origins,
                    bilingual_rows,
                    bilingual_chapters,
                    bilingual_mismatches,
                    bilingual_row_cleanup_reports,
                    mut bilingual_row_joined_line_counts,
                } = flow;
                let mut units = Vec::with_capacity(old_units.len());
                let mut joined_line_counts = Vec::with_capacity(old_units.len());
                for u in old_units {
                    match u {
                        Unit::Decoded(text) => {
                            let normalized = normalize::normalize(&text, &source_lang);
                            joined_line_counts.push(Some(normalized.joined_lines));
                            units.push(Unit::Decoded(normalized.text));
                        }
                        // `Unit::Undecoded` ở bước này là BẤT KHẢ trên mọi thứ tự HỢP LỆ
                        // (`validate_order` đã kiểm — bước 1 luôn đứng trước bước 4). Giữ
                        // nguyên là phòng thủ cho một thứ tự SAI (đối chứng AD-39 đặt bước
                        // này TRƯỚC giải mã): `normalize` cần `&str`, không có nghĩa gì để
                        // chạy nó trên byte thô — cùng khuôn `split_segments_step` ngay
                        // dưới, cũng bỏ qua `Unit::Undecoded` vì cùng lý do. `None` ở đây là
                        // "không đo được", đúng nghĩa `Flow::joined_line_counts`.
                        other @ Unit::Undecoded { .. } => {
                            joined_line_counts.push(None);
                            units.push(other);
                        }
                    }
                }
                // Story 6.16, §Always — cùng luật `Step::CleanByRules`: CHỈ hai cột đã chọn,
                // KHÔNG BAO GIỜ xuyên hàng (mỗi ô chuẩn hoá ĐỘC LẬP). Cột đích chuẩn hoá theo
                // ngôn ngữ đích CỐ ĐỊNH (`prd.md:18`), không theo `source_lang`.
                //
                // 🔴 **THÊM (Story 6.16b)** — `bilingual_row_joined_line_counts[i]` được GÁN
                // ngay tại đây, cùng luật `bilingual_row_cleanup_reports` ở bước 3: cộng dồn
                // `joined_lines` của HAI cột (Decision 2). `None` ⇔ hàng đó THIẾU ÍT NHẤT MỘT
                // trong hai cột đã chọn — cùng lý lẽ bước 3, không mặc định hoá nửa thiếu
                // thành 0.
                let keep_lines = bilingual_unit == BilingualUnit::Paragraph;
                let bilingual_rows = bilingual_rows.map(|mut rows| {
                    for (i, row) in rows.iter_mut().enumerate() {
                        let both_present = row.cells.get(bilingual_source_column).is_some()
                            && row.cells.get(bilingual_target_column).is_some();
                        let mut total = 0usize;
                        if let Some(cell) = row.cells.get_mut(bilingual_source_column) {
                            let normalized = if keep_lines {
                                normalize::normalize_keeping_lines(cell, &source_lang)
                            } else {
                                normalize::normalize(cell, &source_lang)
                            };
                            total += normalized.joined_lines;
                            *cell = normalized.text;
                        }
                        if let Some(cell) = row.cells.get_mut(bilingual_target_column) {
                            let normalized = if keep_lines {
                                normalize::normalize_keeping_lines(
                                    cell,
                                    crate::core::dict::NATIVE_LANG,
                                )
                            } else {
                                normalize::normalize(cell, crate::core::dict::NATIVE_LANG)
                            };
                            total += normalized.joined_lines;
                            *cell = normalized.text;
                        }
                        bilingual_row_joined_line_counts[i] =
                            if both_present { Some(total) } else { None };
                    }
                    rows
                });
                trace.push(step);
                Flow {
                    units,
                    segments,
                    already_chaptered,
                    is_files,
                    cleanup_reports,
                    chapter_titles,
                    labels,
                    blocks,
                    joined_line_counts,
                    chapter_origins,
                    bilingual_rows,
                    bilingual_chapters,
                    bilingual_mismatches,
                    bilingual_row_cleanup_reports,
                    bilingual_row_joined_line_counts,
                }
            }
            Step::SplitChapters => {
                let next =
                    split_chapters_step(flow, chapter_pattern.as_ref(), bilingual_source_column)?;
                trace.push(step);
                next
            }
            Step::Preview => {
                trace.push(step);
                flow
            }
            Step::SplitSegments => {
                let (next, skipped_target_sentence_count) = split_segments_step(
                    flow,
                    &source_lang,
                    &cleanup_rules,
                    &block_overrides,
                    bilingual_source_column,
                    bilingual_target_column,
                    &bilingual_regroupings,
                    bilingual_mismatched_rows,
                    bilingual_unit,
                )?;
                bilingual_skipped_target_sentence_count = skipped_target_sentence_count;
                trace.push(step);
                next
            }
        };
    }

    // 🔴 Story 6.16 — hình dạng `PipelineShape::Bilingual` lắp `ImportedChapter` từ
    // `bilingual_chapters`, KHÔNG từ `units` (đó vẫn là placeholder của đơn vị ban đầu, xem
    // doc-comment `Flow::bilingual_rows`). `chapter.source_text` là các cột nguồn của mọi
    // hàng nối bằng `\n` — cùng cách đường `Blob` giữ nguyên dòng tiêu đề bên trong văn bản
    // đã lưu.
    if let Some(groups) = flow.bilingual_chapters {
        let bilingual_row_count: usize = groups.iter().map(|g| g.rows.len()).sum();
        let bilingual_preview_rows: Vec<BilingualPreviewRow> = groups
            .iter()
            .flat_map(|g| g.preview_rows.iter().cloned())
            .collect();
        let bilingual_sample_rows: Vec<Vec<String>> = groups
            .first()
            .map(|g| {
                g.rows
                    .iter()
                    .take(BILINGUAL_SAMPLE_ROW_CAP)
                    .map(|r| r.cells.clone())
                    .collect()
            })
            .unwrap_or_default();
        let chapters: Vec<ImportedChapter> = groups
            .into_iter()
            .map(|group| {
                let source_text = group
                    .rows
                    .iter()
                    .map(|r| {
                        r.cells
                            .get(bilingual_source_column)
                            .map(String::as_str)
                            .unwrap_or("")
                    })
                    .collect::<Vec<&str>>()
                    .join("\n");
                ImportedChapter {
                    source_text,
                    segments: Vec::new(),
                    // 🔴 **SỬA (Story 6.16b)** — không còn hằng `None`. Hai tín hiệu này giờ
                    // ĐÃ ĐO qua `Step::CleanByRules`/`Step::NormalizeParagraphsAndWhitespace`
                    // (cộng dồn theo hàng ở `Flow::bilingual_row_*`) rồi gộp theo nhóm ở
                    // `split_bilingual_chapters` — xem doc-comment `BilingualChapterGroup`.
                    cleanup_report: group.cleanup_report,
                    title: group.title,
                    blocks: None,
                    joined_line_count: group.joined_line_count,
                    chapter_origin: None,
                    bilingual_segments: Some(group.segments),
                    // Đường song ngữ mang ĐÚNG MỘT đơn vị đầu vào (`PipelineShape::Bilingual`)
                    // — không có khái niệm "tệp nào trong N tệp" để mà hiện, cùng lý do
                    // `chapter_origin`/`blocks` cũng `None` ở nhánh này.
                    source_file: None,
                }
            })
            .collect();
        return Ok(PipelineOutput {
            chapters,
            trace,
            bilingual_mismatches: flow.bilingual_mismatches,
            bilingual_row_count,
            bilingual_sample_rows,
            bilingual_skipped_target_sentence_count,
            bilingual_preview_rows,
        });
    }

    // 🔴 SỬA 2026-09-16 (phản biện) — `is_files` chốt NGAY ĐÂY, TRƯỚC khi `flow.units`/`labels`
    // bị tiêu thụ, vì `ImportedChapter::source_file` chỉ được phép có giá trị trên hình dạng
    // `Files` (xem lý do dưới). Bắt trước đây, không đọc `flow.is_files` sau vòng lặp: `flow`
    // đã bị `.units.into_iter()` di chuyển từng phần từ dòng ngay dưới.
    let is_files = flow.is_files;
    let chapters: Vec<ImportedChapter> = flow
        .units
        .into_iter()
        .zip(flow.segments)
        .zip(flow.cleanup_reports)
        .zip(flow.chapter_titles)
        .zip(flow.blocks)
        .zip(flow.joined_line_counts)
        .zip(flow.chapter_origins)
        // **THÊM 2026-09-15 (Story 6.6b)** — `labels` chảy vào kết quả CÔNG KHAI lần đầu tiên
        // ở đây: `ImportedChapter::source_file` là chỗ DUY NHẤT `Flow::labels` còn sống sau
        // khi bước 7 chạy xong.
        //
        // 🔴 **SỬA 2026-09-16 (phản biện) — `label` không rỗng KHÔNG đủ để suy ra `Files`.**
        // Bản trước chỉ hỏi `label.is_empty()`, nhưng `Blob(ChapterInput::RawBytes{label,..})`
        // (đường tệp ĐƠN — `.txt`/`.md` KHÔNG qua mẫu phân tách) và `Chapters` (đường URL) đều
        // giữ một `label` THẬT KHÔNG rỗng (đường dẫn tuyệt đối/URL) — đo được: `run_import`
        // trên `Blob(RawBytes{label: "/Users/…/chuong-001.txt"})` không mẫu từng trả
        // `source_file: Some("/Users/…/chuong-001.txt")`, và trên `Chapters` từng trả
        // `Some("https://example.com/…")` — hai đường mà story này PHẢI để nguyên (§Always:
        // "N=1 unchanged"; đường URL không thuộc phạm vi story). Gán CÙNG dòng còn cho ra một
        // Chương KHÔNG NHẤT QUÁN với chính nó: `Blob` KHÔNG mẫu trả `Some(label)`, `Blob` CÓ
        // mẫu (đi qua nhánh `split_chapters_step` xoá nhãn về `""`, xem đó) trả `None` — hai
        // trạng thái của CÙNG một đường nhập tệp đơn. Đúng nguồn sự thật duy nhất là HÌNH DẠNG
        // (`is_files`, chốt Ở TRÊN), không phải "nhãn có rỗng hay không" — cùng luật
        // `Flow::already_chaptered` đã theo (rẽ theo hình dạng khai báo, không suy từ dữ liệu
        // quan sát được).
        .zip(flow.labels)
        .map(
            |(
                ((((((u, s), cleanup_report), title), blocks), joined_line_count), chapter_origin),
                label,
            )|
             -> Result<ImportedChapter, ImportError> {
                let source_text = match u {
                    Unit::Decoded(t) => t,
                    // 🔴 KHÔNG THỂ xảy ra sau `validate_order`: `DecodeEncoding` xuất hiện ĐÚNG
                    // một lần trong mọi thứ tự hợp lệ, và nó giải mã MỌI đơn vị đang có tại thời
                    // điểm nó chạy; không bước nào sau đó tạo lại một `Unit::Undecoded` từ một
                    // `Unit::Decoded`. Dù vậy, đây là chỗ DỰNG KẾT QUẢ cuối cùng — một byte thô
                    // lọt tới đây phải là một TỪ CHỐI tường minh (vòng rà đối kháng 2026-09-04:
                    // bản trước dùng `String::from_utf8_lossy`, ghi `U+FFFD` vào văn bản TRONG
                    // IM LẶNG — đúng lớp lỗi "rỗng/hỏng ngầm" mà AGENTS.md gọi tên là trung tâm
                    // của dự án), không phải một lượt thay ký tự.
                    Unit::Undecoded { label, .. } => {
                        return Err(ImportError::UndecodableBytes {
                            path: label,
                            encoding: encoding.name().to_owned(),
                        });
                    }
                };
                Ok(ImportedChapter {
                    source_text,
                    segments: s.unwrap_or_default(),
                    cleanup_report,
                    title,
                    blocks,
                    joined_line_count,
                    chapter_origin,
                    bilingual_segments: None,
                    source_file: if is_files && !label.is_empty() {
                        Some(label)
                    } else {
                        None
                    },
                })
            },
        )
        .collect::<Result<Vec<_>, ImportError>>()?;

    Ok(PipelineOutput {
        chapters,
        trace,
        bilingual_mismatches: Vec::new(),
        bilingual_row_count: 0,
        bilingual_sample_rows: Vec::new(),
        bilingual_skipped_target_sentence_count: 0,
        bilingual_preview_rows: Vec::new(),
    })
}

/// Đường SẢN PHẨM — uỷ quyền cho [`run_import_with_order`] với [`PIPELINE_ORDER`]. Chỗ gọi
/// sản phẩm DUY NHẤT: `commands::project::create_work`
/// (`segment_pipeline_boundary.rs::run_import_is_the_one_product_call_site`).
pub fn run_import(input: PipelineInput) -> Result<PipelineOutput, ImportError> {
    run_import_with_order(&PIPELINE_ORDER, input)
}

// ═════════════════════════════════════════════════════════════════════════════════
// Bước 1 — giải mã bảng mã ĐÃ KHAI, cộng strip BOM
// ═════════════════════════════════════════════════════════════════════════════════

/// Bước 1. `Unit::Decoded` đi qua CHỈ với [`strip_bom`] — vế TRANSCODE bỏ qua cho hình dạng
/// đã-là-văn-bản (`.docx`, dán tay), đúng bảng hình dạng AD-39; strip BOM vẫn chạy đều cho
/// CẢ hai hình dạng vì nó là một chuẩn hoá vô hại và Story 1.15 đã luôn chạy nó cho CẢ đường
/// dán tay lẫn đường đọc tệp — giữ nguyên hành vi đó là điều kiện của §Always ("hành vi sản
/// phẩm không đổi"). ⚠️ Nhánh này không có ca hồi quy riêng cho tới vòng rà đối kháng
/// 2026-09-04 — `project_contract.rs::a_pasted_leading_bom_is_stripped_too` đóng chỗ hở đó.
///
/// `Unit::Undecoded`: **hai đường**, tuỳ bảng mã.
///
/// - `encoding == UTF_8` (ĐƯỜNG SẢN PHẨM, Never clause của spec 6.2) → `String::from_utf8`,
///   TÁI DÙNG chính bộ đệm của `bytes` — **0 memcpy**. Nghiêm y hệt
///   `decode_without_bom_handling_and_without_replacement` (đo dưới đây), nhưng không trả
///   một `Cow::Borrowed` rồi `.into_owned()` COPY TRỌN bộ đệm trong khi bản gốc còn sống —
///   vòng rà đối kháng 2026-09-04 đo ra bản trước làm đúng việc đó, đỉnh bộ nhớ ~2× ở trần
///   `MAX_IMPORT_BYTES` cộng một memcpy đầy, trên CHÍNH đường chạy cho MỌI tệp sản phẩm.
/// - Bảng mã KHÁC UTF-8 (chỉ `tests/**` khai — dựng đối chứng AD-39) →
///   [`encoding_rs::Encoding::decode_without_bom_handling_and_without_replacement`], KHÔNG
///   phải `decode_without_bom_handling` (bản `_lossy`): Quyết định #6 cũ của Story 1.15 đòi
///   TỪ CHỐI tường minh byte không hợp lệ với bảng mã đã khai, không thay thế bằng `U+FFFD`
///   (Bẫy 8 kế thừa từ `import.rs` cũ). Transcode giữa hai bảng mã khác nhau không có đường
///   0-chép nào để mà tối ưu, nên đây đúng là công cụ, không phải một đánh đổi.
fn decode_unit(unit: Unit, encoding: &'static encoding_rs::Encoding) -> Result<Unit, ImportError> {
    match unit {
        Unit::Decoded(t) => Ok(Unit::Decoded(strip_bom(t))),
        Unit::Undecoded { bytes, label } => {
            let text = if encoding == encoding_rs::UTF_8 {
                String::from_utf8(bytes).map_err(|_| ImportError::UndecodableBytes {
                    path: label,
                    encoding: encoding.name().to_owned(),
                })?
            } else {
                encoding
                    .decode_without_bom_handling_and_without_replacement(&bytes)
                    .ok_or_else(|| ImportError::UndecodableBytes {
                        path: label,
                        encoding: encoding.name().to_owned(),
                    })?
                    .into_owned()
            };
            Ok(Unit::Decoded(strip_bom(text)))
        }
    }
}

/// Cắt dấu thứ tự byte (`U+FEFF`) ở **đầu** chuỗi, nếu có.
///
/// 🔵 **CHUYỂN 2026-09-04 (Story 6.2) — hàm này SỐNG Ở ĐÂY, không còn ở `core::segment::import`.**
/// Doc-comment gốc (`import.rs` cũ, Story 1.15) giải thích đầy đủ LÝ DO nó là một bước GIẢI
/// MÃ chứ không phải một bước CHUẨN HOÁ của Epic 6 — lý lẽ đó không đổi, chỉ chỗ Ở của hàm
/// đổi, đúng khuôn "bước giải mã và strip BOM chuyển vào chuỗi" của spec 6.2 (Task 3).
///
/// BOM là một tạo tác của phép mã hoá, không phải một đặc điểm của văn bản — mọi bộ giải mã
/// UTF-8 nghiêm túc đều nuốt nó, và cắt nó hoàn tất đúng bước mà Quyết định #6 (Story 1.15)
/// đã giao: giải mã, không đoán bảng mã. `EF BB BF` là UTF-8 HỢP LỆ nên nó đi lọt một phép
/// giải mã nghiêm mà không cổng nào kêu; AD-4 đóng băng ranh giới segment tính MỘT LẦN lúc
/// nhập, nên một `U+FEFF` nằm lại sẽ trở thành ký tự đầu của segment #1 VĨNH VIỄN.
///
/// CRLF thì NGƯỢC LẠI và cố ý KHÔNG đụng ở đây — xuống dòng LÀ chuẩn hoá văn bản thật
/// (FR124/125), khác TẦNG với BOM. 🔵 **SỬA 2026-09-04 (Story 6.4)** — "Epic 6" ở câu trên
/// từng là một lời hẹn tương lai; nay là một chỗ CỤ THỂ: bước 4 của chuỗi AD-39
/// (`Step::NormalizeParagraphsAndWhitespace`, [`normalize::normalize`], ĐỨNG SAU bước NÀY).
/// Chỉ cắt ở ĐẦU: một `U+FEFF` ở giữa văn bản là zero-width no-break space, một ký tự thật
/// của nội dung.
fn strip_bom(raw: String) -> String {
    match raw.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_owned(),
        None => raw,
    }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Bước 2 (tiếp) — Story 6.9: áp `block_overrides` rồi GHÉP văn bản từ khối ĐANG GIỮ
// ═════════════════════════════════════════════════════════════════════════════════

/// Trạng thái giữ HIỆU LỰC của từng khối trong `blocks` — `overrides[i]` thắng
/// `blocks[i].machine_kept` khi có mặt (`Some`), đúng thứ tự index; `overrides` ngắn hơn
/// `blocks` (kể cả rỗng — trường hợp phổ biến, "chưa ai sửa gì") là hợp lệ, phần còn lại dùng
/// nguyên `machine_kept`. **Hàm thuần, dùng CHUNG** bởi [`join_kept_blocks`] (bước ghép văn
/// bản, ở trên) VÀ `commands::project` (dựng dây tầng 2 hiển thị cho người dùng) — hai nơi đọc
/// override phải thấy CÙNG MỘT kết quả, nếu không màn hình sẽ hiện một trạng thái mà văn bản
/// ghi xuống không khớp.
pub fn effective_kept_for_blocks(blocks: &[Block], overrides: &[Option<bool>]) -> Vec<bool> {
    blocks
        .iter()
        .enumerate()
        .map(|(i, b)| {
            overrides
                .get(i)
                .copied()
                .flatten()
                .unwrap_or(b.machine_kept)
        })
        .collect()
}

/// Ghép văn bản từ các khối ĐANG GIỮ (`effective_kept[i] == true`), theo ĐÚNG thứ tự tài
/// liệu — bỏ qua `BlockBody::Image` (không có "chữ" để ghép) và mọi thân rỗng.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// KHUÔN NỐI — chính xác khi KHÔNG override (AC "trùng đúng Story 6.7"), best-effort khi CÓ
/// ─────────────────────────────────────────────────────────────────────────────
/// Hai khối liền nhau trong đầu ra chỉ được nối bằng `Block::exact_gap_before` (khoảng trắng
/// GỐC, byte-for-byte từ `text_content`) khi chúng CŨNG là một cặp `machine_kept` LIỀN KỀ
/// TRONG DÃY GỐC (không khối `machine_kept` nào khác đứng giữa chúng theo INDEX TUYỆT ĐỐI) —
/// đây là điều kiện DUY NHẤT khiến `exact_gap_before` có nghĩa (xem doc-comment trường đó ở
/// `extractor.rs`). Khi không ai sửa gì, MỌI cặp liền kề trong đầu ra đều thoả điều kiện này
/// theo cấu trúc (`effective_kept == machine_kept`), nên phép ghép tái tạo lại ĐÚNG TỪNG BYTE
/// `text_content` mà [`crate::core::webimport::extract`] đã đọc. Khi người dùng đã bấm
/// `Space`/`[`/`]` làm lệch cặp liền kề đó (loại một khối gốc đứng giữa, hoặc thêm một khối
/// gốc bị loại vào giữa), không còn khoảng trắng GỐC nào để mà đọc — dùng khuôn nối DỰ PHÒNG
/// (`Block::is_list_item`: một dòng đơn cho `<li>`, hai dòng cho mọi khối khác, đúng luật
/// `elem_require_linebreak`/`li` của `dom_query::node::text_formatting::format_text` mà
/// `TextMode::Formatted` dùng — xem doc-comment đầu `extractor.rs`). AC vòng rà chỉ đòi băng
/// qua đúng CA KHÔNG OVERRIDE; ca CÓ OVERRIDE chỉ cần Rust là nơi DUY NHẤT ghép (AD-1) và tự
/// nhất quán giữa xem trước và đĩa (AC "trùng từng byte" — cả hai gọi ĐÚNG hàm này).
pub fn join_kept_blocks(blocks: &[Block], effective_kept: &[bool]) -> String {
    join_kept_blocks_with_ranges(blocks, effective_kept).0
}

/// Also returns each block's half-open code-point range in the joined text; `None` for a block
/// that contributes no text. Separators belong to no block.
pub fn join_kept_blocks_with_ranges(
    blocks: &[Block],
    effective_kept: &[bool],
) -> (String, Vec<Option<(usize, usize)>>) {
    let mut out = String::new();
    let mut out_chars = 0usize;
    let mut ranges: Vec<Option<(usize, usize)>> = vec![None; blocks.len()];
    let mut last_machine_kept_idx: Option<usize> = None;
    let mut last_emitted_idx: Option<usize> = None;

    for (i, b) in blocks.iter().enumerate() {
        let text: Option<&str> = match &b.body {
            BlockBody::Paragraph(t) | BlockBody::Caption(t) => Some(t.as_str()),
            BlockBody::Image { .. } => None,
        };
        let is_kept = effective_kept.get(i).copied().unwrap_or(b.machine_kept);

        if is_kept
            && let Some(t) = text
            && !t.is_empty()
        {
            if let Some(prev) = last_emitted_idx {
                let exact_pair_is_original_neighbors =
                    b.machine_kept && last_machine_kept_idx == Some(prev);
                let gap: &str = if exact_pair_is_original_neighbors {
                    &b.exact_gap_before
                } else if blocks[prev].is_list_item {
                    "\n"
                } else {
                    "\n\n"
                };
                out.push_str(gap);
                out_chars += gap.chars().count();
            }
            let start = out_chars;
            out.push_str(t);
            out_chars += t.chars().count();
            ranges[i] = Some((start, out_chars));
            last_emitted_idx = Some(i);
        }

        if b.machine_kept && text.is_some() {
            last_machine_kept_idx = Some(i);
        }
    }

    (out, ranges)
}

// ═════════════════════════════════════════════════════════════════════════════════
// Bước 5 — tách Chương theo mẫu phân tách
// ═════════════════════════════════════════════════════════════════════════════════

/// Bước 5.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔵 **SỬA 2026-09-05 (Story 6.6) — mẫu người dùng cấu hình được, tách theo VỊ TRÍ.**
/// ─────────────────────────────────────────────────────────────────────────────
/// Trước story này bước 5 chỉ là một cơ chế tối thiểu (so khớp chuỗi con literal qua
/// `str::split`, KHÔNG cấu hình được bởi người dùng) — đủ để chứng minh THỨ TỰ có ý nghĩa
/// thật (AC5 spec 6.2), không hơn. Từ story này [`PipelineInput::chapter_pattern`] mang một
/// [`ChapterPattern`] THẬT (literal HOẶC regex), và nhánh `Unit::Decoded` tách theo **VỊ TRÍ
/// KHỚP** — Chương thứ *i* là dải nửa-mở `[start_i, start_{i+1})` — thay vì `str::split`:
/// `split` XOÁ dấu phân tách khỏi mọi mảnh, nên một mẫu TIÊU ĐỀ cấu hình được sẽ cho ra N
/// Chương mà KHÔNG Chương nào còn tiêu đề — khuyết tật ngữ nghĩa mà §Design Notes spec 6.6
/// "Vì sao tách theo VỊ TRÍ" gọi tên. Dòng khớp ở lại NGUYÊN VẸN ở ĐẦU Chương mới, và
/// [`title_line_of`] đọc `title` từ chính dòng đó.
///
/// Văn bản TRƯỚC khớp đầu tiên (lời tựa, mục lục) LUÔN LUÔN giữ làm Chương `ord = 1` với
/// `title = None` — KHÔNG BAO GIỜ bị vứt (§Always spec 6.6: mất byte im lặng bị cấm).
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 CHỖ TRIỆU CHỨNG AD-39 SỐNG — nhánh `Unit::Undecoded`, GIỮ NGUYÊN literal-byte thuần
/// ─────────────────────────────────────────────────────────────────────────────
/// Khi bước này chạy TRƯỚC [`Step::DecodeEncoding`] (một thứ tự SAI), đơn vị đang chảy vẫn
/// là byte thô theo bảng mã đã khai (ví dụ GBK). Với mẫu `Literal`, mẫu phân tách là một
/// `&str` Rust — bao giờ cũng là byte UTF-8; tìm CHUỖI BYTE UTF-8 của mẫu bên trong byte GBK:
/// byte GBK của một chữ Hán không trùng byte UTF-8 của CHÍNH chữ đó (hai bảng mã khác nhau ở
/// tầng byte), nên phép tìm trả 0 khớp một cách TỰ NHIÊN — không ép, không bắt lỗi giả. Kết
/// quả: một mảnh DUY NHẤT, y hệt input, KHÔNG NÉM LỖI NÀO — đúng câu spine `:470`. Với mẫu
/// `Regex`, một regex engine trên `&[u8]` CÓ THỂ khớp được ở đây (nó không biết gì về bảng
/// mã) và sẽ PHÁ đúng cặp đối chứng AD-39 — vì vậy nhánh này KHÔNG bao giờ biên dịch/chạy một
/// regex trên byte thô: mẫu `Regex` gặp `Unit::Undecoded` LUÔN cho 0 khớp, cùng ngữ nghĩa với
/// `Literal` không khớp (§Always spec 6.6). Nếu bước này chạy SAU khi đã giải mã đúng, mẫu
/// khớp trên văn bản đã giải mã đúng và tách ra nhiều Chương thật — khác biệt QUAN SÁT ĐƯỢC
/// đó là đối chứng cho AC5 (spine `:498`, §Design Notes spec 6.2).
///
/// Chỉ chạm hình dạng [`PipelineShape::Blob`] — rẽ theo [`Flow::already_chaptered`] (HÌNH
/// DẠNG khai báo), KHÔNG suy từ `units.len()` (vòng rà đối kháng 2026-09-04: một
/// [`PipelineShape::Chapters`] với ĐÚNG MỘT phần tử có cùng độ dài quan sát được với một
/// `Blob` chưa tách, nhưng phải BỎ QUA — đúng bảng hình dạng AD-39, spine `:486-491`).
fn split_chapters_step(
    mut flow: Flow,
    pattern: Option<&ChapterPattern>,
    bilingual_source_column: usize,
) -> Result<Flow, ImportError> {
    // 🔴 Story 6.16 — hình dạng `PipelineShape::Bilingual` nhóm HÀNG, không cắt VỊ TRÍ trên
    // văn bản (§Always: "Pattern is tested against each row's source cell"). Nhánh này thay
    // THẾ HOÀN TOÀN logic bên dưới cho hình dạng đó — `flow.units`/`flow.already_chaptered`
    // vẫn là placeholder của MỘT đơn vị ban đầu, không đọc nữa từ đây trở đi.
    if let Some(rows) = flow.bilingual_rows.take() {
        let row_cleanup_reports = std::mem::take(&mut flow.bilingual_row_cleanup_reports);
        let row_joined_line_counts = std::mem::take(&mut flow.bilingual_row_joined_line_counts);
        flow.bilingual_chapters = Some(split_bilingual_chapters(
            rows,
            row_cleanup_reports,
            row_joined_line_counts,
            pattern,
            bilingual_source_column,
        )?);
        return Ok(flow);
    }

    if flow.already_chaptered {
        return Ok(flow);
    }

    // **THÊM 2026-09-15 (Story 6.6b)** — hình dạng `PipelineShape::Files` (N > 1 tệp) tách
    // TỪNG đơn vị RIÊNG, khác nhánh `Blob` ngay dưới (ĐÚNG MỘT đơn vị, gộp cả tài liệu làm
    // một). Nhánh này thay THẾ HOÀN TOÀN logic bên dưới cho hình dạng đó — kể cả khi `pattern
    // == None` (nhánh `Blob` return sớm ở dưới khi không có mẫu; `Files` vẫn phải chạy để gán
    // `title` bằng dòng đầu cho mỗi tệp, §Decisions spec 6.6b).
    if flow.is_files {
        return split_chapters_step_files(flow, pattern);
    }

    let Some(pattern) = pattern else {
        return Ok(flow);
    };
    // `extract_main_content = true` chỉ đi cùng `PipelineShape::Chapters` (đã chia Chương,
    // return sớm ở nhánh `already_chaptered` ngay trên) — nhánh này không bao giờ chạm
    // `labels` mang URL thật trên đường sản phẩm; xử SỚM để phần bên dưới không cần bận
    // tâm giữ nhãn cho một phần tử duy nhất trước khi tách.

    // Bất biến: hình dạng `Blob` khởi tạo ĐÚNG MỘT đơn vị, và không bước nào TRƯỚC bước này
    // (trong bất kỳ hoán vị HỢP LỆ nào — `validate_order` đã kiểm ở đầu
    // `run_import_with_order`) làm tăng số đơn vị. `Vec::pop` không panic trên Vec rỗng (trả
    // `None`) — an toàn hơn `.into_iter().next().expect(..)` của bản trước (vòng rà đối
    // kháng 2026-09-04, item 4: panic trên đường ghi/tính pipeline không có kiểu).
    let Some(unit) = flow.units.pop() else {
        return Ok(flow); // rỗng bất thường — không có gì để tách, giữ nguyên trạng thái rỗng
    };

    let pieces: Vec<(Unit, Option<String>)> = match unit {
        Unit::Decoded(text) => split_on_positions(&text, pattern)?,
        Unit::Undecoded { bytes, label } => match pattern.kind {
            // Nhánh AD-39 — GIỮ NGUYÊN literal-byte thuần, không đụng tới (§Always spec 6.6).
            super::chapterpattern::ChapterPatternKind::Literal => {
                split_on_literal_bytes(&bytes, pattern.pattern.as_bytes())
                    .into_iter()
                    .map(|b| {
                        (
                            Unit::Undecoded {
                                bytes: b.to_vec(),
                                label: label.clone(),
                            },
                            None,
                        )
                    })
                    .collect()
            }
            // Regex trên byte CHƯA giải mã luôn 0 khớp — không biên dịch/chạy gì cả, cùng
            // ngữ nghĩa AD-39 với nhánh Literal không khớp ở trên.
            super::chapterpattern::ChapterPatternKind::Regex => {
                vec![(Unit::Undecoded { bytes, label }, None)]
            }
        },
    };

    let n = pieces.len();
    let (units, titles): (Vec<Unit>, Vec<Option<String>>) = pieces.into_iter().unzip();
    flow.units = units;
    // Reset — số phần tử vừa đổi, một `Some(..)` cũ (nếu có, từ một thứ tự bị đảo NGOÀI
    // phạm vi đối chứng chính thức) không còn khớp INDEX nào có nghĩa.
    flow.segments = vec![None; n];
    // 🔴 **SỬA 2026-09-05 (Story 6.6) — KHÔNG còn vứt báo cáo của luật làm sạch.**
    //
    // ─────────────────────────────────────────────────────────────────────────────
    // 🔴 VÌ SAO GẮN LẠI VÀO CHƯƠNG ĐẦU, KHÔNG PHÂN BỔ THEO TỪNG CHƯƠNG
    // ─────────────────────────────────────────────────────────────────────────────
    // Bản Story 6.5 reset thẳng về `vec![None; n]` — đúng khi N luôn là 1 (mẫu phân tách
    // chưa cấu hình được), nhưng SAI khi N > 1 THẬT SỰ xảy ra (Story 6.6): một luật CÓ khớp
    // sẽ hiện `count_in_chapter = 0` — một lời NÓI DỐI tệ hơn cả "yếu", đúng lớp lỗi rỗng-im-
    // lặng mà AGENTS.md gọi tên là trung tâm của dự án. Không có cách nào phân bổ ĐÚNG báo
    // cáo (tính trên văn bản TRƯỚC bước 4 chuẩn hoá) theo ranh giới N Chương (tính SAU bước 4)
    // mà không có một cơ chế theo dõi vị trí xuyên bước chuẩn hoá — cơ chế đó CHƯA TỒN TẠI, và
    // dựng nó không phải phạm vi story này (`commands::project::cleanup_and_chapters_preview_for`
    // ghi rõ giới hạn này). Gắn NGUYÊN VẸN báo cáo (đo trên TOÀN blob) vào Chương ĐẦU —
    // `count_in_import` (tổng qua N Chương, tính ở `commands::project`) và `count_in_chapter`
    // (đọc từ Chương đầu) vì thế bằng nhau khi N Chương đến từ MẪU PHÂN TÁCH — con số ĐÚNG
    // (không bịa), chỉ không CHI TIẾT theo Chương. Khác `PipelineShape::Chapters` (N đơn vị
    // NGAY TỪ ĐẦU, KHÔNG đi qua hàm này — `already_chaptered` return sớm ở đầu hàm): ở đó bước
    // 3 lặp `apply` một lần MỖI ĐƠN VỊ nên mỗi Chương đã có báo cáo THẬT của riêng nó, hai số
    // trên THỰC SỰ khác nhau khi có ý nghĩa để khác nhau.
    let whole_blob_report = flow.cleanup_reports.into_iter().next().flatten();
    flow.cleanup_reports = vec![None; n];
    if let (Some(report), Some(first)) = (whole_blob_report, flow.cleanup_reports.first_mut()) {
        *first = Some(report);
    }
    flow.chapter_titles = titles;
    // Cùng khuôn reset của `segments`/`chapter_titles` — xem doc-comment `Flow::labels`.
    // Không có nhãn nào có ý nghĩa để mà phân bổ (bước này chỉ chạy trên `Blob`, chưa từng
    // mang một URL thật), nên chuỗi rỗng cho MỌI phần tử là đúng, không phải một xấp xỉ.
    flow.labels = vec![String::new(); n];
    // Cùng khuôn reset của `labels` — xem doc-comment `Flow::blocks`. Bước này chỉ chạy trên
    // `Blob` (return sớm khi `already_chaptered`, đúng nhánh mà `extract_main_content = true`
    // luôn đi cùng `Chapters`), nên `blocks` ở đây luôn TOÀN `None` trước lượt reset này —
    // gán lại `vec![None; n]` không mất dữ liệu có nghĩa nào.
    flow.blocks = vec![None; n];
    // 🔴 **THÊM 2026-09-08 (Story 6.10) — RESET VỀ `None` CHO CẢ N, KHÔNG gắn vào Chương đầu
    // như `cleanup_reports` làm ngay trên.** Con số nối dòng đo được TRƯỚC bước này (bước 4
    // luôn đứng trước bước 5 trong `PIPELINE_ORDER`) là của TOÀN TÀI LIỆU — thuộc về tài liệu,
    // không thuộc về Chương nào, kể cả `ord = 1` (xem doc-comment `Flow::joined_line_counts`
    // cho lý do đầy đủ, và Design Notes spec 6.10 "Vì sao `Blob` không cho `ord = 1` con số
    // FR125, trong khi `cleanup` thì có").
    flow.joined_line_counts = vec![None; n];
    // 🔴 **THÊM 2026-09-10 (Story 6.15) — BROADCAST, không reset.** Xuất xứ mô tả CẢ TRANG, và
    // hình dạng `Blob` khởi tạo ĐÚNG MỘT đơn vị — nên `flow.origins` ở đây luôn có ĐÚNG MỘT
    // phần tử (dù `Some` hay `None`, tuỳ `extract_main_content` có chạy hay không TRƯỚC bước
    // này). Nhân bản giá trị DUY NHẤT đó ra cả N mảnh giữ đúng hàng I/O Matrix "Một trang tách
    // thành nhiều Chương ⇒ cả N Chương nhận CÙNG bộ bốn trường" — xem doc-comment
    // `Flow::chapter_origins` cho lý do đây là ĐÚNG cách xử, khác hẳn `labels`/`blocks` (reset ở trên).
    let origin_for_all = flow.chapter_origins.into_iter().next().flatten();
    flow.chapter_origins = vec![origin_for_all; n];
    Ok(flow)
}

// ═════════════════════════════════════════════════════════════════════════════════
// Bước 5 — nhánh [`PipelineShape::Files`] (Story 6.6b)
// ═════════════════════════════════════════════════════════════════════════════════

/// Bước 5, nhánh [`PipelineShape::Files`] — MỖI đơn vị (mỗi tệp) tách RIÊNG, không gộp N đơn
/// vị coi như một khối duy nhất (khác nhánh `Blob` ngay trên: ở đó [`Flow::already_chaptered`]
/// `== false` LUÔN đi cùng ĐÚNG MỘT đơn vị). Với đơn vị *i* cho ra *k* mảnh (§Always spec
/// 6.6b):
/// - mảnh giữ NHÃN của CHÍNH đơn vị *i* — khác `Blob`, nơi nhãn bị xoá về rỗng (đường `Files`
///   luôn có một tên tệp thật đáng giữ, đường `Blob` chưa từng mang một nhãn có nghĩa);
/// - báo cáo làm sạch (`cleanup_report`) của đơn vị *i* gắn vào mảnh ĐẦU TIÊN của RIÊNG đơn vị
///   đó — khác `Blob`, nơi MỘT báo cáo của toàn blob gắn vào Chương 1 của TOÀN LƯỢT NHẬP (đọc
///   doc-comment `split_chapters_step` "VÌ SAO GẮN LẠI VÀO CHƯƠNG ĐẦU" — lý lẽ đó áp cho một
///   tài liệu duy nhất; ở đây MỖI đơn vị có báo cáo THẬT của riêng nó, bước 3 đã lặp `apply`
///   một lần MỖI ĐƠN VỊ, cùng lý lẽ `PipelineShape::Chapters` dùng);
/// - `joined_line_count` giữ nguyên số THẬT khi `k == 1` (tệp không bị tách thêm — số đó là
///   của CHÍNH tệp này, không đơn vị nào khác đóng góp), và trở thành `None` cho MỌI mảnh khi
///   `k > 1` (không có cách chia số nối dòng đo trên TOÀN tệp — trước bước tách — theo ranh
///   giới k mảnh, cùng lý lẽ `Blob` dùng cho `joined_line_counts` — xem doc-comment
///   `Flow::joined_line_counts`);
/// - xuất xứ (`origins`) broadcast BÊN TRONG chính đơn vị đó (mọi mảnh của ĐÚNG đơn vị *i*
///   nhận cùng giá trị), KHÔNG lan sang đơn vị khác — đường `Files` không bao giờ chạy
///   [`Step::ExtractMainContent`] thật (`extract_main_content` luôn `false` trên đường tệp),
///   nên `chapter_origin` luôn `None` trên sản phẩm hôm nay; quy tắc broadcast-trong-đơn-vị vẫn được
///   viết ra tường minh vì hàm này là seam công khai cho `tests/**`.
///
/// Một Chương chưa-bị-tách-thêm (`k == 1`, dù vì không có mẫu HAY mẫu không khớp CHÍNH đơn vị
/// này) được TITLE bằng dòng đầu của nó qua [`title_line_of`] ([`split_unit_for_files`]) — khác
/// hẳn `Blob`, nơi một khối chưa tách giữ `title = None` vĩnh viễn (§Decisions spec 6.6b "A
/// whole-file Chapter is titled by its first line").
fn split_chapters_step_files(
    mut flow: Flow,
    pattern: Option<&ChapterPattern>,
) -> Result<Flow, ImportError> {
    let old_units = std::mem::take(&mut flow.units);
    let old_labels = std::mem::take(&mut flow.labels);
    let old_cleanup_reports = std::mem::take(&mut flow.cleanup_reports);
    let old_joined_line_counts = std::mem::take(&mut flow.joined_line_counts);
    let old_origins = std::mem::take(&mut flow.chapter_origins);

    let mut units: Vec<Unit> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut cleanup_reports: Vec<Option<crate::core::cleanup::CleanupReport>> = Vec::new();
    let mut chapter_titles: Vec<Option<String>> = Vec::new();
    let mut joined_line_counts: Vec<Option<usize>> = Vec::new();
    let mut chapter_origins: Vec<Option<crate::core::webimport::ChapterOrigin>> = Vec::new();

    for ((((unit, label), unit_report), unit_joined), unit_origin) in old_units
        .into_iter()
        .zip(old_labels)
        .zip(old_cleanup_reports)
        .zip(old_joined_line_counts)
        .zip(old_origins)
    {
        let pieces: Vec<(Unit, Option<String>)> = match unit {
            Unit::Decoded(text) => split_unit_for_files(&text, pattern)?,
            // Bất khả trên mọi thứ tự HỢP LỆ (bước 1 luôn đứng trước bước 5) — giữ nguyên là
            // phòng thủ cho một thứ tự SAI, cùng khuôn mọi nhánh `Unit::Undecoded` khác trong
            // module này. `Files` không có ca AD-39 riêng để bảo toàn (đó là dụng cụ đo của
            // `Blob`, §Design Notes spec 6.6b "Vì sao nhánh byte ở lại literal" chỉ nói về
            // `Blob`), nên một no-op an toàn — không panic, không mất byte — là đủ.
            other @ Unit::Undecoded { .. } => vec![(other, None)],
        };
        let k = pieces.len();
        for (piece_index, (piece_unit, title)) in pieces.into_iter().enumerate() {
            units.push(piece_unit);
            labels.push(label.clone());
            chapter_titles.push(title);
            cleanup_reports.push(if piece_index == 0 {
                unit_report.clone()
            } else {
                None
            });
            joined_line_counts.push(if k == 1 { unit_joined } else { None });
            chapter_origins.push(unit_origin.clone());
        }
    }

    let n = units.len();
    flow.units = units;
    flow.segments = vec![None; n];
    flow.labels = labels;
    flow.cleanup_reports = cleanup_reports;
    flow.chapter_titles = chapter_titles;
    flow.blocks = vec![None; n];
    flow.joined_line_counts = joined_line_counts;
    flow.chapter_origins = chapter_origins;
    Ok(flow)
}

/// Tách MỘT đơn vị (một tệp) của hình dạng [`PipelineShape::Files`] — dùng bởi
/// [`split_chapters_step_files`]. Có mẫu VÀ mẫu khớp ít nhất một lần: uỷ quyền THẲNG cho
/// [`split_on_positions`] (Code Map spec 6.6b: "reused unchanged") — cùng cơ chế tách-theo-
/// VỊ-TRÍ, cùng luật giữ tiêu đề, cùng Chương lời tựa `title = None` mà `Blob` dùng. Không mẫu,
/// HOẶC mẫu không khớp gì trong CHÍNH văn bản này: khác `Blob` (trả `title = None`), đường
/// `Files` title hoá bằng [`title_line_of`] áp lên TOÀN văn bản — §Decisions spec 6.6b "A
/// whole-file Chapter is titled by its first line", cùng hàm `title_line_of` mà nhánh khớp
/// dùng bên trong, "not a second rule".
fn split_unit_for_files(
    text: &str,
    pattern: Option<&ChapterPattern>,
) -> Result<Vec<(Unit, Option<String>)>, ImportError> {
    if let Some(p) = pattern {
        let starts = p
            .match_starts(text)
            .map_err(|e| ImportError::InvalidChapterPattern {
                detail: e.to_string(),
            })?;
        // 🔴 SỬA 2026-09-16 (phản biện) — TÁI DÙNG `starts` đã tính ở trên, không gọi
        // `split_on_positions` (nó tự tính `match_starts` LẦN THỨ HAI trên CÙNG `text`+`pattern`).
        // `ChapterPattern::match_starts` biên dịch lại regex MỖI LƯỢT GỌI — hai lượt gọi nghĩa
        // là hai lần biên dịch + hai lượt quét cho mỗi tệp trên đường có mẫu. `pieces_from_match_starts`
        // là phần THÂN dùng chung mà `split_on_positions` cũng gọi, sau khi TỰ nó tính `starts`.
        if !starts.is_empty() {
            return Ok(pieces_from_match_starts(text, &starts));
        }
    }
    Ok(vec![(Unit::Decoded(text.to_owned()), title_line_of(text))])
}

/// **THÊM 2026-09-11 (Story 6.16)** — nhóm `rows` thành Chương theo mẫu phân tách, áp lên
/// cột NGUỒN của TỪNG hàng (`bilingual_source_column`). Không mẫu ⇒ một Chương duy nhất
/// (`title = None`), cùng khuôn [`split_on_positions`]. Có mẫu: hàng NÀO khớp mở một Chương
/// mới, tiêu đề là cột nguồn ĐÃ TRIM của hàng đó, và chính hàng đó vẫn ở lại như một hàng
/// bình thường của Chương mới (§Always: "same as the Blob path keeps the heading line").
/// Hàng trước khớp ĐẦU TIÊN gộp vào một Chương lời tựa, `title = None` — không bao giờ bị
/// vứt, cùng lý lẽ `split_on_positions`.
fn split_bilingual_chapters(
    rows: Vec<BilingualRow>,
    row_cleanup_reports: Vec<Option<crate::core::cleanup::CleanupReport>>,
    row_joined_line_counts: Vec<Option<usize>>,
    pattern: Option<&ChapterPattern>,
    bilingual_source_column: usize,
) -> Result<Vec<BilingualChapterGroup>, ImportError> {
    let Some(pattern) = pattern else {
        let cleanup_report =
            aggregate_row_signal(row_cleanup_reports.into_iter(), merge_cleanup_reports);
        let joined_line_count =
            aggregate_row_signal(row_joined_line_counts.into_iter(), |a, b| a + b);
        return Ok(vec![BilingualChapterGroup {
            title: None,
            rows,
            segments: Vec::new(),
            preview_rows: Vec::new(),
            cleanup_report,
            joined_line_count,
        }]);
    };

    // Vec::zip silently stops at the shortest vector; a length mismatch here would silently
    // drop rows instead of panicking or erroring.
    debug_assert_eq!(
        rows.len(),
        row_cleanup_reports.len(),
        "rows/row_cleanup_reports lech do dai"
    );
    debug_assert_eq!(
        rows.len(),
        row_joined_line_counts.len(),
        "rows/row_joined_line_counts lech do dai"
    );

    let mut groups: Vec<BilingualChapterGroup> = Vec::new();
    let mut current: Option<BilingualChapterGroup> = None;

    for ((row, cleanup_measured), joined_measured) in rows
        .into_iter()
        .zip(row_cleanup_reports)
        .zip(row_joined_line_counts)
    {
        let cell = row
            .cells
            .get(bilingual_source_column)
            .map(String::as_str)
            .unwrap_or("");
        let starts =
            pattern
                .match_starts(cell)
                .map_err(|e| ImportError::InvalidChapterPattern {
                    detail: e.to_string(),
                })?;

        if starts.is_empty() {
            match current.as_mut() {
                Some(group) => {
                    group.rows.push(row);
                    group.cleanup_report = merge_optional(
                        group.cleanup_report.take(),
                        cleanup_measured,
                        merge_cleanup_reports,
                    );
                    group.joined_line_count =
                        merge_optional(group.joined_line_count, joined_measured, |a, b| a + b);
                }
                // Hàng TRƯỚC khớp đầu tiên — Chương lời tựa, `title = None` (§Always).
                None => {
                    current = Some(BilingualChapterGroup {
                        title: None,
                        rows: vec![row],
                        segments: Vec::new(),
                        preview_rows: Vec::new(),
                        cleanup_report: cleanup_measured,
                        joined_line_count: joined_measured,
                    })
                }
            }
            continue;
        }

        if let Some(group) = current.take() {
            groups.push(group);
        }
        let trimmed = cell.trim();
        let title = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        };
        current = Some(BilingualChapterGroup {
            title,
            rows: vec![row],
            segments: Vec::new(),
            preview_rows: Vec::new(),
            cleanup_report: cleanup_measured,
            joined_line_count: joined_measured,
        });
    }
    if let Some(group) = current.take() {
        groups.push(group);
    }
    if groups.is_empty() {
        // 0 hàng nào cả (tệp rỗng sau khi bỏ tiêu đề) — vẫn một Chương, 0 hàng, đúng khuôn
        // "Chương 0 segment" mà mọi đường nhập khác đã chấp nhận (`split_source_text` trả
        // `Vec` rỗng cho văn bản rỗng) — và đúng nghĩa "không có gì để đo" của hai trường
        // dưới (§I/O Matrix spec 6.16b "Chapter missing both optional signals").
        groups.push(BilingualChapterGroup {
            title: None,
            rows: Vec::new(),
            segments: Vec::new(),
            preview_rows: Vec::new(),
            cleanup_report: None,
            joined_line_count: None,
        });
    }
    Ok(groups)
}

/// Gộp báo cáo làm sạch của HAI hàng thành MỘT — cộng dồn `per_rule_counts` theo khoá luật;
/// `matches` của kết quả LUÔN rỗng — `a.matches` bị XOÁ TƯỜNG MINH ở đây (không chỉ "vốn đã
/// rỗng" ở mọi chỗ gọi hôm nay), `b.matches` bị bỏ (vị trí trong một ô KHÔNG có nghĩa khi ghép
/// nhiều ô lại — xem doc-comment `BilingualChapterGroup::cleanup_report`, không nơi nào đọc
/// `matches` của báo cáo Chương song ngữ).
fn merge_cleanup_reports(
    mut a: crate::core::cleanup::CleanupReport,
    b: crate::core::cleanup::CleanupReport,
) -> crate::core::cleanup::CleanupReport {
    a.matches.clear();
    for (key, count) in b.per_rule_counts {
        *a.per_rule_counts.entry(key).or_insert(0) += count;
    }
    a
}

/// Gộp MỘT tín hiệu "có thể đo được" của HAI HÀNG ĐÃ THUỘC CÙNG một Chương — `None` nếu MỘT
/// TRONG HAI phía chưa đo được (§tầng ② doc-comment `core::segment::review`: một Chương không
/// được tự xưng "đã đo trọn" khi một phần của nó chưa ai đo — không mặc định hoá phần thiếu
/// thành 0). Dùng khi MỞ RỘNG một nhóm đã có ít nhất một hàng; hàng ĐẦU TIÊN của một nhóm lấy
/// thẳng giá trị của chính nó, không qua hàm này (xem chỗ gọi ở [`split_bilingual_chapters`]).
fn merge_optional<T>(acc: Option<T>, next: Option<T>, merge: impl FnOnce(T, T) -> T) -> Option<T> {
    match (acc, next) {
        (Some(a), Some(b)) => Some(merge(a, b)),
        _ => None,
    }
}

/// Gộp tín hiệu của MỌI hàng thuộc MỘT Chương thành một giá trị — dùng cho nhánh "không mẫu"
/// của [`split_bilingual_chapters`] (một Chương DUY NHẤT mang MỌI hàng). `None` khi RỖNG (0
/// hàng) hoặc khi ÍT NHẤT một hàng không đo được — cùng luật [`merge_optional`], áp cho một
/// DÃY thay vì một CẶP.
fn aggregate_row_signal<T>(
    values: impl Iterator<Item = Option<T>>,
    merge: impl Fn(T, T) -> T,
) -> Option<T> {
    let mut acc: Option<T> = None;
    for value in values {
        let value = value?;
        acc = Some(match acc {
            Some(existing) => merge(existing, value),
            None => value,
        });
    }
    acc
}

/// Tách `text` tại VỊ TRÍ khớp của `pattern` — Chương thứ *i* là dải nửa-mở
/// `[start_i, start_{i+1})`, cùng quy ước mà `SegmentTermSpan`/`CleanupSpanWire` đã dùng khắp
/// kho. Dòng khớp ở lại NGUYÊN VẸN Ở ĐẦU mảnh — không `str::split` (xem doc-comment
/// [`split_chapters_step`] cho lý do). Không khớp chỗ nào ⇒ trả nguyên văn bản làm MỘT
/// Chương, `title = None` (không có mẫu khớp nghĩa là không có gì để tách).
///
/// Phần TRƯỚC khớp đầu tiên (nếu có) là một Chương RIÊNG, `title = None` — lời tựa/mục lục
/// không bao giờ bị vứt (§Always spec 6.6).
/// 🔴 **SỬA (vòng nghiệm thu 2026-09-06) — mẫu hỏng KHÔNG còn bị nuốt thành "không khớp
/// gì".** Bản đầu gọi `.unwrap_or_default()` trên `match_starts`, biến một `Err` (regex
/// không biên dịch được) thành `Vec` rỗng ⇒ một Chương DUY NHẤT, KHÔNG lỗi nào ném — đúng
/// lớp lỗi "rỗng im lặng" mà `AGENTS.md` gọi tên là trung tâm của dự án, và lệch với chính
/// module anh em: [`Step::CleanByRules`] (nhánh `match` ngay trên trong hàm này) TRUYỀN lỗi
/// của `core::cleanup::apply` lên thành [`ImportError::InvalidCleanupPattern`], không nuốt.
/// `commands::project::resolve_chapter_pattern` biên dịch thử mẫu TRƯỚC khi gọi
/// `run_pipeline` nên nhánh lỗi ở đây không nên chạm tới trên đường sản phẩm — nhưng đó là
/// rào của MỘT CHỖ GỌI, còn [`run_import`]/[`run_import_with_order`] là seam CÔNG KHAI
/// (`tests/**` gọi thẳng, và `segment_pipeline_boundary.rs` tồn tại chính vì thế) — một lời
/// gọi khác không đi qua `resolve_chapter_pattern` xứng đáng nhận lại đúng lỗi, không một
/// Chương giả trông như bình thường.
fn split_on_positions(
    text: &str,
    pattern: &ChapterPattern,
) -> Result<Vec<(Unit, Option<String>)>, ImportError> {
    let starts = pattern
        .match_starts(text)
        .map_err(|e| ImportError::InvalidChapterPattern {
            detail: e.to_string(),
        })?;
    if starts.is_empty() {
        return Ok(vec![(Unit::Decoded(text.to_owned()), None)]);
    }
    Ok(pieces_from_match_starts(text, &starts))
}

/// Thân dựng mảnh của [`split_on_positions`], tách RIÊNG — **THÊM 2026-09-16 (phản biện)** —
/// để [`split_unit_for_files`] tái dùng ĐÚNG `starts` nó đã tự tính (hỏi rỗng hay không) thay
/// vì gọi `split_on_positions` rồi để hàm đó tính `match_starts` LẦN THỨ HAI trên cùng
/// `text`+`pattern`. `starts` KHÔNG rỗng — cả hai chỗ gọi đã gác điều đó trước khi tới đây.
fn pieces_from_match_starts(text: &str, starts: &[usize]) -> Vec<(Unit, Option<String>)> {
    let mut pieces = Vec::with_capacity(starts.len() + 1);
    if starts[0] > 0 {
        pieces.push((Unit::Decoded(text[..starts[0]].to_owned()), None));
    }
    for (i, &start) in starts.iter().enumerate() {
        let end = starts.get(i + 1).copied().unwrap_or(text.len());
        let piece = &text[start..end];
        pieces.push((Unit::Decoded(piece.to_owned()), title_line_of(piece)));
    }
    pieces
}

/// Tiêu đề HIỂN THỊ của một Chương vừa tách — dòng ĐẦU của `piece` (dòng chứa vị trí khớp),
/// TRIM hai đầu. CHỈ dùng cho cột `title`; KHÔNG áp lên `source_text` được lưu (`piece` giữ
/// NGUYÊN VĂN trong [`split_on_positions`]). Dòng trim rỗng ⇒ `None` (không có gì gọi là tiêu
/// đề).
///
/// 🔴 **SỬA 2026-09-06 (vòng rà đối kháng 3, mục 1) — một mảnh CHỈ CÓ ĐÚNG MỘT DÒNG không có
/// dòng tiêu đề RIÊNG BIỆT với thân.** Bản trước gọi `.lines().next().unwrap_or(piece)` VÔ
/// ĐIỀU KIỆN: khi bước 4 ([`normalize::normalize`], luôn chạy TRƯỚC bước này trong
/// [`PIPELINE_ORDER`]) gộp một nguồn KHÔNG có dòng trống ngăn cách tiêu đề khỏi thân thành
/// ĐÚNG MỘT dòng (luật gộp của bước 4: nối khi dòng không kết bằng dấu kết câu VÀ hai dòng
/// cùng một đoạn), "dòng đầu" của `piece` LÀ CHÍNH `piece` — cả thân Chương (có thể dài hàng
/// nghìn ký tự) đi thẳng vào cột `chapter.title` của `project.db`. Quy tắc sửa là CẤU TRÚC
/// (đếm SỐ DÒNG của `piece`), KHÔNG một ngưỡng ĐỘ DÀI nào (hằng số phù thuỷ bị cấm) — một
/// mảnh đúng một dòng không có cách nào tách "tiêu đề" khỏi "thân" một cách có nghĩa, nên
/// `title = None`. Piece CÓ từ hai dòng trở lên (kể cả khi dòng thứ hai là dòng trống, tức
/// nguồn gốc có dòng trống ngăn cách) giữ nguyên hành vi cũ: dòng đầu, trim, rỗng ⇒ `None`.
fn title_line_of(piece: &str) -> Option<String> {
    let mut lines = piece.lines();
    let first_line = lines.next()?;
    lines.next()?;
    let trimmed = first_line.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// So khớp trên byte thô — nhánh `Unit::Undecoded` với mẫu `Literal` của
/// [`split_chapters_step`] — GIỮ NGUYÊN chưa từng đổi kể từ Story 6.2 (chính là dụng cụ đo
/// AD-39, §Design Notes spec 6.6 "Vì sao nhánh byte ở lại literal"). "không khớp ⇒ trả
/// nguyên bản", chỉ lát byte ĐỘ DÀI 0 bị loại (không có cách nào an toàn để nhận diện
/// "khoảng trắng" trên byte của một bảng mã CHƯA giải mã mà không giải mã nó trước — giải mã
/// Ở ĐÂY sẽ là một bước giải mã THỨ HAI ngoài [`Step::DecodeEncoding`]). Viết tay vì `[u8]`
/// không có `split` theo một CHUỖI CON tuỳ ý trong thư viện chuẩn (chỉ có tách theo một phần
/// tử/vị từ trên từng phần tử).
fn split_on_literal_bytes<'a>(data: &'a [u8], pattern: &[u8]) -> Vec<&'a [u8]> {
    if pattern.is_empty() {
        return vec![data];
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i + pattern.len() <= data.len() {
        if &data[i..i + pattern.len()] == pattern {
            out.push(&data[start..i]);
            i += pattern.len();
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(&data[start..]);

    let filtered: Vec<&[u8]> = out.into_iter().filter(|s| !s.is_empty()).collect();
    if filtered.is_empty() {
        vec![data]
    } else {
        filtered
    }
}

// ═════════════════════════════════════════════════════════════════════════════════
// Bước 7 — tách segment + cờ kết đoạn (GỌI bộ tách đã có, không viết lại)
// ═════════════════════════════════════════════════════════════════════════════════

/// Bước 7. Gọi [`split_source_text`] cho từng đơn vị CHƯA có segment (`segments[i] ==
/// None`) — trên MỌI thứ tự mà spec 6.2 đòi hỏi, đây luôn là toàn bộ `units`, vì bước này
/// đứng CUỐI [`PIPELINE_ORDER`] và chưa bước nào khác từng đặt `segments[i]`.
///
/// ⚠️ `Unit::Undecoded` bị BỎ QUA (để `None`) — phòng thủ cho một thứ tự (vẫn HỢP LỆ về mặt
/// tập hợp bảy bước, xem [`validate_order`]) đặt bước NÀY trước cả giải mã; `split_source_text`
/// cần `&str`, và không có nghĩa để chạy nó trên byte thô. Vòng dựng [`PipelineOutput`] cuối
/// cùng đọc `None` thành 0 segment — không panic.
///
/// 🔴 **THÊM 2026-09-09 (Story 6.13, Quyết định 1)** — đơn vị có `blocks: Some(..)` (đường URL,
/// `Step::ExtractMainContent` đã chạy) đi qua
/// [`super::role::force_caption_segment_boundaries`] thay vì gọi thẳng [`split_source_text`]:
/// ép ranh giới segment tại hai đầu mọi khối `Caption` có ảnh sở hữu, TRƯỚC khi
/// `core::segment::anchor::compute_anchor` (chạy SAU, ở `commands::project::create_work`) tính
/// neo trên chính dãy segment này — dời neo phải thấy đúng số segment ĐÃ ép, không phải số
/// segment sẽ ép SAU. Đường KHÔNG có `blocks` (`.txt`, dán tay, `.docx`) đi ĐÚNG nhánh cũ, gọi
/// thẳng [`split_source_text`] — không một byte nào đổi (§Always spec 6.13).
#[expect(
    clippy::too_many_arguments,
    reason = "each parameter is an independent import option; a parameter struct would only rename the list"
)]
fn split_segments_step(
    mut flow: Flow,
    source_lang: &str,
    cleanup_rules: &[crate::core::cleanup::CleanupRule],
    block_overrides: &[Option<bool>],
    bilingual_source_column: usize,
    bilingual_target_column: usize,
    bilingual_regroupings: &[BilingualRegrouping],
    mismatched_rows: MismatchedRowPolicy,
    unit: BilingualUnit,
) -> Result<(Flow, usize), ImportError> {
    if let Some(mut groups) = flow.bilingual_chapters.take() {
        let mut mismatches = Vec::new();
        // **THÊM (vòng rà đối kháng, Story 6.17)** — tổng câu đích của MỌI hàng vừa giải quyết
        // bằng Skip (nguồn rỗng) trong CHÍNH lượt chạy này — đây là con số "sẽ bị bỏ nếu xác
        // nhận ngay bây giờ", và nó phải SỐNG SÓT qua chính hàng đã biến mất khỏi
        // `bilingual_mismatches` (khác `BilingualMismatch::target_sentence_count`, chỉ có
        // trên hàng CÒN lệch cặp).
        let mut skipped_target_sentence_count = 0usize;
        for (chapter_index, group) in groups.iter_mut().enumerate() {
            for row in &group.rows {
                let source_cell = row
                    .cells
                    .get(bilingual_source_column)
                    .map(String::as_str)
                    .unwrap_or("");
                let target_cell = row
                    .cells
                    .get(bilingual_target_column)
                    .map(String::as_str)
                    .unwrap_or("");
                let derived =
                    super::bilingual::derive_row(source_cell, target_cell, source_lang, unit);

                // 🔴 AD-37/AD-46, §Always — "Line breaks inside a cell never set a flag": bỏ
                // qua HOÀN TOÀN `is_paragraph_end` mà `split_source_text` vừa tính từ nội dung
                // ô (nó chỉ đọc `\n`/`\r` bên trong ô, không đọc gì về vị trí hàng). Cờ THẬT
                // của đường này là vị trí HÀNG: bật đúng ở segment CUỐI của hàng — kể cả hàng
                // cuối của Chương, ghi đè lại `false` cho segment cuối Chương SAU vòng lặp
                // (§Always: "last segment of a Chapter => both off"), cùng khuôn AC7 của
                // `split_source_text`.
                let every_unit_ends_a_paragraph = unit == BilingualUnit::Paragraph;
                let push_pairs = |segments: &mut Vec<BilingualSegment>,
                                  preview_rows: &mut Vec<BilingualPreviewRow>,
                                  pairs: Vec<(String, String)>,
                                  unlinked: bool| {
                    let n = pairs.len();
                    if n > 0 {
                        preview_rows.push(BilingualPreviewRow {
                            chapter_index,
                            row_number: row.row_number,
                            status: if unlinked {
                                BilingualPreviewStatus::Unlinked
                            } else {
                                BilingualPreviewStatus::Paired
                            },
                            pairs: pairs.clone(),
                        });
                    }
                    for (i, (s, t)) in pairs.into_iter().enumerate() {
                        segments.push(BilingualSegment {
                            source_text: s,
                            target_text: t,
                            is_paragraph_end: every_unit_ends_a_paragraph || i + 1 == n,
                            unlinked,
                        });
                    }
                };

                let untranslated_block = unit == BilingualUnit::Paragraph
                    && !derived.source_sentences.is_empty()
                    && derived.target_sentences.is_empty();
                if untranslated_block {
                    push_pairs(
                        &mut group.segments,
                        &mut group.preview_rows,
                        derived
                            .source_sentences
                            .into_iter()
                            .map(|s| (s, String::new()))
                            .collect(),
                        false,
                    );
                    continue;
                }

                if derived.source_sentences.len() == derived.target_sentences.len() {
                    push_pairs(
                        &mut group.segments,
                        &mut group.preview_rows,
                        derived
                            .source_sentences
                            .into_iter()
                            .zip(derived.target_sentences)
                            .collect(),
                        false,
                    );
                    continue;
                }

                // Story 6.17 (FR116) — một hàng lệch cặp có quy nhóm ĐANG CHỜ ⇒ thử áp nó
                // TRƯỚC khi coi hàng là mismatch. `resolve` tự làm lại phép tách (đo trước khi
                // tin) và tự so khớp ảnh chụp (staleness) — module này không lặp lại luật đó.
                let resolution = match bilingual_regroupings
                    .iter()
                    .find(|r| r.row_number == row.row_number)
                {
                    Some(regrouping) => super::bilingual::resolve(
                        source_cell,
                        target_cell,
                        source_lang,
                        unit,
                        regrouping,
                    )
                    .map_err(|err| ImportError::BilingualSkipNotAllowed {
                        row_number: err.row_number,
                    })?,
                    None => None,
                };

                match resolution {
                    Some(super::bilingual::RegroupResolution::Paired(pairs)) => {
                        push_pairs(&mut group.segments, &mut group.preview_rows, pairs, false);
                    }
                    Some(super::bilingual::RegroupResolution::PairedDropping(pairs, dropped)) => {
                        push_pairs(&mut group.segments, &mut group.preview_rows, pairs, false);
                        skipped_target_sentence_count += dropped;
                    }
                    Some(super::bilingual::RegroupResolution::Skipped) => {
                        group.preview_rows.push(BilingualPreviewRow {
                            chapter_index,
                            row_number: row.row_number,
                            status: BilingualPreviewStatus::Skipped,
                            pairs: Vec::new(),
                        });
                        skipped_target_sentence_count += derived.target_sentences.len();
                    }
                    None if mismatched_rows == MismatchedRowPolicy::ImportUnlinked
                        && unit == BilingualUnit::Paragraph
                        && !derived.source_sentences.is_empty() =>
                    {
                        let n = derived.source_sentences.len();
                        let mut targets = derived.target_sentences;
                        if targets.len() > n {
                            let tail = targets.split_off(n - 1).join(" ");
                            targets.push(tail);
                        } else {
                            targets.resize(n, String::new());
                        }
                        push_pairs(
                            &mut group.segments,
                            &mut group.preview_rows,
                            derived.source_sentences.into_iter().zip(targets).collect(),
                            true,
                        );
                    }
                    None if mismatched_rows == MismatchedRowPolicy::ImportUnlinked
                        && !derived.source_sentences.is_empty() =>
                    {
                        let joiner = if source_lang.starts_with("zh") {
                            ""
                        } else {
                            " "
                        };
                        let source_text = derived.source_sentences.join(joiner);
                        group.preview_rows.push(BilingualPreviewRow {
                            chapter_index,
                            row_number: row.row_number,
                            status: BilingualPreviewStatus::Unlinked,
                            pairs: vec![(source_text.clone(), derived.target_line.clone())],
                        });
                        group.segments.push(BilingualSegment {
                            source_text,
                            target_text: derived.target_line,
                            is_paragraph_end: true,
                            unlinked: true,
                        });
                    }
                    None => {
                        let candidate_positions = super::bilingual::candidate_positions(
                            &derived.target_sentences,
                            &derived.target_line,
                        );
                        let initial_cuts =
                            super::bilingual::machine_boundaries(&derived.target_sentences);
                        let proposed_cuts = super::bilingual::propose_cuts(
                            &derived.source_sentences,
                            &derived.target_sentences,
                            unit,
                        );
                        let target_sentence_count = derived.target_sentences.len();
                        group.preview_rows.push(BilingualPreviewRow {
                            chapter_index,
                            row_number: row.row_number,
                            status: BilingualPreviewStatus::Mismatch,
                            pairs: Vec::new(),
                        });
                        mismatches.push(BilingualMismatch {
                            chapter_index,
                            row_number: row.row_number,
                            source_sentences: derived.source_sentences,
                            target_line: derived.target_line,
                            target_sentence_count,
                            candidate_positions,
                            initial_cuts,
                            proposed_cuts,
                        });
                    }
                }
            }
            // Segment CUỐI của Chương — tắt luôn, kể cả khi hàng cuối cùng cặp được (§Always:
            // "last segment of a Chapter => both off").
            if let Some(last) = group.segments.last_mut() {
                last.is_paragraph_end = false;
            }
        }
        flow.bilingual_chapters = Some(groups);
        flow.bilingual_mismatches = mismatches;
        return Ok((flow, skipped_target_sentence_count));
    }

    for (index, (unit, seg)) in flow.units.iter().zip(flow.segments.iter_mut()).enumerate() {
        if seg.is_some() {
            continue;
        }
        let Unit::Decoded(text) = unit else { continue };
        let computed = match flow.blocks.get(index).and_then(Option::as_ref) {
            Some(blocks) => {
                // Chỉ đơn vị ĐẦU TIÊN đọc `block_overrides` — cùng luật
                // `Step::ExtractMainContent` (xem doc-comment `PipelineInput::block_overrides`).
                let overrides_for_unit: &[Option<bool>] =
                    if index == 0 { block_overrides } else { &[] };
                let effective_kept = effective_kept_for_blocks(blocks, overrides_for_unit);
                super::role::force_caption_segment_boundaries(
                    text,
                    blocks,
                    &effective_kept,
                    cleanup_rules,
                    source_lang,
                )
            }
            None => split_source_text(text, source_lang),
        };
        *seg = Some(computed);
    }
    Ok((flow, 0))
}

#[cfg(test)]
mod bilingual_chapter_split_length_guard_tests {
    use super::*;
    use crate::core::segment::bilingual::BilingualRow;
    use crate::core::segment::chapterpattern::ChapterPattern;

    #[test]
    #[should_panic(expected = "lech do dai")]
    fn a_row_cleanup_reports_length_mismatch_panics_in_a_debug_build() {
        let rows = vec![BilingualRow {
            row_number: 1,
            cells: vec!["a".to_owned()],
        }];
        let pattern = ChapterPattern::regex(r"^X");
        let _ = split_bilingual_chapters(rows, Vec::new(), vec![None], Some(&pattern), 0);
    }

    #[test]
    #[should_panic(expected = "lech do dai")]
    fn a_row_joined_line_counts_length_mismatch_panics_in_a_debug_build() {
        let rows = vec![BilingualRow {
            row_number: 1,
            cells: vec!["a".to_owned()],
        }];
        let pattern = ChapterPattern::regex(r"^X");
        let _ = split_bilingual_chapters(rows, vec![None], Vec::new(), Some(&pattern), 0);
    }

    #[test]
    fn matching_vector_lengths_do_not_panic() {
        let rows = vec![BilingualRow {
            row_number: 1,
            cells: vec!["a".to_owned()],
        }];
        let pattern = ChapterPattern::regex(r"^X");
        let result = split_bilingual_chapters(rows, vec![None], vec![None], Some(&pattern), 0);
        assert!(result.is_ok());
    }
}
