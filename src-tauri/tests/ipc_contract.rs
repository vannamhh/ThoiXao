//! Hợp đồng dây của AD-21 — Story 1.5, AC1 và AC3.
//!
//! ⚠️ Tệp riêng có chủ ý. `config_invariants.rs` khai phạm vi của nó ở dòng 1
//! (*"bất biến cấu hình của Story 1.2"*) và trộn vào là làm hỏng đúng thứ khiến nó
//! đọc được.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! NGHIỆM THU AC3 BẰNG `serde_json` — VÌ ĐÓ CHÍNH LÀ THỨ CHẠY TRÊN DÂY
//! ─────────────────────────────────────────────────────────────────────────────
//! Tauri v2 đưa giá trị trả về của `#[tauri::command]` qua IPC bằng **chính
//! `serde_json`**, không có tầng biến đổi nào chen giữa (kiểm trên `tauri = 2.11.5`).
//! `serde_json::to_value(…)` cho ra **đúng byte** mà frontend sẽ nhận. Đây là bằng
//! chứng về dây, không phải một phép mô phỏng.
//!
//! Đừng dựng một `#[tauri::command]` giả để "chứng minh cho thật". Nó là mã sản
//! phẩm không ai gọi; chạy nó cần một webview, tức một bước CI cần phiên đồ hoạ và
//! một lượt biên dịch profile `dev` riêng (đắt nhất trên macOS, hệ số ×10).
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 CẬP NHẬT STORY 1.8 — GIÁ TRỊ ĐEM SERIALIZE NAY ĐẾN TỪ ĐƯỜNG SẢN PHẨM
//! ─────────────────────────────────────────────────────────────────────────────
//! Lúc viết, `src-tauri/src/commands/` chưa có một hàm IPC nào, nên
//! `ipc_error_wire_shape` dựng một `IpcError` bằng tay rồi khẳng định về chính nó — một
//! **mệnh đề vòng** mà `deferred-work.md §*Deferred from: code review of 1-5-tai-nguyen-chuoi-giao-dien-va-hinh-dang-loi-qua-ipc (2026-08-04)*` giao đích danh Story 1.8 phải chữa.
//!
//! Nay dự án có hai command thật, và cả hai đều là vỏ mỏng của một **hàm thuần** nhận
//! `Option<&Store>`. Test gọi thẳng hàm thuần đó: không cần webview, không cần fixture,
//! và thứ được serialize là thứ máy người dùng phát ra.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use thoixao_lib::commands::config::{BootstrapConfig, bootstrap_config};
use thoixao_lib::core::dict::{SkipReason, SkippedLayer, SourceAttributions};
use thoixao_lib::core::i18n::{IpcError, MessageKey};

/// `CARGO_MANIFEST_DIR` trỏ `src-tauri/`, nên phải lùi một cấp. Cùng khuôn
/// `config_invariants.rs`.
fn vi_json_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("src")
        .join("i18n")
        .join("vi.json")
}

/// Đọc `vi.json` thành một map PHẲNG.
///
/// ⚠️ Kiểu đích là `BTreeMap<String, String>` chứ không phải `serde_json::Value`, và
/// đó là một phép kiểm chứ không phải một lựa chọn cho tiện: một object lồng
/// (`{"lookup": {"empty_result": "…"}}`) hay một giá trị không phải chuỗi làm
/// deserialize gãy ngay tại đây. Hình dạng phẳng của AC1 vì thế được cưỡng chế ở cả
/// hai phía — `scripts/check-i18n.mjs` Kiểm B nói bằng thông báo rõ ràng cho người
/// sửa, chỗ này chặn bằng kiểu cho người viết Rust.
///
/// không `panic!` kèm đường dẫn, không `unwrap()` trần: một lỗi đọc file phải chỉ ra
/// được đang đọc cái gì.
fn read_vi_json() -> BTreeMap<String, String> {
    let path = vi_json_path();
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| {
        panic!(
            "không parse được {} thành object phẳng `khoá chấm -> chuỗi`: {e}\n\
             AC1 đòi `vi.json` là object PHẲNG, mọi giá trị là chuỗi. Object lồng là sai hình dạng.",
            path.display()
        )
    })
}

/// AC3 — bốn trường, đúng chính tả, `message_key` ra chuỗi khoá chấm.
///
/// 🔴 Phép kiểm quan trọng nhất ở đây là `keys()` so với **bốn chuỗi nguyên văn**.
/// `#[serde(rename_all = "camelCase")]` trên `IpcError` biên dịch sạch và không làm
/// đỏ bất cứ thứ gì khác trong repo — chỉ dòng này đỏ.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 ĐÃ CHỮA MỆNH ĐỀ VÒNG — Story 1.8 đóng `deferred-work.md §*Deferred from: code review of 1-5-tai-nguyen-chuoi-giao-dien-va-hinh-dang-loi-qua-ipc (2026-08-04)*`
/// ─────────────────────────────────────────────────────────────────────────────
/// Bản trước dựng một `IpcError` bằng tay ngay tại đây rồi khẳng định về **chính cái
/// nó vừa dựng**. Nó chứng minh `Serialize` của `IpcError` đúng, và không chứng minh
/// được rằng có **đường sản phẩm nào** thật sự phát ra hình dạng đó — hai mệnh đề khác
/// nhau, và mệnh đề thứ hai là thứ AD-21 nói.
///
/// Nay giá trị đến từ `commands::config::bootstrap_config(None)` — **đường sản phẩm
/// thật**, đúng hàm mà `#[tauri::command]` cùng tên bọc lại, chạy đúng nhánh mà một
/// `$APPDATA` không ghi được sẽ chạy trên máy người dùng.
///
/// Và **không** phải một command giả dựng lên cho vừa lời hứa cũ:
/// `deferred-work.md §*Deferred from: code review of 1-5-tai-nguyen-chuoi-giao-dien-va-hinh-dang-loi-qua-ipc (2026-08-04)*` cấm đích danh đường đó. Hàm này nhận `Option<&Store>` để test
/// gọi được **mà không cần webview** (§Quyết định #6), chứ không phải để test có một
/// thứ riêng để gọi.
#[test]
fn ipc_error_wire_shape() {
    // `None` = kho chưa bao giờ được `manage` — nhánh mà `lib.rs::open_global_store` để
    // ngỏ khi `$APPDATA` không ghi được, và là bề mặt lỗi mà `deferred-work.md §*Deferred from: 1-6-commandregistry-ba-che-do-va-tieu-diem-ban-phim (2026-08-04)*` chờ.
    let err = bootstrap_config(None).expect_err(
        "`bootstrap_config(None)` phải trả lỗi: không có kho thì không có gì để đọc. \
         Một `Ok` ở đây nghĩa là hàm đã im lặng bịa ra một cấu hình.",
    );

    assert_eq!(
        err.code(),
        "store.open_failed",
        "kho vắng mặt phải nói đúng tên của nó — frontend rẽ nhánh trên `code`"
    );
    assert_eq!(err.message_key(), MessageKey::StoreOpenFailed);
    assert!(
        !err.retryable(),
        "một kho chưa bao giờ mở được không tự mở ra ở lần bấm thứ hai — \
         `retryable` ở đây là nói dối (AD-22)"
    );

    let value = serde_json::to_value(&err).expect("IpcError phải serialize được");
    let object = value
        .as_object()
        .expect("IpcError phải serialize thành một JSON object");

    let keys: Vec<&str> = object.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        vec!["code", "message_key", "params", "retryable"],
        "AD-21 phát biểu bốn trường NGUYÊN VĂN, snake_case. Nhận được: {keys:?}. \
         Nghi phạm số một: `#[serde(rename_all = \"camelCase\")]` trên `IpcError` — \
         nó biến `message_key` thành `messageKey` và mọi chỗ đọc theo AD-21 nhận `undefined`."
    );

    assert_eq!(
        object.get("message_key").and_then(|v| v.as_str()),
        Some("err.store.open_failed"),
        "`message_key` phải serialize thành KHOÁ CHẤM, không phải tên biến thể. \
         Nhận `\"IoReadFailed\"` nghĩa là `Serialize` viết tay đã bị thay bằng `#[derive(Serialize)]` \
         — một chuỗi hợp lệ mà frontend không tra được, tức hỏng im lặng."
    );

    assert_eq!(
        object.get("params").and_then(|v| v.as_object()),
        Some(&serde_json::Map::from_iter([(
            "store".to_owned(),
            serde_json::Value::String("global".to_owned())
        )])),
        "`params` phải là object `chuỗi -> chuỗi` và mang DỮ LIỆU (tên kho), không mang \
         câu — `detail` thô của SQLite không bao giờ đi vào đây (Story 1.7 §Completion Notes #5)"
    );
    assert_eq!(
        object.get("retryable").and_then(|v| v.as_bool()),
        Some(false),
        "`retryable` phải là boolean thật, không phải chuỗi \"false\""
    );
    assert_eq!(
        object.get("code").and_then(|v| v.as_str()),
        Some("store.open_failed"),
        "`code` phải đi nguyên văn — frontend rẽ nhánh trên nó"
    );

    // 🔴 Đối chứng dương của việc chữa mệnh đề vòng: đường thành công cũng phải serialize
    // đúng hình dạng đã hứa. Không có nó thì `bootstrap_config` được phép chỉ đúng ở
    // nhánh lỗi — tức nửa đường sản phẩm vẫn chưa ai quan sát.
    let ok_shape = serde_json::to_value(BootstrapConfig {
        theme: "light".to_owned(),
        mode: "library".to_owned(),
        shortcuts: BTreeMap::new(),
        layout_presets: BTreeMap::new(),
        // ⚠️ Story 1.14 — trường thứ năm. Struct literal ở đây KHÔNG biên dịch được cho tới
        // khi nó có mặt, và đó là hành vi ĐÚNG: một trường mới đi qua IPC phải làm ai đó
        // dừng lại. Đừng "sửa" bằng `..Default::default()` — nó sẽ nuốt luôn trường thứ
        // sáu, thứ bảy, và danh sách khoá đóng băng dưới đây mất hết giá trị.
        workspace_layout: String::new(),
        // ⚠️ Story 1.19 — trường thứ **sáu**, và nó đúng là lượt dừng lại mà chú thích ngay
        // trên vừa hứa. Tên trên dây phải ở lại `snake_case`: một
        // `#[serde(rename_all = "camelCase")]` biến nó thành `dictSourcesDisabled`,
        // `src/config/bootstrap.ts` nhận `undefined`, **không lỗi nào được ném**, và lựa
        // chọn tắt nguồn của người dùng biến mất sau mỗi lần khởi động lại (Bẫy 1).
        dict_sources_disabled: String::new(),
        // ⚠️ Story 3.5 — trường thứ **bảy**. Cùng lời dừng như hai trường trên: một trường
        // mới đi qua IPC phải làm ai đó dừng lại và đối chiếu danh sách khoá đóng băng.
        glossary_scan_threshold: 5,
        quick_translation_purge_days: 30,
        // ⚠️ Trường thứ **tám**. Cùng lời dừng như các trường trên.
        reading_preferences: String::new(),
        tm_fuzzy_threshold: 65,
        ai_usage_visible: String::new(),
        update_check_enabled: true,
        panel_headers_shown: false,
        app_version: "0.1.0".to_owned(),
    })
    .expect("BootstrapConfig phải serialize được");
    // ⚠️ Sắp xếp trước khi so: `serde_json::Map` là `BTreeMap` hay `IndexMap` tuỳ feature
    // `preserve_order`, tức thứ tự khoá là chi tiết cài đặt của một crate. Mệnh đề ở đây
    // là về **chính tả tên khoá**, không về thứ tự — buộc nó vào thứ tự là tự tạo một ca
    // đỏ giả vào ngày ai đó bật một feature không liên quan.
    let mut ok_keys: Vec<&str> = ok_shape
        .as_object()
        .expect("BootstrapConfig phải serialize thành một JSON object")
        .keys()
        .map(String::as_str)
        .collect();
    ok_keys.sort_unstable();
    assert_eq!(
        ok_keys,
        vec![
            "ai_usage_visible",
            "app_version",
            "dict_sources_disabled",
            "glossary_scan_threshold",
            "layout_presets",
            "mode",
            "panel_headers_shown",
            "quick_translation_purge_days",
            "reading_preferences",
            "shortcuts",
            "theme",
            "tm_fuzzy_threshold",
            "update_check_enabled",
            "workspace_layout",
        ],
        "khoá trên dây là `snake_case`. Nhận được: {ok_keys:?}. Nghi phạm số một: \
         `#[serde(rename_all = \"camelCase\")]` trên `BootstrapConfig` — nó biến \
         `layout_presets` thành `layoutPresets` và chỗ đọc nhận `undefined`."
    );

    // Không văn bản hiển thị nào được đi qua dây. Mệnh đề trung tâm của AD-21, và
    // nó kiểm được bằng máy: chuỗi hiển thị của dự án là tiếng Việt có dấu.
    //
    // ⚠️ Một BỘ KÝ TỰ TƯỜNG MINH, không phải một dải `'à'..='ỹ'`. Dải đó chạy từ
    // U+00E0 tới U+1EF9 và nuốt trọn Hy Lạp, Cyrillic, Do Thái, Ả Rập — một đường dẫn
    // Cyrillic trong `params` sẽ bị tuyên là "văn bản hiển thị" và test đỏ vì một lý
    // do không có thật. Cùng bộ 134 ký tự mà `scripts/check-i18n.mjs` dùng.
    let wire = serde_json::to_string(&err).expect("IpcError phải serialize được");
    const VI_DIACRITICS: &str =
        "àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđ";
    let vietnamese_diacritic = wire.chars().any(|c| {
        VI_DIACRITICS.contains(c) || VI_DIACRITICS.contains(c.to_lowercase().next().unwrap_or(c))
    });
    assert!(
        !vietnamese_diacritic,
        "payload lỗi mang ký tự có dấu tiếng Việt ⇒ có văn bản hiển thị trên dây. \
         AD-21: *Rust không bao giờ trả về văn bản hiển thị*. Payload: {wire}"
    );
}

/// Wire shape only; the hydrate-failure behavior itself is covered by `dict_sources.rs`.
#[test]
fn lookup_response_wire_shape_carries_senses_failed() {
    let response =
        thoixao_lib::commands::dict::lookup(None, "khong quan trong", &BTreeSet::new(), &[]);

    let value = serde_json::to_value(&response).expect("LookupResponse phải serialize được");
    let object = value
        .as_object()
        .expect("LookupResponse phải serialize thành một JSON object");
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "grouped",
            "query_truncated",
            "senses_by_layer",
            "senses_failed"
        ],
        "khoá trên dây là snake_case, bốn trường ĐÚNG tên. Nhận được: {keys:?}. Nghi phạm \
         số một: `#[serde(rename_all = \"camelCase\")]` biến `senses_failed` thành \
         `sensesFailed`."
    );
    assert_eq!(
        object.get("senses_failed"),
        Some(&serde_json::Value::Array(Vec::new())),
        "0 lớp gắn ⇒ khong lop nao de hydrate hong ⇒ `senses_failed` phai la MOT MANG \
         RONG, khong `null` va khong vang mat"
    );
}

/// Wire shape only; skip detail/path redaction itself is covered by `dict_sources.rs`.
#[test]
fn source_attributions_wire_shape_hides_skip_detail_and_path() {
    let raw_detail = "disk I/O error tren may nguoi dung, khong ai can biet";
    let value = serde_json::to_value(SourceAttributions {
        sources: Vec::new(),
        skipped: vec![SkippedLayer {
            path: PathBuf::from("/Users/vi-du/rieng-tu/dict-core.db"),
            reason: SkipReason::OpenFailed {
                detail: raw_detail.to_owned(),
            },
        }],
    })
    .expect("SourceAttributions phải serialize được");

    let object = value
        .as_object()
        .expect("phải serialize thành một JSON object");
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["skipped", "sources"],
        "khoá trên dây là snake_case, đúng hai trường. Nhận được: {keys:?}."
    );

    let json = value.to_string();
    assert!(
        !json.contains(raw_detail),
        "🔴 AD-21 vỡ — lỗi thô SQLite lộ ra JSON đi qua dây: {json}"
    );
    assert!(
        !json.contains("dict-core.db") && !json.contains("rieng-tu"),
        "đường dẫn TỆP của máy người dùng không được đi qua dây: {json}"
    );
    assert_eq!(
        object.get("skipped"),
        Some(&serde_json::Value::Array(vec![serde_json::Value::String(
            "open_failed".to_owned()
        )])),
        "`skipped` phải ra một MẢNG MÃ MÁY, cùng khuôn `GroupedLookup::skipped`"
    );
}

/// AC1 — mọi khoá Rust được phép phát ra đều có trong `vi.json`.
///
/// ⚠️ Chỉ kiểm MỘT CHIỀU, có chủ ý. Chiều ngược lại (`vi.json` có khoá mà Rust không
/// biết) là **bình thường**: phần lớn chuỗi giao diện chỉ frontend dùng và không lỗi
/// nào phát ra chúng.
#[test]
fn every_message_key_exists_in_vi_json() {
    let catalog = read_vi_json();

    // Ngưỡng sàn — "cây rỗng không phải cây sạch", thừa kế từ `check-deps.mjs`. Một
    // `MessageKey::ALL` rỗng làm vòng lặp dưới đây xanh mà không kiểm gì cả, và một
    // `vi.json` rỗng thì đã đỏ ở vòng lặp. Chặn cả hai đường.
    assert!(
        !MessageKey::ALL.is_empty(),
        "`MessageKey::ALL` rỗng — vòng lặp dưới đây sẽ xanh mà không kiểm gì. \
         Nhiều khả năng `message_keys!` đã bị gỡ hoặc khai rỗng."
    );

    let missing: Vec<&str> = MessageKey::ALL
        .iter()
        .map(|k| k.as_str())
        .filter(|k| !catalog.contains_key(*k))
        .collect();

    assert!(
        missing.is_empty(),
        "{} khoá có trong danh mục `MessageKey` nhưng KHÔNG có trong `src/i18n/vi.json`: {missing:?}\n\
         Frontend sẽ hiện khoá nguyên văn ra màn hình (AC4 — đúng hành vi, sai kết quả).\n\
         Thêm chúng vào `vi.json`, đừng gỡ khỏi `MessageKey::ALL`.",
        missing.len()
    );
}

/// `ALL` và `as_str()` sinh từ CÙNG một khai báo — khẳng định điều đó thành một phép
/// kiểm để nó không lặng lẽ thôi đúng.
///
/// Hai khoá trùng `as_str()` là một lỗi gõ phím trong `message_keys!`, và hậu quả của
/// nó đúng bằng hậu quả của một khoá thiếu: một trong hai lỗi sẽ hiện ra câu của lỗi
/// kia, mà không gì báo.
#[test]
fn message_key_catalog_has_no_duplicate_keys() {
    let mut seen: Vec<&str> = MessageKey::ALL.iter().map(|k| k.as_str()).collect();
    let before = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(
        seen.len(),
        before,
        "`message_keys!` khai trùng khoá chấm — hai biến thể trỏ về cùng một chuỗi. \
         Danh mục sau khi khử trùng: {seen:?}"
    );

    // Hình dạng khoá phải khớp đúng luật mà `scripts/check-i18n.mjs` Kiểm B áp cho
    // `vi.json`: `^[a-z0-9]+(\.[a-z0-9_]+)+$`.
    //
    // ⚠️ Bản trước kiểm bằng `contains('.')` cộng một bộ lọc ký tự, và nó LỎNG HƠN Kiểm
    // B thật: `err_io.read_failed` (gạch dưới ở đoạn ĐẦU) và `err.` (đoạn cuối rỗng) qua
    // được ở đây rồi đỏ ở cổng. Hai cổng bất đồng về cùng một bất biến là một cổng cộng
    // một cái bẫy — nên chỗ này áp đúng văn phạm ấy, viết ra thành từng đoạn.
    for key in MessageKey::ALL {
        let s = key.as_str();
        let mut segments = s.split('.');
        let head = segments.next().unwrap_or("");
        let tail: Vec<&str> = segments.collect();
        let head_ok = !head.is_empty()
            && head
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        let tail_ok = !tail.is_empty()
            && tail.iter().all(|seg| {
                !seg.is_empty()
                    && seg
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            });
        assert!(
            head_ok && tail_ok,
            "khoá `{s}` sai hình dạng — phải khớp `^[a-z0-9]+(\\.[a-z0-9_]+)+$`, đúng văn \
             phạm mà `scripts/check-i18n.mjs` Kiểm B áp cho `vi.json`. Ví dụ đúng: \
             `err.io.read_failed`. Bắt được: `err_io.read_failed`, `err.`, `Err.X`."
        );
    }
}

/// 🔴 CHỖ NỐI DUY NHẤT giữa `params` phía Rust và placeholder trong `vi.json` — và
/// trước lượt review này thì không có chỗ nào cả.
///
/// Lỗ hổng: `message_key` có kiểu nên khoá sai không biên dịch được, nhưng `params`
/// là `BTreeMap` tự do. `every_message_key_exists_in_vi_json` chỉ hỏi *"khoá có mặt
/// không"*; Kiểm C của cổng chỉ hỏi *"placeholder có đúng hình dạng không"*. Không ai
/// hỏi *"khoá này cần những tham số nào, và chỗ gọi có đưa đủ không"* — nên
/// `params: BTreeMap::new()` cho `IoReadFailed` xanh cả ba cổng và người dùng đọc được
/// nguyên văn `{path}`.
///
/// Kiểm **cả hai chiều**, vì mỗi chiều hỏng một kiểu khác nhau:
/// - bảng thiếu tham số mà chuỗi có ⇒ `IpcError::new` không chặn được chỗ gọi thiếu
/// - bảng thừa tham số mà chuỗi không có ⇒ `new` đòi một thứ vô nghĩa và mọi chỗ gọi
///   hợp lệ rơi về `Unknown`
#[test]
fn every_message_key_declares_the_params_its_string_needs() {
    let catalog = read_vi_json();

    for key in MessageKey::ALL {
        let template = catalog
            .get(key.as_str())
            .unwrap_or_else(|| panic!("`{}` không có trong vi.json", key.as_str()));

        // Cùng dải với `PLACEHOLDER_RE` của `resolve.ts` và Kiểm C: `{ten_tham_so}`.
        let mut in_string: Vec<String> = Vec::new();
        let mut rest = template.as_str();
        while let Some(open) = rest.find('{') {
            rest = &rest[open + 1..];
            let Some(close) = rest.find('}') else { break };
            let name = &rest[..close];
            let valid = !name.is_empty()
                && name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            if valid {
                in_string.push(name.to_owned());
            }
            rest = &rest[close + 1..];
        }
        in_string.sort_unstable();
        in_string.dedup();

        let mut declared: Vec<String> = key
            .required_params()
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        declared.sort_unstable();
        declared.dedup();

        assert_eq!(
            declared,
            in_string,
            "`{}` — bảng `required_params` khai {:?} nhưng chuỗi trong `vi.json` dùng {:?}.\n\
             Chuỗi: \"{}\"\n\
             Hai danh sách này PHẢI khớp: `IpcError::new` chặn chỗ gọi bằng bảng, còn thứ \
             người dùng đọc là chuỗi. Lệch một cái tên là một placeholder thô trên màn hình \
             hoặc một lời gọi hợp lệ bị đẩy về `err.unknown`.",
            key.as_str(),
            declared,
            in_string,
            template,
        );
    }
}

/// `IpcError::new` phải NỔ ở debug khi thiếu tham số — đây là chỗ lỗi lập trình được
/// bắt, và `cargo test` chạy ở profile debug nên phép kiểm này thật sự chạy.
///
/// ⚠️ Ở release `debug_assert!` biến mất và khoá rơi về `Unknown` thay vì panic: xem
/// doc-comment của `IpcError::new` để biết vì sao (`panic = "abort"` + writer nối tiếp
/// của AD-11/AD-12 — một panic trong đường BÁO LỖI giết cả tiến trình).
#[test]
#[should_panic(expected = "err.io.read_failed")]
fn ipc_error_new_rejects_missing_params_in_debug() {
    let _ = IpcError::new(
        "io.read_failed",
        MessageKey::IoReadFailed,
        BTreeMap::new(),
        false,
    );
}

/// **THÊM Story 5.3.** Đóng băng tên trường của các struct wire của `commands::library` —
/// cùng khuôn phần `ok_shape`/`ok_keys` của [`ipc_error_wire_shape`] ở trên: một trường mới
/// đi qua IPC mà không ai đối chiếu là đúng thứ ca này tồn tại để chặn.
///
/// 🔵 **SỬA (2026-08-27, phán quyết Ice #3) — thêm `ConflictEntry`, `conflicts` đổi hình
/// dạng.** `RescanReport.conflicts` không còn là một `usize` nén — AC4 nói "phát hiện VÀ
/// cảnh báo", và một con số trần không mang đủ dữ kiện cho vế "cảnh báo" (không nói được CHỖ
/// NÀO trùng). Nay nó là `Vec<ConflictEntry>`, đóng băng CẢ hai tầng khoá (top-level VÀ một
/// mục `conflicts`) cùng lượt với `orphans`/`OrphanEntry`.
#[test]
fn library_wire_structs_keep_snake_case_field_names() {
    let report = thoixao_lib::commands::library::RescanReport {
        root: "/tmp/library".to_owned(),
        // P1 (vòng rà bốn lớp 2026-08-27) -- trường mới, đóng băng cùng lượt.
        root_missing: false,
        indexed: 1,
        // Phán quyết Ice #3 -- không còn một `usize` trần.
        conflicts: vec![thoixao_lib::commands::library::ConflictEntry {
            work_id: "id-2".to_owned(),
            kept_path: "/tmp/kept.atproj".to_owned(),
            duplicate_path: "/tmp/duplicate.atproj".to_owned(),
        }],
        skipped: 0,
        orphans: vec![thoixao_lib::commands::library::OrphanEntry {
            work_id: "id-1".to_owned(),
            name: "Tên".to_owned(),
            atproj_path: "/tmp/x.atproj".to_owned(),
        }],
        // 🔵 THÊM (retro Epic 5, AI-2/AI-3 — 2026-09-03) -- trường mới, đóng băng cùng lượt.
        text_skipped: vec![thoixao_lib::commands::library::TextSkippedEntry {
            work_id: "id-3".to_owned(),
            reason: "schema_too_old".to_owned(),
        }],
        appeared: vec![thoixao_lib::commands::library::AppearedEntry {
            work_id: "id-4".to_owned(),
            name: "Mới".to_owned(),
            atproj_path: "/tmp/new.atproj".to_owned(),
        }],
        moved: vec![thoixao_lib::commands::library::MovedEntry {
            work_id: "id-5".to_owned(),
            name: "Dời".to_owned(),
            from_path: "/tmp/a.atproj".to_owned(),
            to_path: "/tmp/b.atproj".to_owned(),
        }],
        newly_orphaned: vec![thoixao_lib::commands::library::OrphanEntry {
            work_id: "id-1".to_owned(),
            name: "Tên".to_owned(),
            atproj_path: "/tmp/x.atproj".to_owned(),
        }],
        rebuilt_at: None,
    };
    let value = serde_json::to_value(&report).expect("RescanReport phải serialize được");
    let mut top_keys: Vec<&str> = value
        .as_object()
        .expect("RescanReport phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    top_keys.sort_unstable();
    assert_eq!(
        top_keys,
        vec![
            "appeared",
            "conflicts",
            "indexed",
            "moved",
            "newly_orphaned",
            "orphans",
            "rebuilt_at",
            "root",
            "root_missing",
            "skipped",
            "text_skipped"
        ],
        "khoá trên dây của RescanReport là snake_case. Nhận được: {top_keys:?}."
    );

    let text_skipped_value = value
        .get("text_skipped")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("text_skipped phải mang ít nhất một mục cho ca test này");
    let mut text_skipped_keys: Vec<&str> = text_skipped_value
        .as_object()
        .expect("một mục text_skipped phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    text_skipped_keys.sort_unstable();
    assert_eq!(
        text_skipped_keys,
        vec!["reason", "work_id"],
        "khoá trên dây của TextSkippedEntry là snake_case. Nhận được: {text_skipped_keys:?}."
    );

    let orphan_value = value
        .get("orphans")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("orphans phải mang ít nhất một mục cho ca test này");
    let mut orphan_keys: Vec<&str> = orphan_value
        .as_object()
        .expect("một mục orphans phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    orphan_keys.sort_unstable();
    assert_eq!(
        orphan_keys,
        vec!["atproj_path", "name", "work_id"],
        "khoá trên dây của OrphanEntry là snake_case. Nhận được: {orphan_keys:?}. Nghi phạm số \
         một: `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );

    for (field, expected) in [
        ("appeared", vec!["atproj_path", "name", "work_id"]),
        ("moved", vec!["from_path", "name", "to_path", "work_id"]),
        ("newly_orphaned", vec!["atproj_path", "name", "work_id"]),
    ] {
        let entry = value
            .get(field)
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .unwrap_or_else(|| panic!("{field} phải mang ít nhất một mục cho ca test này"));
        let mut keys: Vec<&str> = entry
            .as_object()
            .unwrap_or_else(|| panic!("một mục {field} phải serialize thành object"))
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys, expected,
            "khoá trên dây của mục {field} là snake_case."
        );
    }

    let conflict_value = value
        .get("conflicts")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("conflicts phải mang ít nhất một mục cho ca test này");
    let mut conflict_keys: Vec<&str> = conflict_value
        .as_object()
        .expect("một mục conflicts phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    conflict_keys.sort_unstable();
    assert_eq!(
        conflict_keys,
        vec!["duplicate_path", "kept_path", "work_id"],
        "khoá trên dây của ConflictEntry là snake_case. Nhận được: {conflict_keys:?}. Nghi phạm \
         số một: `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );
}

/// **THÊM Story 5.4.** Đóng băng tên trường `snake_case` của `WorkRow`/`WorkListReport` —
/// cùng lý lẽ và cùng khuôn [`library_wire_structs_keep_snake_case_field_names`] ngay trên:
/// một trường mới đi qua IPC mà không ai đối chiếu là đúng thứ ca này tồn tại để chặn.
#[test]
fn library_work_list_wire_structs_keep_snake_case_field_names() {
    let report = thoixao_lib::commands::library::WorkListReport {
        total: 4,
        matched: 1,
        works: vec![thoixao_lib::commands::library::WorkRow {
            work_id: "id-1".to_owned(),
            atproj_path: "/tmp/x.atproj".to_owned(),
            name: "Tên".to_owned(),
            source_lang: "zh".to_owned(),
            genre: "".to_owned(),
            created_at: "2026-08-01T00:00:00.000Z".to_owned(),
            updated_at: "2026-08-01T00:00:00.000Z".to_owned(),
            chapter_count: 1,
            status: Some("paused".to_owned()),
            status_is_override: true,
            // 🔵 THÊM (2026-08-28, Story 5.5).
            chapter_done_count: Some(1),
        }],
        // 🔵 THÊM (2026-08-28, Story 5.6).
        genres: vec!["Tiên hiệp".to_owned()],
        source_langs: vec!["zh".to_owned()],
    };
    let value = serde_json::to_value(&report).expect("WorkListReport phải serialize được");
    let mut top_keys: Vec<&str> = value
        .as_object()
        .expect("phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    top_keys.sort_unstable();
    assert_eq!(
        top_keys,
        vec!["genres", "matched", "source_langs", "total", "works"],
        "khoá trên dây của WorkListReport là snake_case. Nhận được: {top_keys:?}."
    );

    let work_value = value
        .get("works")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("works phải mang ít nhất một mục cho ca test này");
    let mut work_keys: Vec<&str> = work_value
        .as_object()
        .expect("một mục works phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    work_keys.sort_unstable();
    assert_eq!(
        work_keys,
        vec![
            "atproj_path",
            "chapter_count",
            "chapter_done_count",
            "created_at",
            "genre",
            "name",
            "source_lang",
            "status",
            "status_is_override",
            "updated_at",
            "work_id",
        ],
        "khoá trên dây của WorkRow là snake_case. Nhận được: {work_keys:?}. Nghi phạm số một: \
         `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );
}

/// **THÊM Story 5.9, mở rộng Story 5.10.** Đóng băng tên trường `snake_case` của
/// `SearchHit`/`SearchReport` — cùng lý lẽ và cùng khuôn
/// [`library_work_list_wire_structs_keep_snake_case_field_names`] ngay trên.
/// 🔵 SỬA (2026-08-29, Story 5.10) — bốn trường MỚI: `SearchHit::match_kind`,
/// `SearchReport::{mode, effective_mode, widened}`.
#[test]
fn library_search_wire_structs_keep_snake_case_field_names() {
    let report = thoixao_lib::commands::library::SearchReport {
        hits: vec![thoixao_lib::commands::library::SearchHit {
            work_id: "id-1".to_owned(),
            work_name: "Tên".to_owned(),
            chapter_id: 7,
            chapter_ord: 1,
            chapter_title: Some("Chương Một".to_owned()),
            segment_id: Some(42),
            field: "target".to_owned(),
            snippet: "‹má› của tôi".to_owned(),
            match_kind: "exact".to_owned(),
            segment_ord: Some(3),
            segment_status: Some("confirmed".to_owned()),
            work_status: Some("in_progress".to_owned()),
            source_lang: "zh".to_owned(),
        }],
        total: 1,
        indexed_segments: 5,
        short_query: false,
        truncated: true,
        mode: "exact".to_owned(),
        effective_mode: "exact".to_owned(),
        widened: false,
        // 🔵 THÊM (retro Epic 5, AI-3 — 2026-09-03) -- hai trường mới, đóng băng cùng lượt.
        works_total: 47,
        works_with_text: 12,
        scope: "both".to_owned(),
        chapters_total: 120,
        chapters_filtered_out: 30,
        work_counts: vec![thoixao_lib::commands::library::WorkSearchCount {
            work_id: "id-1".to_owned(),
            target_count: 4,
            source_count: 9,
            source_count_is_lower_bound: true,
        }],
        source_counts_capped: false,
    };
    let value = serde_json::to_value(&report).expect("SearchReport phải serialize được");
    let mut top_keys: Vec<&str> = value
        .as_object()
        .expect("phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    top_keys.sort_unstable();
    assert_eq!(
        top_keys,
        vec![
            "chapters_filtered_out",
            "chapters_total",
            "effective_mode",
            "hits",
            "indexed_segments",
            "mode",
            "scope",
            "short_query",
            "source_counts_capped",
            "total",
            "truncated",
            "widened",
            "work_counts",
            "works_total",
            "works_with_text",
        ],
        "khoá trên dây của SearchReport là snake_case. Nhận được: {top_keys:?}."
    );

    let hit_value = value
        .get("hits")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("hits phải mang ít nhất một mục cho ca test này");
    let mut hit_keys: Vec<&str> = hit_value
        .as_object()
        .expect("một mục hits phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    hit_keys.sort_unstable();
    assert_eq!(
        hit_keys,
        vec![
            "chapter_id",
            "chapter_ord",
            "chapter_title",
            "field",
            "match_kind",
            "segment_id",
            "segment_ord",
            "segment_status",
            "snippet",
            "source_lang",
            "work_id",
            "work_name",
            "work_status",
        ],
        "khoá trên dây của SearchHit là snake_case. Nhận được: {hit_keys:?}. Nghi phạm số một: \
         `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );

    let count_value = value
        .get("work_counts")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("work_counts phải mang ít nhất một mục cho ca test này");
    let mut count_keys: Vec<&str> = count_value
        .as_object()
        .expect("một mục work_counts phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    count_keys.sort_unstable();
    assert_eq!(
        count_keys,
        vec![
            "source_count",
            "source_count_is_lower_bound",
            "target_count",
            "work_id",
        ],
        "khoá trên dây của WorkSearchCount là snake_case. Nhận được: {count_keys:?}."
    );
}

/// **THÊM Story 5.4.** Đóng băng tên trường `snake_case` của `WorkLifecycle` — struct trả về
/// của cả ba lệnh vòng đời (`read_work_lifecycle`/`set_chapter_status`/
/// `set_work_status_override`).
#[test]
fn lifecycle_wire_struct_keeps_snake_case_field_names() {
    let lifecycle = thoixao_lib::commands::lifecycle::WorkLifecycle {
        status: Some("paused".to_owned()),
        status_is_override: true,
        derived_status: "in_progress".to_owned(),
    };
    let value = serde_json::to_value(&lifecycle).expect("WorkLifecycle phải serialize được");
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["derived_status", "status", "status_is_override"],
        "khoá trên dây của WorkLifecycle là snake_case. Nhận được: {keys:?}."
    );
}

/// **THÊM Story 5.7.** Đóng băng tên trường `snake_case` của `ChapterRow` — hàng của danh
/// sách Chương (`list_chapters`). Cùng lý lẽ mọi ca đóng băng khoá khác ở tệp này: một
/// trường mới đi qua IPC mà không ai đối chiếu là đúng thứ ca này tồn tại để chặn.
#[test]
fn chapter_row_wire_struct_keeps_snake_case_field_names() {
    let row = thoixao_lib::commands::chapter::ChapterRow {
        chapter_id: 1,
        ord: 1,
        title: None,
        status: "not_started".to_owned(),
        segment_count: 0,
        origin_author: None,
        origin_site_name: None,
        origin_url: None,
        origin_published_at: None,
        translated_count: 0,
        unconfirmed_count: 0,
        updated_at: String::new(),
        in_translation_count: 0,
        unlinked_count: 0,
    };
    let value = serde_json::to_value(&row).expect("ChapterRow phải serialize được");
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "chapter_id",
            "in_translation_count",
            "ord",
            "origin_author",
            "origin_published_at",
            "origin_site_name",
            "origin_url",
            "segment_count",
            "status",
            "title",
            "translated_count",
            "unconfirmed_count",
            "unlinked_count",
            "updated_at"
        ],
        "khoá trên dây của ChapterRow là snake_case. Nhận được: {keys:?}. Nghi phạm số một: \
         `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );
}

/// **THÊM Story 5.7.** Đóng băng tên trường `snake_case` của `OpenedWork` — kết quả của
/// `open_work` (mở lại một `.atproj` đã có trên đĩa).
#[test]
fn opened_work_wire_struct_keeps_snake_case_field_names() {
    let meta = thoixao_lib::core::library::WorkMeta {
        meta_schema_version: thoixao_lib::core::library::META_SCHEMA_VERSION,
        work_id: "id-1".to_owned(),
        name: "Ten".to_owned(),
        source_lang: "zh".to_owned(),
        genre: String::new(),
        created_at: "2026-08-01T00:00:00.000Z".to_owned(),
        updated_at: "2026-08-01T00:00:00.000Z".to_owned(),
        chapter_count: 1,
        status: Some("not_started".to_owned()),
        status_is_override: false,
        chapter_done_count: Some(0),
    };
    let opened = thoixao_lib::commands::project::wire::OpenedWork {
        meta,
        folder: "/tmp/x.atproj".to_owned(),
        chapter_id: Some(7),
    };
    let value = serde_json::to_value(&opened).expect("OpenedWork phải serialize được");
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["chapter_id", "folder", "meta"],
        "khoá trên dây của OpenedWork là snake_case. Nhận được: {keys:?}. Nghi phạm số một: \
         `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );
}

/// **THÊM Story 5.7.** Đóng băng trường MỚI `caret_segment_id` của `ChapterSegments` —
/// `None` phải serialize thành `null`, không bị `#[serde(skip_serializing_if = "..")]` nào
/// nuốt mất (đúng lý lẽ AC5: webview phải phân biệt được "chưa có giá trị" với "trường vắng
/// mặt trên dây").
#[test]
fn chapter_segments_wire_struct_carries_caret_segment_id() {
    let loaded = thoixao_lib::commands::segment::ChapterSegments {
        chapter_id: 1,
        segments: Vec::new(),
        caret_segment_id: None,
        assets: Vec::new(),
        assets_dir: "/tmp/x.atproj/assets".to_owned(),
        tm_filled_segment_ids: Vec::new(),
        tm_prefill: thoixao_lib::commands::segment::TmPrefillStatus::NotAsked,
    };
    let value = serde_json::to_value(&loaded).expect("ChapterSegments phải serialize được");
    let object = value.as_object().expect("phải serialize thành object");
    assert_eq!(
        object.get("tm_prefill"),
        Some(&serde_json::json!({ "kind": "not_asked" }))
    );
    use thoixao_lib::commands::segment::TmPrefillStatus;
    assert_eq!(
        serde_json::to_value(TmPrefillStatus::Ran { hidden_count: 2 }).unwrap(),
        serde_json::json!({ "kind": "ran", "hidden_count": 2 })
    );
    assert_eq!(
        serde_json::to_value(TmPrefillStatus::Skipped {
            code: "store.open_failed".into()
        })
        .unwrap(),
        serde_json::json!({ "kind": "skipped", "code": "store.open_failed" })
    );
    assert!(
        object.contains_key("caret_segment_id"),
        "truong `caret_segment_id` phai co mat tren day, ke ca khi None -- webview phai phan \
         biet duoc voi mot truong vang mat"
    );
    assert_eq!(
        object.get("caret_segment_id"),
        Some(&serde_json::Value::Null),
        "`caret_segment_id: None` phai serialize thanh `null`, khong bi nuot boi mot \
         `skip_serializing_if`"
    );

    let with_value = thoixao_lib::commands::segment::ChapterSegments {
        chapter_id: 1,
        segments: Vec::new(),
        caret_segment_id: Some(42),
        assets: Vec::new(),
        assets_dir: "/tmp/x.atproj/assets".to_owned(),
        tm_filled_segment_ids: Vec::new(),
        tm_prefill: thoixao_lib::commands::segment::TmPrefillStatus::NotAsked,
    };
    let value = serde_json::to_value(&with_value).expect("ChapterSegments phải serialize được");
    assert_eq!(
        value.get("caret_segment_id"),
        Some(&serde_json::Value::from(42)),
        "`caret_segment_id: Some(42)` phai serialize thanh so 42"
    );
}

/// **THÊM Story 5.8.** Bốn vỏ tổ chức Chương phải CÓ MẶT trong `generate_handler![…]`, và
/// tên tham số của chúng phải đúng thứ `src/config/chapter.ts` gõ ở phía kia của dây.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO CA NÀY TỒN TẠI — MỘT KHOẢNG TRỐNG ĐO ĐƯỢC, KHÔNG MỘT LO XA
/// ─────────────────────────────────────────────────────────────────────────────
/// ⚠️ **Đo 2026-08-29:** `grep -rn "generate_handler" src-tauri/tests/` cho **0** kết quả —
/// trước ca này **không phép kiểm nào** đối chiếu danh sách handler với các `mod wire`. Một
/// vỏ viết đúng, biên dịch sạch, đi qua cả mười một cổng, mà quên một dòng ở `lib.rs` thì
/// `invoke()` trả *"command not found"* **chỉ khi người dùng bấm nút** — và bộ e2e hôm nay
/// chỉ phủ đường chuột của một phần bề mặt.
///
/// ⚠️ **GIỚI HẠN THẬT, ghi ra thay vì để người sau tưởng đã xét:** ca này đọc `lib.rs` như
/// **văn bản**, nên nó chứng minh cái tên CÓ MẶT chứ không chứng minh `tauri::generate_handler`
/// nhận đúng nó — một macro chỉ được nghiệm thu đầy đủ bằng một webview thật, thứ mà khối
/// doc-comment đầu tệp này đã phân xử là quá đắt. Nó bắt được lớp lỗi *"quên một dòng"*, và
/// chỉ lớp đó.
#[test]
fn the_four_chapter_organise_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::chapter::wire::rename_chapter",
        "crate::commands::chapter::wire::move_chapter",
        "crate::commands::chapter::wire::merge_chapters",
        "crate::commands::chapter::wire::split_chapter_at_segment",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra              \"command not found\" va KHONG cong nao do -- xem doc-comment cua ca test nay."
        );
    }

    let chapter_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("chapter.rs");
    let chapter_src = fs::read_to_string(&chapter_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", chapter_rs.display()));

    // Ten tham so tren day. `invoke()` gui chung o dang camelCase (`chapterId`/`segmentId`/
    // `title`) du Rust nhan snake_case -- hai chieu khac nhau la cho de sai nhat tren day
    // (`src/AGENTS.md`), va `src/config/chapter.ts` la cho duy nhat go ca hai.
    for param in ["chapter_id: i64", "segment_id: i64", "title: String"] {
        assert!(
            chapter_src.contains(param),
            "vo IPC cua commands/chapter.rs phai khai `{param}` -- doi ten tham so la doi DAY,              va `src/config/chapter.ts` gui theo ten cu."
        );
    }
}

/// **THÊM Story 6.15 (FR128/AD-43).** `update_chapter_origin` phải CÓ MẶT trong
/// `generate_handler![…]`, và năm tham số của nó phải đúng thứ `src/config/chapter.ts` gõ ở
/// phía kia của dây — cùng lý lẽ và cùng khuôn
/// [`the_four_chapter_organise_wires_are_registered_and_keep_their_parameter_names`] ngay
/// trên.
#[test]
fn update_chapter_origin_wire_is_registered_and_keeps_its_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    assert!(
        lib_src.contains("crate::commands::chapter::wire::update_chapter_origin"),
        "`crate::commands::chapter::wire::update_chapter_origin` phai co mat trong \
         generate_handler! cua lib.rs. Thieu no thi invoke() tra \"command not found\" va \
         KHONG cong nao do."
    );

    let chapter_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("chapter.rs");
    let chapter_src = fs::read_to_string(&chapter_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", chapter_rs.display()));

    for param in [
        "chapter_id: i64",
        "author: String",
        "site_name: String",
        "url: String",
        "published_at: String",
        "apply_through_ord: Option<i64>",
    ] {
        assert!(
            chapter_src.contains(param),
            "vo IPC `update_chapter_origin` phai khai `{param}` -- doi ten tham so la doi DAY, \
             va `src/config/chapter.ts` gui theo ten cu."
        );
    }
}

/// **THÊM Story 6.15 (FR128/AD-43, lượt rà 2026-09-10).** `set_chapter_origin_override` phải
/// CÓ MẶT trong `generate_handler![…]`, và năm tham số của nó phải đúng thứ
/// `src/config/project.ts` gõ ở phía kia của dây — cùng lý lẽ và cùng khuôn
/// [`update_chapter_origin_wire_is_registered_and_keeps_its_parameter_names`] ngay trên.
#[test]
fn set_chapter_origin_override_wire_is_registered_and_keeps_its_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    assert!(
        lib_src.contains("crate::commands::project::wire::set_chapter_origin_override"),
        "`crate::commands::project::wire::set_chapter_origin_override` phai co mat trong \
         generate_handler! cua lib.rs. Thieu no thi invoke() tra \"command not found\" va \
         KHONG cong nao do."
    );

    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    let wire_src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    for param in [
        "chapter_index: usize",
        "author: Option<String>",
        "site_name: Option<String>",
        "url: Option<String>",
        "published_at: Option<String>",
    ] {
        assert!(
            wire_src.contains(param),
            "vo IPC `set_chapter_origin_override` phai khai `{param}` -- doi ten/kieu tham so la \
             doi DAY, va `src/config/project.ts` gui theo ten/kieu cu."
        );
    }
}

/// 🔴 **Hai vo XEM TRUOC phai DON `ChapterOriginOverridesState`, khong chi `Tier2BlockOverrides`.**
/// Story 6.15, vong ra 1 muc 1/2 (2026-09-10).
///
/// ⚠️ **Vi sao mot phep quet MA NGUON chu khong mot ca goi that.** Vo `#[tauri::command]` doi
/// mot `tauri::AppHandle` cu the (Wry), khong phai `AppHandle<R>` -- nen KHONG ca nao goi duoc
/// vo that. Ca dau tien viet cho lo hong nay (`chapter_origin_contract.rs::a_leftover_override_from_a_cancelled_url_preview_...`)
/// TU GOI `reset_chapter_origin_overrides` roi khang dinh khong ro ri: DO 2026-09-10 bang phep
/// go THAT -- binh luan ca sau `reset_chapter_origin_overrides(&app);` khoi CA SAU cho goi
/// trong `mod wire` roi chay lai -- ca do van **15/15 XANH**. No canh chinh no, khong canh ban
/// va. Phep quet duoi day thi do DUNG dong trong THAN vo, cung khuon
/// `config_invariants.rs::the_blocking_wires_run_off_the_main_thread` da dung cho `(async)`.
#[test]
fn both_preview_wires_reset_the_chapter_origin_overrides_before_building_a_preview() {
    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    let src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    // 🔵 SỬA 2026-09-11 (Story 6.16) — thêm vỏ xem trước song ngữ vào danh sách: nó cũng mở
    // một lượt xem trước MỚI (đọc tệp `.csv`/`.tsv` rồi `stash_pending_import_source`), cùng
    // nghĩa vụ dọn hai state override — xem doc-comment `wire::preview_bilingual_import_from_file`.
    for wire in [
        "preview_import_encoding_from_text",
        "preview_import_encoding_from_file",
        "preview_bilingual_import_from_file",
        "preview_docx_import",
        "switch_docx_import_shape",
    ] {
        let (start, signature) = [format!("pub fn {wire}("), format!("pub fn {wire}<")]
            .into_iter()
            .find_map(|signature| src.find(&signature).map(|start| (start, signature)))
            .unwrap_or_else(|| panic!("khong tim thay vo `{wire}` trong commands/project/wire.rs"));
        // Than vo = tu chu ky toi chu ky `pub fn` KE TIEP (hoac het tep).
        let rest = &src[start + signature.len()..];
        let end = rest.find("\npub fn ").unwrap_or(rest.len());
        let body = &rest[..end];

        // 🔴 Dem tren DONG MA, khong tren van ban tho: mot dong bi CHU THICH van con nguyen
        // chuoi trong tep, nen `body.contains(...)` se xanh cho mot lot don da bi vo hieu hoa.
        // Do 2026-09-10: phep doi chung dau tien cua chinh ca nay (chu thich sau dong goi roi
        // chay lai) cho XANH -- day la ly do lop loc duoi day ton tai. Khuon loc chep tu
        // `webimport_boundary.rs:89` (`code_lines`).
        let code_has = |needle: &str| {
            body.lines()
                .map(str::trim_start)
                .filter(|line| {
                    !line.starts_with("//") && !line.starts_with("* ") && !line.starts_with("/*")
                })
                .any(|line| line.contains(needle))
        };

        assert!(
            code_has("reset_tier2_block_overrides(&app);"),
            "than vo `{wire}` phai con lot don `reset_tier2_block_overrides` (Story 6.9) --              neo cho khang dinh ngay duoi"
        );
        assert!(
            code_has("reset_chapter_origin_overrides(&app);"),
            "than vo `{wire}` PHAI don `ChapterOriginOverridesState` (Story 6.15). Thieu no,              mot override con treo tu mot lot nhap URL DA HUY se duoc              `confirm_import_with_encoding` doc lai va dong dau xuat xu cua lot web bi bo len \
             Chuong cua mot Tac pham nhap tu TEP/DAN TAY -- pha hang I/O Matrix (Nhap tu \
             file / dan tay ⇒ ca bon o khong tim thay). Khong cong nao khac do dieu nay."
        );
    }
}

/// 🔴 **Story 6.16 — ba vo song ngu: dang ky theo TEN, doc luat lam sach, va vo DUNG LAI khong
/// doc lai tep.** Them o buoc nghiem thu 2026-09-11.
///
/// ⚠️ Cung ly do quet MA NGUON nhu ca ngay tren: vo doi mot `tauri::AppHandle` cu the (Wry), nen khong
/// ca nao goi duoc vo that. Ba dieu duoi day deu la mot DONG trong than vo ma go di van bien
/// dich va van xanh o `bilingual_import_contract.rs` (ca do goi HAM THUAN):
/// ① thieu dong dang ky o `lib.rs` ⇒ `invoke()` tra "command not found" chi khi nguoi dung bam;
/// ② thieu `resolve_cleanup_rules_for(&app` ⇒ luat nguoi dung da bat khong toi duong song ngu —
///    dung trang thai ban dau cua story nay (hai cho goi truyen `Vec::new()`);
/// ③ vo dung lai goi `import_bilingual_file` ⇒ moi lan doi cot DOC LAI TEP — trai Quyet dinh
///    Ice "toggling rebuilds the preview in memory", cung la trang thai ban dau cua story nay.
#[test]
fn the_three_bilingual_import_wires_are_registered_read_cleanup_rules_and_rebuild_never_reads_the_file()
 {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));
    let wires = [
        "preview_bilingual_import_from_file",
        "rebuild_bilingual_import_preview",
        "confirm_bilingual_import",
    ];
    for wire in wires {
        let registered = format!("crate::commands::project::wire::{wire}");
        assert!(
            lib_src
                .lines()
                .map(str::trim_start)
                .filter(|l| !l.starts_with("//"))
                .any(|l| l.contains(&registered)),
            "`{registered}` phai co mat (khong bi chu thich) trong generate_handler! cua lib.rs"
        );
    }

    // `confirm_bilingual_import` co HAI khoi `pub fn` cung ten (ham thuan o `commands/project/bilingual.rs`,
    // vo IPC o `commands/project/wire.rs`), cung bay ma ca Story 6.3 ben duoi da ghi -- doc thang
    // `wire.rs` la du de tranh nham lan, khong can neo `pub mod wire {` nua.
    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    let wire_src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    let code_lines_of = |wire: &str| -> Vec<String> {
        let signature = format!("pub fn {wire}(");
        let start = wire_src
            .find(&signature)
            .unwrap_or_else(|| panic!("khong tim thay vo `{wire}` trong `mod wire`"));
        let rest = &wire_src[start + signature.len()..];
        let end = rest.find("\npub fn ").unwrap_or(rest.len());
        rest[..end]
            .lines()
            .map(str::trim_start)
            .filter(|line| {
                !line.starts_with("//") && !line.starts_with("* ") && !line.starts_with("/*")
            })
            .map(str::to_owned)
            .collect()
    };

    for wire in wires {
        assert!(
            code_lines_of(wire)
                .iter()
                .any(|l| l.contains("resolve_cleanup_rules_for(&app")),
            "than vo `{wire}` phai phan giai luat lam sach hai tang (`resolve_cleanup_rules_for(&app`) — \
             thieu no thi luat nguoi dung da bat khong bao gio toi duong song ngu"
        );
    }

    let rebuild = code_lines_of("rebuild_bilingual_import_preview");
    assert!(
        rebuild.iter().any(|l| l.contains("p.shape.clone()")),
        "vo dung lai phai clone `shape` tu `PendingImportSourceState` — neo cho hai khang dinh duoi"
    );
    for forbidden in [
        "import_bilingual_file",
        "stash_pending_import_source",
        "std::fs",
    ] {
        assert!(
            !rebuild.iter().any(|l| l.contains(forbidden)),
            "vo `rebuild_bilingual_import_preview` KHONG duoc goi `{forbidden}` — dung lai la tren \
             byte DA CAT luc mo, khong doc lai tep (Quyet dinh Ice 2026-09-11)"
        );
    }

    for wire in wires {
        let lines = code_lines_of(wire);
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("paragraph_blocks: bool")),
            "vo `{wire}` phai nhan doi so `paragraph_blocks: bool` (che do giu khoi doan)"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains("bilingual_unit(paragraph_blocks)")),
            "vo `{wire}` phai chuyen `paragraph_blocks` xuong loi qua `bilingual_unit(paragraph_blocks)`"
        );
    }
}

/// **THÊM Story 6.3 (FR126).** Ba vỏ của màn xem trước bảng mã phải CÓ MẶT trong
/// `generate_handler![…]`, và tham số của chúng phải đúng thứ `src/config/project.ts` gõ ở
/// phía kia của dây — cùng lý lẽ và cùng khuôn
/// [`the_four_chapter_organise_wires_are_registered_and_keep_their_parameter_names`] ngay
/// trên (khoảng trống đo được, không một lo xa — quên MỘT dòng ở `lib.rs` thì `invoke()` trả
/// "command not found" chỉ khi người dùng bấm nút).
#[test]
fn the_three_import_encoding_preview_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::project::wire::preview_import_encoding_from_text",
        "crate::commands::project::wire::preview_import_encoding_from_file",
        "crate::commands::project::wire::confirm_import_with_encoding",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra              \"command not found\" va KHONG cong nao do -- xem doc-comment cua ca test nay."
        );
    }

    // 🔴 SỬA (vòng rà đối kháng 2, mục 1) — `PendingImportSourceState` phải được `app.manage(...)`
    // TRƯỚC khi webview có thể gọi bất kỳ vỏ nào ở trên, nếu không hai vỏ xem trước rơi vào
    // `try_state::<PendingImportSourceState>() == None`. Đo (2026-09-04): xoá dòng này rồi
    // `cargo test --no-fail-fast` cho exit=0/0 ca đỏ TRƯỚC khi có assert này — chức năng
    // nhập chết hoàn toàn mà không cổng nào thấy. Cùng lớp lỗi "quên một dòng trong `lib.rs`"
    // mà cụm assert `generate_handler!` ngay trên tồn tại để chặn, mở rộng sang dòng đăng ký
    // trạng thái.
    assert!(
        lib_src
            .contains("app.manage(crate::commands::project::PendingImportSourceState::new(\n        None,\n    ));"),
        "thieu `app.manage(crate::commands::project::PendingImportSourceState::new(None))` trong          `lib.rs` -- hai vo xem truoc roi vao nhanh state-chua-quan-ly, va (sau vong ra doi khang          2) tra loi tuong minh thay vi `eprintln!` roi van `Ok`."
    );

    // 🔴 SỬA (vòng rà đối kháng 2, mục 16) — bản trước chỉ hỏi "chuỗi `text: String` có xuất
    // hiện Ở ĐÂU ĐÓ trong tệp 2.400+ dòng không", không biết VỎ NÀO sở hữu THAM SỐ NÀO. Một
    // vỏ mới đổi tên tham số trong khi một hàm KHÁC còn mang cùng token vẫn để cổng này
    // xanh. Neo vào ĐÚNG khối `pub fn <tên>(...)` của từng vỏ, khớp TOÀN BỘ danh sách tham
    // số (thứ tự + tên + kiểu), không chỉ một chuỗi con rời rạc.
    // `confirm_import_with_encoding` có HAI khối `pub fn` cùng tên (hàm THUẦN ở
    // `commands/project/mod.rs`, vỏ IPC ở `commands/project/wire.rs`) với danh sách tham số
    // KHÁC HẲN nhau — đọc thẳng `wire.rs` là đủ để tránh khớp nhầm khối đầu tiên (hàm thuần),
    // đúng bẫy mà đối chứng dương ngay dưới chứng minh được.
    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    let wire_src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    for (fn_name, expected_params) in [
        // 🔵 SỬA 2026-09-04 (Story 6.4) — thêm tham số `source_lang: String` vào CẢ HAI vỏ
        // xem trước: `encoding::render_candidates` cần biết nhánh Trung/Anh để dựng bản
        // chuẩn hoá của mỗi ứng viên (`normalize::normalize`) — KHÔNG một lệnh mới, `source_lang`
        // đã có sẵn ở form phía frontend trước khi lệnh này chạy (xem doc-comment
        // `preview_import_encoding_from_text` ở `commands/project/wire.rs`).
        //
        // 🔵 SỬA 2026-09-05 (Story 6.6) — thêm tham số `chapter_pattern:
        // Option<ChapterPatternWire>` vào CẢ BA vỏ: mẫu phân tách Chương là tham số MỖI LƯỢT
        // NHẬP (§Always spec 6.6), gửi lại ở MỌI lượt xem trước VÀ xác nhận.
        // 🔴 SỬA 2026-09-16 (Story 6.7b, Phase 4) — tham số CUỐI `destination: Option<String>`
        // thêm vào cả `preview_import_encoding_from_text`/`_from_file` (AC3: màn xem trước cần
        // biết ĐÍCH để phân giải đúng tầng Work của luật làm sạch — `resolve_cleanup_rules_for`).
        // `confirm_import_with_encoding` KHÔNG đổi (đọc đích qua `PendingImportSourceState`,
        // xem Implementation Notes Phase 2 "2026-09-16 correction" — chữ ký của nó ở đây không
        // đổi so với trước story).
        (
            "preview_import_encoding_from_text",
            "app: tauri::AppHandle,\n        text: String,\n        source_lang: String,\n        chapter_pattern: Option<super::ChapterPatternWire>,\n        destination: Option<String>,",
        ),
        // 🔵 SỬA 2026-09-15 (Story 6.6b) — tham số `path: String` đổi thành `paths:
        // Vec<String>`: reason "parameter retyped to a list", KHÔNG một lời nới lỏng — N = 1
        // vẫn build đúng `PipelineShape::Blob` y hệt hôm nay (§Always spec 6.6b), kiểu trả
        // cũng đổi rộng ra thành `FileImportBatchWire` (envelope per-item cho MỌI N).
        (
            "preview_import_encoding_from_file",
            "app: tauri::AppHandle<R>,\n        paths: Vec<String>,\n        source_lang: String,\n        chapter_pattern: Option<super::ChapterPatternWire>,\n        destination: Option<String>,",
        ),
        (
            "confirm_import_with_encoding",
            "app: tauri::AppHandle<R>,\n        name: String,\n        source_lang: String,\n        genre: String,\n        encoding: String,\n        chapter_pattern: Option<super::ChapterPatternWire>,",
        ),
    ] {
        let params = fn_param_list(&wire_src, fn_name);
        assert_eq!(
            normalize_param_list(&params),
            normalize_param_list(expected_params),
            "vo `{fn_name}` trong `pub mod wire` cua commands/project/wire.rs khong con dung danh sach tham so          mong doi -- doi ten/thu tu tham so la doi DAY, va `src/config/project.ts` la cho duy nhat go lai          theo dung ten/thu tu do."
        );
    }
}

/// **THÊM Story 6.7 (FR122).** Ba vỏ "Nhập từ URL bằng danh sách link" phải CÓ MẶT trong
/// `generate_handler![…]`, và tham số phải đúng thứ `src/config/project.ts` gõ ở phía kia của
/// dây — cùng khuôn [`the_three_import_encoding_preview_wires_are_registered_and_keep_their_parameter_names`]
/// ngay trên.
#[test]
fn the_three_url_import_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::project::wire::start_url_import",
        "crate::commands::project::wire::reload_url_import_item",
        "crate::commands::project::wire::remove_url_import_item",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra              \"command not found\" chi khi nguoi dung bam nut."
        );
    }

    assert!(
        lib_src.contains("app.manage(crate::commands::project::UrlImportItemsState::new(None));"),
        "thieu `app.manage(crate::commands::project::UrlImportItemsState::new(None))` trong `lib.rs`          -- ba vo o tren roi vao nhanh state-chua-quan-ly."
    );

    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    let wire_src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    for (fn_name, expected_params) in [
        // 🔴 SỬA 2026-09-16 (Story 6.7b, Phase 4) — tham số CUỐI `destination: Option<String>`
        // thêm vào `start_url_import` (mở một phiên URL MỚI ⇒ đích là giá trị người dùng vừa
        // chọn, Quyết định 1). `reload_url_import_item`/`remove_url_import_item` KHÔNG đổi —
        // chúng tinh chỉnh một danh sách ĐÃ có đích, đọc lại đích đã cất qua
        // `current_pending_destination` thay vì nhận tham số mới (xem Implementation Notes
        // Phase 2 "2026-09-16 correction").
        (
            "start_url_import",
            "app: tauri::AppHandle,\n        urls: Vec<String>,\n        source_lang: String,\n        destination: Option<String>,",
        ),
        (
            "reload_url_import_item",
            "app: tauri::AppHandle,\n        index: usize,\n        source_lang: String,",
        ),
        (
            "remove_url_import_item",
            "app: tauri::AppHandle,\n        index: usize,\n        source_lang: String,",
        ),
    ] {
        let params = fn_param_list(&wire_src, fn_name);
        assert_eq!(
            normalize_param_list(&params),
            normalize_param_list(expected_params),
            "vo `{fn_name}` trong `pub mod wire` cua commands/project/wire.rs khong con dung danh sach tham so          mong doi -- doi ten/thu tu tham so la doi DAY, va `src/config/project.ts` la cho duy nhat go lai          theo dung ten/thu tu do."
        );
    }
}

/// **THÊM Story 6.9 (FR123).** `list_domain_log` (Story 6.8) TRÔI qua trọn một story mà không
/// một cổng nào canh nó có mặt trong `generate_handler!`/`app.manage(DomainLogState)` — đóng
/// lỗ đó CÙNG LƯỢT với hai vỏ mới của story này (sửa ranh giới bóc bằng bàn phím), theo đúng
/// khuôn [`the_three_url_import_wires_are_registered_and_keep_their_parameter_names`] ngay
/// trên.
#[test]
fn the_domain_log_wire_and_the_two_tier2_block_wires_are_registered_and_keep_their_parameter_names()
{
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::project::wire::list_domain_log",
        "crate::commands::project::wire::tier2_block_set_kept",
        "crate::commands::project::wire::tier2_block_confirm_range",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra              \"command not found\" chi khi nguoi dung bam nut."
        );
    }

    for managed in [
        "app.manage(crate::core::webimport::DomainLogState::new(Vec::new()));",
        "app.manage(crate::commands::project::Tier2BlockOverridesState::new(\n        Vec::new(),\n    ));",
    ] {
        assert!(
            lib_src.contains(managed),
            "thieu `{managed}` trong `lib.rs` -- cac vo o tren roi vao nhanh state-chua-quan-ly."
        );
    }

    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    let wire_src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    for (fn_name, expected_params) in [
        ("list_domain_log", "app: tauri::AppHandle"),
        (
            "tier2_block_set_kept",
            "app: tauri::AppHandle,\n        index: usize,\n        kept: bool,\n        source_lang: String,\n        detail_chapter_index: usize,",
        ),
        (
            "tier2_block_confirm_range",
            "app: tauri::AppHandle,\n        start: usize,\n        end: usize,\n        total: usize,\n        source_lang: String,\n        detail_chapter_index: usize,",
        ),
    ] {
        let params = fn_param_list(&wire_src, fn_name);
        assert_eq!(
            normalize_param_list(&params),
            normalize_param_list(expected_params),
            "vo `{fn_name}` trong `pub mod wire` cua commands/project/wire.rs khong con dung danh sach tham so          mong doi -- doi ten/thu tu tham so la doi DAY, va `src/config/project.ts` la cho duy nhat go lai          theo dung ten/thu tu do."
        );
    }
}

/// **THÊM Story 6.10a.** `preview_chapter_detail` (con trỏ *Chương đang chọn* — chi tiết tầng
/// 2/3 LAZY khi con trỏ dời) là lệnh IPC MỚI DUY NHẤT của story này — §Always: "lệnh mới phải
/// vào `generate_handler!` VÀ có một ca test mang tên nó", đúng khuôn hai ca ngay trên.
#[test]
fn the_preview_chapter_detail_wire_is_registered_and_keeps_its_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    assert!(
        lib_src.contains("crate::commands::project::wire::preview_chapter_detail"),
        "`crate::commands::project::wire::preview_chapter_detail` phai co mat trong          generate_handler! cua lib.rs. Thieu no thi invoke() tra \"command not found\" chi khi          nguoi dung bam nut."
    );

    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    let wire_src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    let params = fn_param_list(&wire_src, "preview_chapter_detail");
    assert_eq!(
        normalize_param_list(&params),
        normalize_param_list(
            "app: tauri::AppHandle,\n        chapter_index: usize,\n        encoding: String,\n        source_lang: String,\n        chapter_pattern: Option<super::ChapterPatternWire>,"
        ),
        "vo `preview_chapter_detail` trong `pub mod wire` cua commands/project/wire.rs khong con dung          danh sach tham so mong doi -- doi ten/thu tu tham so la doi DAY, va `src/config/project.ts`          la cho duy nhat go lai theo dung ten/thu tu do."
    );
}

/// Bóc danh sách tham số của khối `pub fn <fn_name>(...)` ĐẦU TIÊN trong `src` — neo vào
/// ĐÚNG chữ ký hàm đó, không phải một chuỗi con rời rạc bất kỳ đâu trong tệp. Giả định (đúng
/// cho cả ba vỏ Story 6.3): thân tham số không chứa dấu `)` nào (không kiểu generic lồng
/// ngoặc tròn) — chữ ký cắt tại dấu `)` đầu tiên SAU `pub fn <fn_name>(`.
///
/// ⚠️ `src` PHẢI được chỗ gọi thu hẹp tới đúng phạm vi trước (`pub mod wire { … }`) khi tệp
/// có nhiều khối `pub fn <fn_name>` cùng tên — hàm này khớp CÁI ĐẦU TIÊN trong `src` truyền
/// vào, không phân biệt module. Xem đối chứng dương ngay dưới cho ca bẫy đó.
fn fn_param_list(src: &str, fn_name: &str) -> String {
    let plain = format!("pub fn {fn_name}(");
    let generic = format!("pub fn {fn_name}<R: tauri::Runtime>(");
    let (start, needle) = match (src.find(&plain), src.find(&generic)) {
        (Some(at), _) => (at, plain),
        (None, Some(at)) => (at, generic),
        (None, None) => panic!("khong tim thay `{plain}` hay `{generic}` trong nguon"),
    };
    let after_open = start + needle.len();
    let close = src[after_open..]
        .find(')')
        .unwrap_or_else(|| panic!("khong tim thay dau `)` dong tham so cho `{fn_name}`"));
    src[after_open..after_open + close].to_owned()
}

/// Chuẩn hoá KHOẢNG TRẮNG của một danh sách tham số — CHỈ so TÊN/KIỂU/THỨ TỰ, không so
/// CÁCH XUỐNG DÒNG/THỤT LỀ. **THÊM 2026-09-07 (vòng rà bước 4, mục 27).**
///
/// 🔴 **SỬA — bản trước so `params.trim() == expected_params` TRÊN NGUYÊN VĂN, kể cả
/// `\n        ` (xuống dòng + thụt lề 8 dấu cách) bên trong chuỗi hằng.** `fn_param_list` bóc
/// NGUYÊN VĂN từ mã nguồn — một lượt `cargo fmt` đổi độ rộng dòng (ví dụ gộp một danh sách
/// tham số DÀI xuống MỘT dòng, hoặc đổi số dấu cách thụt lề) làm ba ca này ĐỎ dù tên/kiểu/thứ
/// tự tham số KHÔNG đổi một ký tự nào — đúng cái mà chính câu message của assert tuyên bố nó
/// canh ("đổi tên/thứ tự tham số LÀ đổi DÂY", không phải "đổi cách xuống dòng là đổi dây").
/// Một phép so nhạy với khoảng trắng KHÔNG-CÓ-NGHĨA là một LỜI KHAI SAI về điều cổng này
/// đang bảo vệ. Chuẩn hoá bằng cách gộp MỌI dải khoảng trắng (dấu cách/tab/xuống dòng) liên
/// tiếp thành một dấu cách — Rust không phân biệt hai kiểu đó về mặt cú pháp, nên chuẩn hoá
/// không thể che giấu một khác biệt THẬT về tên/kiểu/thứ tự.
fn normalize_param_list(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Đối chứng dương cho [`fn_param_list`] — khuôn `segment_encoding_boundary.rs`: chứng minh
/// hàm bóc THẬT SỰ khớp đúng khối, không khớp lung tung/khớp rỗng oan; VÀ chứng minh cạm
/// bẫy "hai khối cùng tên" là có thật (đúng hình dạng `confirm_import_with_encoding` trong
/// `commands/project/mod.rs`) — không thu hẹp phạm vi trước thì hàm khớp nhầm khối ĐẦU TIÊN.
#[test]
fn fn_param_list_would_actually_bind_to_the_right_function_block() {
    let src = "pub fn foo(a: i32, b: String) -> bool { true }\npub fn bar(c: u8) -> u8 { c }";
    assert_eq!(fn_param_list(src, "foo"), "a: i32, b: String");
    assert_eq!(fn_param_list(src, "bar"), "c: u8");

    // Ca bẫy — hai khối CÙNG TÊN, tham số KHÁC nhau. Không thu hẹp phạm vi ⇒ khớp nhầm.
    let duped = "pub fn same(x: u8) -> u8 { x }\nmod inner {\n  pub fn same(y: String, z: bool) -> bool { z }\n}";
    assert_eq!(
        fn_param_list(duped, "same"),
        "x: u8",
        "khong thu hep pham vi -- PHAI khop khoi DAU TIEN, dung boi canh cua bay nay"
    );
    let inner_start = duped
        .find("mod inner {")
        .expect("fixture phai co `mod inner {`");
    assert_eq!(
        fn_param_list(&duped[inner_start..], "same"),
        "y: String, z: bool"
    );
}

/// **THÊM Story 5.9.** `library_search` phải CÓ MẶT trong `generate_handler![…]`, và tham số
/// của nó phải đúng thứ `src/config/library.ts` gõ ở phía kia của dây — cùng lý lẽ và cùng
/// khuôn [`the_four_chapter_organise_wires_are_registered_and_keep_their_parameter_names`]
/// ngay trên (khoảng trống đo được, không một lo xa).
#[test]
fn the_library_search_wire_is_registered_and_keeps_its_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    assert!(
        lib_src.contains("crate::commands::library::wire::library_search"),
        "`crate::commands::library::wire::library_search` phai co mat trong generate_handler! \
         cua lib.rs. Thieu no thi invoke() tra \"command not found\" va KHONG cong nao do."
    );

    let library_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("library.rs");
    let library_src = fs::read_to_string(&library_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", library_rs.display()));

    // `src/config/library.ts` is the only place that types `query` and `limit`.
    for param in [
        "query: String",
        "limit: Option<u32>",
        "scope: Option<String>",
        "status: Option<Vec<String>>",
        "source_lang: Option<String>",
        "sort: Option<String>",
        "work_id: Option<String>",
    ] {
        assert!(
            library_src.contains(param),
            "vo IPC `library_search` (commands/library.rs) phai khai `{param}` -- doi ten tham \
             so la doi DAY, va `src/config/library.ts` gui theo ten cu."
        );
    }
    assert!(
        !library_src.contains("mode: Option<String>"),
        "vo IPC `library_search` khong con tham so `mode`: Rust suy che do dau tu truy van (AD-61)"
    );
}

/// **SỬA TẠI CHỖ Story 5.12** (trước: `reading_wire_structs_keep_snake_case_field_names`,
/// Story 5.11). Đóng băng tên trường `snake_case` của NĂM struct dây — `ReadingSegment`
/// (**thêm** `is_confirmed`) / `ReadingBlock` / `ReadingChapter` (**thêm**
/// `segment_count`) / `ReadingFrontierChapter` / `ReadingFrontier` — VÀ hai chuỗi biến thể
/// của `ReadingFrontierKind` trên dây (`"next-unreadable"` · `"end-of-work"`), cùng lý lẽ và
/// cùng khuôn [`library_search_wire_structs_keep_snake_case_field_names`] ở trên.
#[test]
fn reading_wire_structs_keep_snake_case_field_names() {
    let run = thoixao_lib::commands::segment::ReadingRun {
        chapters: vec![thoixao_lib::commands::segment::ReadingChapter {
            chapter_id: 1,
            chapter_ord: 1,
            chapter_title: Some("Chương Một".to_owned()),
            blocks: vec![
                thoixao_lib::commands::segment::ReadingBlock::Paragraph {
                    segments: vec![thoixao_lib::commands::segment::ReadingSegment {
                        id: 42,
                        source_text: "原文".to_owned(),
                        target_text: "Bản dịch".to_owned(),
                        is_confirmed: true,
                        is_marked: true,
                    }],
                },
                thoixao_lib::commands::segment::ReadingBlock::Untranslated {
                    segment_ids: vec![43, 44],
                },
            ],
            segment_count: 1,
            translation_origin_counts: thoixao_lib::commands::segment::TranslationOriginCounts {
                self_count: 1,
                other_count: 2,
                bilingual_import_count: 3,
            },
            // **THÊM Story 6.14** — một ảnh, để `chapter_keys`/nội dung image dưới đây có
            // ít nhất một mục thật đi qua serde.
            images: vec![thoixao_lib::commands::segment::ReadingImage {
                asset_id: 9,
                file_name: "9.jpg".to_owned(),
                source_url: Some("https://example.test/9.jpg".to_owned()),
                after_segment_id: Some(42),
                alt_text: Some("mo ta".to_owned()),
                caption_text: None,
            }],
        }],
        frontier: thoixao_lib::commands::segment::ReadingFrontier {
            kind: thoixao_lib::commands::segment::ReadingFrontierKind::NextUnreadable,
            chapter: Some(thoixao_lib::commands::segment::ReadingFrontierChapter {
                chapter_id: 2,
                chapter_ord: 2,
                chapter_title: None,
                status: "in_progress".to_owned(),
            }),
        },
        // **THÊM Story 6.14**.
        assets_dir: "/tmp/x.atproj/assets".to_owned(),
    };
    let value = serde_json::to_value(&run).expect("ReadingRun phải serialize được");
    let mut top_keys: Vec<&str> = value
        .as_object()
        .expect("phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    top_keys.sort_unstable();
    assert_eq!(
        top_keys,
        vec!["assets_dir", "chapters", "frontier"],
        "khoá trên dây của ReadingRun là snake_case. Nhận được: {top_keys:?}."
    );

    let chapter_value = value
        .get("chapters")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("chapters phải mang ít nhất một mục cho ca test này");
    let mut chapter_keys: Vec<&str> = chapter_value
        .as_object()
        .expect("một mục chapters phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    chapter_keys.sort_unstable();
    assert_eq!(
        chapter_keys,
        vec![
            "blocks",
            "chapter_id",
            "chapter_ord",
            "chapter_title",
            "images",
            "segment_count",
            "translation_origin_counts"
        ],
        "khoá trên dây của ReadingChapter là snake_case. Nhận được: {chapter_keys:?}. Nghi phạm \
         số một: `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );

    let mut count_keys: Vec<&str> = chapter_value["translation_origin_counts"]
        .as_object()
        .expect("translation_origin_counts phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    count_keys.sort_unstable();
    assert_eq!(
        count_keys,
        vec!["bilingual_import_count", "other_count", "self_count"]
    );

    // **THÊM Story 6.14** — khoá trên dây của `ReadingImage`.
    let image_value = chapter_value
        .get("images")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("images phải mang ít nhất một mục cho ca test này");
    let mut image_keys: Vec<&str> = image_value
        .as_object()
        .expect("một mục images phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    image_keys.sort_unstable();
    assert_eq!(
        image_keys,
        vec![
            "after_segment_id",
            "alt_text",
            "asset_id",
            "caption_text",
            "file_name",
            "source_url"
        ],
        "khoá trên dây của ReadingImage là snake_case. Nhận được: {image_keys:?}."
    );

    let block_values = chapter_value
        .get("blocks")
        .and_then(|v| v.as_array())
        .expect("blocks phải là mảng");
    let paragraph_value = &block_values[0];
    let mut paragraph_keys: Vec<&str> = paragraph_value
        .as_object()
        .expect("một khối phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    paragraph_keys.sort_unstable();
    assert_eq!(
        paragraph_keys,
        vec!["kind", "segments"],
        "khoá trên dây của ReadingBlock::Paragraph. Nhận được: {paragraph_keys:?}."
    );
    assert_eq!(paragraph_value["kind"], "paragraph");

    let untranslated_value = &block_values[1];
    assert_eq!(
        untranslated_value,
        &serde_json::json!({ "kind": "untranslated", "segment_ids": [43, 44] }),
        "khối chưa dịch chỉ mang kind và segment_ids; không một khoá văn bản nào."
    );

    let segment_value = paragraph_value
        .get("segments")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .expect("segments phải mang ít nhất một mục cho ca test này");
    let mut segment_keys: Vec<&str> = segment_value
        .as_object()
        .expect("một mục segments phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    segment_keys.sort_unstable();
    assert_eq!(
        segment_keys,
        vec![
            "id",
            "is_confirmed",
            "is_marked",
            "source_text",
            "target_text"
        ],
        "khoá trên dây của ReadingSegment là snake_case. Nhận được: {segment_keys:?}. Nghi phạm \
         số một: `#[serde(rename_all = \"camelCase\")]` đặt nhầm lên struct này."
    );

    let frontier_value = value
        .get("frontier")
        .expect("frontier phải có mặt trên dây");
    let mut frontier_keys: Vec<&str> = frontier_value
        .as_object()
        .expect("frontier phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    frontier_keys.sort_unstable();
    assert_eq!(
        frontier_keys,
        vec!["chapter", "kind"],
        "khoá trên dây của ReadingFrontier là snake_case. Nhận được: {frontier_keys:?}."
    );
    assert_eq!(
        frontier_value.get("kind").and_then(|v| v.as_str()),
        Some("next-unreadable"),
        "ReadingFrontierKind::NextUnreadable phải serialize thành chuỗi \"next-unreadable\" NGUYÊN \
         VĂN — webview khớp đúng chuỗi này, không một biến thể nào khác."
    );

    let frontier_chapter_value = frontier_value
        .get("chapter")
        .expect("chapter phải có mặt khi kind == NextUnreadable");
    let mut frontier_chapter_keys: Vec<&str> = frontier_chapter_value
        .as_object()
        .expect("frontier.chapter phải serialize thành object")
        .keys()
        .map(String::as_str)
        .collect();
    frontier_chapter_keys.sort_unstable();
    assert_eq!(
        frontier_chapter_keys,
        vec!["chapter_id", "chapter_ord", "chapter_title", "status"],
        "khoá trên dây của ReadingFrontierChapter là snake_case. Nhận được: \
         {frontier_chapter_keys:?}."
    );

    // Biến thể còn lại của `ReadingFrontierKind` — chuỗi NGUYÊN VĂN cũng phải đóng băng,
    // không chỉ biến thể đã kiểm ở trên.
    let end_of_work = thoixao_lib::commands::segment::ReadingFrontier {
        kind: thoixao_lib::commands::segment::ReadingFrontierKind::EndOfWork,
        chapter: None,
    };
    let end_value =
        serde_json::to_value(&end_of_work).expect("ReadingFrontier phải serialize được");
    assert_eq!(
        end_value.get("kind").and_then(|v| v.as_str()),
        Some("end-of-work"),
        "ReadingFrontierKind::EndOfWork phải serialize thành chuỗi \"end-of-work\" NGUYÊN VĂN."
    );
    assert_eq!(
        end_value.get("chapter"),
        Some(&serde_json::Value::Null),
        "chapter phải là null khi kind == EndOfWork."
    );
}

/// **SỬA TẠI CHỖ Story 5.12** (trước: `the_read_reading_chapter_wire_is_registered`, Story
/// 5.11). `read_reading_run` phải CÓ MẶT trong `generate_handler![…]`, và tên CŨ
/// `read_reading_chapter` không còn — cùng lý lẽ và cùng khuôn
/// [`the_library_search_wire_is_registered_and_keeps_its_parameter_names`] ở trên.
/// ⚠️ Không tham số nào đi trên dây (cùng khuôn `read_open_chapter_segments`), nên không
/// có vế "giữ nguyên tên tham số" để nghiệm thu ở đây.
#[test]
fn the_read_reading_run_wire_is_registered() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    assert!(
        lib_src.contains("crate::commands::segment::wire::read_reading_run"),
        "`crate::commands::segment::wire::read_reading_run` phai co mat trong \
         generate_handler! cua lib.rs. Thieu no thi invoke() tra \"command not found\" va \
         KHONG cong nao do."
    );
    assert!(
        !lib_src.contains("crate::commands::segment::wire::read_reading_chapter"),
        "ten CU `read_reading_chapter` khong duoc con lai trong generate_handler! -- hai lenh \
         doc cung mot be mat Che do doc la hai nguon su that."
    );

    for wire in [
        "mark_reading_segment",
        "list_reading_marks",
        "unmark_reading_segment",
        "clear_reading_marks",
    ] {
        assert!(
            lib_src.contains(&format!("crate::commands::segment::wire::{wire}")),
            "wire marker `{wire}` phai co mat trong generate_handler!"
        );
    }
    let segment_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("segment")
        .join("wire.rs");
    let segment_src = fs::read_to_string(&segment_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", segment_rs.display()));
    assert!(
        segment_src.contains(
            "pub fn mark_reading_segment(\n    app: tauri::AppHandle,\n    segment_id: i64,"
        ),
        "wire mark_reading_segment phai giu tham so `segment_id` (webview gui `segmentId`)"
    );
    assert!(
        segment_src
            .contains("pub fn unmark_reading_segment(app: tauri::AppHandle, segment_id: i64)"),
        "wire unmark_reading_segment phai giu tham so `segment_id` (webview gui `segmentId`)"
    );
    assert!(
        segment_src.contains("pub fn clear_reading_marks(app: tauri::AppHandle)"),
        "wire clear_reading_marks khong nhan tham so nao ngoai `app`"
    );
}

#[test]
fn reading_mark_wire_fields_stay_snake_case() {
    let mark = thoixao_lib::commands::segment::ReadingMark {
        segment_id: 1,
        navigation_segment_id: 7,
        chapter_id: 2,
        chapter_ord: 3,
        chapter_title: Some("Chương Ba".to_owned()),
        source_text: "原文".to_owned(),
        target_text: "Bản dịch".to_owned(),
        is_retired: true,
        marked_at: "2026-08-31T00:00:00.000Z".to_owned(),
    };
    let value = serde_json::to_value(mark).expect("ReadingMark serialize");
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "chapter_id",
            "chapter_ord",
            "chapter_title",
            "is_retired",
            "marked_at",
            "navigation_segment_id",
            "segment_id",
            "source_text",
            "target_text",
        ]
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 6.7b, Phase 4 (coordinator review 2026-09-16) — nêm cho vỏ của khuôn bốn bước
// (`reindex_library(&app, &root)`) ở `wire.rs`: đối chứng đỏ ① (§Verification) đo được 0 ca
// đỏ khi gỡ dòng đó ở nhánh APPEND — không test nào gọi được `wire::confirm_import_with_
// encoding` (vỏ này lúc đó nhận `tauri::AppHandle` cụ thể, không `AppHandle<R>`), nên một lần xoá dòng gọi
// TẠI CHÍNH VỎ không bị bắt bởi bất kỳ ca nào. Cổng này canh SỰ CÓ MẶT của nguồn (không canh
// HÀNH VI lúc chạy), cùng khuôn `ipc_contract.rs::the_three_bilingual_import_wires_are_
// registered_read_cleanup_rules_and_rebuild_never_reads_the_file` (containment trên nguồn) +
// `webimport_boundary.rs::code_lines`/`text_before_first_cfg_test_line` (lọc chú thích).
// ═════════════════════════════════════════════════════════════════════════════════

/// Dòng gọi CHÍNH XÁC của bước 4 — cả năm chỗ trong `wire.rs` (`:499`, `:545`, `:837`,
/// `:905`, `:1102`) mang ĐÚNG cùng một chuỗi này (đo lại 2026-09-16, sau Phase 1-4).
const REINDEX_LIBRARY_CALL_LINE: &str = "reindex_library(&app, &root);";

/// Same call inside `append_into_destination`, whose `app`/`root` are already borrowed.
const REINDEX_LIBRARY_BORROWED_CALL_LINE: &str = "reindex_library(app, root);";

/// Dòng KHÔNG phải chú thích — cùng khuôn `webimport_boundary.rs::code_lines`.
fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).filter(|code| {
        !code.is_empty()
            && !code.starts_with("//")
            && !code.starts_with("/*")
            && !code.starts_with("* ")
            && !code.starts_with("*/")
    })
}

/// Đếm số dòng MÃ THẬT (đã lọc chú thích) trùng NGUYÊN VĂN [`REINDEX_LIBRARY_CALL_LINE`] — một
/// dòng bị COMMENT ra (`// reindex_library(&app, &root);`) không được đếm là còn mặt, dù
/// chuỗi vẫn CÓ MẶT trong văn bản — đúng cái bẫy "gỡ giả" mà `AGENTS.md:68` gọi tên, và một
/// `str::contains`/`grep` trần sẽ bị nó lừa.
fn count_reindex_library_calls(text: &str) -> usize {
    code_lines(text)
        .filter(|&code| {
            code == REINDEX_LIBRARY_CALL_LINE || code == REINDEX_LIBRARY_BORROWED_CALL_LINE
        })
        .count()
}

/// Cắt thân MỘT `pub fn` trong `mod wire` — từ đúng chữ ký `pub fn {fn_name}(` tới NGAY TRƯỚC
/// khối `pub fn` kế tiếp (hoặc hết tệp) — cùng khuôn `code_lines_of` (đóng cục bộ trong
/// [`the_three_import_encoding_preview_wires_are_registered_and_keep_their_parameter_names`]
/// ngay trên), tổng quát hoá thành một hàm dùng lại được cho nhiều ca.
fn wire_fn_body<'a>(wire_src: &'a str, fn_name: &str) -> &'a str {
    let candidates = [
        format!("pub fn {fn_name}("),
        format!("pub fn {fn_name}<R: tauri::Runtime>("),
        format!("\nfn {fn_name}<R: tauri::Runtime>("),
        format!("\nfn {fn_name}("),
    ];
    let (start, signature) = candidates
        .iter()
        .find_map(|sig| {
            wire_src
                .find(sig.as_str())
                .map(|at| (at + sig.starts_with('\n') as usize, sig))
        })
        .unwrap_or_else(|| panic!("khong tim thay vo `{fn_name}` trong `mod wire`"));
    let rest = &wire_src[start..];
    let skip = signature.len();
    let end = ["\npub fn ", "\nfn ", "\npub(crate) fn "]
        .iter()
        .filter_map(|next| rest[skip..].find(next).map(|offset| offset + skip))
        .min()
        .unwrap_or(rest.len());
    &rest[..end]
}

fn read_wire_rs() -> String {
    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("project")
        .join("wire.rs");
    fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()))
}

/// **THÊM 2026-09-16 (Story 6.7b, coordinator review)** — cả NĂM chỗ gọi bước 4
/// (`reindex_library(&app, &root)`) trong `mod wire` phải CÒN MẶT: `create_work_from_text`
/// (`:499`), `create_work_from_file` (`:545`), `confirm_import_with_encoding` (nhánh Tác phẩm
/// MỚI), `confirm_bilingual_import` (nhánh Tác phẩm MỚI) và `append_into_destination` — helper
/// APPEND dùng chung của hai lệnh confirm, nhánh Tác phẩm đang mở; hai nhánh APPEND của confirm
/// chỉ gọi helper nên không mang lời gọi riêng.
/// Xoá (hoặc COMMENT ra) BẤT KỲ một trong năm phải làm ca này đỏ — đối chứng đo 2026-09-16,
/// bảng năm lượt gỡ ở Implementation Notes của spec 6.7b.
///
/// 🔴 **Vì sao neo THEO TỪNG SEAM, không chỉ đếm tổng** — `confirm_import_with_encoding` mang
/// HAI trong năm chỗ gọi; một phép đếm tổng bằng 5 không nói được CHỖ NÀO chết nếu một chỗ mất
/// trong khi một chỗ khác vô tình được thêm ở đâu đó khác trong `mod wire` (tổng vẫn là 5, ca
/// vẫn xanh — đúng bẫy "một khẳng định đúng trên cả hai nhánh không canh nhánh nào",
/// `AGENTS.md:68`). Bổ đôi thân hàm CHUNG (`confirm_import_with_encoding`) tại đúng dòng chú
/// thích neo `"// Đường APPEND (Story 6.7b)"` — ranh giới THẬT giữa nhánh Tác phẩm MỚI và
/// nhánh APPEND, không phải một số dòng đoán chừng. Sàn quần thể (tổng = 5 trên TOÀN VĂN
/// `wire.rs`) chạy CỘNG THÊM, không thay thế, năm phép neo — phòng một chùm khác len lỏi vào
/// `mod wire` mà năm seam neo ở trên không biết tới.
#[test]
fn all_five_reindex_library_call_sites_in_wire_rs_are_present() {
    let wire_src = read_wire_rs();

    let create_from_text = wire_fn_body(&wire_src, "create_work_from_text");
    let create_from_file = wire_fn_body(&wire_src, "create_work_from_file");
    let confirm = wire_fn_body(&wire_src, "confirm_import_with_encoding");
    let bilingual = wire_fn_body(&wire_src, "confirm_bilingual_import");
    let append_helper = wire_fn_body(&wire_src, "append_into_destination");

    const APPEND_BRANCH_ANCHOR: &str = "// Đường APPEND (Story 6.7b)";
    let append_split = confirm.find(APPEND_BRANCH_ANCHOR).unwrap_or_else(|| {
        panic!(
            "khong tim thay neo `{APPEND_BRANCH_ANCHOR}` trong than `confirm_import_with_encoding` \
             -- neo doi khi ranh gioi giua nhanh Tac pham MOI va nhanh APPEND doi vi tri/loi van, \
             sua lai neo nay theo dung ranh gioi that roi chay lai"
        )
    });
    let new_work_branch = &confirm[..append_split];
    let append_branch = &confirm[append_split..];
    assert!(
        append_branch.contains("append_into_destination("),
        "nhanh APPEND cua confirm_import_with_encoding phai di qua `append_into_destination`"
    );

    for (seam, body, expected) in [
        ("create_work_from_text (:499)", create_from_text, 1),
        ("create_work_from_file (:545)", create_from_file, 1),
        (
            "confirm_import_with_encoding, nhanh Tac pham MOI (:837)",
            new_work_branch,
            1,
        ),
        (
            "confirm_import_with_encoding, nhanh APPEND (goi helper, khong tu reindex)",
            append_branch,
            0,
        ),
        (
            "append_into_destination (nhanh Tac pham dang mo)",
            append_helper,
            1,
        ),
        ("confirm_bilingual_import (tao moi)", bilingual, 1),
    ] {
        let found = count_reindex_library_calls(body);
        assert_eq!(
            found, expected,
            "seam `{seam}` phai mang DUNG {expected} loi goi `{REINDEX_LIBRARY_CALL_LINE}` -- tim \
             thay {found}. Buoc 4 (Indexer::rebuild qua reindex_library) mat o day lam library-\
             index.db noi doi im lang sau lan ghi ke tiep qua seam nay (src-tauri/AGENTS.md:54)."
        );
    }

    let total = count_reindex_library_calls(&wire_src);
    assert_eq!(
        total, 5,
        "tong so loi goi `{REINDEX_LIBRARY_CALL_LINE}` trong toan bo wire.rs phai la DUNG 5 -- tim \
         thay {total}. Mot con so khac 5 la mot chum da xuat hien/bien mat o dau do trong `mod \
         wire` ma nam seam neo o tren khong biet toi."
    );
}

/// Đối chứng dương/âm cho [`count_reindex_library_calls`] — khuôn `webimport_boundary.rs::
/// the_content_parsing_token_check_would_actually_flag_a_seeded_violation_and_ignore_clean_code`.
/// Chứng minh vị từ THẬT SỰ bắt được một dòng bị COMMENT ra (chuỗi vẫn CÓ MẶT trong văn bản,
/// nhưng không còn là MÃ) — cái bẫy `AGENTS.md:68` gọi tên nguyên văn, và một `str::contains`
/// trần sẽ bị nó lừa.
#[test]
fn count_reindex_library_calls_is_not_fooled_by_a_commented_out_line() {
    let clean = "fn confirm() {\n    reindex_library(&app, &root);\n    Ok(())\n}\n";
    assert_eq!(
        count_reindex_library_calls(clean),
        1,
        "ca DUONG -- mot dong MA THAT phai duoc dem"
    );

    let commented = "fn confirm() {\n    // reindex_library(&app, &root);\n    Ok(())\n}\n";
    assert_eq!(
        count_reindex_library_calls(commented),
        0,
        "ca AM (bay 'go gia') -- mot dong bi COMMENT RA khong duoc dem la con mat, du chuoi van \
         CO MAT trong van ban -- day chinh la loai loi ma AGENTS.md:68 goi ten"
    );

    let doc_commented = "fn confirm() {\n    /// reindex_library(&app, &root);\n    Ok(())\n}\n";
    assert_eq!(
        count_reindex_library_calls(doc_commented),
        0,
        "ca AM thu hai -- chu thich TAI LIEU (`///`) cung khong duoc dem"
    );

    let unrelated =
        "fn other() {\n    do_something_else();\n    reindex_library(&app, &different_root);\n}\n";
    assert_eq!(
        count_reindex_library_calls(unrelated),
        0,
        "ca AM thu ba -- mot loi goi GAN GIONG (tham so khac) khong duoc dem la khop, danh cho mot \
         lan sua tay lam sai tham so ma khong xoa han dong goi"
    );
}

/// Đối chứng dương/âm cho [`wire_fn_body`] — chứng minh hàm cắt ĐÚNG khối, không lấn sang hàm
/// kế tiếp, cùng khuôn `fn_param_list_would_actually_bind_to_the_right_function_block`.
#[test]
fn wire_fn_body_stops_before_the_next_pub_fn_and_does_not_bleed_into_it() {
    let src = "pub fn foo(a: i32) {\n    reindex_library(&app, &root);\n}\n\npub fn bar(b: i32) {\n    reindex_library(&app, &root);\n}\n";

    let foo = wire_fn_body(src, "foo");
    assert_eq!(
        count_reindex_library_calls(foo),
        1,
        "than `foo` phai mang DUNG 1 loi goi cua CHINH no"
    );
    assert!(
        !foo.contains("fn bar"),
        "than `foo` khong duoc lan sang `bar`"
    );

    let bar = wire_fn_body(src, "bar");
    assert_eq!(
        count_reindex_library_calls(bar),
        1,
        "than `bar` phai mang DUNG 1 loi goi cua CHINH no"
    );
}

/// **THÊM Story 4.3.** `ai_config_save_key`/`ai_config_delete_key` phải CÓ MẶT trong
/// `generate_handler![…]` — cùng lý lẽ và cùng khuôn
/// [`the_library_search_wire_is_registered_and_keeps_its_parameter_names`]. `aiconfig_contract.rs`
/// gọi thẳng hai hàm thuần (`commands::aiconfig::ai_config_save_key`/`ai_config_delete_key`),
/// không đi qua `wire::`, và mọi test frontend mock `src/config/aiconfig` ở biên module — nên
/// xoá hai dòng đăng ký này khỏi `lib.rs` để `cargo test --locked` VÀ `npx vitest run` xanh cả
/// hai trong khi Lưu/Xoá khoá vỡ trên một bản dựng thật. Phạm vi CHỈ hai lệnh Story 4.3 thêm —
/// ba lệnh `ai_config_*` của Story 4.2 (`ai_config_get`/`ai_config_save_field`/
/// `ai_config_clear_override`) có cùng lỗ hổng từ trước story này và không thuộc phạm vi sửa ở
/// đây.
#[test]
fn the_aiconfig_key_wires_are_registered() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::aiconfig::wire::ai_config_save_key",
        "crate::commands::aiconfig::wire::ai_config_delete_key",
        "crate::commands::aiconfig::wire::ai_config_save_fields,",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra \
             \"command not found\" va Luu/Xoa khoa API vo tren mot ban dung that."
        );
    }
}

#[test]
fn the_model_list_wires_are_registered() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::aitranslate::wire::ai_config_list_models,",
        "crate::commands::aitranslate::wire::ai_config_list_models_cancel,",
        "crate::commands::aitranslate::wire::quick_ai_config_list_models,",
        "crate::commands::aitranslate::wire::quick_ai_config_list_models_cancel,",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi danh sach mo \
             hinh tra \"command not found\" tren mot ban dung that."
        );
    }
    for state in ["ModelListGeneration", "QuickModelListGeneration"] {
        assert!(
            lib_src.contains(&format!("aitranslate::{state}::default()")),
            "`{state}` phai duoc `manage` trong lib.rs, neu khong lenh liet ke mo hinh tra loi \
             noi bo ngay lan goi dau."
        );
    }
}

#[test]
fn the_connection_check_and_shortcut_file_wires_are_registered() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::aitranslate::wire::ai_config_test_connection,",
        "crate::commands::aitranslate::wire::ai_config_test_connection_cancel,",
        "crate::commands::shortcuts::wire::shortcuts_export,",
        "crate::commands::shortcuts::wire::shortcuts_import,",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi Thu ket noi \
             va Xuat/Nhap phim tat tra \"command not found\" tren mot ban dung that."
        );
    }
}

/// **THÊM Story 4.4, Phase 2; MỞ RỘNG Story 4.5.** Chín vỏ `commands::promptset::wire::*`
/// phải CÓ MẶT trong `generate_handler![…]` — cùng lý lẽ và cùng khuôn
/// [`the_aiconfig_key_wires_are_registered`] ngay trên: `ipc_contract.rs:1824` (doc-comment
/// của test đó) tự ghi rằng cổng này là một danh sách gõ tay THEO TỪNG DOMAIN, không phải
/// một phép quét chung — một domain mới không có gì canh nó trừ khi một sibling được thêm
/// vào. Năm vỏ Phase 2 gọi thẳng năm hàm thuần qua `prompt_set_contract.rs`; bốn vỏ Story
/// 4.5 (xuất/mở-xem-trước/xác nhận/huỷ lượt nhập) gọi thẳng qua
/// `prompt_set_exchange_contract.rs` — cả hai không đi qua `wire::`, nên xoá một dòng đăng ký
/// ở đây khỏi `lib.rs` để `cargo test --locked` VẪN xanh trong khi nút bấm tương ứng vỡ trên
/// một bản dựng thật — đúng lỗ mà spec 4.4's AC2 (nhắc lại nguyên văn ở AC2 spec 4.5) đặt tên
/// ("Given the whole repository ... when `generate_handler!` loses any one prompt-set line,
/// then a Rust case goes red").
#[test]
fn the_prompt_set_wires_are_registered() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::promptset::wire::prompt_set_list",
        "crate::commands::promptset::wire::prompt_set_create",
        "crate::commands::promptset::wire::prompt_set_rename",
        "crate::commands::promptset::wire::prompt_set_update_body",
        "crate::commands::promptset::wire::prompt_set_delete",
        "crate::commands::promptset::wire::prompt_set_choice_get",
        "crate::commands::promptset::wire::prompt_set_choice_set",
        // Story 4.5 -- xuat/nhap mot bo prompt qua tep `.prompt.md` (FR79, NFR9, AD-48).
        "crate::commands::promptset::wire::prompt_set_export",
        "crate::commands::promptset::wire::prompt_set_export_many",
        "crate::commands::promptset::wire::prompt_set_open_import_preview",
        "crate::commands::promptset::wire::prompt_set_confirm_import",
        "crate::commands::promptset::wire::prompt_set_cancel_import",
        "crate::commands::promptset::wire::prompt_set_proofread_choice_get",
        "crate::commands::promptset::wire::prompt_set_proofread_choice_set_global",
        "crate::commands::promptset::wire::prompt_set_proofread_choice_set_work",
        "crate::commands::promptset::wire::prompt_set_proofread_delete_consequence",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra \
             \"command not found\" va man Thu vien Prompt vo tren mot ban dung that."
        );
    }

    let promptset_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("promptset.rs");
    let promptset_src = fs::read_to_string(&promptset_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", promptset_rs.display()));
    for (name, params) in [
        ("prompt_set_proofread_choice_get", "app: tauri::AppHandle,"),
        (
            "prompt_set_proofread_choice_set_global",
            "app: tauri::AppHandle, name: Option<String>,",
        ),
        (
            "prompt_set_proofread_choice_set_work",
            "app: tauri::AppHandle, name: Option<String>, off: bool,",
        ),
        (
            "prompt_set_proofread_delete_consequence",
            "app: tauri::AppHandle, tier: PromptSetTier, id: i64,",
        ),
    ] {
        let wire_start = promptset_src
            .find("pub mod wire")
            .expect("`pub mod wire` trong commands/promptset.rs");
        assert_eq!(
            normalize_param_list(&fn_param_list(&promptset_src[wire_start..], name)),
            normalize_param_list(params),
            "vo `{name}` khong con dung danh sach tham so mong doi"
        );
    }
}

/// 🔴 Story 4.7, finding V2 (loop 1) — cổng này là một danh sách gõ tay THEO TỪNG DOMAIN
/// (doc-comment [`the_aiconfig_key_wires_are_registered`] tự ghi vậy) — Story 4.7 thêm HAI vỏ
/// mới (`ai_prompt_assemble`/`ai_prompt_read_record`) và không sibling nào canh chúng cho tới
/// ca này. Trước ca này: xoá cả hai dòng `generate_handler!` của `commands::aiprompt::wire::…`
/// khỏi `lib.rs` vẫn để `cargo test --locked` VÀ `npx vitest run` xanh trong khi màn "Xem
/// prompt" vỡ trên một bản dựng thật ("command not found") — đúng lỗ `ipc_contract.rs` tồn tại
/// để chặn cho MỌI domain khác, chỉ riêng domain này chưa có.
///
/// Cùng khuôn [`the_three_import_encoding_preview_wires_are_registered_and_keep_their_parameter_names`]
/// — kiểm CẢ nửa đăng ký (`generate_handler!`) LẪN nửa tham số (neo vào đúng khối `pub fn` của
/// `commands/aiprompt.rs`, không phải một chuỗi con rời rạc). `fn_param_list` khớp khối ĐẦU
/// TIÊN khớp tên — an toàn ở đây vì `ai_prompt_assemble`/`ai_prompt_read_record` chỉ xuất hiện
/// đúng MỘT lần mỗi tên trong tệp (không trùng tên với hàm thuần
/// `assemble_and_record_prompt`/`read_last_assembled_prompt`, khác tên có chủ ý — xem
/// doc-comment `commands/aiprompt.rs::wire`).
#[test]
fn the_ai_prompt_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::aiprompt::wire::ai_prompt_assemble",
        "crate::commands::aiprompt::wire::ai_prompt_read_record",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra \
             \"command not found\" va man Xem prompt vo tren mot ban dung that."
        );
    }

    assert!(
        lib_src.contains(
            "app.manage(crate::commands::aiprompt::LastAssembledPromptState::new(\n        None,\n    ));"
        ),
        "thieu `app.manage(crate::commands::aiprompt::LastAssembledPromptState::new(None))` \
         trong `lib.rs` -- ca hai vo tren roi vao nhanh state-chua-quan-ly."
    );

    let aiprompt_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("aiprompt.rs");
    let aiprompt_src = fs::read_to_string(&aiprompt_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", aiprompt_rs.display()));

    for (fn_name, expected_params) in [
        (
            "ai_prompt_assemble",
            "app: tauri::AppHandle, prompt_set_name: Option<String>, segment_id: i64,",
        ),
        (
            "ai_prompt_read_record",
            "app: tauri::AppHandle, segment_id: Option<i64>,",
        ),
    ] {
        let params = fn_param_list(&aiprompt_src, fn_name);
        assert_eq!(
            normalize_param_list(&params),
            normalize_param_list(expected_params),
            "vo `{fn_name}` trong `pub mod wire` cua commands/aiprompt.rs khong con dung danh \
             sach tham so mong doi -- doi ten/thu tu tham so la doi DAY, va \
             `src/config/aiprompt.ts` la cho duy nhat go lai theo dung ten/thu tu do."
        );
    }
}

fn per_work_state_body(src: &str) -> &str {
    let start_marker =
        "pub fn clear_per_work_state<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {";
    let start = src
        .find(start_marker)
        .unwrap_or_else(|| panic!("khong tim thay `{start_marker}`"));
    let end = src[start..]
        .find("\n}\n")
        .map(|rel| start + rel)
        .expect("het than ham");
    &src[start..end]
}

/// 🔴 Story 4.7 loop 2, finding P5 — song sinh của
/// `project_contract.rs::replace_open_work_clears_the_last_assembled_prompt_record_beside_its_two_siblings`,
/// nhưng cho nhánh CÒN LẠI: `lib.rs::close_open_work` (không `pub`, `RunEvent::Exit` gọi khi
/// ứng dụng thoát — xem doc-comment tại chỗ). Trước ca này, nhánh dọn `LastAssembledPromptState`
/// mà Phase 2's judgment call thêm vào `close_open_work` không một ca nào canh: xoá ba dòng đó
/// (nhánh `if let Some(record) = handle.try_state::<crate::commands::aiprompt::
/// LastAssembledPromptState>() { … }`) vẫn để CẢ `cargo test --locked` LẪN `npx vitest run`
/// xanh — bản ghi prompt của Tác phẩm vừa đóng sống sót sang phiên kế tiếp, đọc nhầm "đúng
/// Chương/segment này" cho một Tác phẩm nó chưa từng thấy (cùng khuyết tật V1, một tầng khác).
///
/// Neo vào ĐÚNG khối `fn close_open_work`, không một chuỗi con rời rạc trong cả `lib.rs` — cùng
/// lý do doc-comment của ca song sinh: `crate::commands::aiprompt::LastAssembledPromptState`
/// còn xuất hiện ở NHIỀU nơi khác của `lib.rs` (đăng ký `generate_handler!`, `app.manage`), nên
/// một `lib_src.contains(...)` trên cả tệp sẽ xanh dù lời gọi dọn nằm ở một hàm khác hẳn.
#[test]
fn close_open_work_clears_the_last_assembled_prompt_record_beside_its_two_siblings() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    let start_marker = "fn close_open_work(handle: &tauri::AppHandle) {";
    let start = lib_src
        .find(start_marker)
        .unwrap_or_else(|| panic!("khong tim thay `{start_marker}` trong {}", lib_rs.display()));
    // Neo diem ket THAT: doc-comment mo dau ham lang gieng ngay sau no trong tep that
    // (`close_library_index`) — on dinh hon dem ngoac tay, va da la mot chuoi DUY NHAT trong tep.
    let end_marker = "đóng `library-index.db`";
    let end = lib_src[start..]
        .find(end_marker)
        .map(|rel| start + rel)
        .unwrap_or_else(|| panic!("khong tim thay moc ket `{end_marker}` sau `close_open_work`"));
    let body = &lib_src[start..end];
    assert!(
        body.contains("clear_per_work_state("),
        "than `close_open_work` phai goi `clear_per_work_state`:\n{body}"
    );
    let project_mod = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/commands/project/mod.rs");
    let project_src = fs::read_to_string(&project_mod)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", project_mod.display()));
    let body = per_work_state_body(&project_src);

    assert!(
        body.contains("crate::commands::aiprompt::LastAssembledPromptState")
            && body.contains("clear_last_assembled_prompt_on_work_close"),
        "than `close_open_work` phai goi `clear_last_assembled_prompt_on_work_close` qua \
         `LastAssembledPromptState` — hien tai KHONG co, nen ban ghi prompt cua Tac pham vua \
         DONG song sot sang phien ke tiep:\n{body}"
    );
    // Đối chứng dương của phép neo: hai người láng giềng đã có (Story 3.10b/4.5) phải cũng nằm
    // TRONG đúng thân này — nếu không, phép cắt thân ở trên đang sai vị trí và assert phía trên
    // có thể xanh giả nhờ một chuỗi con ở NƠI KHÁC của `lib.rs`.
    assert!(
        body.contains("crate::commands::glossary::PendingImportState")
            && body.contains("clear_pending_import_for_tier"),
        "phep cat than co the sai vi tri -- nguoi lang gieng Story 3.10b phai nam TRONG than nay:\n{body}"
    );
    assert!(
        body.contains("crate::commands::promptset::PendingPromptImportState")
            && body.contains("clear_pending_prompt_import_work_tier"),
        "phep cat than co the sai vi tri -- nguoi lang gieng Story 4.5 phai nam TRONG than nay:\n{body}"
    );
    assert!(
        body.contains("crate::commands::tm::PendingTmxImportState")
            && body.contains("clear_pending_tmx_import_for_work"),
        "than `close_open_work` phai don lo nhap TMX tang Work:\n{body}"
    );
    assert!(
        body.contains("crate::commands::convention::clear_pending_convention_import_for_work"),
        "than `close_open_work` phai don ke hoach nhap quy uoc tang Work dang cho:\n{body}"
    );
}

/// `replace_open_work` (every path that swaps the open Work) must drop a pending Work-tier TMX
/// plan beside its Glossary sibling; `tmx_contract` only calls the helper directly.
#[test]
fn replace_open_work_clears_a_pending_tmx_plan_beside_the_glossary_sibling() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/commands/project/mod.rs");
    let src = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", path.display()));
    let start_marker =
        "fn replace_open_work<R: tauri::Runtime>(app: &tauri::AppHandle<R>, new_work: OpenWork) {";
    let start = src
        .find(start_marker)
        .unwrap_or_else(|| panic!("khong tim thay `{start_marker}`"));
    let end = src[start..]
        .find("\n}\n")
        .map(|rel| start + rel)
        .expect("het than ham");
    let body = &src[start..end];
    assert!(
        body.contains("clear_per_work_state("),
        "than `replace_open_work` phai goi `clear_per_work_state`:\n{body}"
    );
    let body = per_work_state_body(&src);

    assert!(
        body.contains("crate::commands::glossary::PendingImportState")
            && body.contains("clear_pending_import_for_tier"),
        "phep cat than co the sai vi tri -- nguoi lang gieng Glossary phai nam TRONG than nay:\n{body}"
    );
    assert!(
        body.contains("crate::commands::tm::PendingTmxImportState")
            && body.contains("clear_pending_tmx_import_for_work"),
        "than `replace_open_work` phai don lo nhap TMX tang Work:\n{body}"
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// Spec 4.8, Phase 4 — registration test cho ba wire mới: `ai_translate_segment`,
// `ai_translate_cancel`, `promote_ai_translation`. Cùng khuôn
// [`the_ai_prompt_wires_are_registered_and_keep_their_parameter_names`].
//
// 🔵 MỞ RỘNG 2026-09-21 (Story 4.9, Phase 2) — thêm `ai_translate_batch` vào CÙNG ca này
// (`the_ai_translate_wires_are_registered_and_keep_their_parameter_names`) thay vì một ca mới:
// vỏ này đứng cạnh `ai_translate_segment`/`ai_translate_cancel` trong CÙNG tệp, tái dùng CÙNG
// `AiTranslateGeneration`, và spec 4.9's Phase 2 task nói thẳng "extend the registration test",
// không "add a new one".
// ═════════════════════════════════════════════════════════════════════════════════

/// Cùng khuôn [`fn_param_list`], neo `"pub async fn {fn_name}("` thay vì `"pub fn {fn_name}("`
/// — `ai_translate_segment` là `async fn` LITERAL đầu tiên của kho (spec 4.8 §Code Map: "There
/// is no literal `async fn` command in the tree today"), không một thân đồng bộ bọc bởi
/// `#[tauri::command(async)]` như mọi vỏ khác — tiền tố `pub fn` không khớp được chữ ký của nó.
fn fn_param_list_async(src: &str, fn_name: &str) -> String {
    let plain = format!("pub async fn {fn_name}(");
    let generic = format!("pub async fn {fn_name}<R: tauri::Runtime>(");
    let (start, needle) = match (src.find(&plain), src.find(&generic)) {
        (Some(at), _) => (at, plain),
        (None, Some(at)) => (at, generic),
        (None, None) => panic!("khong tim thay `{plain}` hay `{generic}` trong nguon"),
    };
    let after_open = start + needle.len();
    let close = src[after_open..]
        .find(')')
        .unwrap_or_else(|| panic!("khong tim thay dau `)` dong tham so cho `{fn_name}`"));
    src[after_open..after_open + close].to_owned()
}

/// 🔴 Không có ca đăng ký TOÀN CỤC nào cho ba wire này trước ca này — đúng lỗ mà
/// [`the_ai_prompt_wires_are_registered_and_keep_their_parameter_names`]'s doc-comment ghi cho
/// domain trước (Story 4.7, finding V2): xoá cả ba dòng `generate_handler!`/`app.manage` khỏi
/// `lib.rs` vẫn để `cargo test --locked` VÀ `npx vitest run` xanh trong khi màn AI Translation
/// vỡ trên một bản dựng thật ("command not found").
#[test]
fn the_ai_translate_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::aitranslate::wire::ai_translate_segment",
        "crate::commands::aitranslate::wire::ai_translate_cancel",
        "crate::commands::segment::wire::promote_ai_translation",
        "crate::commands::aitranslate::wire::ai_translate_batch",
        "crate::commands::aitranslate::wire::ai_translate_resend",
        "crate::commands::aitranslate::wire::ai_translate_resend_call",
    ] {
        assert!(
            lib_src.contains(wire),
            "`{wire}` phai co mat trong generate_handler! cua lib.rs. Thieu no thi invoke() tra \
             \"command not found\" va man AI Translation vo tren mot ban dung that."
        );
    }

    assert!(
        lib_src.contains(
            "app.manage(crate::commands::aitranslate::AiTranslateGeneration::default());"
        ),
        "thieu `app.manage(crate::commands::aitranslate::AiTranslateGeneration::default())` \
         trong `lib.rs` -- huy giua chung khong con gi de bom the he len, va vo se panic tren \
         nhanh `try_state` chua duoc quan ly."
    );

    let aitranslate_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("aitranslate.rs");
    let aitranslate_src = fs::read_to_string(&aitranslate_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", aitranslate_rs.display()));

    let segment_params = fn_param_list_async(&aitranslate_src, "ai_translate_segment");
    assert_eq!(
        normalize_param_list(&segment_params),
        normalize_param_list(
            "app: tauri::AppHandle<R>, segment_id: i64, prompt_set_name: Option<String>, \
             channel: tauri::ipc::Channel<AiTranslatePieceWire>,"
        ),
        "vo `ai_translate_segment` trong `pub mod wire` cua commands/aitranslate.rs khong con \
         dung danh sach tham so mong doi -- doi ten/thu tu tham so la doi DAY, va \
         `src/config/aitranslate.ts` la cho duy nhat go lai theo dung ten/thu tu do."
    );

    let cancel_params = fn_param_list(&aitranslate_src, "ai_translate_cancel");
    assert_eq!(
        normalize_param_list(&cancel_params),
        normalize_param_list("app: tauri::AppHandle<R>"),
        "vo `ai_translate_cancel` trong `pub mod wire` cua commands/aitranslate.rs khong con \
         dung danh sach tham so mong doi"
    );

    let resend_params = fn_param_list_async(&aitranslate_src, "ai_translate_resend");
    assert_eq!(
        normalize_param_list(&resend_params),
        normalize_param_list(
            "app: tauri::AppHandle<R>, channel: tauri::ipc::Channel<AiTranslatePieceWire>,"
        ),
        "vo `ai_translate_resend` khong nhan prompt tu webview: chi `channel`."
    );

    // Story 4.9, Phase 2 — `ai_translate_batch` cung la `async fn` LITERAL (cung ly do
    // `ai_translate_segment` o tren), nen dung `fn_param_list_async`, khong `fn_param_list`.
    let batch_params = fn_param_list_async(&aitranslate_src, "ai_translate_batch");
    assert_eq!(
        normalize_param_list(&batch_params),
        normalize_param_list(
            "app: tauri::AppHandle<R>, scope: AiTranslateScope, prompt_set_name: Option<String>, \
             channel: tauri::ipc::Channel<AiTranslateBatchEventWire>,"
        ),
        "vo `ai_translate_batch` trong `pub mod wire` cua commands/aitranslate.rs khong con \
         dung danh sach tham so mong doi -- doi ten/thu tu tham so la doi DAY, va \
         `src/config/aitranslate.ts` la cho duy nhat go lai theo dung ten/thu tu do."
    );

    let resend_call_params = fn_param_list_async(&aitranslate_src, "ai_translate_resend_call");
    assert_eq!(
        normalize_param_list(&resend_call_params),
        normalize_param_list(
            "app: tauri::AppHandle<R>, operation_id: u64, call_index: u32, \
             channel: tauri::ipc::Channel<AiTranslateBatchEventWire>,"
        ),
        "`ai_translate_resend_call` names the recorded call by (operation_id, call_index) and \
         takes no prompt from the webview"
    );

    // `promote_ai_translation` mang HAI khối `pub fn` cùng tên: hàm thuần ở
    // `commands/segment/targets.rs` và vỏ ở `commands/segment/wire.rs`. `fn_param_list` khớp
    // khối ĐẦU TIÊN trong `src` truyền vào (xem doc-comment của nó), nên chỉ đọc `wire.rs`.
    let segment_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("segment")
        .join("wire.rs");
    let segment_src = fs::read_to_string(&segment_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", segment_rs.display()));
    let segment_wire_src = segment_src.as_str();

    let promote_params = fn_param_list(segment_wire_src, "promote_ai_translation");
    assert_eq!(
        normalize_param_list(&promote_params),
        normalize_param_list(
            "app: tauri::AppHandle<R>, segment_id: i64, target_text: String, force: bool, \
             source_hash: Option<String>, sibling_texts: Option<Vec<String>>,"
        ),
        "vo `promote_ai_translation` trong `commands/segment/wire.rs` khong con \
         dung danh sach tham so mong doi -- doi ten/thu tu tham so la doi DAY, va \
         `src/config/segment.ts` la cho duy nhat go lai theo dung ten/thu tu do."
    );
}

#[test]
fn the_ai_proofread_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));

    for wire in [
        "crate::commands::proofread::wire::ai_proofread_segments",
        "crate::commands::proofread::wire::ai_proofread_cancel",
        "app.manage(crate::commands::proofread::ProofreadGeneration::default());",
    ] {
        assert!(lib_src.contains(wire), "`{wire}` phai co mat trong lib.rs");
    }

    let proofread_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("proofread.rs");
    let proofread_src = fs::read_to_string(&proofread_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", proofread_rs.display()));

    assert_eq!(
        normalize_param_list(&fn_param_list_async(
            &proofread_src,
            "ai_proofread_segments"
        )),
        normalize_param_list(
            "app: tauri::AppHandle<R>, segment_ids: Vec<i64>, channel: tauri::ipc::Channel<AiProofreadEventWire>,"
        ),
        "vo `ai_proofread_segments` khong con dung danh sach tham so mong doi -- \
         `src/config/proofread.ts` la cho duy nhat go lai theo dung ten/thu tu do."
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&proofread_src, "ai_proofread_cancel")),
        normalize_param_list("app: tauri::AppHandle")
    );
}

#[test]
fn the_proofread_memory_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));
    let proofread_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("proofread.rs");
    let proofread_src = fs::read_to_string(&proofread_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", proofread_rs.display()));

    for (name, params) in [
        (
            "ai_proofread_ignore_add",
            "app: tauri::AppHandle<R>, segment_id: i64, expected_text: String, start: u32, end: u32, \
             expected_phrase: String, kind: ProofreadKind,",
        ),
        ("ai_proofread_ignore_list", "app: tauri::AppHandle<R>,"),
        (
            "ai_proofread_ignore_remove",
            "app: tauri::AppHandle<R>, id: i64,",
        ),
        ("ai_proofread_ignore_clear", "app: tauri::AppHandle<R>,"),
        (
            "ai_proofread_decision_skip",
            "app: tauri::AppHandle<R>, kind: ProofreadKind,",
        ),
        ("ai_proofread_decision_counts", "app: tauri::AppHandle<R>,"),
        (
            "ai_proofread_scan_record",
            "app: tauri::AppHandle<R>, scan_id: u64, work_id: String, scope: String, reported: i64, \
             filtered: i64, blocked: Vec<super::ProofreadBlockedWire>,",
        ),
    ] {
        let registered = format!("crate::commands::proofread::wire::{name}");
        assert!(
            lib_src.contains(&registered),
            "`{registered}` phai co mat trong lib.rs"
        );
        assert_eq!(
            normalize_param_list(&fn_param_list(&proofread_src, name)),
            normalize_param_list(params),
            "vo `{name}` khong con dung danh sach tham so mong doi -- `src/config/proofread.ts` la cho \
             duy nhat go lai theo dung ten/thu tu do."
        );
    }
}

#[test]
fn the_convention_ignore_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));
    let convention_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("convention.rs");
    let convention_full = fs::read_to_string(&convention_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", convention_rs.display()));
    let convention_src = convention_full
        .split_once("pub mod wire")
        .map(|(_, wire)| wire.to_owned())
        .expect("`pub mod wire` trong commands/convention.rs");

    for (name, params) in [
        (
            "convention_ignore_add",
            "app: tauri::AppHandle<R>, segment_id: i64, expected_text: String, start: u32, end: u32, \
             expected_phrase: String, rule_key: String,",
        ),
        ("convention_ignore_list", "app: tauri::AppHandle<R>,"),
        (
            "convention_ignore_remove",
            "app: tauri::AppHandle<R>, id: i64,",
        ),
        ("convention_ignore_clear", "app: tauri::AppHandle<R>,"),
    ] {
        let registered = format!("crate::commands::convention::wire::{name}");
        assert!(
            lib_src.contains(&registered),
            "`{registered}` phai co mat trong lib.rs"
        );
        assert_eq!(
            normalize_param_list(&fn_param_list(&convention_src, name)),
            normalize_param_list(params),
            "vo `{name}` khong con dung danh sach tham so mong doi -- `src/config/convention.ts` la \
             cho duy nhat go lai theo dung ten/thu tu do."
        );
    }
}

#[test]
fn the_proofread_write_wires_are_registered_and_keep_their_parameter_names() {
    let lib_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("lib.rs");
    let lib_src = fs::read_to_string(&lib_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", lib_rs.display()));
    let wire_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("segment")
        .join("wire.rs");
    let wire_src = fs::read_to_string(&wire_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", wire_rs.display()));

    let accept_params = "app: tauri::AppHandle<R>, segment_id: i64, expected_text: String, start: u32, end: u32, \
                 expected_phrase: String, replacement: String, kind: crate::core::segment::proofread_kind::ProofreadKind,";
    let revert_params = format!("{accept_params} decision_id: i64,");
    for (name, params) in [
        ("ai_proofread_accept", accept_params.to_owned()),
        ("ai_proofread_revert", revert_params),
    ] {
        let registered = format!("crate::commands::segment::wire::{name}");
        assert!(
            lib_src.contains(&registered),
            "`{registered}` phai co mat trong lib.rs"
        );
        assert_eq!(
            normalize_param_list(&fn_param_list(&wire_src, name)),
            normalize_param_list(&params),
            "vo `{name}` khong con dung danh sach tham so mong doi -- `src/config/proofread.ts` la cho \
             duy nhat go lai theo dung ten/thu tu do."
        );
    }
}

/// `confirm_segment` chỉ mang `segment_id` trên dây (AD-50 rule 5): mốc so xuất xứ nằm ở Rust,
/// webview không khai mốc nào, và DTO của segment không mang khoá `baseline_*` nào ra ngoài.
#[test]
fn the_confirm_segment_wire_takes_only_the_segment_id_and_the_segment_dto_carries_no_baseline() {
    let segment_rs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("commands")
        .join("segment")
        .join("wire.rs");
    let segment_src = fs::read_to_string(&segment_rs)
        .unwrap_or_else(|err| panic!("khong doc duoc {}: {err}", segment_rs.display()));
    let segment_wire_src = segment_src.as_str();

    let confirm_params = fn_param_list(segment_wire_src, "confirm_segment");
    assert_eq!(
        normalize_param_list(&confirm_params),
        normalize_param_list("app: tauri::AppHandle<R>, segment_id: i64,"),
        "vo `confirm_segment` trong `commands/segment/wire.rs` khong con dung danh \
         sach tham so mong doi -- doi ten/thu tu tham so la doi DAY."
    );

    let dto = serde_json::to_value(thoixao_lib::commands::segment::ChapterSegment {
        id: 1,
        ord: 1,
        source_text: String::new(),
        target_text: String::new(),
        is_paragraph_end: false,
        retired_at: None,
        status: "draft".to_owned(),
        is_omitted: false,
        is_target_paragraph_end: false,
        role: None,
        translation_origin: String::new(),
        unlinked: false,
    })
    .expect("ChapterSegment phai serialize duoc");
    let leaked: Vec<&String> = dto
        .as_object()
        .expect("phai serialize thanh object")
        .keys()
        .filter(|key| key.starts_with("baseline"))
        .collect();
    assert!(
        leaked.is_empty(),
        "DTO segment khong duoc mang moc so ra day: {leaked:?}"
    );
}

/// The TM management wire structs keep snake_case keys and `copies` on every row.
#[test]
fn tm_manage_wire_structs_keep_their_snake_case_keys() {
    use thoixao_lib::commands::tm::{
        TmCopyArg, TmCopyWire, TmDeleteOthersOutcome, TmGroupRowWire, TmOriginCountWire,
        TmPairList, TmPairWire, TmSourceGroupWire,
    };
    let keys = |v: &serde_json::Value| -> Vec<String> {
        let mut k: Vec<String> = v.as_object().expect("object").keys().cloned().collect();
        k.sort();
        k
    };
    let list = TmPairList {
        work_open: true,
        tm_empty: false,
        health: vec![TmOriginCountWire {
            translation_origin: "self",
            count: 1,
        }],
        tier_totals: thoixao_lib::commands::tm::TmTierTotalsWire {
            work: Some(1),
            global: 0,
        },
        total_pairs: 1,
        total_groups: 1,
        groups: vec![TmSourceGroupWire {
            source_text: "s".to_owned(),
            distinct_targets: 1,
            rows: vec![TmGroupRowWire {
                tier: "work",
                unit_id: 1,
                copies: vec![TmCopyWire {
                    tier: "work",
                    unit_id: 1,
                }],
                target_text: "t".to_owned(),
                translation_origin: "self",
                side: "mine",
                created_at: "2026-03-01T00:00:00.000Z".to_owned(),
                hidden_copies: 0,
            }],
        }],
    };
    let json = serde_json::to_value(&list).expect("serialize");
    assert_eq!(
        keys(&json),
        [
            "groups",
            "health",
            "tier_totals",
            "tm_empty",
            "total_groups",
            "total_pairs",
            "work_open"
        ]
    );
    assert_eq!(
        keys(&json["groups"][0]),
        ["distinct_targets", "rows", "source_text"]
    );
    assert_eq!(
        keys(&json["groups"][0]["rows"][0]),
        [
            "copies",
            "created_at",
            "hidden_copies",
            "side",
            "target_text",
            "tier",
            "translation_origin",
            "unit_id"
        ]
    );
    assert_eq!(
        keys(&json["groups"][0]["rows"][0]["copies"][0]),
        ["tier", "unit_id"]
    );
    assert_eq!(keys(&json["health"][0]), ["count", "translation_origin"]);
    let pair = serde_json::to_value(TmPairWire {
        tier: "global",
        unit_id: 2,
        source_text: "s".to_owned(),
        target_text: "t".to_owned(),
        translation_origin: "other",
        side: "others",
        created_at: "2026-03-01T00:00:00.000Z".to_owned(),
    })
    .expect("serialize");
    assert_eq!(
        keys(&pair),
        [
            "created_at",
            "side",
            "source_text",
            "target_text",
            "tier",
            "translation_origin",
            "unit_id"
        ]
    );
    let outcome = serde_json::to_value(TmDeleteOthersOutcome {
        deleted_work: 1,
        deleted_global: 2,
    })
    .expect("serialize");
    assert_eq!(keys(&outcome), ["deleted_global", "deleted_work"]);
    let arg: TmCopyArg =
        serde_json::from_value(serde_json::json!({ "tier": "work", "unit_id": 5 })).expect("parse");
    assert_eq!((arg.tier.as_str(), arg.unit_id), ("work", 5));
}

/// The TMX exchange wire structs keep snake_case keys.
#[test]
fn tmx_exchange_wire_structs_keep_their_snake_case_keys() {
    use thoixao_lib::commands::tm::{TmxImportPreviewWire, TmxImportSummaryWire};
    let keys = |v: &serde_json::Value| -> Vec<String> {
        let mut k: Vec<String> = v.as_object().expect("object").keys().cloned().collect();
        k.sort();
        k
    };
    let preview = serde_json::to_value(TmxImportPreviewWire {
        file_name: "a.tmx".to_owned(),
        tier: "work",
        unit_count: 4,
        new_count: 1,
        already_count: 2,
        skipped_count: 1,
    })
    .expect("serialize");
    assert_eq!(
        keys(&preview),
        [
            "already_count",
            "file_name",
            "new_count",
            "skipped_count",
            "tier",
            "unit_count"
        ]
    );
    let summary = serde_json::to_value(TmxImportSummaryWire {
        inserted: 1,
        already_count: 0,
        future_dated_count: 0,
    })
    .expect("serialize");
    assert_eq!(
        keys(&summary),
        ["already_count", "future_dated_count", "inserted"]
    );
}

#[test]
fn the_glossary_tm_suggestions_wire_is_registered_and_keeps_its_parameter_names() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib_src = fs::read_to_string(manifest.join("lib.rs")).expect("doc lib.rs");
    let glossary_src =
        fs::read_to_string(manifest.join("commands").join("glossary.rs")).expect("doc glossary.rs");

    assert!(
        lib_src.contains("crate::commands::glossary::wire::glossary_tm_suggestions"),
        "`glossary_tm_suggestions` phai co mat trong lib.rs"
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(
            &glossary_src[glossary_src.find("pub mod wire {").expect("wire module")..],
            "glossary_tm_suggestions"
        )),
        normalize_param_list("app: tauri::AppHandle, source_term: String,"),
        "`src/config/glossary.ts` la cho duy nhat go lai theo dung ten/thu tu do."
    );
}

#[test]
fn the_context_reference_wires_are_registered_and_keep_their_parameter_names() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib_src = fs::read_to_string(manifest.join("lib.rs")).expect("doc lib.rs");
    let glossary_src =
        fs::read_to_string(manifest.join("commands").join("glossary.rs")).expect("doc glossary.rs");
    let ai_src = fs::read_to_string(manifest.join("commands").join("aitranslate.rs"))
        .expect("doc aitranslate.rs");

    for wire in [
        "crate::commands::glossary::wire::glossary_context_translation,",
        "crate::commands::aitranslate::wire::ai_context_reference_translate,",
        "crate::commands::aitranslate::wire::ai_translate_activity,",
        "crate::commands::aitranslate::wire::ai_context_reference_cancel,",
        "crate::commands::aitranslate::wire::quick_translation_lookup,",
        "crate::commands::aitranslate::wire::quick_translate_blocks,",
        "crate::commands::aitranslate::wire::quick_translation_lookup_many,",
        "crate::commands::aitranslate::wire::quick_translation_stats,",
        "crate::commands::aitranslate::wire::quick_translation_count_older,",
        "crate::commands::aitranslate::wire::quick_translation_purge,",
        "app.manage(crate::commands::aitranslate::QuickTranslateGeneration::default());",
    ] {
        assert!(lib_src.contains(wire), "`{wire}` phai co mat trong lib.rs");
    }
    assert_eq!(
        normalize_param_list(&fn_param_list(
            &glossary_src[glossary_src.find("pub mod wire {").expect("wire module")..],
            "glossary_context_translation"
        )),
        normalize_param_list("app: tauri::AppHandle, context_example: String,"),
        "`src/config/glossaryContextReference.ts` la cho duy nhat go lai theo dung ten/thu tu do."
    );
    assert_eq!(
        normalize_param_list(&fn_param_list_async(
            &ai_src,
            "ai_context_reference_translate"
        )),
        normalize_param_list(
            "app: tauri::AppHandle<R>, context_example: String, trigger: super::QuickTranslateTrigger, run_id: u64, retranslate: bool, channel: tauri::ipc::Channel<String>,"
        ),
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&ai_src, "ai_translate_activity")),
        normalize_param_list("app: tauri::AppHandle<R>,")
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&ai_src, "ai_context_reference_cancel")),
        normalize_param_list("app: tauri::AppHandle<R>, run_id: u64")
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&ai_src, "quick_translation_lookup")),
        normalize_param_list("app: tauri::AppHandle<R>, text: String,")
    );
    assert_eq!(
        normalize_param_list(&fn_param_list_async(&ai_src, "quick_translate_blocks")),
        normalize_param_list(
            "app: tauri::AppHandle<R>, texts: Vec<String>, trigger: super::QuickTranslateTrigger, retranslate: bool, run_id: u64, channel: tauri::ipc::Channel<QuickBlockEventWire>,"
        )
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&ai_src, "quick_translation_lookup_many")),
        normalize_param_list("app: tauri::AppHandle<R>, texts: Vec<String>,")
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&ai_src, "quick_translation_stats")),
        normalize_param_list("app: tauri::AppHandle<R>,")
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&ai_src, "quick_translation_count_older")),
        normalize_param_list("app: tauri::AppHandle<R>, days: i64,")
    );
    assert_eq!(
        normalize_param_list(&fn_param_list(&ai_src, "quick_translation_purge")),
        normalize_param_list("app: tauri::AppHandle<R>, scope: QuickPurgeScopeWire,")
    );
}

#[test]
fn the_quick_purge_wire_keeps_its_json_keys() {
    use thoixao_lib::commands::aitranslate::{
        QuickModelCountWire, QuickPurgeScopeWire, QuickPurgeWire, QuickStatsWire,
    };
    assert_eq!(
        serde_json::to_value(QuickStatsWire {
            count: 1,
            bytes: 2,
            by_model: vec![QuickModelCountWire {
                model: "m".to_owned(),
                count: 1
            }],
        })
        .unwrap(),
        serde_json::json!({"count": 1, "bytes": 2, "by_model": [{"model": "m", "count": 1}]})
    );
    assert_eq!(
        serde_json::to_value(QuickPurgeWire {
            deleted: 3,
            bytes_before: 10,
            bytes_after: 4,
            compact_error: None,
        })
        .unwrap(),
        serde_json::json!({"deleted": 3, "bytes_before": 10, "bytes_after": 4, "compact_error": null})
    );
    assert_eq!(
        serde_json::from_value::<QuickPurgeScopeWire>(serde_json::json!({"kind": "all"})).unwrap(),
        QuickPurgeScopeWire::All
    );
    assert_eq!(
        serde_json::from_value::<QuickPurgeScopeWire>(
            serde_json::json!({"kind": "older_than", "days": 7})
        )
        .unwrap(),
        QuickPurgeScopeWire::OlderThan { days: 7 }
    );
}

#[test]
fn the_quick_batch_wire_keeps_its_json_keys() {
    use thoixao_lib::commands::aitranslate::{
        QuickBatchOutcomeWire, QuickBlockEventWire, QuickMissingWire,
    };
    let event = |e: QuickBlockEventWire| serde_json::to_value(e).expect("json");
    assert_eq!(
        event(QuickBlockEventWire::Cached {
            index: 1,
            text: "t".into(),
            model: "m".into()
        }),
        serde_json::json!({"kind": "cached", "index": 1, "text": "t", "model": "m"})
    );
    assert_eq!(
        event(QuickBlockEventWire::Started {
            indices: vec![0, 2]
        }),
        serde_json::json!({"kind": "started", "indices": [0, 2]})
    );
    assert_eq!(
        event(QuickBlockEventWire::Token {
            index: 0,
            text: "t".into()
        }),
        serde_json::json!({"kind": "token", "index": 0, "text": "t"})
    );
    assert_eq!(
        event(QuickBlockEventWire::Received {
            index: 0,
            text: "t".into(),
            model: "m".into(),
            saved: true
        }),
        serde_json::json!({"kind": "received", "index": 0, "text": "t", "model": "m", "saved": true})
    );
    assert_eq!(
        serde_json::to_value(QuickBatchOutcomeWire::Done {
            model: None,
            usage: None,
            missing: vec![QuickMissingWire {
                index: 3,
                reason: "missing"
            }],
            deferred: 2
        })
        .unwrap(),
        serde_json::json!({"state": "done", "model": null, "usage": null,
            "missing": [{"index": 3, "reason": "missing"}], "deferred": 2})
    );
    assert_eq!(
        serde_json::to_value(QuickBatchOutcomeWire::Busy).unwrap(),
        serde_json::json!({"state": "busy"})
    );
}

#[test]
fn the_quick_add_lookup_wire_carries_variant_term_as_null_or_string() {
    use thoixao_lib::commands::glossary::QuickAddLookup;
    let json = |variant_term: Option<&str>| {
        serde_json::to_value(QuickAddLookup {
            work_tier_available: true,
            entry: None,
            variant_term: variant_term.map(str::to_owned),
        })
        .expect("json")
    };
    assert_eq!(
        json(None),
        serde_json::json!({"work_tier_available": true, "entry": null, "variant_term": null})
    );
    assert_eq!(json(Some("大纪元"))["variant_term"], "大纪元");
}

#[test]
fn the_tm_only_mine_wires_are_registered_keep_their_parameter_names_and_json_keys() {
    use thoixao_lib::commands::glossary::{GlossaryTmSuggestion, GlossaryTmSuggestions};
    use thoixao_lib::commands::tm::{TmExportCounts, TmOnlyMineState};

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib_src = fs::read_to_string(manifest.join("lib.rs")).expect("doc lib.rs");
    let tm_src = fs::read_to_string(manifest.join("commands").join("tm.rs")).expect("doc tm.rs");
    let wire = &tm_src[tm_src.find("pub mod wire {").expect("wire module")..];
    for name in ["tm_only_mine_get", "tm_only_mine_set", "tm_export_counts"] {
        assert!(
            lib_src.contains(&format!("crate::commands::tm::wire::{name}")),
            "`{name}` phai co mat trong lib.rs"
        );
    }
    let params = |name: &str| normalize_param_list(&fn_param_list(wire, name));
    assert_eq!(
        params("tm_only_mine_set"),
        "app: tauri::AppHandle<R>, only_mine: bool,"
    );
    assert_eq!(
        params("tm_export_counts"),
        "app: tauri::AppHandle<R>, tier: String,"
    );
    assert!(
        params("tm_list_pairs").ends_with("search: String, sort: Option<String>,"),
        "tham so sap xep phai la tham so cuoi, tuy chon"
    );
    assert!(
        params("tm_export_tier").contains("filter: Option<String>"),
        "bo loc xuat phai la tham so tuy chon"
    );

    let keys = |v: serde_json::Value| -> Vec<String> {
        let mut k: Vec<String> = v.as_object().expect("object").keys().cloned().collect();
        k.sort();
        k
    };
    assert_eq!(
        keys(
            serde_json::to_value(TmOnlyMineState {
                work_open: true,
                only_mine: false
            })
            .expect("serialize")
        ),
        ["only_mine", "work_open"]
    );
    assert_eq!(
        keys(serde_json::to_value(TmExportCounts { all: 2, mine: 1 }).expect("serialize")),
        ["all", "mine"]
    );
    let suggestions = serde_json::to_value(GlossaryTmSuggestions {
        suggestions: vec![GlossaryTmSuggestion {
            target_text: "x".to_owned(),
            count: 1,
        }],
        hidden_count: 3,
    })
    .expect("serialize");
    assert_eq!(keys(suggestions.clone()), ["hidden_count", "suggestions"]);
    assert_eq!(
        keys(suggestions["suggestions"][0].clone()),
        ["count", "target_text"]
    );
}

#[test]
fn setting_the_tm_only_mine_switch_without_an_open_work_is_refused_and_reading_it_is_false() {
    use thoixao_lib::commands::tm::{tm_only_mine_get, tm_only_mine_set};

    let err = tm_only_mine_set(None, true).expect_err("khong co tac pham thi tu choi");
    assert_eq!(err.code(), "work.none_open");
    let state = tm_only_mine_get(None).expect("doc khi khong mo tac pham");
    assert!(!state.work_open);
    assert!(!state.only_mine);
}

#[test]
fn reviewer_import_summary_wire_carries_per_chapter_match_counts_in_snake_case() {
    use thoixao_lib::commands::export::{
        ReviewerHarvestRefreshWire, ReviewerImportChapterMatchWire, ReviewerImportSummaryWire,
    };
    let summary = ReviewerImportSummaryWire {
        chapter_count: 1,
        row_count: 3,
        replaced_count: 0,
        chapters: vec![ReviewerImportChapterMatchWire {
            chapter_id: 7,
            chapter_ord: 3,
            matched_rows: 2,
            total_rows: 3,
            unresolved_count: 2,
        }],
        harvest_candidate_count: Some(0),
        harvest_error: None,
    };
    let value = serde_json::to_value(&summary).expect("serialize");
    let mut chapter_keys: Vec<&str> = value["chapters"][0]
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    chapter_keys.sort_unstable();
    assert_eq!(
        chapter_keys,
        vec![
            "chapter_id",
            "chapter_ord",
            "matched_rows",
            "total_rows",
            "unresolved_count"
        ]
    );
    assert!(value.get("chapters").is_some());

    let refresh = ReviewerHarvestRefreshWire {
        harvest_candidate_count: Some(1),
        harvest_error: None,
    };
    let value = serde_json::to_value(&refresh).expect("serialize");
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, vec!["harvest_candidate_count", "harvest_error"]);
}

/// The docx shape switch rebuilds from the stash: it registers by name and never reads the path.
#[test]
fn the_docx_import_wires_are_registered_and_the_switch_never_reads_the_file() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib_src = fs::read_to_string(manifest.join("lib.rs")).expect("read lib.rs");
    for wire in ["preview_docx_import", "switch_docx_import_shape"] {
        let registered = format!("crate::commands::project::wire::{wire}");
        assert!(
            lib_src
                .lines()
                .map(str::trim_start)
                .filter(|l| !l.starts_with("//"))
                .any(|l| l.contains(&registered)),
            "`{registered}` must be registered, uncommented, in generate_handler!"
        );
    }
    let code_lines = |path: &str, signature: &str| -> Vec<String> {
        let src = fs::read_to_string(manifest.join(path)).expect("read source");
        let start = src.find(signature).expect("signature present");
        let rest = &src[start + signature.len()..];
        let end = rest.find("\npub fn ").unwrap_or(rest.len());
        rest[..end]
            .lines()
            .map(str::trim_start)
            .filter(|l| !l.starts_with("//") && !l.starts_with("* ") && !l.starts_with("/*"))
            .map(str::to_owned)
            .collect()
    };
    let wire_switch = code_lines(
        "commands/project/wire.rs",
        "pub fn switch_docx_import_shape(",
    );
    let wire_preview = code_lines("commands/project/wire.rs", "pub fn preview_docx_import(");
    for (name, lines) in [
        ("preview_docx_import", &wire_preview),
        ("switch_docx_import_shape", &wire_switch),
    ] {
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("paragraph_blocks: bool")),
            "`{name}` must take `paragraph_blocks: bool`"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains("bilingual_unit(paragraph_blocks)")),
            "`{name}` must pass the unit down"
        );
    }
    let core_switch = code_lines(
        "commands/project/docx_shape.rs",
        "pub fn switch_docx_import_shape(",
    );
    assert!(
        core_switch.iter().any(|l| l.contains(".docx_source")),
        "the switch must clone the docx source out of the pending state"
    );
    for forbidden in [
        "read_docx_source",
        "docx_source_from_bytes",
        "import_files",
        "import_file(",
        "import_bilingual_file",
        "std::fs",
    ] {
        for lines in [&wire_switch, &core_switch] {
            assert!(
                !lines.iter().any(|l| l.contains(forbidden)),
                "the docx shape switch must not call `{forbidden}`: it rebuilds from the stash"
            );
        }
    }
}

#[test]
fn update_wire_shapes_are_tagged_and_the_failure_carries_the_plugin_text() {
    use thoixao_lib::commands::update::{UpdateCheckWire, UpdateProgressWire, update_failed};
    use thoixao_lib::core::update::UpdateFailure;

    assert_eq!(
        serde_json::to_value(UpdateCheckWire::Available {
            latest: "9.9.9".to_owned()
        })
        .unwrap(),
        serde_json::json!({ "kind": "available", "latest": "9.9.9" })
    );
    assert_eq!(
        serde_json::to_value(UpdateCheckWire::UpToDate {
            current: "1.4.0".to_owned()
        })
        .unwrap(),
        serde_json::json!({ "kind": "up_to_date", "current": "1.4.0" })
    );
    assert_eq!(
        serde_json::to_value(UpdateProgressWire::Progress {
            downloaded: 7,
            total: None
        })
        .unwrap(),
        serde_json::json!({ "kind": "progress", "downloaded": 7, "total": null })
    );
    let err = serde_json::to_value(update_failed(UpdateFailure {
        detail: "signature verification failed".to_owned(),
    }))
    .unwrap();
    assert_eq!(err["code"], "update.failed");
    assert_eq!(err["message_key"], "err.update.failed");
    assert_eq!(err["params"]["detail"], "signature verification failed");
    assert_eq!(err["retryable"], true);
}
