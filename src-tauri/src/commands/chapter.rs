//! Bề mặt IPC đọc **Chương đang mở** — Story 1.16, AC8.
//!
//! Cùng khuôn `commands::config`/`commands::project`: hàm thuần trước, `#[tauri::command]`
//! chỉ là vỏ mỏng trong `wire`. Hàm thuần nhận `Option<&OpenWork>` — đúng khuôn
//! `Option<&Store>` của `commands::config` — chứ không nhận `Store` trực tiếp, vì Chương
//! sống trong Tác phẩm **đang mở** (`OpenWorkState`), không phải một kho được `app.manage`
//! thẳng như `global.db`.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 STORY NÀY KHÔNG DỰNG "MỞ LẠI MỘT `.atproj` TỪ ĐĨA"
//! ─────────────────────────────────────────────────────────────────────────────
//! Đọc `OpenWorkState` — Tác phẩm mà `create_work_from_text`/`create_work_from_file` (Story
//! 1.15) vừa đặt vào, hoặc `chưa có` khi webview vừa mở lại từ đầu. Không có đường
//! `WorkMeta::read` nào ở đây.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔵 THÊM 2026-08-21 (Story 3.4) — ĐÂY LÀ ĐƯỜNG "MỞ CHƯƠNG" MÀ `Jieba` HÂM NÓNG VÀO
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔵 **SỬA 2026-08-29 (Story 5.7) — "HAI điểm duy nhất" nay là BA.** `open_chapter` (mở một
//! Chương ĐÍCH DANH, story này) là điểm thứ ba, và nó gọi cùng hàm hâm nóng vì cùng lý do.
//! Mệnh đề "duy nhất" giữ nguyên hình dạng — mọi đường đưa một `source_lang` mới lên webview
//! đều phải hâm — chỉ con số đổi. *(`open_work` KHÔNG nằm trong danh sách này và đó là đúng:
//! nó không trả `source_text`/`source_lang` nào lên webview; webview luôn theo sau bằng
//! `read_open_chapter`, và lượt đó hâm.)*
//!
//! `read_open_chapter`/`open_adjacent_chapter`/`open_chapter` là ba điểm sản phẩm duy nhất đưa
//! một `source_lang` mới lên webview. Cả ba gọi
//! `core::glossary::warm_jieba_for_source_lang` NGAY sau khi biết `open` tồn tại — đóng
//! `deferred-work.md §*Deferred from: 1-11-ba-nhanh-truy-van-tieng-trung (2026-08-05)*`: khởi tạo lạnh `Jieba` vượt trần NFR2, và nó phải rơi vào một
//! thao tác đã chấp nhận độ trễ đó (mở Chương), không rơi vào đường gõ.
//!
//! ⚠️ Mọi chuỗi trong tệp này viết KHÔNG DẤU — `scripts/check-i18n.mjs` Kiểm A quét
//! `src-tauri/**/*.rs`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::commands::project::OpenWork;
use crate::core::export::UNTRANSLATED_SQL;
use crate::core::i18n::{IpcError, MessageKey};
use crate::core::segment::omit::IN_TRANSLATION_SQL;
use crate::core::store::{SqlResult, Store, Transaction};
use crate::core::webimport;

/// Chương **đang mở**, đọc từ `OpenWorkState` — không phải một hàng chọn được (Epic 2).
///
/// ⚠️ `#[serde(rename_all = ...)]` KHÔNG đặt — cùng luật với mọi struct qua biên IPC.
#[derive(Debug, Clone, serde::Serialize)]
pub struct OpenChapter {
    /// `chapter.id` — định danh Chương, `dict_entry.id`-style: chỉ có nghĩa trong
    /// `project.db` của chính Tác phẩm đang mở.
    pub chapter_id: i64,
    /// `chapter.source_text` — nguyên khối, không tách câu/đoạn (AD-4, Story 2.1 sở hữu
    /// việc tách).
    pub source_text: String,
    /// `work.source_lang` — `"zh"` hoặc `"en"`, trường **bất biến** ghi lúc tạo (AD-18).
    /// Panel Source dùng đúng trường này để quyết có tab Hán Việt hay không (AC3), không
    /// không đoán từ nội dung `source_text`.
    pub source_lang: String,
}

/// Tác phẩm đang mở ⇒ lỗi *chưa mở Tác phẩm nào*, và đó là câu đúng theo nghĩa đen.
///
/// Đi qua `IpcError::new` với `MessageKey::WorkNoneOpen` — không phải một lỗi kho
/// (`StoreError`), nên nó không thuộc từ vựng `store.*` (§Quyết định của Story 1.16).
///
/// ⚠️ Riêng tư trở lại từ 2026-08-11: Story 1.20 từng nâng nó lên `pub(crate)` để
/// `commands::pinned` tái dùng, nhưng lượt Ice ký lại chuyển mục ghim sang `global.db` —
/// nơi *"chưa mở Tác phẩm nào"* **không phải** một câu có nghĩa. Đọc Chương lại là chỗ duy
/// nhất nói câu đó, nên nó về đúng phạm vi cũ.
///
/// ⚠️ `pub(crate)` **trở lại** từ 2026-08-11 (Story 2.1), và điều kiện hạ phạm vi ở trên
/// không còn đúng: `commands::segment` tách một Chương **của Tác phẩm đang mở**, nên với nó
/// câu *"chưa mở Tác phẩm nào"* là câu đúng theo nghĩa đen — khác hẳn ca mục ghim. Hai chỗ
/// gọi, **một** khoá; một khoá thứ hai cho cùng câu là hai chuỗi phải giữ khớp nhau bằng
/// kỷ luật.
pub(crate) fn no_work_open() -> IpcError {
    IpcError::new(
        "work.none_open",
        MessageKey::WorkNoneOpen,
        std::collections::BTreeMap::new(),
        false,
    )
}

/// Hàng `chapter` được chỉ **không có** trong `project.db` đang mở.
///
/// 🔵 **THÊM 2026-08-18 (Story 2.11)** — đóng món nợ `deferred-work.md §*Deferred from: 1-14-khung-bon-panel (2026-08-06)*`. Trước đây
/// `conn.query_row(...)` ném `QueryReturnedNoRows` khi bảng `chapter` rỗng, đi qua
/// `From<StoreError>` thành `store.read_failed`, và người dùng đọc *"khong mo duoc kho du
/// lieu"* cho một Tác phẩm hoàn toàn lành lặn — một câu **sai về loại**: không tệp nào hỏng.
///
/// ⚠️ **Tái dùng `MessageKey::SegmentChapterNotFound`, KHÔNG một khoá thứ hai.** Cùng câu,
/// cùng nghĩa, cùng tham số `chapter_id`; hai khoá cho cùng một câu là hai chuỗi phải giữ
/// khớp nhau bằng kỷ luật. Cùng lập luận `no_work_open` ở trên đã đi qua hai lần.
///
/// ⚠️ `pub(crate)` từ 2026-08-27 (Story 5.4): `commands::lifecycle::set_chapter_status` tái
/// dùng ĐÚNG hàm này cho ca "`chapter_id` không tồn tại" — cùng lý do `no_work_open` đã lên
/// `pub(crate)` trước đó, không đúc một bản chép thứ hai cho cùng một `IpcError`.
pub(crate) fn chapter_not_found(chapter_id: i64) -> IpcError {
    IpcError::new(
        "segment.chapter_not_found",
        MessageKey::SegmentChapterNotFound,
        std::collections::BTreeMap::from([("chapter_id".to_owned(), chapter_id.to_string())]),
        false,
    )
}

/// The open Chapter id, or `work.none_open` for a Work that has no Chapter left.
pub(crate) fn require_open_chapter(open: &OpenWork) -> Result<i64, IpcError> {
    open.chapter_id.ok_or_else(no_work_open)
}

/// Đặt CẢ HAI: con trỏ Chương đang mở trong bộ nhớ (`OpenWork::chapter_id`) VÀ
/// `work.last_chapter_id` trên đĩa — MỘT hàm cho cả hai để không có đường nào đổi cái này mà
/// quên đổi cái kia. Ghi ngay lập tức (một thao tác RỜI RẠC, không
/// qua bộ đệm auto-save của Editor — cùng lớp `set_chapter_status`).
///
/// Gọi SAU khi mọi kiểm tra khác (hàng `chapter` tồn tại, …) đã qua — cùng luật đã ghi ở
/// [`open_adjacent_chapter`]/[`open_chapter`]: con trỏ chỉ đổi SAU một lượt xác nhận thành
/// công, không trước.
pub(crate) fn set_open_chapter(
    open: &mut OpenWork,
    chapter_id: Option<i64>,
) -> Result<(), IpcError> {
    open.store.write(move |tx: &Transaction<'_>| {
        tx.execute("UPDATE work SET last_chapter_id = ?1", [chapter_id])
    })?;
    open.chapter_id = chapter_id;
    Ok(())
}

/// Đọc Chương đang mở — **hàm thuần, đây là thứ test gọi**.
///
/// 🔵 **SỬA 2026-08-18 (Story 2.11 · Quyết định #2(a), Ice ký).** Câu SQL cũ là
/// `SELECT ... FROM chapter ORDER BY ord LIMIT 1` — nó **suy ra** Chương đang mở thay vì
/// **hỏi** nó, và mệnh đề đứng sau nó *(một Tác phẩm có đúng một Chương)* hết đúng ngay lượt
/// Chương thứ hai tồn tại. Nay nó đọc [`OpenWork::chapter_id`], nguồn sự thật DUY NHẤT.
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - hàng `chapter` được chỉ vắng mặt ⇒ `segment.chapter_not_found` *(một lỗi **có tên** —
///   xem [`chapter_not_found`])*;
/// - đường đọc trượt (kho hỏng) ⇒ `store.read_failed` (qua `From<StoreError>`).
pub fn read_open_chapter(open: Option<&OpenWork>) -> Result<OpenChapter, IpcError> {
    // 🔵 SUA 2026-08-18 (Story 2.11) — ba dong o day truoc kia viet: "Epic 1 tao DUNG MOT
    // Chuong cho moi Tac pham, `ord = 1` (Story 1.15). Chon Chuong / chuyen Chuong la Epic 2
    // — khong thuoc pham vi story nay." Ve THU HAI da HET DUNG: story nay LA story do. Ve
    // thu nhat van dung ve mat du lieu (khong duong san pham nao sinh Chuong thu hai, mon no
    // co chu: Epic 6), nhung no khong con la mot tien de cua ma nay.
    let open = open.ok_or_else(no_work_open)?;
    let chapter_id = require_open_chapter(open)?;

    // 🔵 THEM 2026-08-21 (Story 3.4) — day la duong MO CHUONG ma deferred-work.md §*Deferred from: 1-11-ba-nhanh-truy-van-tieng-trung (2026-08-05)* cho
    // ham Jieba vao: khoi tao lanh vuot tran NFR2, va lan goi dau tien khong duoc phep roi
    // dung phim dau nguoi dung go. Ham nong o DAY (mot thao tac da chap nhan do tre vai
    // tram ms), khong trong than mot ham khop. Chi ham that su khi `source_lang` la tieng
    // Trung -- xem doc-comment cua `warm_jieba_for_source_lang`.
    crate::core::glossary::warm_jieba_for_source_lang(&open.meta.source_lang);

    // 🔴 `query_map().next()` chu KHONG `query_row`: `query_row` bien "0 hang" thanh mot
    // `QueryReturnedNoRows`, tuc mot loi KHO — xem `chapter_not_found`. `Option` o day la
    // mot trang thai san pham binh thuong, khong mot tep nao hong.
    let found = open.store.read(move |conn| {
        let mut stmt = conn.prepare("SELECT source_text FROM chapter WHERE id = ?1")?;
        let mut rows = stmt.query_map([chapter_id], |row| row.get::<_, String>(0))?;
        rows.next().transpose()
    })?;

    let Some(source_text) = found else {
        return Err(chapter_not_found(chapter_id));
    };

    Ok(OpenChapter {
        chapter_id,
        source_text,
        source_lang: open.meta.source_lang.clone(),
    })
}

/// Hướng của một lượt chuyển Chương — **danh mục ĐÓNG hai giá trị**, Story 2.11 · FR26.
///
/// ⚠️ `#[serde(rename = …)]` **từng biến thể**, không `#[serde(rename_all)]` — đúng tiền lệ
/// `core::dict::QueryRoute`: một câu snake_case tự động đúng cho hai cái tên hôm nay nhưng
/// không đảm bảo cho một biến thể tương lai, còn rename từng cái là tường minh.
///
/// 🔴 **HAI giá trị, không một `i32` mang dấu.** Một `step: i32` cho phép `0`, `2`, `-7` —
/// ba giá trị không nghĩa mà mọi chỗ gọi phải tự từ chối, mỗi chỗ theo một cách.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub enum ChapterDirection {
    /// Chương kế tiếp theo thứ tự `(ord, id)` tăng dần.
    #[serde(rename = "next")]
    Next,
    /// Chương liền trước theo thứ tự `(ord, id)` giảm dần.
    #[serde(rename = "prev")]
    Prev,
}

/// Kết cục một lượt gọi [`open_adjacent_chapter`] — **phân biệt được**, không phải một
/// `Option` trần.
///
/// 🔴 **VÌ SAO KHÔNG CHỈ MỘT `Option<OpenChapter>`.** `project-context.md:473-499`:
/// *"Rỗng IM LẶNG bị cấm; rỗng CÓ LÝ DO thì không"*. Một `null` trên dây không tự nói vì sao
/// nó `null` — *"đã ở Chương đầu"* và *"đã ở Chương cuối"* là hai câu khác nhau trên màn
/// hình (AC4 đòi *"báo rõ đã ở biên"*), và webview không được phép suy ra chúng từ hướng nó
/// vừa gửi đi: suy ra là dựng một nguồn sự thật thứ hai cho cùng một dữ kiện.
///
/// ⚠️ Và **không** biến thể nào cho *"lỗi"*. Vượt biên **không phải một lỗi** — nó là một
/// kết cục hợp lệ của một thao tác hợp lệ. Lỗi đi bằng `Err(IpcError)`, đúng chỗ của nó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum ChapterSwitchOutcome {
    /// Con trỏ Chương **đã đổi** ⇒ trường `chapter` mang Chương mới.
    #[serde(rename = "moved")]
    Moved,
    /// Đã ở Chương **đầu**, lệnh *Chương trước* không đi đâu cả.
    #[serde(rename = "at-first")]
    AtFirst,
    /// Đã ở Chương **cuối**, lệnh *Chương sau* không đi đâu cả.
    #[serde(rename = "at-last")]
    AtLast,
}

/// Kết quả một lượt chuyển Chương — thứ đi ra qua dây. Story 2.11 · AC1 · AC2 · AC4.
///
/// ⚠️ `#[serde(rename_all = ...)]` KHÔNG đặt — cùng luật với mọi struct qua biên IPC.
/// Trường đi trên dây đúng tên này: `outcome` · `chapter`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ChapterSwitch {
    /// Vì sao lượt gọi kết thúc như nó đã kết thúc.
    pub outcome: ChapterSwitchOutcome,
    /// Chương **mới** — `Some` khi và chỉ khi `outcome == Moved`.
    ///
    /// 🔴 `None` ở biên là **có chủ ý**, không một chỗ tiết kiệm: `source_text` là nguyên
    /// khối văn bản của cả Chương *(9.850 câu ở Chương lớn nhất có thật)*, và trả lại đúng
    /// Chương cũ ở một lượt **không đổi** là mời webview đọc nó như một lượt **đã đổi**.
    pub chapter: Option<OpenChapter>,
}

/// **Mở Chương kề** theo một hướng — hàm thuần, đây là thứ test gọi. Story 2.11 · FR26.
///
/// Ice ký **Quyết định #3 đường (a)** ngày 2026-08-18: **Rust** quyết Chương kề, webview chỉ
/// nói **hướng**. Hai đường bị loại: `list_chapters()` + webview tự chọn *(webview phải mang
/// luật "kề là gì" ⇒ đụng AD-1)*, và thêm `chapter_id: Option<i64>` vào hai lệnh đọc *(hình
/// dạng mà chú thích ở `commands/segment.rs:773-775` cấm tường minh)*.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 SO SÁNH BỘ ĐÔI `(ord, id)` — VÀ `ord + 1` BỊ CẤM, KHÔNG PHẢI MỘT GU
/// ─────────────────────────────────────────────────────────────────────────────
/// `chapter.ord` **cố ý không `UNIQUE`** (`schema.rs:249`, doc-comment `:233-235`) và không
/// gì bảo đảm nó liên tục. Một cài đặt `WHERE ord = ?1 + 1` biên dịch sạch, đi qua **mọi**
/// cổng, và báo *"đã ở Chương cuối"* trên một Tác phẩm còn nguyên Chương phía sau ngay khi
/// `ord` thưa hoặc trùng. Lượt code review 2026-08-17 trên `commands/segment.rs` đã gọi đúng
/// tên lớp lỗi này: *"một phép trừ im lặng trỏ sai hàng"*.
///
/// ⇒ Vị từ là một so sánh **từ điển** trên bộ đôi: `(ord, id) > (ord0, id0)` viết ra thành
/// `ord > ?1 OR (ord = ?1 AND id > ?2)`, và thứ tự sắp xếp mang **cùng** hai khoá. Đúng khuôn
/// `commands/segment.rs` đã dùng cho lượt tìm câu liền trên.
///
/// ⚠️ **SQLite hiểu cú pháp `(a, b) > (?1, ?2)` từ 3.15**, và kho ghim sàn cao hơn thế nhiều
/// (FTS5 `trigram` đòi ≥ 3.34). Dạng viết tay ở đây được chọn **có chủ ý**: nó là dạng mà
/// planner dùng được index `(ord, id)` trên **mọi** phiên bản, và nó đọc ra thành đúng mệnh
/// đề mà doc-comment này vừa phát biểu.
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - đi được nhưng hàng đích biến mất giữa hai truy vấn ⇒ `segment.chapter_not_found`;
/// - đường đọc trượt ⇒ `store.read_failed`.
pub fn open_adjacent_chapter(
    open: Option<&mut OpenWork>,
    direction: ChapterDirection,
) -> Result<ChapterSwitch, IpcError> {
    let open = open.ok_or_else(no_work_open)?;
    let current = require_open_chapter(open)?;

    // 🔵 THEM 2026-08-21 (Story 3.4) — cung ly do da ghi o `read_open_chapter`: day cung la
    // mot duong MO CHUONG. Goi lap voi `read_open_chapter` khong ton gi (LazyLock chi chay
    // ham khoi tao dung mot lan, ~1us tu lan thu hai).
    crate::core::glossary::warm_jieba_for_source_lang(&open.meta.source_lang);

    // ⚠️ `ord` cua chinh Chuong dang mo — nua con lai cua bo doi. Doc trong CUNG mot lan
    // `read` voi luot tim hang ke: hai lan `read` la hai ket noi, va giua chung mot luot ghi
    // cua Epic 5 (sap lai Chuong) chen duoc vao.
    let found = open.store.read(move |conn| {
        let mut current_stmt = conn.prepare("SELECT ord FROM chapter WHERE id = ?1")?;
        let mut current_rows = current_stmt.query_map([current], |row| row.get::<_, i64>(0))?;
        let Some(current_ord) = current_rows.next().transpose()? else {
            // Hang dang mo bien mat ⇒ khong co "ke" nao co nghia. Bao bang mot `None` o
            // tang nay; tang tren doi no thanh mot loi CO TEN.
            return Ok(None);
        };

        let sql = match direction {
            ChapterDirection::Next => {
                "SELECT id, source_text FROM chapter \
                 WHERE ord > ?1 OR (ord = ?1 AND id > ?2) \
                 ORDER BY ord, id LIMIT 1"
            }
            ChapterDirection::Prev => {
                "SELECT id, source_text FROM chapter \
                 WHERE ord < ?1 OR (ord = ?1 AND id < ?2) \
                 ORDER BY ord DESC, id DESC LIMIT 1"
            }
        };

        let mut stmt = conn.prepare(sql)?;
        let mut rows = stmt.query_map((current_ord, current), |row| {
            let id: i64 = row.get(0)?;
            let source_text: String = row.get(1)?;
            Ok((id, source_text))
        })?;
        Ok(Some(rows.next().transpose()?))
    })?;

    let Some(neighbour) = found else {
        return Err(chapter_not_found(current));
    };

    let Some((chapter_id, source_text)) = neighbour else {
        // 🔴 KHONG quay vong. Cung luat, cung ly do da ghi bang chu o
        // `src/panels/segmentNavigation.ts:80-81` cho luot dieu huong CAU: mot luot quay vong
        // im lang dua nguoi dung ve dau ma khong dau hieu nao. AC4 doi mot bao hieu, va day
        // la cho no duoc sinh ra.
        return Ok(ChapterSwitch {
            outcome: match direction {
                ChapterDirection::Next => ChapterSwitchOutcome::AtLast,
                ChapterDirection::Prev => ChapterSwitchOutcome::AtFirst,
            },
            chapter: None,
        });
    };

    // 🔴 Con tro doi SAU khi truy van thanh cong, khong truoc. Dat truoc roi truy van truot
    // la de `OpenWork` tro vao mot Chuong ma webview chua bao gio nap.
    set_open_chapter(open, Some(chapter_id))?;

    Ok(ChapterSwitch {
        outcome: ChapterSwitchOutcome::Moved,
        chapter: Some(OpenChapter {
            chapter_id,
            source_text,
            source_lang: open.meta.source_lang.clone(),
        }),
    })
}

/// Một hàng của danh sách Chương — **THÊM Story 5.7 (AC2)**. KHÔNG `source_text` (§Never
/// của story: Chương lớn nhất có thật là 48.640 ký tự, và 2.000 hàng như thế là một lượt
/// IPC vô nghĩa cho một màn hình chỉ cần liệt kê).
///
/// ⚠️ `#[serde(rename_all = ...)]` KHÔNG đặt — cùng luật với mọi struct qua biên IPC.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ChapterRow {
    pub chapter_id: i64,
    pub ord: i64,
    /// `NULL` ⇒ Chương chưa đặt tên — webview dựng nhãn từ `ord` qua
    /// `t('mode.library.chapter_untitled', { ord })` (§Always: "danh sách rỗng phải nói vì
    /// sao nó rỗng" áp dụng tương tự cho một HÀNG thiếu dữ kiện — không để trống im lặng).
    pub title: Option<String>,
    /// Trạng thái vòng đời (`chapter.status`), chuỗi tự do ở tầng SQL — cưỡng chế ở tầng
    /// Rust gọi nó (`commands::lifecycle`), cùng khuôn `IndexedWork::status`.
    pub status: String,
    /// Số segment **còn sống** (`retired_at IS NULL`) — cùng bộ lọc [`super::super::segment`]
    /// dùng cho lưới Editor, không đếm cả hàng đã về hưu.
    pub segment_count: i64,
    /// **THÊM 2026-09-10 (Story 6.15, FR128/AD-43)** — bốn cột xuất xứ `chapter.origin_*`.
    /// `None` ⇔ chưa tìm thấy/chưa ai nhập (Chương từ tệp/dán tay, hoặc trang web khai
    /// thiếu). Không cưỡng chế khuôn nào — cột SQL là `TEXT` tự do.
    pub origin_author: Option<String>,
    pub origin_site_name: Option<String>,
    pub origin_url: Option<String>,
    pub origin_published_at: Option<String>,
    /// Câu sống thuộc bản dịch (không `is_omitted`): mẫu số của tiến độ `translated_count`.
    pub in_translation_count: i64,
    /// Câu sống thuộc bản dịch (không `is_omitted`) đã có chữ dịch — cùng định nghĩa với màn
    /// Xuất (`core::export::scope`). `0` khi Chương chưa có câu nào.
    pub translated_count: i64,
    /// Câu sống thuộc bản dịch chưa ở trạng thái `confirmed`. Câu `is_omitted` không tính.
    pub unconfirmed_count: i64,
    /// Live sentences still marked unlinked by a bilingual "Nhập luôn" import.
    pub unlinked_count: i64,
    /// ISO-8601 UTC: the later of `chapter.updated_at` and the Chapter's last sentence confirmation
    /// (`segment_version.created_at`); unconfirmed drafts do not move it.
    pub updated_at: String,
}

/// **Liệt kê Chương của Tác phẩm đang mở** — hàm thuần, đây là thứ test gọi. Story 5.7,
/// AC2.
///
/// Sắp theo `(ord, id)` — cùng bộ đôi so sánh mà [`open_adjacent_chapter`] đã dùng, đúng
/// khuôn: `ord` không `UNIQUE` (schema.rs), nên khoá phụ `id` giữ thứ tự ỔN ĐỊNH khi hai
/// Chương trùng `ord`.
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - đường đọc trượt ⇒ `store.read_failed`.
pub fn list_chapters(open: Option<&OpenWork>) -> Result<Vec<ChapterRow>, IpcError> {
    let open = open.ok_or_else(no_work_open)?;
    fetch_chapter_rows(&open.store)
}

/// Câu SQL của [`list_chapters`], rút ra thành một hàm nhận thẳng `&Store` — **THÊM Story
/// 5.8**. `rename_chapter` gọi lại đúng câu này để trả `Vec<ChapterRow>` đã dựng lại (Task 6:
/// *"webview không phải đoán"*) mà không đúc một bản chép SQL thứ hai của cùng một câu.
fn fetch_chapter_rows(store: &Store) -> Result<Vec<ChapterRow>, IpcError> {
    let rows = store.read(|conn| {
        let mut stmt = conn.prepare(&format!(
            "SELECT c.id, c.ord, c.title, c.status, \
             (SELECT COUNT(*) FROM segment s WHERE s.chapter_id = c.id AND s.retired_at IS NULL), \
             c.origin_author, c.origin_site_name, c.origin_url, c.origin_published_at, \
             COALESCE(n.translated, 0), COALESCE(n.unconfirmed, 0), \
             MAX(c.updated_at, COALESCE(v.last_confirmed, c.updated_at)), \
             COALESCE(n.in_translation, 0), COALESCE(u.unlinked, 0) \
             FROM chapter c LEFT JOIN ( \
               SELECT chapter_id, COUNT(*) AS in_translation, SUM(NOT ({UNTRANSLATED_SQL})) AS translated, \
                      SUM(status <> 'confirmed') AS unconfirmed \
               FROM segment WHERE retired_at IS NULL AND {IN_TRANSLATION_SQL} \
               GROUP BY chapter_id) n ON n.chapter_id = c.id \
             LEFT JOIN ( \
               SELECT s.chapter_id, COUNT(*) AS unlinked \
               FROM segment_unlinked m JOIN segment s ON s.id = m.segment_id \
               WHERE s.retired_at IS NULL GROUP BY s.chapter_id) u ON u.chapter_id = c.id \
             LEFT JOIN ( \
               SELECT s.chapter_id, MAX(sv.created_at) AS last_confirmed \
               FROM segment_version sv JOIN segment s ON s.id = sv.segment_id \
               GROUP BY s.chapter_id) v ON v.chapter_id = c.id \
             ORDER BY c.ord, c.id"
        ))?;
        let mapped = stmt.query_map([], |row| {
            Ok(ChapterRow {
                chapter_id: row.get(0)?,
                ord: row.get(1)?,
                title: row.get(2)?,
                status: row.get(3)?,
                segment_count: row.get(4)?,
                origin_author: row.get(5)?,
                origin_site_name: row.get(6)?,
                origin_url: row.get(7)?,
                origin_published_at: row.get(8)?,
                translated_count: row.get(9)?,
                unconfirmed_count: row.get(10)?,
                updated_at: row.get(11)?,
                in_translation_count: row.get(12)?,
                unlinked_count: row.get(13)?,
            })
        })?;
        mapped.collect::<SqlResult<Vec<ChapterRow>>>()
    })?;

    Ok(rows)
}

/// **Mở một Chương đích danh** — hàm thuần, đây là thứ test gọi. Story 5.7, AC3.
///
/// 🔴 KIỂM hàng tồn tại TRƯỚC, dời `OpenWork::chapter_id` SAU khi truy vấn thành công —
/// đúng luật đã ghi ở [`open_adjacent_chapter`] (dòng *"Con trỏ đổi SAU khi truy vấn thành
/// công, không trước"*): đặt trước rồi truy vấn trượt là để `OpenWork` trỏ vào một Chương mà
/// webview chưa bao giờ nạp.
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - `chapter_id` không tồn tại ⇒ `segment.chapter_not_found` (tái dùng khoá đã có) — con
///   trỏ Chương **không đổi**;
/// - đường đọc trượt ⇒ `store.read_failed`.
pub fn open_chapter(open: Option<&mut OpenWork>, chapter_id: i64) -> Result<OpenChapter, IpcError> {
    let open = open.ok_or_else(no_work_open)?;

    let found = open.store.read(move |conn| {
        let mut stmt = conn.prepare("SELECT source_text FROM chapter WHERE id = ?1")?;
        let mut rows = stmt.query_map([chapter_id], |row| row.get::<_, String>(0))?;
        rows.next().transpose()
    })?;

    let Some(source_text) = found else {
        return Err(chapter_not_found(chapter_id));
    };

    // 🔵 THEM (Story 5.7) — cung ly do da ghi o `read_open_chapter`/`open_adjacent_chapter`:
    // day cung la mot duong MO CHUONG. Goi lap khong ton gi (LazyLock chi chay ham khoi tao
    // dung mot lan).
    crate::core::glossary::warm_jieba_for_source_lang(&open.meta.source_lang);

    // Con tro doi SAU khi truy van thanh cong — xem doc-comment cua ham nay.
    set_open_chapter(open, Some(chapter_id))?;

    Ok(OpenChapter {
        chapter_id,
        source_text,
        source_lang: open.meta.source_lang.clone(),
    })
}

// ═════════════════════════════════════════════════════════════════════════════════
// 🔴 STORY 5.8 — TỔ CHỨC LẠI CHƯƠNG SAU KHI NHẬP (FR15, AD-32)
// ═════════════════════════════════════════════════════════════════════════════════
// Bốn thao tác: đổi tên · dời lên/xuống · gộp vào Chương liền trước · tách tại một câu.
// AD-32 là mệnh đề nghiệm thu chính của cả bốn: gộp/tách đổi ĐÚNG HAI cột trên các hàng
// `segment` liên quan (`chapter_id` và `ord`) — không `retired_at`, không cột nào khác, và
// mọi hàng `segment_version` giữ nguyên từng byte (khác AD-5, gộp/tách SEGMENT).

/// Dời một Chương lên đã ở Chương đầu, hoặc gộp một Chương không có Chương liền trước —
/// cùng một sự thật cho hai lệnh khác nhau: *"không có hàng liền trước theo `(ord, id)`"*.
/// **0 hàng bị chạm.**
fn chapter_at_first(chapter_id: i64) -> IpcError {
    // ⚠️ `chapter_id` GIU o chu ky nhung KHONG di vao `params` — luot ra 2026-08-29. Ba cau nay
    // ban ra o mot thao tac THUONG NHAT (bam "Doi len" tren Chuong dau), va mot `chapter.id`
    // (`AUTOINCREMENT`, cuc bo trong tung `project.db`) khong khop mot con so nao nguoi dung
    // nhin thay tren man hinh -- danh sach hien `chapter.ord`, khong hien `id`. Tien le:
    // `MessageKey::LibraryRootInvalid` ("Khong tham so: duong dan cu the khong phai du lieu can
    // thiet cho cau nay"). Tham so giu o chu ky vi chuoi chan doan cua tang goi van dung no.
    let _ = chapter_id;
    IpcError::new(
        "chapter.at_first",
        MessageKey::ChapterAtFirst,
        std::collections::BTreeMap::new(),
        false,
    )
}

/// Dời một Chương xuống đã ở Chương cuối — không có hàng liền sau theo `(ord, id)`.
/// **0 hàng bị chạm.**
fn chapter_at_last(chapter_id: i64) -> IpcError {
    // ⚠️ `chapter_id` GIU o chu ky nhung KHONG di vao `params` — luot ra 2026-08-29. Ba cau nay
    // ban ra o mot thao tac THUONG NHAT (bam "Doi len" tren Chuong dau), va mot `chapter.id`
    // (`AUTOINCREMENT`, cuc bo trong tung `project.db`) khong khop mot con so nao nguoi dung
    // nhin thay tren man hinh -- danh sach hien `chapter.ord`, khong hien `id`. Tien le:
    // `MessageKey::LibraryRootInvalid` ("Khong tham so: duong dan cu the khong phai du lieu can
    // thiet cho cau nay"). Tham so giu o chu ky vi chuoi chan doan cua tang goi van dung no.
    let _ = chapter_id;
    IpcError::new(
        "chapter.at_last",
        MessageKey::ChapterAtLast,
        std::collections::BTreeMap::new(),
        false,
    )
}

/// Gộp nhiều Chương mà tập chọn có dưới hai Chương, hoặc không liền nhau theo `(ord, id)`.
/// **0 hàng bị chạm.**
fn chapter_merge_not_contiguous() -> IpcError {
    IpcError::new(
        "chapter.merge_not_contiguous",
        MessageKey::ChapterMergeNotContiguous,
        std::collections::BTreeMap::new(),
        false,
    )
}

/// Tách tại một câu để lại Chương đứng trước RỖNG — không hàng SỐNG nào còn đứng trước điểm
/// cắt trong Chương đó. **0 hàng bị chạm.** `chapter_id` là Chương sẽ bị để rỗng (Chương đang
/// mở, phía trước điểm cắt).
fn chapter_split_leaves_empty(chapter_id: i64) -> IpcError {
    // ⚠️ `chapter_id` GIU o chu ky nhung KHONG di vao `params` — luot ra 2026-08-29. Ba cau nay
    // ban ra o mot thao tac THUONG NHAT (bam "Doi len" tren Chuong dau), va mot `chapter.id`
    // (`AUTOINCREMENT`, cuc bo trong tung `project.db`) khong khop mot con so nao nguoi dung
    // nhin thay tren man hinh -- danh sach hien `chapter.ord`, khong hien `id`. Tien le:
    // `MessageKey::LibraryRootInvalid` ("Khong tham so: duong dan cu the khong phai du lieu can
    // thiet cho cau nay"). Tham so giu o chu ky vi chuoi chan doan cua tang goi van dung no.
    let _ = chapter_id;
    IpcError::new(
        "chapter.split_leaves_empty",
        MessageKey::ChapterSplitLeavesEmpty,
        std::collections::BTreeMap::new(),
        false,
    )
}

/// **Chuẩn hoá `chapter.ord` về `1..N`** theo `(ord, id)`, chạy ĐẦU mọi giao dịch tổ chức —
/// Task 5 của story.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO BƯỚC NÀY BẮT BUỘC, VÀ VÌ SAO `WHERE ord <> ?1`
/// ─────────────────────────────────────────────────────────────────────────────
/// `chapter.ord` cố ý KHÔNG `UNIQUE` và không hứa liên tục (`schema.rs::CHAPTER_DDL`) — đúng
/// khuôn `segment.ord`. Một phép `ord ± 1` trần trên một dãy thưa/trùng (`5, 5, 9`) trỏ sai
/// hàng hoặc thành no-op im lặng, đúng lớp lỗi mà `open_adjacent_chapter` đã phải viết so
/// sánh bộ đôi `(ord, id)` để tránh. Chuẩn hoá MỘT LẦN ở đầu mỗi giao dịch làm mọi phép còn
/// lại (hoán vị, chèn ở `ordA + 1`, tịnh tiến `± 1`) là số học AN TOÀN trên một dãy `1..N`
/// liên tục.
///
/// `WHERE ord <> ?1` chỉ `UPDATE` những hàng THẬT SỰ đổi — một Chương đã đúng vị trí không bị
/// đụng, nên `chapter.updated_at` của nó (KHÔNG có trong câu `UPDATE` này, xem bên dưới)
/// không nhảy oan. Chuẩn hoá là một phép SẮP LẠI, không phải một phép ghi nội dung — cùng
/// triết lý `ord` dời bằng phép tịnh tiến của segment (§Design Notes): nó không đổi
/// `updated_at`.
pub(crate) fn normalize_chapter_ord(tx: &Transaction<'_>) -> SqlResult<()> {
    let ids: Vec<i64> = {
        let mut stmt = tx.prepare("SELECT id FROM chapter ORDER BY ord, id")?;
        let rows = stmt.query_map([], |row| row.get::<_, i64>(0))?;
        rows.collect::<SqlResult<Vec<i64>>>()?
    };

    let mut stmt = tx.prepare("UPDATE chapter SET ord = ?1 WHERE id = ?2 AND ord <> ?1")?;
    for (index, id) in ids.into_iter().enumerate() {
        // `index` bắt đầu từ 0 -- `ord` đánh số từ 1 (AD-3, tiền đề của Story 2.10).
        let new_ord = i64::try_from(index).unwrap_or(i64::MAX) + 1;
        stmt.execute((new_ord, id))?;
    }
    Ok(())
}

/// **Đổi tên một Chương** — hàm thuần, đây là thứ test gọi. Story 5.8, Task 6.
///
/// `str::trim()` của RUST, không `trim()` của SQLite (§Always: SQLite chỉ cắt dấu cách
/// ASCII, đo 2026-08-19 — một tên chỉ gồm U+3000 sẽ lọt xuống đĩa thành "có chữ" mà màn hình
/// hiện ra trống). Rỗng sau khi cắt ⇒ `NULL` — *chưa đặt tên*, một trạng thái hợp lệ, không
/// một lỗi.
///
/// Trả `Vec<ChapterRow>` đã dựng lại để webview không phải đoán (Task 6) — dù chỗ gọi hôm
/// nay (`libraryChapters.ts::renameCurrentChapter`) vẫn tự `loadChapters()` sau đó theo đúng
/// khuôn ba thao tác kia; giá trị trả về ở đây là để bề mặt IPC tự đủ, không bắt chỗ gọi
/// phải biết "gọi `list_chapters` lần hai để thấy tên mới".
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - `chapter_id` không tồn tại ⇒ `segment.chapter_not_found` (tái dùng khoá đã có) — **0
///   hàng `segment` nào bị chạm**, và bản thân `chapter` cũng khớp 0 hàng.
pub fn rename_chapter(
    open: Option<&mut OpenWork>,
    chapter_id: i64,
    title: &str,
) -> Result<Vec<ChapterRow>, IpcError> {
    let open = open.ok_or_else(no_work_open)?;

    let trimmed = title.trim();
    let title_value: Option<String> = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    };

    let touched: usize = open.store.write(move |tx: &Transaction<'_>| {
        tx.execute(
            "UPDATE chapter SET title = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') \
             WHERE id = ?2",
            (title_value, chapter_id),
        )
    })?;

    if touched == 0 {
        return Err(chapter_not_found(chapter_id));
    }

    crate::commands::lifecycle::write_lifecycle_after_change(open)?;
    fetch_chapter_rows(&open.store)
}

/// **THÊM 2026-09-10 (Story 6.15, FR128/AD-43)** — sửa bốn ô xuất xứ của một Chương ĐÃ TRÊN
/// ĐĨA, từ danh sách Chương. Hàm thuần, đây là thứ test gọi — vỏ IPC ở `mod wire`. Khuôn ĐẦY
/// ĐỦ chép từ [`rename_chapter`] ngay trên (§Boundaries của story: "mọi lượt ghi vào `chapter`
/// phải đi qua khuôn bốn bước `lifecycle::write_lifecycle_after_change`").
///
/// Mỗi trong bốn tham số `str::trim()` rồi rỗng ⇒ `NULL` (cột về "không tìm thấy"), cùng luật
/// `title` của `rename_chapter` — không phải một luật MỚI riêng cho xuất xứ.
///
/// 🔵 **2026-09-15 (spec AI-7)** — câu ngay trên không còn đúng: mỗi trong bốn tham số nay đi
/// qua [`webimport::chapter_origin_trim_or_none`], rỗng sau khi cắt ⇒ `NULL` (cột về "không
/// tìm thấy") — nhưng KHÔNG còn "cùng luật `title`" nữa. `title` vẫn dùng `str::trim()` trần;
/// bốn cột xuất xứ dùng luật cắt riêng khớp JS `.trim()` (`White_Space ∖ {U+0085} ∪ {U+FEFF}`)
/// vì đây là trường người dùng đối chiếu với một màn xem trước chạy JS, không phải một tiêu
/// đề gõ tại chỗ. Xem doc-comment `core::webimport::chapter_origin::is_chapter_origin_trim_char`.
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - `chapter_id` không tồn tại ⇒ `segment.chapter_not_found` (tái dùng khoá đã có) — **0
///   hàng `segment` nào bị chạm**, và bản thân `chapter` cũng khớp 0 hàng.
///
/// `apply_through_ord: Some(ord)` writes all four origin fields to every Chapter whose
/// `ord` lies between the edited Chapter and `ord` (inclusive, either order); `None` keeps
/// the old behavior of touching only the edited Chapter.
pub fn update_chapter_origin(
    open: Option<&mut OpenWork>,
    chapter_id: i64,
    author: &str,
    site_name: &str,
    url: &str,
    published_at: &str,
    apply_through_ord: Option<i64>,
) -> Result<Vec<ChapterRow>, IpcError> {
    let open = open.ok_or_else(no_work_open)?;

    let author_value = webimport::chapter_origin_trim_or_none(author);
    let site_name_value = webimport::chapter_origin_trim_or_none(site_name);
    let url_value = webimport::chapter_origin_trim_or_none(url);
    let published_at_value = webimport::chapter_origin_trim_or_none(published_at);

    let touched: usize =
        open.store.write(move |tx: &Transaction<'_>| {
            let Some(through_ord) = apply_through_ord else {
                return tx.execute(
                "UPDATE chapter SET origin_author = ?1, origin_site_name = ?2, origin_url = ?3, \
                 origin_published_at = ?4, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') \
                 WHERE id = ?5",
                (author_value, site_name_value, url_value, published_at_value, chapter_id),
            );
            };

            let start_ord =
                match tx.query_row("SELECT ord FROM chapter WHERE id = ?1", [chapter_id], |r| {
                    r.get::<_, i64>(0)
                }) {
                    Ok(ord) => ord,
                    // A missing chapter maps to the same touched == 0 sentinel as a real
                    // 0-row UPDATE, so the caller's not-found check covers both branches.
                    Err(crate::core::store::SqlError::QueryReturnedNoRows) => return Ok(0),
                    Err(err) => return Err(err),
                };
            let (lo, hi) = if start_ord <= through_ord {
                (start_ord, through_ord)
            } else {
                (through_ord, start_ord)
            };

            tx.execute(
                "UPDATE chapter SET origin_author = ?1, origin_site_name = ?2, origin_url = ?3, \
             origin_published_at = ?4, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') \
             WHERE ord BETWEEN ?5 AND ?6",
                (
                    author_value,
                    site_name_value,
                    url_value,
                    published_at_value,
                    lo,
                    hi,
                ),
            )
        })?;

    if touched == 0 {
        return Err(chapter_not_found(chapter_id));
    }

    crate::commands::lifecycle::write_lifecycle_after_change(open)?;
    fetch_chapter_rows(&open.store)
}

/// **Dời một Chương lên/xuống** — hoán vị `ord` với hàng liền kề — hàm thuần, đây là thứ test
/// gọi. Story 5.8, Task 7.
///
/// Tìm hàng kề bằng ĐÚNG câu SQL của [`open_adjacent_chapter`] (so sánh bộ đôi `(ord, id)`,
/// không `ord ± 1` trần — xem doc-comment của hàm đó). `ChapterDirection::Prev` = *dời lên*
/// (hoán vị với Chương liền TRƯỚC, biên là *"đã ở đầu"*); `ChapterDirection::Next` = *dời
/// xuống* (hoán vị với Chương liền SAU, biên là *"đã ở cuối"*) — cùng chiều ngữ nghĩa
/// `open_adjacent_chapter` đã dùng cho *"Chương trước/sau"*.
///
/// 🔴 **Chỉ cột `ord` đổi trên đúng hai hàng** (§I/O Matrix) — câu `UPDATE` của lượt hoán vị
/// KHÔNG mang `updated_at`: đây là một phép SẮP LẠI, không phải một phép ghi nội dung, cùng
/// lý lẽ đã ghi ở [`normalize_chapter_ord`].
///
/// 🔵 **THÊM 2026-09-09 (vòng rà đối kháng 3, mục T8) — đây là đường TỔ CHỨC LẠI Chương THỨ
/// TƯ (cùng họ với gộp/tách Chương, gộp/tách câu — xem "duy trì hàng `asset` qua bốn đường
/// tổ chức lại Chương" ở `core::store::schema::ASSET_DDL`), và là đường DUY NHẤT trong bốn
/// đường đó KHÔNG chạm bảng `asset`.** Lý do: hàm này chỉ hoán vị `chapter.ord` giữa HAI hàng
/// `chapter` — nó không đổi `chapter_id` của bất kỳ `segment`/`asset` nào, và không đổi
/// `segment.ord` (thứ tự CÂU bên trong mỗi Chương không đổi, chỉ thứ tự CHƯƠNG với nhau đổi).
/// `asset.chapter_id`/`anchor_after_segment_ord` vì thế không có lý do gì phải đổi theo một
/// lượt gọi hàm này — xem ca
/// `moving_a_chapter_up_or_down_never_touches_any_asset_row_byte_for_byte`
/// (`tests/project_contract.rs`) cho bằng chứng đo được, không chỉ suy luận.
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - `chapter_id` không tồn tại ⇒ `segment.chapter_not_found` (tái dùng khoá đã có), **0 hàng
///   bị chạm** — xem khối 🔴 trong thân hàm cho phép đo đã bắt được lỗ này;
/// - đã ở biên (không có hàng kề theo hướng đã chọn) ⇒ `err.chapter.at_first` /
///   `err.chapter.at_last`, **0 hàng bị chạm** — không một `Ok` im lặng.
pub fn move_chapter(
    open: Option<&mut OpenWork>,
    chapter_id: i64,
    direction: ChapterDirection,
) -> Result<(), IpcError> {
    let open = open.ok_or_else(no_work_open)?;

    let at_boundary: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    let at_boundary_in = Arc::clone(&at_boundary);
    let khong_ton_tai: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    let khong_ton_tai_in = Arc::clone(&khong_ton_tai);

    let touched: usize = open.store.write(move |tx: &Transaction<'_>| {
        // 🔴 KIEM HANG TON TAI TRUOC MOI THU KHAC, KE CA TRUOC `normalize_chapter_ord`:
        // `normalize_chapter_ord(tx)?` chay TRUOC kiem hang ton tai se DANH LAI `ord` that su
        // cho MOI Chuong con song, roi moi phat hien `chapter_id` la va tra `Ok(0)` —
        // `Store::write` van COMMIT boi vi `Ok` la `Ok`, du "0 hang bi cham" chi dung cho
        // BANG `chapter`. Duong tach Chuong (`:988`) da lam DUNG thu tu nay tu truoc; hai ham
        // nay giờ khop no.
        //
        // Khong co khoi kiem nay, `query_row` duoi day tra `QueryReturnedNoRows` cho mot
        // `chapter_id` la, va `Store::write` goi no thanh `StoreError::WriteFailed` ⇒ nguoi
        // dung doc mot cau LOI KHO ("khong ghi duoc kho du lieu") cho mot Tac pham hoan toan
        // lanh lan, trong khi `rename_chapter` ngay tren tra `segment.chapter_not_found` cho
        // đúng ca đó.
        //
        // ⚠️ Day DUNG lop loi ma Story 2.11 da sua MOT LAN cho `chapter_not_found` (xem
        // doc-comment cua ham do: mot cau SAI VE LOAI, khong tep nao hong). Mot lop loi da co
        // ten ma lai lot lai o hai ham moi la ly do khoi nay mang chu ky nay thay vi mot dong
        // `?` im lang.
        let ton_tai: i64 = tx.query_row(
            "SELECT COUNT(*) FROM chapter WHERE id = ?1",
            [chapter_id],
            |row| row.get(0),
        )?;
        if ton_tai == 0 {
            *khong_ton_tai_in
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = true;
            return Ok(0);
        }

        normalize_chapter_ord(tx)?;

        let current_ord: i64 = tx.query_row(
            "SELECT ord FROM chapter WHERE id = ?1",
            [chapter_id],
            |row| row.get(0),
        )?;

        // Cùng câu SQL của `open_adjacent_chapter` -- Task 7 đòi đúng chữ.
        let sql = match direction {
            ChapterDirection::Next => {
                "SELECT id, ord FROM chapter \
                 WHERE ord > ?1 OR (ord = ?1 AND id > ?2) \
                 ORDER BY ord, id LIMIT 1"
            }
            ChapterDirection::Prev => {
                "SELECT id, ord FROM chapter \
                 WHERE ord < ?1 OR (ord = ?1 AND id < ?2) \
                 ORDER BY ord DESC, id DESC LIMIT 1"
            }
        };

        let neighbour: Option<(i64, i64)> = {
            let mut stmt = tx.prepare(sql)?;
            let mut rows = stmt.query_map((current_ord, chapter_id), |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
            })?;
            rows.next().transpose()?
        };

        let Some((neighbour_id, neighbour_ord)) = neighbour else {
            *at_boundary_in
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = true;
            return Ok(0);
        };

        // 🔴 Chỉ cột `ord` đổi -- xem doc-comment cua ham nay.
        tx.execute(
            "UPDATE chapter SET ord = ?1 WHERE id = ?2",
            (neighbour_ord, chapter_id),
        )?;
        tx.execute(
            "UPDATE chapter SET ord = ?1 WHERE id = ?2",
            (current_ord, neighbour_id),
        )?;
        Ok(2)
    })?;

    if touched == 0 {
        if *khong_ton_tai
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            return Err(chapter_not_found(chapter_id));
        }
        if *at_boundary
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            return Err(match direction {
                ChapterDirection::Next => chapter_at_last(chapter_id),
                ChapterDirection::Prev => chapter_at_first(chapter_id),
            });
        }
    }

    crate::commands::lifecycle::write_lifecycle_after_change(open)?;
    Ok(())
}

/// **Gộp nhiều Chương liền nhau thành Chương đầu của dải** — hàm thuần, đây là thứ test gọi.
/// Mỗi Chương sau Chương đầu được gộp vào Chương liền trước nó, TẤT CẢ trong một giao dịch:
/// một bước hỏng thì không Chương nào đổi. Trả danh sách Chương dựng lại.
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - `chapter_id` không tồn tại ⇒ `segment.chapter_not_found`, không ghi gì;
/// - ít hơn hai Chương khác nhau, hoặc không liền nhau theo `(ord, id)` ⇒
///   `err.chapter.merge_not_contiguous`, không ghi gì.
pub fn merge_chapters(
    open: Option<&mut OpenWork>,
    chapter_ids: &[i64],
) -> Result<Vec<ChapterRow>, IpcError> {
    let open = open.ok_or_else(no_work_open)?;

    let wanted: std::collections::BTreeSet<i64> = chapter_ids.iter().copied().collect();
    let wanted_in = wanted.clone();

    enum Outcome {
        NotFound(i64),
        NotContiguous,
        Merged { first: i64 },
    }

    let outcome = open.store.write(move |tx: &Transaction<'_>| {
        let ordered: Vec<i64> = {
            let mut stmt = tx.prepare("SELECT id FROM chapter ORDER BY ord, id")?;
            let rows = stmt.query_map([], |row| row.get::<_, i64>(0))?;
            rows.collect::<SqlResult<Vec<i64>>>()?
        };
        if let Some(missing) = wanted_in.iter().find(|id| !ordered.contains(id)) {
            return Ok(Outcome::NotFound(*missing));
        }
        let positions: Vec<usize> = ordered
            .iter()
            .enumerate()
            .filter(|(_, id)| wanted_in.contains(id))
            .map(|(index, _)| index)
            .collect();
        let contiguous = positions.windows(2).all(|pair| pair[1] == pair[0] + 1);
        if positions.len() < 2 || !contiguous {
            return Ok(Outcome::NotContiguous);
        }
        let run: Vec<i64> = positions.iter().map(|&index| ordered[index]).collect();
        for id in run.iter().skip(1) {
            if !matches!(merge_into_previous_tx(tx, *id)?, MergeStep::Merged) {
                return Err(crate::core::store::SqlError::QueryReturnedNoRows);
            }
        }
        Ok(Outcome::Merged { first: run[0] })
    })?;

    let first = match outcome {
        Outcome::NotFound(id) => return Err(chapter_not_found(id)),
        Outcome::NotContiguous => return Err(chapter_merge_not_contiguous()),
        Outcome::Merged { first } => first,
    };

    if open.chapter_id.is_some_and(|id| wanted.contains(&id)) {
        set_open_chapter(open, Some(first))?;
    }

    crate::commands::lifecycle::write_lifecycle_after_change(open)?;
    fetch_chapter_rows(&open.store)
}

/// Kết cục của một bước gộp trong giao dịch đang mở.
enum MergeStep {
    NotFound,
    NoPrevious,
    Merged,
}

/// Thân giao dịch của việc gộp một Chương vào Chương liền trước nó; chạy trong giao dịch của
/// người gọi để [`merge_chapters`] gọi lặp mà vẫn là MỘT giao dịch. `NotFound` và `NoPrevious`
/// trả về TRƯỚC mọi câu ghi của bước đó.
fn merge_into_previous_tx(tx: &Transaction<'_>, chapter_id: i64) -> SqlResult<MergeStep> {
    // Must precede `normalize_chapter_ord`: a renumbering that commits before an unknown
    // `chapter_id` is detected would still be persisted.
    let ton_tai: i64 = tx.query_row(
        "SELECT COUNT(*) FROM chapter WHERE id = ?1",
        [chapter_id],
        |row| row.get(0),
    )?;
    if ton_tai == 0 {
        return Ok(MergeStep::NotFound);
    }

    normalize_chapter_ord(tx)?;

    let b_ord: i64 = tx.query_row(
        "SELECT ord FROM chapter WHERE id = ?1",
        [chapter_id],
        |row| row.get(0),
    )?;

    let previous: Option<(i64, String)> = {
        let mut stmt = tx.prepare(
            "SELECT id, status FROM chapter \
             WHERE ord < ?1 OR (ord = ?1 AND id < ?2) \
             ORDER BY ord DESC, id DESC LIMIT 1",
        )?;
        let mut rows = stmt.query_map((b_ord, chapter_id), |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.next().transpose()?
    };

    let Some((a_id, a_status)) = previous else {
        return Ok(MergeStep::NoPrevious);
    };

    let b_status: String = tx.query_row(
        "SELECT status FROM chapter WHERE id = ?1",
        [chapter_id],
        |row| row.get(0),
    )?;

    let shift: i64 = tx.query_row(
        "SELECT COALESCE(MAX(ord), 0) FROM segment WHERE chapter_id = ?1",
        [a_id],
        |row| row.get(0),
    )?;

    // Retired rows move with the block; no `retired_at` filter on purpose.
    tx.execute(
        "UPDATE segment SET chapter_id = ?1, ord = ord + ?2 WHERE chapter_id = ?3",
        (a_id, shift, chapter_id),
    )?;

    tx.execute(
        "UPDATE asset SET chapter_id = ?1, anchor_after_segment_ord = anchor_after_segment_ord + ?2 \
         WHERE chapter_id = ?3",
        (a_id, shift, chapter_id),
    )?;

    let done = crate::core::lifecycle::LifecycleStatus::Done.as_str();
    let merged_status: String = if a_status == done && b_status != done {
        crate::core::lifecycle::LifecycleStatus::InProgress
            .as_str()
            .to_owned()
    } else {
        a_status
    };

    tx.execute(
        "UPDATE chapter SET source_text = source_text || char(10) || char(10) || \
         (SELECT source_text FROM chapter WHERE id = ?2), status = ?3, \
         updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = ?1",
        (a_id, chapter_id, merged_status),
    )?;

    tx.execute(
        "DELETE FROM chapter_position WHERE chapter_id = ?1",
        [chapter_id],
    )?;
    crate::core::glossary::copy_scan_pending(tx, chapter_id, a_id)?;
    crate::core::glossary::clear_scan_pending(tx, chapter_id)?;
    crate::core::export::delete_alignment_of_chapter(tx, chapter_id)?;
    tx.execute(
        "DELETE FROM review_row WHERE review_chapter_id IN \
         (SELECT id FROM review_chapter WHERE chapter_id = ?1)",
        [chapter_id],
    )?;
    tx.execute(
        "DELETE FROM review_chapter WHERE chapter_id = ?1",
        [chapter_id],
    )?;
    tx.execute(
        "UPDATE review_chapter SET stale_at = COALESCE(stale_at, strftime('%Y-%m-%dT%H:%M:%fZ','now')) \
         WHERE chapter_id = ?1",
        [a_id],
    )?;
    tx.execute("DELETE FROM chapter WHERE id = ?1", [chapter_id])?;
    tx.execute("UPDATE chapter SET ord = ord - 1 WHERE ord > ?1", [b_ord])?;

    Ok(MergeStep::Merged)
}

/// **Tách Chương đang mở tại một câu** — hàm thuần, đây là thứ test gọi. Story 5.8, Task 9.
/// Điểm tách sống ở Editor (`editorCaretSegmentId`), nên hàm này làm việc trên
/// `open.chapter_id`, KHÔNG nhận một `chapter_id` riêng — `segment_id` phải thuộc đúng Chương
/// ĐANG MỞ.
///
/// Chương mới (B) chèn ngay sau Chương đang mở (A); mọi hàng `segment` TẠI và SAU `(ord, id)`
/// của `s` -- SỐNG và VỀ HƯU -- đổi sang B, `ord` tịnh tiến để B đếm lại từ 1. `status` của B
/// chép từ A; `title` của B luôn `NULL` (một Chương mới tách chưa từng được ai đặt tên).
/// `source_text` của CẢ HAI Chương dựng lại từ phép nối `source_text` của segment CÒN SỐNG,
/// phân tách bằng `"\n"` (§Design Notes "Vì sao `source_text` của lượt TÁCH dựng lại từ
/// segment" -- không đường nào giữ nguyên byte ở lượt tách, và đây là phương án DUY NHẤT
/// không cần hai bản cài đặt của cùng một quy tắc).
///
/// # Lỗi
/// - chưa Tác phẩm nào mở ⇒ `work.none_open`;
/// - `segment_id` không tồn tại, đã VỀ HƯU, hoặc không thuộc Chương đang mở ⇒
///   `segment.not_found` (tái dùng [`crate::commands::segment::segment_not_found`]), **0
///   hàng bị chạm**;
/// - `s` là câu ĐẦU Chương (không còn hàng SỐNG nào đứng trước nó) ⇒
///   `err.chapter.split_leaves_empty`, **0 hàng bị chạm** -- một Chương rỗng không phải một
///   kết quả có nghĩa.
pub fn split_chapter_at_segment(
    open: Option<&mut OpenWork>,
    segment_id: i64,
) -> Result<(), IpcError> {
    let open = open.ok_or_else(no_work_open)?;
    let chapter_a = require_open_chapter(open)?;

    #[derive(Clone, Copy)]
    enum SplitRefusal {
        SegmentNotFound,
        LeavesEmpty,
    }
    let refusal: Arc<Mutex<Option<SplitRefusal>>> = Arc::new(Mutex::new(None));
    let refusal_in = Arc::clone(&refusal);

    let touched: usize = open.store.write(move |tx: &Transaction<'_>| {
        // ① `segment_id` phải là một hàng SỐNG của ĐÚNG Chương đang mở -- một segment về hưu
        // hoặc của Chương khác đọc lên GIỐNG HỆT "không tồn tại" từ góc nhìn của lệnh này.
        let found: Option<(i64, i64)> = {
            let mut stmt =
                tx.prepare("SELECT chapter_id, ord FROM segment WHERE id = ?1 AND retired_at IS NULL")?;
            let mut rows = stmt.query_map([segment_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
            })?;
            rows.next().transpose()?
        };

        let Some((seg_chapter_id, seg_ord)) = found else {
            *refusal_in
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(SplitRefusal::SegmentNotFound);
            return Ok(0);
        };
        if seg_chapter_id != chapter_a {
            *refusal_in
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(SplitRefusal::SegmentNotFound);
            return Ok(0);
        }

        // ② Không hàng SỐNG nào đứng trước `s` trong A ⇒ Chương A sẽ RỖNG sau lượt tách.
        let living_before: i64 = tx.query_row(
            "SELECT COUNT(*) FROM segment WHERE chapter_id = ?1 AND retired_at IS NULL \
             AND (ord < ?2 OR (ord = ?2 AND id < ?3))",
            (chapter_a, seg_ord, segment_id),
            |row| row.get(0),
        )?;
        if living_before == 0 {
            *refusal_in
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(SplitRefusal::LeavesEmpty);
            return Ok(0);
        }

        normalize_chapter_ord(tx)?;

        let (ord_a, status_a): (i64, String) = tx.query_row(
            "SELECT ord, status FROM chapter WHERE id = ?1",
            [chapter_a],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        tx.execute(
            "INSERT INTO chapter (ord, title, source_text, status, created_at, updated_at) \
             VALUES (?1, NULL, '', ?2, strftime('%Y-%m-%dT%H:%M:%fZ','now'), \
             strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
            (ord_a + 1, status_a),
        )?;
        let chapter_b = tx.last_insert_rowid();

        // Chương sau A (trừ B vừa chèn) tịnh tiến `+1` -- một phép SẮP LẠI, không `updated_at`.
        tx.execute(
            "UPDATE chapter SET ord = ord + 1 WHERE ord > ?1 AND id <> ?2",
            (ord_a, chapter_b),
        )?;

        tx.execute(
            "UPDATE review_chapter SET stale_at = COALESCE(stale_at, strftime('%Y-%m-%dT%H:%M:%fZ','now')) \
             WHERE chapter_id = ?1",
            [chapter_a],
        )?;

        // 🔴 Mọi hàng TẠI và SAU `(ord, id)` của `s` -- SỐNG và VỀ HƯU -- đổi sang B, không
        // mệnh đề `retired_at` nào lọc bớt. `seg_ord` đọc TRƯỚC chuẩn hoá vẫn đúng: chuẩn hoá
        // chỉ đổi `chapter.ord`, không đổi `segment.ord`.
        tx.execute(
            "UPDATE segment SET chapter_id = ?1, ord = ord - (?2 - 1) \
             WHERE chapter_id = ?3 AND (ord > ?2 OR (ord = ?2 AND id >= ?4))",
            (chapter_b, seg_ord, chapter_a, segment_id),
        )?;

        // 🔴 THÊM (Ice chốt 2026-09-09, "duy trì hàng `asset` qua bốn đường tổ chức lại
        // Chương") — hàng `asset` đi theo ĐÚNG nửa chứa vị trí neo của nó. `anchor_after_segment_ord`
        // = k nghĩa là "ngay sau segment thứ k (đếm 1..N, 0 = trước segment đầu)" theo đúng
        // đánh số CŨ của A. Segment mang `ord >= seg_ord` đổi sang B (dòng ngay trên) — một
        // ảnh neo tại k < seg_ord nằm TRỌN trong phần CÒN LẠI của A (không cần dời số, các
        // segment nó đếm vẫn giữ nguyên `ord` trong A); một ảnh neo tại k >= seg_ord nằm
        // SAU (hoặc ngay tại) segment ĐẦU TIÊN chuyển sang B, nên đổi Chương và dời số ĐÚNG
        // công thức hệt segment: `k - (seg_ord - 1)`. Không cần so `id` tie-break như segment
        // (segment có thể trùng `ord` giữa hàng SỐNG/VỀ HƯU; `asset.anchor_after_segment_ord`
        // không có khái niệm đó — một GIÁ TRỊ, ranh giới tại `seg_ord` là đủ, không mơ hồ).
        tx.execute(
            "UPDATE asset SET chapter_id = ?1, anchor_after_segment_ord = anchor_after_segment_ord - (?2 - 1) \
             WHERE chapter_id = ?3 AND anchor_after_segment_ord >= ?2",
            (chapter_b, seg_ord, chapter_a),
        )?;

        // Hàng vị trí ĐÃ DỜI theo câu -- xác định "đã dời" bằng cách đọc lại `chapter_id`
        // SAU lượt UPDATE ngay trên, không bằng một tập `id` tính tay ở Rust.
        tx.execute(
            "UPDATE chapter_position SET chapter_id = ?1 \
             WHERE chapter_id = ?2 AND segment_id IN \
             (SELECT id FROM segment WHERE chapter_id = ?1)",
            (chapter_b, chapter_a),
        )?;
        crate::core::glossary::copy_scan_pending(tx, chapter_a, chapter_b)?;

        // Dựng lại `source_text` của CẢ HAI Chương từ segment CÒN SỐNG, nối bằng "\n" --
        // §Design Notes.
        for id in [chapter_a, chapter_b] {
            let text: String = {
                let mut stmt = tx.prepare(
                    "SELECT source_text FROM segment WHERE chapter_id = ?1 AND retired_at IS NULL \
                     ORDER BY ord, id",
                )?;
                let parts = stmt
                    .query_map([id], |row| row.get::<_, String>(0))?
                    .collect::<SqlResult<Vec<String>>>()?;
                parts.join("\n")
            };
            tx.execute(
                "UPDATE chapter SET source_text = ?1, \
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = ?2",
                (text, id),
            )?;
        }

        Ok(1)
    })?;

    if touched == 0 {
        return Err(
            match *refusal
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
            {
                Some(SplitRefusal::SegmentNotFound) => {
                    crate::commands::segment::segment_not_found(segment_id)
                }
                Some(SplitRefusal::LeavesEmpty) => chapter_split_leaves_empty(chapter_a),
                // Không đường nào tới đây: `touched == 0` LUÔN đi kèm một trong hai nhánh từ chối
                // ở trên đã đặt `refusal`. Rơi về đây là một lỗi LẬP TRÌNH, không một ca nghiệp vụ
                // -- `Unknown` đúng vai của nó (xem doc-comment `IpcError::new`).
                None => IpcError::new(
                    "chapter.split_internal_error",
                    MessageKey::Unknown,
                    BTreeMap::new(),
                    false,
                ),
            },
        );
    }

    // 🔴 `open.chapter_id` GIỮ NGUYÊN A -- Chương đang mở không đổi định danh sau một lượt
    // tách; nó chỉ mất bớt vài câu cuối sang B.
    crate::commands::lifecycle::write_lifecycle_after_change(open)?;
    Ok(())
}

// ── Bốn hàm `*_indexed` -- khuôn `commands::lifecycle::set_chapter_status_indexed` -- cộng
// bước 4, dùng bởi `tests/**` để chứng minh `library_work` theo kịp SAU một lượt tổ chức. ────

/// [`rename_chapter`] cộng bước 4.
pub fn rename_chapter_indexed(
    open: Option<&mut OpenWork>,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: &std::path::Path,
    chapter_id: i64,
    title: &str,
) -> Result<Vec<ChapterRow>, IpcError> {
    crate::commands::lifecycle::finish_lifecycle_write(
        rename_chapter(open, chapter_id, title),
        indexer,
        global,
        root,
    )
}

/// [`move_chapter`] cộng bước 4.
pub fn move_chapter_indexed(
    open: Option<&mut OpenWork>,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: &std::path::Path,
    chapter_id: i64,
    direction: ChapterDirection,
) -> Result<(), IpcError> {
    crate::commands::lifecycle::finish_lifecycle_write(
        move_chapter(open, chapter_id, direction),
        indexer,
        global,
        root,
    )
}

/// [`merge_chapters`] cộng bước 4.
pub fn merge_chapters_indexed(
    open: Option<&mut OpenWork>,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: &std::path::Path,
    chapter_ids: &[i64],
) -> Result<Vec<ChapterRow>, IpcError> {
    crate::commands::lifecycle::finish_lifecycle_write(
        merge_chapters(open, chapter_ids),
        indexer,
        global,
        root,
    )
}

/// [`split_chapter_at_segment`] cộng bước 4.
pub fn split_chapter_at_segment_indexed(
    open: Option<&mut OpenWork>,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: &std::path::Path,
    segment_id: i64,
) -> Result<(), IpcError> {
    crate::commands::lifecycle::finish_lifecycle_write(
        split_chapter_at_segment(open, segment_id),
        indexer,
        global,
        root,
    )
}

/// Result of [`delete_chapter`] as the webview sees it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ChapterDeleted {
    pub disposition: crate::core::chapter_delete::Disposition,
    /// The `.atproj` folder is gone and the Work left the Library; no Work is open any more.
    pub work_removed: bool,
    /// Chapter the open pointer now rests on; `None` when no live Chapter is left.
    pub open_chapter_id: Option<i64>,
    /// Remaining Chapters in order; empty when the Work was removed.
    pub chapters: Vec<ChapterRow>,
}

/// A Work whose last Chapter is gone, taken out of `OpenWorkState` with its `Store` still open so
/// the caller can close it outside the lock.
#[derive(Debug)]
pub struct RemovedWork {
    pub open: OpenWork,
}

type DeleteStep = (ChapterDeleted, Option<RemovedWork>);

fn chapter_not_found_for_delete(chapter_id: i64) -> IpcError {
    IpcError::new(
        "chapter.not_found",
        MessageKey::ChapterNotFound,
        BTreeMap::from([("chapter_id".to_owned(), chapter_id.to_string())]),
        false,
    )
}

/// What [`delete_chapter`] would do to `chapter_id`, decided by the test it runs. Writes nothing.
///
/// # Errors
/// - no Work open => `work.none_open`;
/// - `chapter_id` not a `chapter` row => `err.chapter.not_found`.
pub fn delete_chapter_preview(
    open: Option<&OpenWork>,
    chapter_id: i64,
) -> Result<crate::core::chapter_delete::DeletePreview, IpcError> {
    let open = open.ok_or_else(no_work_open)?;
    open.store
        .read(move |conn| crate::core::chapter_delete::preview(conn, chapter_id))?
        .ok_or_else(|| chapter_not_found_for_delete(chapter_id))
}

/// Deletes one Chapter in a single write: outright when nothing in it is worth keeping, else soft
/// (moved to `chapter_deleted`, segments retired). Rust decides, never the webview. When neither
/// `chapter` nor `chapter_deleted` has a row left, the Work leaves `state` as a [`RemovedWork`]
/// for [`complete_chapter_delete`].
///
/// # Errors
/// - no Work open => `work.none_open`;
/// - `chapter_id` not a `chapter` row => `err.chapter.not_found`, no row touched.
pub fn delete_chapter(
    state: &mut Option<OpenWork>,
    chapter_id: i64,
) -> Result<DeleteStep, IpcError> {
    let open = state.as_mut().ok_or_else(no_work_open)?;
    let open_chapter_id = open.chapter_id;

    let outcome = open.store.write(move |tx: &Transaction<'_>| {
        crate::core::chapter_delete::delete_chapter_tx(tx, chapter_id, open_chapter_id)
    })?;
    let Some(outcome) = outcome else {
        return Err(chapter_not_found_for_delete(chapter_id));
    };

    if outcome.work_empty {
        let open = state.take().ok_or_else(no_work_open)?;
        return Ok((
            ChapterDeleted {
                disposition: outcome.disposition,
                work_removed: true,
                open_chapter_id: None,
                chapters: Vec::new(),
            },
            Some(RemovedWork { open }),
        ));
    }

    if outcome.next_open_chapter_id != open.chapter_id {
        set_open_chapter(open, outcome.next_open_chapter_id)?;
    }
    crate::commands::lifecycle::write_lifecycle_after_change(open)?;
    let chapters = fetch_chapter_rows(&open.store)?;
    Ok((
        ChapterDeleted {
            disposition: outcome.disposition,
            work_removed: false,
            open_chapter_id: open.chapter_id,
            chapters,
        },
        None,
    ))
}

/// Step 4 of [`delete_chapter`]. For a removed Work: close its `Store` (the caller has released
/// the `OpenWorkState` lock), delete the `.atproj` folder, then rebuild the index and forget the
/// orphan entry the rebuild writes for the vanished folder (FR99). A folder that cannot be
/// deleted is an error, never `work_removed`.
pub fn complete_chapter_delete(
    deleted: Result<DeleteStep, IpcError>,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: Option<&std::path::Path>,
) -> Result<ChapterDeleted, IpcError> {
    let reindex = || {
        if let Some(root) = root {
            crate::commands::lifecycle::reindex_after_lifecycle_write(indexer, global, root);
        }
    };
    let (result, removed) = deleted?;
    let Some(RemovedWork { open }) = removed else {
        reindex();
        return Ok(result);
    };

    remove_closed_work(open, indexer, global, root, IpcError::from)?;
    Ok(result)
}

/// Closes `open`'s `Store` (the caller has released the `OpenWorkState` lock), deletes its
/// `.atproj` folder, rebuilds the index and forgets the orphan entry the rebuild writes for the
/// vanished folder. The rebuild runs even when the folder could not be deleted.
pub fn remove_closed_work(
    open: OpenWork,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: Option<&std::path::Path>,
    folder_error: fn(crate::core::library::WorkError) -> IpcError,
) -> Result<(), IpcError> {
    let dir = open.dir.clone();
    let work_id = open.meta.work_id.clone();
    let name = open.meta.name.clone();
    open.store.close();
    drop(open);
    remove_work_folder_and_index(&dir, &work_id, &name, indexer, global, root, folder_error)
}

/// The tail of [`remove_closed_work`] for a Work whose `Store` is already closed.
pub fn remove_work_folder_and_index(
    dir: &std::path::Path,
    work_id: &str,
    name: &str,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: Option<&std::path::Path>,
    folder_error: fn(crate::core::library::WorkError) -> IpcError,
) -> Result<(), IpcError> {
    let folder = crate::core::library::delete_work_folder(dir, name);
    if let Some(root) = root {
        crate::commands::lifecycle::reindex_after_lifecycle_write(indexer, global, root);
    }
    folder.map_err(folder_error)?;
    if let Some(global) = global
        && let Err(err) = crate::core::library::orphan_store::forget(global, work_id)
    {
        eprintln!("work[delete] orphan_store::forget failed: {err}");
    }
    Ok(())
}

/// [`delete_chapter`] against the managed states of a running app: the write under the
/// `OpenWorkState` lock, then, outside it, the per-Work cleanup and the `Store` close when the
/// Work is removed (AC10), the folder deletion and the index rebuild.
pub fn delete_chapter_in_app<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    chapter_id: i64,
) -> Result<ChapterDeleted, IpcError> {
    use tauri::Manager as _;

    let Some(state) = app.try_state::<crate::commands::project::OpenWorkState>() else {
        return delete_chapter(&mut None, chapter_id).map(|(result, _)| result);
    };
    let deleted = {
        let mut guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        delete_chapter(&mut guard, chapter_id)
    };
    if matches!(&deleted, Ok((_, Some(_)))) {
        crate::commands::project::clear_closed_work_state(app);
    }
    let store = app.try_state::<Store>();
    let root = crate::commands::project::resolve_library_root(app, store.as_deref())
        .map_err(|err| {
            eprintln!("chapter[reindex] khong giai quyet duoc thu muc goc Library: {err:?}");
        })
        .ok();
    let indexer = app.try_state::<crate::core::library::indexer::Indexer>();
    complete_chapter_delete(
        deleted,
        indexer.as_deref(),
        store.as_deref(),
        root.as_deref(),
    )
}

/// [`delete_chapter`] plus step 4.
pub fn delete_chapter_indexed(
    state: &mut Option<OpenWork>,
    indexer: Option<&crate::core::library::indexer::Indexer>,
    global: Option<&Store>,
    root: Option<&std::path::Path>,
    chapter_id: i64,
) -> Result<ChapterDeleted, IpcError> {
    complete_chapter_delete(delete_chapter(state, chapter_id), indexer, global, root)
}

/// Một vỏ `#[tauri::command]`. **Không một quy tắc nào sống ở đây.**
pub mod wire {
    use super::{ChapterDirection, ChapterRow, ChapterSwitch, IpcError, OpenChapter};
    use crate::commands::project::OpenWorkState;
    use crate::core::library::indexer::Indexer;
    use crate::core::store::Store;

    /// Vỏ IPC của [`super::read_open_chapter`].
    ///
    /// ⚠️ `try_state`, không `state()` — cùng lý do `commands::config::wire`: state có
    /// thể chưa từng được `app.manage` (lỗi cấu hình `setup()`), và `panic = "abort"` giết
    /// tiến trình nếu ta thẳng tay `.unwrap()`.
    #[tauri::command]
    pub fn read_open_chapter(app: tauri::AppHandle) -> Result<OpenChapter, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::read_open_chapter(None);
        };
        let guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::read_open_chapter(guard.as_ref())
    }

    /// Vỏ IPC của [`super::open_adjacent_chapter`]. Story 2.11 · FR26.
    ///
    /// ⚠️ Tên tham số trên dây là **`direction`**, và `invoke()` gửi camelCase — một từ đơn
    /// nên hai chiều trùng nhau ở đây. Giá trị là `"next"` hoặc `"prev"`.
    ///
    /// ⚠️ Khoá `Mutex` giữ **qua** lời gọi, khác vỏ đọc ở trên: hàm thuần nhận `&mut` vì nó
    /// dời con trỏ Chương. Một lượt ghi giữa lúc đọc-rồi-ghi là đúng cuộc đua mà một
    /// `OpenWork` **trong** `Mutex` tồn tại để chặn.
    #[tauri::command]
    pub fn open_adjacent_chapter(
        app: tauri::AppHandle,
        direction: ChapterDirection,
    ) -> Result<ChapterSwitch, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::open_adjacent_chapter(None, direction);
        };
        let mut guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::open_adjacent_chapter(guard.as_mut(), direction)
    }

    /// Vỏ IPC của [`super::list_chapters`]. Story 5.7, AC2.
    #[tauri::command]
    pub fn list_chapters(app: tauri::AppHandle) -> Result<Vec<ChapterRow>, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::list_chapters(None);
        };
        let guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::list_chapters(guard.as_ref())
    }

    /// Vỏ IPC của [`super::open_chapter`]. Story 5.7, AC3.
    ///
    /// ⚠️ `chapter_id` đi trên dây dưới tên **`chapterId`** — `invoke()` gửi tham số ở dạng
    /// camelCase.
    ///
    /// 🔴 `MutexGuard` giữ **XUYÊN SUỐT** lời gọi, cùng lý do [`open_adjacent_chapter`] ngay
    /// trên: hàm thuần nhận `&mut` vì nó dời con trỏ Chương.
    #[tauri::command]
    pub fn open_chapter(app: tauri::AppHandle, chapter_id: i64) -> Result<OpenChapter, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::open_chapter(None, chapter_id);
        };
        let mut guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::open_chapter(guard.as_mut(), chapter_id)
    }

    // ═════════════════════════════════════════════════════════════════════════════════
    // 🔴 STORY 5.8 — bốn vỏ tổ chức lại Chương, cộng `finish_with_reindex` dùng chung
    // ═════════════════════════════════════════════════════════════════════════════════
    // 🔴 `#[tauri::command(async)]` bắt buộc cho cả bốn — bước 4 (`finish_with_reindex`) quét
    // TOÀN BỘ thư mục gốc Library, cùng lý do đã ghi ở `commands::lifecycle::wire`. Cổng canh:
    // `config_invariants.rs::the_blocking_wires_run_off_the_main_thread`.

    /// Vỏ IPC của [`super::rename_chapter`]. Story 5.8.
    ///
    /// ⚠️ `chapter_id`/`title` đi trên dây dưới tên **`chapterId`**/`title` — `invoke()` gửi
    /// tham số ở dạng camelCase, và `title` là một từ đơn nên hai chiều trùng nhau ở đây.
    #[tauri::command(async)]
    pub fn rename_chapter(
        app: tauri::AppHandle,
        chapter_id: i64,
        title: String,
    ) -> Result<Vec<ChapterRow>, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::rename_chapter(None, chapter_id, &title);
        };
        // 🔴 Khoá `OpenWorkState` NHẢ trước bước 4 — cùng khuôn `commands::lifecycle::wire`:
        // giữ nó qua một lượt quét đĩa chặn mọi lệnh khác đọc Tác phẩm đang mở.
        let result = {
            let mut guard = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            super::rename_chapter(guard.as_mut(), chapter_id, &title)
        };
        finish_with_reindex(&app, result)
    }

    /// Vỏ IPC của [`super::update_chapter_origin`]. Story 6.15 (FR128/AD-43).
    ///
    /// ⚠️ Invoke parameters are camelCase (`chapterId`/`author`/`siteName`/`url`/
    /// `publishedAt`/`applyThroughOrd`); the returned `ChapterRow` fields stay
    /// snake_case — the two conventions are never mixed. `applyThroughOrd` absent
    /// or `null` keeps the old single-Chapter behavior.
    #[tauri::command(async)]
    pub fn update_chapter_origin(
        app: tauri::AppHandle,
        chapter_id: i64,
        author: String,
        site_name: String,
        url: String,
        published_at: String,
        apply_through_ord: Option<i64>,
    ) -> Result<Vec<ChapterRow>, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::update_chapter_origin(
                None,
                chapter_id,
                &author,
                &site_name,
                &url,
                &published_at,
                apply_through_ord,
            );
        };
        let result = {
            let mut guard = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            super::update_chapter_origin(
                guard.as_mut(),
                chapter_id,
                &author,
                &site_name,
                &url,
                &published_at,
                apply_through_ord,
            )
        };
        finish_with_reindex(&app, result)
    }

    /// Vỏ IPC của [`super::move_chapter`]. Story 5.8.
    ///
    /// ⚠️ `chapter_id`/`direction` đi trên dây dưới tên **`chapterId`**/`direction`.
    #[tauri::command(async)]
    pub fn move_chapter(
        app: tauri::AppHandle,
        chapter_id: i64,
        direction: ChapterDirection,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::move_chapter(None, chapter_id, direction);
        };
        let result = {
            let mut guard = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            super::move_chapter(guard.as_mut(), chapter_id, direction)
        };
        finish_with_reindex(&app, result)
    }

    /// Vỏ IPC của [`super::merge_chapters`]. Tham số trên dây: `chapterIds`.
    #[tauri::command(async)]
    pub fn merge_chapters(
        app: tauri::AppHandle,
        chapter_ids: Vec<i64>,
    ) -> Result<Vec<ChapterRow>, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::merge_chapters(None, &chapter_ids);
        };
        let result = {
            let mut guard = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            super::merge_chapters(guard.as_mut(), &chapter_ids)
        };
        finish_with_reindex(&app, result)
    }

    /// Read-only preview of [`super::delete_chapter`]. Wire parameter: `chapterId`.
    #[tauri::command]
    pub fn delete_chapter_preview(
        app: tauri::AppHandle,
        chapter_id: i64,
    ) -> Result<crate::core::chapter_delete::DeletePreview, IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::delete_chapter_preview(None, chapter_id);
        };
        let guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::delete_chapter_preview(guard.as_ref(), chapter_id)
    }

    /// IPC shell of [`super::delete_chapter`]. Wire parameter: `chapterId`. When the Work is
    /// removed, its per-Work state is cleared and its `Store` closed outside the lock (AC10).
    #[tauri::command(async)]
    pub fn delete_chapter(
        app: tauri::AppHandle,
        chapter_id: i64,
    ) -> Result<super::ChapterDeleted, IpcError> {
        super::delete_chapter_in_app(&app, chapter_id)
    }

    /// Vỏ IPC của [`super::split_chapter_at_segment`]. Story 5.8.
    ///
    /// ⚠️ `segment_id` đi trên dây dưới tên **`segmentId`**. Điểm tách sống ở Editor, nên
    /// hàm này KHÔNG nhận `chapterId` — Chương làm việc trên chính là `OpenWork::chapter_id`.
    #[tauri::command(async)]
    pub fn split_chapter_at_segment(
        app: tauri::AppHandle,
        segment_id: i64,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;

        let Some(state) = app.try_state::<OpenWorkState>() else {
            return super::split_chapter_at_segment(None, segment_id);
        };
        let result = {
            let mut guard = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            super::split_chapter_at_segment(guard.as_mut(), segment_id)
        };
        finish_with_reindex(&app, result)
    }

    /// Bước 4 cho cả bốn vỏ ở trên — khuôn `commands::lifecycle::wire::finish_with_reindex`,
    /// chép TẠI ĐÂY vì mỗi tệp `wire` tự giải quyết `State` của chính nó (spec Task 11: "cộng
    /// `finish_with_reindex` riêng của tệp"). **Không một quy tắc nào sống ở đây** — hàm này
    /// chỉ biết cách lấy `Indexer`/`Store`/`root` ra khỏi `AppHandle` rồi giao TRỌN quyết định
    /// cho [`crate::commands::lifecycle::finish_lifecycle_write`].
    fn finish_with_reindex<T>(
        app: &tauri::AppHandle,
        result: Result<T, IpcError>,
    ) -> Result<T, IpcError> {
        use tauri::Manager as _;

        let store = app.try_state::<Store>();
        let root = match crate::commands::project::resolve_library_root(app, store.as_deref()) {
            Ok(root) => root,
            Err(err) => {
                eprintln!("chapter[reindex] khong giai quyet duoc thu muc goc Library: {err:?}");
                return result;
            }
        };
        let indexer = app.try_state::<Indexer>();
        crate::commands::lifecycle::finish_lifecycle_write(
            result,
            indexer.as_deref(),
            store.as_deref(),
            &root,
        )
    }
}
