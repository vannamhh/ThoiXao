//! Bề mặt IPC đọc âm Hán Việt cho tab Hán Việt — Story 1.16, AC4. Bề mặt IPC tra cứu từ
//! điển có cấu trúc cho Panel Lookup — Story 1.17, AC8.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 VÌ SAO MỘT COMMAND RIÊNG, KHÔNG GỘP VÀO `read_open_chapter`
//! ─────────────────────────────────────────────────────────────────────────────
//! `commands::chapter::read_open_chapter` trả `source_text` — dữ liệu bắt buộc cho MỌI
//! Chương. Gom âm Hán Việt vào cùng lượt trả về đó buộc MỌI lần mở Chương (kể cả nguồn
//! **tiếng Anh**, AC3 — không tab Hán Việt) tính toán qua tập ba tệp `.db` từ điển. Tách
//! thành một command riêng để webview chỉ gọi nó **khi `source_lang == "zh"`** — cùng
//! nguyên tắc "adapter mỏng, chỗ gọi quyết khi nào cần" đã áp cho `bootstrap_config`/
//! `put_config` (Story 1.8).
//!
//! **Không cổng thứ tư** (AD-2): command này chỉ là vỏ IPC gọi xuống
//! [`crate::core::dict::lookup_han_viet`] — cổng vẫn đúng ba: `DictionarySource` (+ `Store`
//! + `ReadOnlyDb`, hai cổng còn lại của bộ ba AD-2).
//!
//! ⚠️ Mọi chuỗi trong tệp này viết KHÔNG DẤU — `scripts/check-i18n.mjs` Kiểm A quét
//! `src-tauri/**/*.rs`.

use std::collections::{BTreeMap, BTreeSet};

use crate::core::dict::{
    DictLayers, GroupedLookup, HanVietLookup, LookupMode, QUICK_GROUP_ROWS, QueryRoute, QuickGroup,
    QuickGroupId, QuickRow, SenseRecord, SourceAttributions, list_source_attributions,
    lookup_grouped, lookup_han_viet, pinyin_group, read_license_text, vietnamese_to_chinese_group,
};
use crate::core::store::Store;
use crate::ports::DictionarySource;

/// Tập `dict_source.code` người dùng đã TẮT, đọc từ tầng Global — **Story 1.19, AC4**.
///
/// 🔴 **Đọc `Store` ở TẦNG COMMAND, đúng một chỗ**, rồi truyền giá trị xuống. `core/dict/**`
/// không đọc `Store` một lời nào (`tests/dict_boundary.rs` canh bằng máy) — cùng doctrine mà
/// `route`/`branch`/`limit` đã đi qua: chính sách quyết ở đây, tầng gom chỉ nhận giá trị.
///
/// ⚠️ **Kho vắng mặt hay đường đọc trượt ⇒ tập RỖNG, không một lỗi.** Một `global.db` không
/// mở được đã có bề mặt báo lỗi riêng (`bootstrap_config`, Story 1.8); biến nó thành *"không
/// tra cứu được"* là dựng một chế độ hỏng thứ hai cho cùng một nguyên nhân. Tập rỗng = **mọi
/// nguồn đều bật**, tức đúng hành vi mặc định của một bản cài mới.
///
/// 🔵 **NÂNG 2026-08-24 (Story 3.7) — `pub(crate)`, mệnh đề "riêng tư hôm nay" hết đúng.**
/// Đề xuất âm Hán Việt (FR113) theo **cùng bộ lọc nguồn đã tắt** với tab Hán Việt (Story
/// 1.19 §Quyết định #3a) — `commands::glossary::wire` tái dùng đúng hàm này thay vì đúc một
/// phép đọc `disabled_source_codes()` thứ hai, thứ sẽ lệch khỏi hàm này trong im lặng đúng
/// ngày một trong hai chỗ đổi mà chỗ kia quên theo.
pub(crate) fn disabled_sources(store: Option<&Store>) -> BTreeSet<String> {
    let Some(store) = store else {
        return BTreeSet::new();
    };
    match crate::core::scope::load_global_config(store) {
        Ok(config) => config.disabled_source_codes(),
        Err(err) => {
            eprintln!("dict[commands] cannot read the disabled source list: {err}");
            BTreeSet::new()
        }
    }
}

/// User-chosen source order from the Global layer; absent store or failed read means no order.
pub(crate) fn source_order(store: Option<&Store>) -> Vec<String> {
    let Some(store) = store else {
        return Vec::new();
    };
    match crate::core::scope::load_global_config(store) {
        Ok(config) => config.source_order_codes(),
        Err(err) => {
            eprintln!("dict[commands] cannot read the source order: {err}");
            Vec::new()
        }
    }
}

/// Stable reorder: rows whose key is in `order` follow its index; the rest keep their
/// relative order after them. Codes in `order` with no row are ignored.
pub fn order_by_user<T>(items: &mut [T], key: impl Fn(&T) -> &str, order: &[String]) {
    items.sort_by_key(|item| {
        let code = key(item);
        order.iter().position(|c| c == code).unwrap_or(usize::MAX)
    });
}

/// Đọc âm Hán Việt cho `chars` — **hàm thuần, đây là thứ test gọi**.
///
/// `layers = None` đối xử **giống hệt** một tập lớp rỗng — `DictLayers` luôn được
/// `app.manage(...)` ở `setup()` (kể cả khi rỗng, xem `lib.rs::open_dict_layers`), nên
/// nhánh `None` chỉ xảy ra nếu cấu hình `setup()` sai, và hành vi đúng của nó là **giống
/// ca "0 lớp"** — một trạng thái BÌNH THƯỜNG có tên (AD-25), không phải một lỗi.
///
/// **Không có nhánh lỗi**: một lớp hỏng lúc tra được [`lookup_han_viet`] xử lý bằng cách
/// coi lớp đó không đóng góp gì (cùng luật `lookup_grouped`), không làm hỏng cả lượt.
///
/// 🔴 `disabled` **nhận từ chỗ gọi** — Story 1.19, §Quyết định #3a: tab Hán Việt theo cùng
/// một bộ lọc với Panel Lookup, nếu không một nguồn *"đã tắt"* vẫn viết tên mình lên màn hình.
pub fn read_han_viet(
    layers: Option<&DictLayers>,
    chars: &[String],
    disabled: &BTreeSet<String>,
    order: &[String],
) -> HanVietLookup {
    let refs: Vec<&str> = chars.iter().map(String::as_str).collect();
    let empty = DictLayers::empty();
    lookup_han_viet(layers.unwrap_or(&empty), &refs, disabled, order)
}

/// **Ghi công của mọi nguồn trong mọi tệp đang gắn** — Story 1.19, AC1 · AC7 · AC10.
///
/// Hàm **thuần**, khuôn [`read_han_viet`]: `layers = None` ⇒ danh sách rỗng, cùng luật AD-25.
///
/// 🔴 **KHÔNG nhận `disabled`**, và đó là AC10 viết thành chữ ký: *"tắt"* chỉ giấu một nguồn
/// khỏi **kết quả tra cứu** — nó vẫn phải có mặt **đầy đủ** trong bảng ghi công. *"Gỡ"* là xoá
/// tệp dữ liệu, việc của người đóng gói (FR112), và đó là đường **duy nhất** làm một hàng ở
/// đây biến mất.
///
/// `skipped` distinguishes an empty result from a dictionary layer that failed to read.
pub fn list_sources(layers: Option<&DictLayers>, order: &[String]) -> SourceAttributions {
    let empty = DictLayers::empty();
    let mut attributions = list_source_attributions(layers.unwrap_or(&empty));
    order_by_user(&mut attributions.sources, |s| s.code.as_str(), order);
    attributions
}

/// Pure core of `wire::read_dict_license_text`: maps `LicenseTextError` to `IpcError`.
pub fn license_text_for_ipc(
    layers: Option<&DictLayers>,
    code: &str,
) -> Result<String, crate::core::i18n::IpcError> {
    use crate::core::dict::LicenseTextError;
    use crate::core::i18n::{IpcError, MessageKey};

    read_license_text(layers, code).map_err(|err| match err {
        LicenseTextError::UnknownSourceCode { code } => IpcError::new(
            "dict.unknown_source_code",
            MessageKey::DictUnknownSourceCode,
            BTreeMap::from([("code".to_owned(), code)]),
            false,
        ),
        LicenseTextError::Unreadable(err) => err.into(),
    })
}

/// 🔴 **Quyết định #4 (Story 1.17)** — cỡ trang pha một, **quyết ở ĐÂY** (Panel Lookup),
/// không phải một hằng chôn trong `core/dict/**` (`ports/dict_source.rs` viết sẵn lý do:
/// một `LIMIT` là **chính sách sản phẩm**, không phải quy tắc dữ liệu).
///
/// ✅ **CHỐT ở Task 8** (2026-08-06), từ số đo đầu-cuối thật trên `tools/dict-build/out/*.db`
/// (`--release`, 4 lớp thật): `20` là giá trị đã đo — cắt nhánh `char_idx` một ký tự từ p95
/// **20,836 ms** (không `LIMIT`) xuống **5,109 ms** (`LIMIT 20`), và đường sản phẩm thật
/// (`commands::dict::lookup`, `LookupMode::Exact` cố định) đo được p95 **6,535 ms** cho ca
/// xấu nhất tìm được (`"山"`, 7 nhóm/10 hàng) — dưới xa trần đầu-cuối 100 ms của NFR1. Xem
/// §Debug Log References của story cho bảng đầy đủ.
const LOOKUP_PAGE_LIMIT: usize = 20;

/// 🔴 `deferred-work.md §*Deferred from: code review of 1-10-dong-goi-bon-lop-go-roi-thanh-file-doc-lap (2026-08-05)*` — *"Không giới hạn độ dài truy vấn — validate thuộc tầng
/// IPC/UI của 1.13/**1.17**"*. Một sàn TRÊN có tên, **không** một `panic`: một lượt bôi
/// đen vô tình kéo qua nhiều đoạn văn (hàng nghìn ký tự) vẫn phải trả lời, không đơ máy
/// hay ném lỗi — nó chỉ bị CẮT trước khi vào đường tra, vì một truy vấn dài hơn ngần này
/// vô nghĩa với `LookupMode::Exact` (Quyết định #3): không đầu mục nào trong từ điển dài đến
/// thế, nên phần vượt sàn chỉ tốn công so khớp mà không bao giờ khớp.
const QUERY_LENGTH_CEILING: usize = 200;

/// 🔴 **STORY 1.18 — TRẦN ĐỘ DÀI CỦA ĐƯỜNG LUI `Substring`.** Ice chốt 2026-08-07.
///
/// Story 1.17 cố định `LookupMode::Exact` và ghi lý do: *"một lượt bôi đen là một câu hỏi
/// 'cụm này nghĩa gì', không 'đầu mục nào chứa cụm này'"*. Mệnh đề đó **vẫn đúng** — nên
/// `Substring` vào đây như một **ĐƯỜNG LUI**, không một phép thay thế.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO ĐƯỜNG LUI, KHÔNG "NGẮN THÌ DÙNG `Substring`"
/// ─────────────────────────────────────────────────────────────────────────────
/// Thay thẳng theo độ dài **hồi quy AC1** (*"`Mod+Alt+L` vẫn hoạt động y hệt trước story
/// này"*): bôi đen `山` sẽ trả về mọi đầu mục **CHỨA** `山` thay vì nghĩa của `山` — đó là
/// Concordance (FR64, Story 7.7), một năng lực khác với một màn hình khác, và nó đẩy đúng
/// nghĩa người dùng hỏi xuống dưới hai mươi mục nhiễu.
///
/// ⇒ Thứ tự: tra `Exact` trước. **Rỗng** *và* truy vấn ngắn ⇒ tra lại `Substring`. Một lượt
/// tra đang trả lời được không bao giờ đổi hành vi; chỉ ca *"không tìm thấy gì"* mới được thêm một
/// cơ hội thứ hai.
///
/// ⚠️ Ngân sách: `Exact` đo p95 **6,535 ms** (Story 1.17, Task 8), nên lượt thứ hai vẫn xa
/// dưới trần đầu-cuối 100 ms của NFR1 — và nó **chỉ chạy khi lượt đầu rỗng**.
///
/// 🔴 **4 ký tự, và con số đó có lý do:** một thành ngữ tiếng Trung là **bốn** ký tự — đơn
/// vị dài nhất còn đáng tra như một chuỗi con. Dài hơn thế, ứng viên chuỗi con là nhiễu.
/// Với đường tiếng Anh, mọi truy vấn < 3 ký tự rơi vào [`QueryBranch::NoBranchQueryTooShort`]
/// — **đó là ca đóng `deferred-work.md §*Deferred from: 1-13-duong-tra-cuu-giu-nguyen-bat-dong-giua-cac-nguon (2026-08-05)*`**, nhánh trước nay không thực thi được.
const SUBSTRING_FALLBACK_CEILING: usize = 4;

/// Có thử đường lui `Substring` không — **hàm thuần, đây là thứ test gọi**.
///
/// ⚠️ `chars().count()`, không `len()`: cùng phép đo mà cả `core::dict` dùng. `len()` trên một
/// truy vấn thuần Hán đếm **byte** (3 mỗi ký tự), nên `山河` sẽ ra 6 và trượt trần.
pub fn should_try_substring(query: &str) -> bool {
    let n = query.chars().count();
    // Rỗng không đáng một lượt tra thứ hai: `runLookup` đã chặn chuỗi rỗng ở webview, nhưng
    // hàm này là `pub` và không dựa vào chỗ gọi.
    n > 0 && n <= SUBSTRING_FALLBACK_CEILING
}

/// Kết quả một lượt tra Panel Lookup — pha một GOM cộng pha hai HYDRATE, **một lượt IPC**.
///
/// ⚠️ **`senses_by_layer` khoá theo LỚP**, không theo `entry_id` phẳng: `entry_id` chỉ
/// duy nhất **trong một tệp**, nên một khoá phẳng sẽ trộn nghĩa của hai lớp mang cùng số
/// `entry_id` — đúng lỗi mà [`crate::core::dict::SourceGroup::layer`] tồn tại để ngăn.
/// Webview zip `senses_by_layer[group.layer]` lại với `group.entries` theo `entry_id`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LookupResponse {
    /// Pha một — nhóm theo nguồn, không hợp nhất.
    pub grouped: GroupedLookup,
    /// Pha hai — nghĩa đã hydrate, **chỉ cho tập đầu mục pha một vừa trả về** (đã bị
    /// `LIMIT` của Quyết định #4 cắt bớt nếu cần) — không hydrate toàn bộ từ điển.
    pub senses_by_layer: BTreeMap<String, Vec<SenseRecord>>,

    /// 🔴 **Truy vấn đã bị [`QUERY_LENGTH_CEILING`] CẮT trước khi vào đường tra.**
    ///
    /// ⚠️ Cùng nguyên tắc `truncated_layers` của Quyết định #4, áp cho trần **độ dài** thay
    /// vì trần **số hàng**: một lượt bôi đen dài hơn trần bị cắt rồi tra `Exact` ⇒ chắc
    /// chắn 0 kết quả ⇒ panel hiện *"không tìm thấy trong từ điển"*, một câu **SAI** — hệ
    /// thống không hề tra thứ người dùng chọn. Bản đầu của 1.17 cắt im lặng (bắt ở code review
    /// 2026-08-07). Panel đọc cờ này để nói ra rằng vùng chọn quá dài, không im.
    pub query_truncated: bool,

    /// Names of layers whose sense hydration failed after the entry lookup already matched.
    /// A layer name appears here or in [`Self::senses_by_layer`], never in both.
    pub senses_failed: Vec<String>,
}

/// Tra `query` — **hàm thuần, đây là thứ test gọi** (khuôn `read_han_viet`).
///
/// 🔴 `LookupMode::Exact` **cố định** — Quyết định #3: một lượt bôi đen là một câu hỏi
/// *"cụm này nghĩa gì"*, không *"đầu mục nào chứa cụm này"* (câu đó là Concordance,
/// Story 7.7). **Không** tham số `mode` trên chữ ký — cùng doctrine `route`/`branch`:
/// một quyết định sản phẩm không phải thứ chỗ gọi (webview) tự chọn lại mỗi lượt.
///
/// **Không nhánh lỗi cho ca "0 lớp"** — cùng luật [`read_han_viet`] (AD-25).
///
/// 🔴 Pha hai đi **đúng lớp của từng nhóm** — [`DictLayers::layer`] nhận `group.layer`,
/// không một tập `entry_id` gộp xuyên lớp (Bẫy 3 của story: trộn `entry_id` giữa các
/// lớp đọc nhầm nghĩa mà không lỗi nào được ném). Một lượt gọi `senses()` cho **mỗi lớp có
/// nhóm**, không một lượt cho mỗi nhóm — một lớp mang nhiều nhóm (nhiều nguồn) dùng
/// chung đúng một lượt gọi.
///
/// 🔴 `disabled` **nhận từ chỗ gọi** (Story 1.19, §Quyết định #2a) và đi xuống **CẢ HAI**
/// lượt tra — bỏ nó ở lượt `Substring` nghĩa là đường lui của Story 1.18 lôi ngược một nguồn
/// đã tắt lên màn hình ở đúng ca *"lượt đầu không tìm thấy gì"*.
pub fn lookup(
    layers: Option<&DictLayers>,
    query: &str,
    disabled: &BTreeSet<String>,
    order: &[String],
) -> LookupResponse {
    let empty = DictLayers::empty();
    let layers = layers.unwrap_or(&empty);

    let truncated_query: String = query.chars().take(QUERY_LENGTH_CEILING).collect();
    // ⚠️ Đếm ký tự chứ không so độ dài byte: `truncated_query.len() < query.len()` đúng theo
    // byte nhưng không trả lời được câu "đã cắt chưa" cho một truy vấn thuần Hán.
    let query_truncated = query.chars().count() > QUERY_LENGTH_CEILING;

    // 🔴 **HAI LƯỢT, VÀ LƯỢT THỨ HAI CHỈ CHẠY KHI LƯỢT ĐẦU KHÔNG TÌM THẤY GÌ** — Story 1.18,
    // Ice chốt 2026-08-07. Xem [`SUBSTRING_FALLBACK_CEILING`] cho lý lẽ đầy đủ.
    let exact = with_senses(
        layers,
        lookup_grouped(
            layers,
            &truncated_query,
            LookupMode::Exact,
            LOOKUP_PAGE_LIMIT,
            disabled,
        ),
    );

    // ⚠️ `layers_loaded` phải được hỏi: với **0 lớp gắn** (trạng thái của mọi bản dựng
    // trong git — `.gitignore: *.db`, AD-25) `groups` luôn rỗng, và một lượt tra thứ hai ở
    // đó chỉ tốn công để trả về đúng một tập rỗng thứ hai. Rỗng-vì-không-có-từ-điển không phải
    // rỗng-vì-không-khớp; AD-44 ④ phân biệt hai thứ đó, nên chỗ này cũng phải.
    let (mut grouped, senses_by_layer, senses_failed) = if exact.0.layers_loaded
        && exact.0.groups.is_empty()
        && should_try_substring(&truncated_query)
    {
        with_senses(
            layers,
            lookup_grouped(
                layers,
                &truncated_query,
                LookupMode::Substring,
                LOOKUP_PAGE_LIMIT,
                disabled,
            ),
        )
    } else {
        exact
    };

    order_by_user(&mut grouped.groups, |g| g.source.code.as_str(), order);

    LookupResponse {
        grouped,
        senses_by_layer,
        query_truncated,
        senses_failed,
    }
}

/// Hydrates the senses of `grouped` and drops every group none of whose entries has a sense.
fn with_senses(
    layers: &DictLayers,
    mut grouped: GroupedLookup,
) -> (
    GroupedLookup,
    BTreeMap<String, Vec<SenseRecord>>,
    Vec<String>,
) {
    let mut entry_ids_by_layer: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for group in &grouped.groups {
        entry_ids_by_layer
            .entry(group.layer.as_str())
            .or_default()
            .extend(group.entries.iter().map(|hit| hit.entry_id));
    }

    let mut senses_by_layer = BTreeMap::new();
    let mut senses_failed: Vec<String> = Vec::new();
    for (layer_name, entry_ids) in entry_ids_by_layer {
        let Some(layer) = layers.layer(layer_name) else {
            // Bất khả trong một tập lớp toàn vẹn: `group.layer` đến từ chính
            // `layers.layers()` mà `lookup_grouped` vừa duyệt qua. Rỗng còn hơn panic.
            continue;
        };
        match layer.senses(&entry_ids) {
            Ok(senses) => {
                senses_by_layer.insert(layer_name.to_owned(), senses);
            }
            Err(err) => {
                eprintln!(
                    "dict[commands] layer {layer_name} failed to hydrate senses for {} entries: {err}",
                    entry_ids.len()
                );
                senses_failed.push(layer_name.to_owned());
            }
        }
    }

    // A layer absent from `senses_by_layer` failed to hydrate: its groups stay so the panel can name the failure.
    let sensed: BTreeMap<&str, BTreeSet<i64>> = senses_by_layer
        .iter()
        .map(|(layer, senses)| {
            let ids = senses.iter().map(|s| s.entry_id).collect();
            (layer.as_str(), ids)
        })
        .collect();
    grouped
        .groups
        .retain(|group| match sensed.get(group.layer.as_str()) {
            Some(ids) => group.entries.iter().any(|hit| ids.contains(&hit.entry_id)),
            None => true,
        });

    (grouped, senses_by_layer, senses_failed)
}

/// The palette's quick lookup (AD-69). The route comes from the single `lookup_grouped` call
/// inside [`lookup`]; a Han query answers one `zh_vi` group, anything else answers `pinyin`,
/// `vi_zh` and `en_vi` in that order.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct QuickLookupResponse {
    pub route: QueryRoute,
    pub query_truncated: bool,
    pub layers_loaded: bool,
    pub skipped: Vec<&'static str>,
    pub groups: Vec<QuickGroup>,
}

pub fn quick_lookup(
    layers: Option<&DictLayers>,
    query: &str,
    disabled: &BTreeSet<String>,
    order: &[String],
) -> QuickLookupResponse {
    let empty = DictLayers::empty();
    let layers = layers.unwrap_or(&empty);
    let query = query.trim();

    let panel = lookup(Some(layers), query, disabled, order);
    let route = panel.grouped.route;
    let (rows, has_more) = rows_from_lookup(layers, &panel);

    let groups = match route {
        QueryRoute::Zh => vec![QuickGroup::from_rows(
            QuickGroupId::ChineseToVietnamese,
            rows,
            has_more,
        )],
        QueryRoute::En => {
            let capped: String = query.chars().take(QUERY_LENGTH_CEILING).collect();
            vec![
                pinyin_group(layers, &capped, disabled),
                vietnamese_to_chinese_group(layers, &capped, disabled),
                QuickGroup::from_rows(QuickGroupId::EnglishToVietnamese, rows, has_more),
            ]
        }
    };

    QuickLookupResponse {
        route,
        query_truncated: panel.query_truncated,
        layers_loaded: panel.grouped.layers_loaded,
        skipped: panel
            .grouped
            .skipped
            .iter()
            .map(|layer| layer.reason.wire_code())
            .collect(),
        groups,
    }
}

fn rows_from_lookup(layers: &DictLayers, panel: &LookupResponse) -> (Vec<QuickRow>, bool) {
    let mut rows: Vec<QuickRow> = Vec::new();
    let mut sources: Vec<BTreeSet<String>> = Vec::new();
    let is_vietnamese = |group: &crate::core::dict::SourceGroup| {
        layers
            .layer(&group.layer)
            .and_then(|layer| layer.gloss_lang(&group.source.code))
            == Some("vi")
    };
    let mut ordered: Vec<&crate::core::dict::SourceGroup> = panel.grouped.groups.iter().collect();
    ordered.sort_by_key(|group| !is_vietnamese(group));
    for group in ordered {
        let senses = panel.senses_by_layer.get(&group.layer);
        for hit in &group.entries {
            if let Some(at) = rows.iter().position(|row| row.headword == hit.headword) {
                sources[at].insert(group.source.code.clone());
                continue;
            }
            let gloss = senses.and_then(|list| {
                list.iter()
                    .filter(|sense| sense.entry_id == hit.entry_id)
                    .min_by_key(|sense| (sense.ord, sense.sense_id))
                    .map(|sense| sense.gloss.clone())
            });
            rows.push(QuickRow {
                headword: hit.headword.clone(),
                headword_simp: hit.headword_simp.clone(),
                reading: hit.reading.clone(),
                gloss,
                source_code: group.source.code.clone(),
                source_name: group.source.display_name.clone(),
                source_count: 1,
            });
            sources.push(BTreeSet::from([group.source.code.clone()]));
        }
    }
    for (row, codes) in rows.iter_mut().zip(&sources) {
        row.source_count = u32::try_from(codes.len()).unwrap_or(u32::MAX);
    }
    let has_more = rows.len() > QUICK_GROUP_ROWS || !panel.grouped.truncated_layers.is_empty();
    rows.truncate(QUICK_GROUP_ROWS);
    (rows, has_more)
}

/// Một vỏ `#[tauri::command]`. **Không một quy tắc nào sống ở đây.**
pub mod wire {
    use super::{
        DictLayers, HanVietLookup, LookupResponse, QuickLookupResponse, SourceAttributions, Store,
    };

    /// Vỏ IPC của [`super::read_han_viet`].
    ///
    /// 🔴 **HAI state, và cả hai qua `try_state`** — Story 1.19: tập nguồn bị tắt sống trong
    /// `global.db`, nên đường này phải hỏi `Store` **ở đây**, không trong `core/dict/**` (AC4).
    #[tauri::command]
    pub fn read_han_viet(app: tauri::AppHandle, chars: Vec<String>) -> HanVietLookup {
        use tauri::Manager as _;

        let managed = app.try_state::<DictLayers>();
        let store = app.try_state::<Store>();
        let disabled = super::disabled_sources(store.as_deref());
        let order = super::source_order(store.as_deref());
        super::read_han_viet(managed.as_deref(), &chars, &disabled, &order)
    }

    /// Vỏ IPC của [`super::lookup`].
    ///
    /// ⚠️ `try_state`, không `state()` — cùng lý do [`read_han_viet`]: state có thể
    /// chưa từng được `app.manage` (lỗi cấu hình `setup()`), và `panic = "abort"` giết
    /// tiến trình nếu ta thẳng tay `.unwrap()`.
    #[tauri::command]
    pub fn lookup_dictionary(app: tauri::AppHandle, query: String) -> LookupResponse {
        use tauri::Manager as _;

        let managed = app.try_state::<DictLayers>();
        let store = app.try_state::<Store>();
        let disabled = super::disabled_sources(store.as_deref());
        let order = super::source_order(store.as_deref());
        super::lookup(managed.as_deref(), &query, &disabled, &order)
    }

    #[tauri::command(async)]
    pub fn quick_lookup(app: tauri::AppHandle, query: String) -> QuickLookupResponse {
        use tauri::Manager as _;

        let managed = app.try_state::<DictLayers>();
        let store = app.try_state::<Store>();
        let disabled = super::disabled_sources(store.as_deref());
        let order = super::source_order(store.as_deref());
        super::quick_lookup(managed.as_deref(), &query, &disabled, &order)
    }

    /// Vỏ IPC của [`super::list_sources`] — Story 1.19, AC1 · AC7.
    ///
    /// ⚠️ **Không** hỏi `Store`: bảng ghi công liệt kê **mọi** nguồn có mặt, kể cả nguồn đang
    /// tắt (AC10). Chỉ `DictLayers` mới trả lời được câu *"những tệp nào đang gắn"*.
    #[tauri::command]
    pub fn list_dict_sources(app: tauri::AppHandle) -> SourceAttributions {
        use tauri::Manager as _;

        let managed = app.try_state::<DictLayers>();
        let store = app.try_state::<Store>();
        let order = super::source_order(store.as_deref());
        super::list_sources(managed.as_deref(), &order)
    }

    /// IPC shell of [`super::license_text_for_ipc`]; read on click, one source at a time.
    #[tauri::command]
    pub fn read_dict_license_text(
        app: tauri::AppHandle,
        code: String,
    ) -> Result<String, crate::core::i18n::IpcError> {
        use tauri::Manager as _;

        let managed = app.try_state::<DictLayers>();
        super::license_text_for_ipc(managed.as_deref(), &code)
    }
}
