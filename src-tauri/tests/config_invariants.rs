//! Bất biến cấu hình của Story 1.2 — AC3 (phạm vi filesystem) và AC4 (CSP).
//!
//! Vì sao là test chứ không phải chú thích: `tauri.conf.json` là JSON, không mang được
//! chú thích, và cả hai AC này **hỏng im lặng** — `"csp": null` vẫn build thành công,
//! thêm một mục vào `assetProtocol.scope` vẫn build thành công. Lời văn nằm ở
//! `src-tauri/SECURITY-NOTES.md`; chỗ này là phần máy cưỡng chế.

use std::fs;
use std::path::PathBuf;

#[path = "support/boundary_scan.rs"]
#[allow(dead_code)] // shared module: not every helper is used in this file
mod boundary_scan;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_json(rel: &str) -> serde_json::Value {
    let path = manifest_dir().join(rel);
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

/// Tách CSP thành `chỉ thị → tập nguồn`.
///
/// ⚠️ Đừng quay lại kiểu so chuỗi con trên cả chuỗi CSP. Bản trước làm vậy và có
/// **bốn** lối lách: `http://asset.localhost.evil.com` sống sót phép `replace` dạng
/// tiền tố; origin không scheme (`cdn.example.com`) không chứa `//` nên lọt; `data:`
/// bị ĐẾM chứ không bị ĐỊNH VỊ nên chuyển sang `script-src` vẫn xanh; và
/// `'unsafe-inline'` trong `script-src` không bị cấm ở đâu cả.
///
/// 🔴 **Lối lách thứ NĂM, do chính bản viết lại tạo ra — đã sửa ở đây.** Bản trước
/// `.collect()` thẳng vào `BTreeMap`, và `FromIterator` giữ mục **CUỐI** khi khoá trùng.
/// Trình duyệt làm NGƯỢC LẠI: trong **một** policy, chỉ thị xuất hiện lần đầu là thứ
/// được thi hành, mọi lần lặp sau bị **bỏ qua** (CSP Level 3 §"Should directive be
/// executed"). Nên
/// `"… font-src https://cdn.evil.com; font-src 'self' asset: …"` đi qua sạch sẽ toàn bộ
/// tệp test này — map chỉ thấy bản lành — trong khi webview thật nạp font từ CDN.
///
/// Nay hàm **giữ bản ĐẦU**, đúng ngữ nghĩa trình duyệt, và
/// `csp_declares_each_directive_exactly_once` cấm hẳn việc khai trùng để không ai phải
/// nhớ luật này lần nữa.
fn csp_directives(csp: &str) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut map = std::collections::BTreeMap::new();
    for part in csp.split(';') {
        let mut it = part.split_whitespace();
        let Some(name) = it.next() else { continue };
        map.entry(name.to_owned())
            .or_insert_with(|| it.map(str::to_owned).collect::<Vec<String>>());
    }
    map
}

/// Đếm số lần MỖI tên chỉ thị xuất hiện trong chuỗi CSP thô.
fn csp_directive_counts(csp: &str) -> std::collections::BTreeMap<String, usize> {
    let mut counts = std::collections::BTreeMap::new();
    for part in csp.split(';') {
        if let Some(name) = part.split_whitespace().next() {
            *counts.entry(name.to_owned()).or_insert(0usize) += 1;
        }
    }
    counts
}

/// Nguồn cục bộ được phép, đã cân nhắc từng cái. Mọi thứ ngoài danh sách này là
/// origin từ xa cho tới khi có người chứng minh ngược lại.
///
/// - `'self'` — chính bản cài.
/// - `asset:` / `http://asset.localhost` — asset protocol, tài nguyên đã nằm trong
///   bản cài (`http://asset.localhost` là dạng của Windows; bỏ nó thì macOS vẫn chạy
///   và Windows hỏng im lặng).
/// - `ipc:` / `http://ipc.localhost` — kênh IPC của chính Tauri. Thiếu chúng trong
///   `connect-src` thì `fetch` IPC bị CSP chặn và Tauri âm thầm tụt xuống
///   `postMessage` — chỉ có một `console.warn`. Xem SECURITY-NOTES.md.
/// - `data:` — CHỈ ở `img-src`, cưỡng chế riêng bên dưới.
/// - `'none'` — tập nguồn RỖNG. Chặt hơn `'self'`, dùng cho bốn chỉ thị siết ở
///   `csp_declares_the_directives_that_do_not_inherit_default_src`.
const ALLOWED_LOCAL_SOURCES: &[&str] = &[
    "'self'",
    "'none'",
    "asset:",
    "http://asset.localhost",
    "ipc:",
    "http://ipc.localhost",
];

/// Bốn chỉ thị **KHÔNG kế thừa `default-src`** theo spec CSP — vắng mặt nghĩa là
/// **không giới hạn**, không phải "rơi về `'self'`". Đây là điểm mù của
/// `csp_allows_no_remote_origin`: nó chỉ duyệt các chỉ thị ĐANG CÓ MẶT, nên sự vắng
/// mặt vô hình với toàn bộ suite.
///
/// `base-uri` đáng lo nhất: AD-16 tồn tại vì nội dung nhập từ web là không tin được,
/// mà một điểm chèn DOM đủ để ghi `<base href="https://…">` và trỏ lại **mọi** đường
/// dẫn tương đối — một đường ra mạng nằm ngoài ba điểm của AD-15. `form-action` là
/// cùng lớp: `<form action="https://…">` không bị `default-src` ngăn.
const DIRECTIVES_THAT_DO_NOT_INHERIT_DEFAULT_SRC: &[&str] =
    &["base-uri", "form-action", "object-src", "frame-ancestors"];

/// Test này tồn tại để chứng minh `tests/` `use` được mã sản phẩm — lý do Task 1 bắt
/// bố cục `lib.rs` + `main.rs`.
///
/// ⚠️ Phép kiểm thật ở đây là **khâu link**, không phải một `assert!`: nếu bố cục crate
/// bị phá thì tệp này không biên dịch được. Bản trước có `assert!(entry as usize != 0)`
/// — con trỏ hàm trong Rust an toàn không bao giờ null, nên assertion đó không thể đỏ
/// và chỉ tạo ảo giác có thêm một phép kiểm. Đã bỏ.
#[test]
fn product_crate_is_linkable_from_tests() {
    let _entry: fn() = thoixao_lib::run;
}

// ── AC4 — CSP chặn mọi origin từ xa ─────────────────────────────────────────────

#[test]
fn csp_is_declared_explicitly_not_null() {
    let conf = read_json("tauri.conf.json");
    let csp = &conf["app"]["security"]["csp"];
    assert!(
        csp.is_string(),
        "`csp` phải là chuỗi tường minh. `null` là TẮT CSP, không phải 'dùng mặc định' \
         — đọc src-tauri/SECURITY-NOTES.md"
    );
    assert!(
        !csp.as_str().unwrap().trim().is_empty(),
        "`csp` rỗng thì cũng như tắt"
    );
}

#[test]
fn csp_allows_no_remote_origin() {
    let conf = read_json("tauri.conf.json");
    let csp = conf["app"]["security"]["csp"].as_str().unwrap().to_string();
    let directives = csp_directives(&csp);

    // Danh sách CHO PHÉP, không phải danh sách CẤM. Một danh sách cấm chỉ chặn được
    // những hình dạng ai đó đã nghĩ ra; `cdn.example.com` là origin từ xa hợp lệ theo
    // spec CSP và không chứa `//`, nên nó lọt qua mọi danh sách cấm dựa trên chuỗi.
    for (directive, sources) in &directives {
        for src in sources {
            if directive == "img-src" && src == "data:" {
                continue; // hợp lệ, và chỉ ở đây — xem test riêng bên dưới
            }
            assert!(
                ALLOWED_LOCAL_SOURCES.contains(&src.as_str()),
                "`{directive}` chứa nguồn không nằm trong danh sách cục bộ cho phép: `{src}`.\n\
                 Nếu đây thật sự là nguồn cục bộ mới thì thêm vào ALLOWED_LOCAL_SOURCES kèm lý do; \
                 mọi origin TỪ XA đều bị AD-15 cấm (không CDN, không font ngoài, không ảnh ngoài).\n\
                 CSP: {csp}"
            );
        }
    }

    assert!(
        csp.starts_with("default-src 'self'"),
        "CSP phải mở đầu bằng `default-src 'self'`: {csp}"
    );

    // `unsafe-eval` và `unsafe-inline` đều là nới, và `script-src` là mục tiêu nguy
    // hiểm hơn `style-src` hẳn một bậc. Bản trước chỉ cấm `unsafe-eval`, nên
    // `script-src 'self' 'unsafe-inline'` đi qua toàn bộ suite mà không ai biết.
    for unsafe_token in ["'unsafe-eval'", "'unsafe-inline'"] {
        assert!(
            !csp.contains(unsafe_token),
            "`{unsafe_token}` không được phép ở bất kỳ chỉ thị nào. \
             Story 1.2 đã hạ `style-src` xuống `'self'` và kiểm chứng trên bản release — \
             mở lại phải là quyết định có ghi lý do: {csp}"
        );
    }
}

#[test]
fn csp_scheme_sources_are_pinned_to_the_directive_that_needs_them() {
    // Comment thôi không cưỡng chế được gì: bản trước ĐẾM số lần `data:` xuất hiện
    // rồi khẳng định nó "chỉ ở `img-src`". Chuyển `data:` sang `script-src` giữ nguyên
    // số đếm là 1 → xanh, trong khi vừa mở đường thực thi mã tuỳ ý từ URI `data:`.
    let conf = read_json("tauri.conf.json");
    let csp = conf["app"]["security"]["csp"].as_str().unwrap();
    let directives = csp_directives(csp);

    for (directive, sources) in &directives {
        if directive != "img-src" {
            assert!(
                !sources.iter().any(|s| s == "data:"),
                "`data:` chỉ được phép ở `img-src`, thấy ở `{directive}`: {csp}"
            );
        }
        assert!(
            !sources.iter().any(|s| s.contains('*')),
            "`{directive}` chứa wildcard: {csp}"
        );
    }

    // `connect-src` phải khai tường minh và phải chứa kênh IPC. Không khai thì nó rơi
    // về `default-src 'self'`, và `fetch` IPC của Tauri bị CSP chặn — Tauri tụt xuống
    // `postMessage` với đúng MỘT dòng `console.warn`, kể cả đường dữ liệu của Channel
    // (AD-22). Hỏng im lặng, và chỉ lộ ra khi Story 4.x đo throughput streaming.
    let connect = directives
        .get("connect-src")
        .unwrap_or_else(|| panic!("CSP phải khai `connect-src` tường minh: {csp}"));
    for needed in ["ipc:", "http://ipc.localhost"] {
        assert!(
            connect.iter().any(|s| s == needed),
            "`connect-src` thiếu `{needed}` — IPC sẽ âm thầm tụt xuống `postMessage`: {csp}"
        );
    }
}

#[test]
fn no_dev_csp_and_no_platform_config_overrides() {
    // Bộ test này đọc `tauri.conf.json`. Tauri merge `tauri.<platform>.conf.json` tự
    // động, và `devCsp` ghi đè `csp` ở chế độ dev — mà Kiểm 3 chạy ở chính chế độ dev.
    // Không chốt chúng thì `csp` và `scope` THẬT lúc build/dev có thể khác hẳn thứ
    // các test trên đang khẳng định, và mọi khẳng định ở đây thành vô nghĩa.
    let conf = read_json("tauri.conf.json");
    assert!(
        conf["app"]["security"]["devCsp"].is_null(),
        "`devCsp` ghi đè `csp` ở chế độ dev — nơi Kiểm 3 chạy. Thêm nó là vô hiệu hoá \
         mọi test CSP ở tệp này mà không test nào đỏ."
    );

    for platform in ["macos", "windows", "linux", "android", "ios"] {
        for name in [
            format!("tauri.{platform}.conf.json"),
            format!("tauri.{platform}.conf.json5"),
            format!("Tauri.{platform}.toml"),
        ] {
            let overlay = manifest_dir().join(&name);
            assert!(
                !overlay.exists(),
                "`{}` tồn tại và được Tauri merge tự động — bộ test này chỉ đọc \
                 `tauri.conf.json` nên sẽ khẳng định sai. Mở rộng test trước khi thêm tệp đó.",
                overlay.display()
            );
        }
    }
    for name in ["tauri.conf.json5", "Tauri.toml"] {
        let variant = manifest_dir().join(name);
        assert!(
            !variant.exists(),
            "`{}` tồn tại và Tauri ưu tiên nó hơn `tauri.conf.json` tuỳ định dạng — mọi test CSP \
             ở tệp này sẽ đọc nhầm tệp.",
            variant.display()
        );
    }
}

#[test]
fn csp_declares_each_directive_exactly_once() {
    // 🔴 Trình duyệt thi hành lần xuất hiện ĐẦU của một chỉ thị và BỎ QUA mọi lần sau.
    // Một `BTreeMap` thì ngược lại — nó giữ bản cuối. Khoảng chênh đó là một lối lách
    // trọn vẹn: khai `font-src` hai lần, bản đầu mở ra CDN và bản sau viết lành, thì
    // mọi test ở tệp này đọc bản lành còn webview nạp bản mở.
    //
    // `csp_directives` nay giữ bản đầu (đúng ngữ nghĩa trình duyệt). Test này đóng nốt
    // đường còn lại: cấm hẳn việc khai trùng, để không ai phải nhớ luật ưu tiên nữa.
    let conf = read_json("tauri.conf.json");
    let csp = conf["app"]["security"]["csp"].as_str().unwrap();

    let dupes: Vec<String> = csp_directive_counts(csp)
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(name, n)| format!("`{name}` ×{n}"))
        .collect();

    assert!(
        dupes.is_empty(),
        "CSP khai trùng chỉ thị: {}.\n\
         Trình duyệt thi hành lần xuất hiện ĐẦU và bỏ qua các lần sau — nên bản thứ hai \
         chỉ làm bộ test này đọc sai, không làm webview an toàn hơn. Gộp thành một chỉ \
         thị duy nhất.\n\
         CSP: {csp}",
        dupes.join(", ")
    );
}

#[test]
fn csp_declares_the_directives_that_do_not_inherit_default_src() {
    // Bốn chỉ thị này KHÔNG rơi về `default-src`. Vắng mặt = không giới hạn, và sự vắng
    // mặt là thứ `csp_allows_no_remote_origin` không thể thấy vì nó chỉ duyệt những gì
    // đã được khai. Đây là chỗ bịt điểm mù đó.
    let conf = read_json("tauri.conf.json");
    let csp = conf["app"]["security"]["csp"].as_str().unwrap();
    let directives = csp_directives(csp);

    for needed in DIRECTIVES_THAT_DO_NOT_INHERIT_DEFAULT_SRC {
        let sources = directives.get(*needed).unwrap_or_else(|| {
            panic!(
                "CSP thiếu `{needed}` — chỉ thị này KHÔNG kế thừa `default-src`, nên vắng \
                 mặt nghĩa là KHÔNG GIỚI HẠN, không phải 'rơi về self'.\n\
                 Đọc doc-comment của DIRECTIVES_THAT_DO_NOT_INHERIT_DEFAULT_SRC trước khi \
                 sửa test này.\n\
                 CSP: {csp}"
            )
        });
        assert!(
            !sources.is_empty(),
            "`{needed}` khai rỗng — viết `'none'` tường minh: {csp}"
        );
    }
}

#[test]
fn csp_style_src_stays_at_self() {
    // Story 1.2 hạ `style-src` từ `'self' 'unsafe-inline'` (app thăm dò của Story 1.1)
    // xuống `'self'` và kiểm chứng trên bản build release. Mở lại `'unsafe-inline'`
    // phải là quyết định có ghi lý do, không phải một lần sửa cho qua.
    let conf = read_json("tauri.conf.json");
    let csp = conf["app"]["security"]["csp"].as_str().unwrap();
    assert!(
        csp.contains("style-src 'self';") || csp.ends_with("style-src 'self'"),
        "`style-src` đã bị nới khỏi `'self'` — đọc src-tauri/SECURITY-NOTES.md \
         trước khi sửa test này: {csp}"
    );
}

// ── AC3 — phạm vi filesystem tĩnh ───────────────────────────────────────────────

/// 🔴 Story 1.9, Task 10 — Ice chốt 2026-08-04: **gỡ** `$RESOURCE/dict/**` khỏi
/// `assetProtocol.scope`. Webview KHÔNG BAO GIỜ đọc tệp từ điển — AD-1 và AD-11 đặt
/// mọi truy cập dữ liệu ở Rust, và `rusqlite` mở tệp bằng đường dẫn hệ thống, không
/// đi qua asset protocol. Mục scope đó là một QUYỀN THỪA; mâu thuẫn với `connect-src`
/// (`deferred-work.md §*Deferred from: code review of 1-5-tai-nguyen-chuoi-giao-dien-va-hinh-dang-loi-qua-ipc (2026-08-04)*`) chỉ là hệ quả của việc nó thừa.
///
/// ⚠️ Tên hàm đã ĐỔI cùng lúc với giá trị — một tên còn nói `..._the_two_...` trong khi
/// scope chỉ còn MỘT mục là để lại một cái tên nói dối, và tên test là thứ lượt rà soát
/// sau đọc TRƯỚC tiên.
///
/// 🔴 Lưới thay thế: `tauri.conf.json` không nhắc tới `dict`. Từ điển vào bản cài qua lớp
/// phủ `tauri.release.conf.json` mà chỉ `release.yml` truyền; các ca `release_overlay_…`
/// ở dưới canh lớp phủ đó, và ca này canh `assetProtocol.scope` vẫn chỉ có `fonts`.
#[test]
fn asset_protocol_scope_has_exactly_the_one_readonly_resource_area() {
    let conf = read_json("tauri.conf.json");
    let ap = &conf["app"]["security"]["assetProtocol"];

    assert_eq!(
        ap["enable"],
        serde_json::json!(true),
        "`assetProtocol` phải bật"
    );

    let scope: Vec<&str> = ap["scope"]
        .as_array()
        .expect("`assetProtocol.scope` phải là mảng")
        .iter()
        .map(|v| v.as_str().expect("mỗi mục scope là chuỗi"))
        .collect();

    assert_eq!(
        scope,
        vec!["$RESOURCE/fonts/**"],
        "AD-23 (Story 1.9 Task 10): đúng MỘT mục — webview không bao giờ đọc tệp từ \
         điển, `$RESOURCE/dict/**` là quyền thừa đã gỡ"
    );
}

#[test]
fn asset_protocol_scope_never_contains_appdata() {
    // Nửa `$APPDATA/**` của AD-23 là phạm vi của mã Rust và nghiệm thu bằng VẮNG MẶT
    // bề mặt IPC. Đưa nó vào đây là phơi `global.db` / `library-index.db` ra webview.
    let conf = read_json("tauri.conf.json");
    let ap = conf["app"]["security"]["assetProtocol"].to_string();
    assert!(
        !ap.contains("$APPDATA"),
        "`$APPDATA` không bao giờ được vào `assetProtocol.scope` (AD-1, AD-11, AD-23)"
    );
}

#[test]
fn main_capability_grants_the_minimum_and_no_plugin_permission() {
    let cap = read_json("capabilities/main.json");

    let windows: Vec<&str> = cap["windows"]
        .as_array()
        .expect("`windows` phải là mảng")
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(windows, vec!["main"], "AD-24: một cửa sổ OS, label `main`");

    let perms: Vec<&str> = cap["permissions"]
        .as_array()
        .expect("`permissions` phải là mảng")
        .iter()
        .map(|v| v.as_str().expect("quyền dạng chuỗi, không dạng object"))
        .collect();
    assert_eq!(
        perms,
        vec![
            "core:path:default",
            "core:event:default",
            "core:resources:default",
            "core:window:allow-start-dragging",
            "core:window:allow-internal-toggle-maximize"
        ],
        "Tối thiểu THẬT, năm quyền: path (resolveResource) · event (emit/Channel, AD-22) · \
         resources (dọn resource table) · hai quyền `core:window` cho `drag.js` của Tauri, \
         vùng kéo thanh tiêu đề macOS (AD-58): start-dragging (kéo) và \
         internal-toggle-maximize (bấm đúp).\n\
         Đừng quay lại `core:default`: nó là một BUNDLE kéo theo cả \
         `core:window:default`, `core:webview:default`, `core:menu:default`, \
         `core:tray:default`, `core:app:default` — dự án này dựng cả một script để cấm \
         `tauri-plugin-fs` vì bề mặt IPC, mở sẵn nhóm kia là tự mâu thuẫn.\n\
         Mọi quyền `<plugin>:…` ở đây là một bề mặt IPC mới — phải là một AD mới trước đã"
    );
}

#[test]
fn main_window_block_matches_ad_58() {
    let conf = read_json("tauri.conf.json");
    let windows = conf["app"]["windows"]
        .as_array()
        .expect("`app.windows` phải là mảng");
    assert_eq!(windows.len(), 1, "AD-24: đúng một cửa sổ");
    let main = &windows[0];
    assert_eq!(main["label"], "main", "AD-24: label `main`");
    assert_eq!(main["title"], "Thôi Xao", "tiêu đề cửa sổ là tên hiển thị");
    assert_ne!(
        main["decorations"],
        serde_json::json!(false),
        "AD-58 Rule 1: giữ `decorations`, ba nút cửa sổ là của hệ điều hành"
    );
    assert_eq!(
        main["titleBarStyle"], "Overlay",
        "AD-58 Rule 1: `titleBarStyle` phải là `Overlay`"
    );
    assert_eq!(
        main["hiddenTitle"],
        serde_json::json!(true),
        "AD-58 Rule 1: `hiddenTitle` phải là `true`"
    );
    assert!(
        main["trafficLightPosition"].is_object(),
        "AD-58 Rule 1: `trafficLightPosition` phải có mặt"
    );
    assert!(
        main.get("acceptFirstMouse")
            .is_none_or(|v| v == &serde_json::json!(false)),
        "AD-58 Rule 7: `acceptFirstMouse` vắng hoặc `false`"
    );
}

#[test]
fn capabilities_directory_holds_exactly_the_one_reviewed_file() {
    // Tauri nạp MỌI tệp trong `capabilities/`. Test trên chỉ đọc `main.json`, nên thêm
    // một `extra.json` với `"permissions": ["fs:default"]` là cấp một bề mặt IPC mới
    // mà không test nào đỏ — đúng loại hỏng im lặng mà cả tệp này tồn tại để chặn.
    //
    // 🔴 Bản trước bịt lỗ đó **chưa kín**, theo đúng hai cách:
    //   1. `.filter(|n| n.ends_with(".json"))` — Tauri nhận **ba** phần mở rộng.
    //      `tauri-utils/src/acl/build.rs`: `CAPABILITY_FILE_EXTENSIONS = ["json","json5","toml"]`.
    //      Nên `capabilities/extra.toml` được nạp thật mà test vẫn xanh.
    //   2. `fs::read_dir` **không đệ quy**, còn Tauri nạp bằng glob `"{capabilities}/**/*"`.
    //      Nên `capabilities/sub/extra.json` cũng lọt.
    // Nay: liệt kê **mọi** tệp, **mọi** phần mở rộng, **đệ quy**.
    let dir = manifest_dir().join("capabilities");
    let mut files = Vec::new();
    collect_files_recursively(&dir, &dir, &mut files);
    files.sort();

    assert_eq!(
        files,
        vec!["main.json".to_owned()],
        "Mọi tệp trong `capabilities/` đều được Tauri nạp — MỌI phần mở rộng \
         (`.json`, `.json5`, `.toml`) và MỌI thư mục con (glob của Tauri là `**/*`). \
         Thêm tệp thứ hai là mở một bề mặt IPC mới — cập nhật \
         `main_capability_grants_the_minimum_and_no_plugin_permission` CÙNG LÚC, \
         đừng chỉ thêm tệp"
    );
}

/// Liệt kê mọi tệp dưới `dir`, đường dẫn tương đối so với `base`, dùng `/` trên mọi
/// nền tảng để thông báo lỗi đọc giống nhau ở macOS và Windows (NFR14).
fn collect_files_recursively(base: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("đọc mục trong capabilities/").path();
        if path.is_dir() {
            collect_files_recursively(base, &path, out);
        } else {
            let rel = path.strip_prefix(base).unwrap_or(&path);
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn macos_bundle_shows_the_display_name_while_its_files_keep_the_ascii_product_name() {
    let conf = read_json("tauri.conf.json");
    let display = thoixao_lib::core::DISPLAY_NAME;
    assert_eq!(conf["app"]["windows"][0]["title"], display);

    // Finder shows the localized name only when the base CFBundleDisplayName (productName)
    // equals the .app file name and LSHasLocalizedDisplayName is set.
    let mac = &conf["bundle"]["macOS"];
    let plist_path = mac["infoPlist"].as_str().expect("bundle.macOS.infoPlist");
    let plist: String = fs::read_to_string(manifest_dir().join(plist_path))
        .expect("read macOS Info.plist")
        .split_whitespace()
        .collect();
    assert!(
        plist.contains("<key>LSHasLocalizedDisplayName</key><true/>"),
        "thiếu LSHasLocalizedDisplayName: Finder, Dock, Launchpad hiện `ThoiXao` thay vì `{display}`"
    );

    let strings_src = mac["files"]["Resources/en.lproj/InfoPlist.strings"]
        .as_str()
        .expect("bundle.macOS.files phải chép en.lproj/InfoPlist.strings vào Resources");
    let strings =
        fs::read_to_string(manifest_dir().join(strings_src)).expect("read InfoPlist.strings");
    for key in ["CFBundleDisplayName", "CFBundleName"] {
        assert!(
            strings.contains(&format!("\"{key}\" = \"{display}\";")),
            "InfoPlist.strings phải khai {key} = {display}"
        );
    }
}

// ── AC1 / AC6 — những thứ sai một lần là sai ở 300 chỗ ──────────────────────────

#[test]
fn identifier_and_product_name_are_the_committed_ones() {
    let conf = read_json("tauri.conf.json");

    assert_eq!(
        conf["identifier"], "com.ztavi.thoixao",
        "identifier mặc định kiểu `com.tauri.dev` bị Tauri từ chối build"
    );
    assert!(
        !conf["identifier"].as_str().unwrap().ends_with(".app"),
        "identifier kết thúc bằng `.app` đụng phần mở rộng bundle của macOS"
    );
    assert_eq!(
        conf["productName"], "ThoiXao",
        "productName đặt tên tệp và thư mục (`.app`, `.dmg`, ổ đĩa của `.dmg`, `.msi`, lối tắt \
         Windows) nên không dấu, không dấu cách; tên hiển thị `Thôi Xao` nằm ở \
         `core::DISPLAY_NAME`, tiêu đề cửa sổ và `macos/en.lproj/InfoPlist.strings`.\n\
         ⚠️ Nó KHÔNG quyết định tên tiến trình: tên tiến trình lấy từ `package.name` của \
         Cargo, tức `thoixao` chữ thường (đã đo 2026-08-03 — binary thật là \
         `target/release/thoixao`). Công thức quan sát mạng của AC5 phải là \
         `pgrep -x thoixao`, KHÔNG phải `pgrep -n ThoiXao` (trả rỗng)"
    );
}

#[test]
fn the_renamed_identities_are_pinned_and_the_upgrade_code_is_kept() {
    let conf = read_json("tauri.conf.json");
    assert_eq!(
        conf["bundle"]["publisher"], "ztavi",
        "khoá registry MSI theo publisher (AD-73)"
    );
    assert_eq!(
        conf["bundle"]["windows"]["wix"]["upgradeCode"], "4623100b-41a7-5b8e-95fa-6db406038c3e",
        "đổi upgradeCode làm MSI mới cài song song với bản cũ thay vì nâng cấp"
    );

    let code_lines = |text: String| {
        text.lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let cargo = fs::read_to_string(manifest_dir().join("Cargo.toml")).expect("đọc Cargo.toml");
    assert!(
        cargo.contains("name = \"thoixao\""),
        "tên gói phải là `thoixao`"
    );

    let keychain = code_lines(
        fs::read_to_string(manifest_dir().join("src/core/aiconfig/keychain.rs"))
            .expect("đọc keychain.rs"),
    );
    assert!(keychain.contains("const KEYCHAIN_SERVICE: &str = \"com.ztavi.thoixao\";"));
    assert!(
        keychain.contains("const LEGACY_KEYCHAIN_SERVICE: &str = \"com.auratranslate.desktop\";")
    );

    let project = code_lines(
        fs::read_to_string(manifest_dir().join("src/commands/project/mod.rs"))
            .expect("đọc project/mod.rs"),
    );
    assert!(project.contains("const DOCUMENTS_SUBFOLDER: &str = \"ThoiXao\";"));
}

#[test]
fn build_block_points_at_the_real_frontend() {
    // Bốn trường này sai một cái là `tauri dev` treo hoặc `tauri build` đóng gói một
    // thư mục rỗng — và bản rỗng vẫn build THÀNH CÔNG. Hỏng im lặng.
    let conf = read_json("tauri.conf.json");
    let build = &conf["build"];
    assert_eq!(build["beforeDevCommand"], "npm run dev");
    assert_eq!(build["beforeBuildCommand"], "npm run build");
    assert_eq!(build["devUrl"], "http://localhost:1420");
    assert_eq!(build["frontendDist"], "../dist");
}

// ── Story 1.3 · AC6 — lớp phủ đo dung lượng font ────────────────────────────────

/// `tauri.nofonts.conf.json` là NỬA KIA của phép trừ đo bộ font trong `.msi`/`.dmg`.
/// CI dựng hai bản từ CÙNG một khâu biên dịch: bản thường (có font) và bản
/// `--config src-tauri/tauri.nofonts.conf.json` (không font); hiệu là dung lượng font.
///
/// 🔴 **Vì sao test này tồn tại: `{}` và `null` khác nhau, và `{}` hỏng IM LẶNG.**
/// Tauri merge cấu hình theo **JSON Merge Patch (RFC 7396)** — `json_patch::merge`,
/// gọi từ `tauri-utils-2.9.3/src/config/parse.rs:7,185`. Đọc `json-patch-3.0.1/src/lib.rs:661-681`:
/// hàm duyệt **từng khoá của patch**; khoá có giá trị `null` thì `map.remove(key)`,
/// còn lại thì merge đệ quy. Patch là object **rỗng** ⇒ vòng lặp chạy **0 lần** ⇒ tài
/// liệu **không đổi**.
///
/// ⇒ Với `{ "bundle": { "resources": {} } }` thì bản "không font" **vẫn có font**, hai
/// số bằng nhau, chênh lệch **0 MiB**, và **không lỗi nào được ném** — CI xanh với một
/// con số vô nghĩa. §Công thức đo trên Windows của báo cáo mũi thăm dò viết đúng chữ
/// `{}` đó; đây là chỗ sửa nó lại, và chỗ khoá nó lại.
///
/// ⚠️ Tên tệp là `tauri.nofonts.conf.json`, KHÔNG phải `tauri.windows.conf.json`: Tauri
/// tự merge `tauri.<platform>.conf.json` vào **mọi** lượt build, và
/// `no_dev_csp_and_no_platform_config_overrides` ở trên cấm đúng điều đó.
#[test]
fn nofonts_overlay_drops_resources_with_an_explicit_null() {
    let path = manifest_dir().join("tauri.nofonts.conf.json");
    assert!(
        path.exists(),
        "thiếu {} — không có nó thì AC6 của Story 1.3 không có nửa kia của phép trừ",
        path.display()
    );

    let conf = read_json("tauri.nofonts.conf.json");

    let root = conf
        .as_object()
        .expect("`tauri.nofonts.conf.json` phải là một object JSON");
    let keys: Vec<&str> = root.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        vec!["bundle"],
        "Lớp phủ này chỉ được làm ĐÚNG MỘT việc: gỡ `bundle.resources`. Mọi khoá thêm \
         vào đây đều lặng lẽ đổi bản build đang được đem đi trừ, và phép đo font hết \
         nghĩa. Thấy: {keys:?}"
    );

    let bundle = root["bundle"].as_object().expect("`bundle` phải là object");
    let bundle_keys: Vec<&str> = bundle.keys().map(String::as_str).collect();
    assert_eq!(
        bundle_keys,
        vec!["resources"],
        "cùng lý do như trên — đúng một khoá. Thấy: {bundle_keys:?}"
    );

    // Điểm mấu chốt. `conf["bundle"]["resources"]` cũng trả `Null` khi khoá VẮNG MẶT,
    // nên phải hỏi qua `get()`: khoá phải CÓ MẶT và giá trị phải là `null` tường minh.
    let resources = bundle
        .get("resources")
        .expect("`bundle.resources` phải CÓ MẶT — vắng mặt là một no-op y hệt `{}`");
    assert!(
        resources.is_null(),
        "`bundle.resources` phải là `null` tường minh, không phải `{resources}`.\n\
         RFC 7396: chỉ `null` mới XOÁ khoá. `{{}}` duyệt 0 khoá và không đổi gì — bản \
         'không font' vẫn có font, chênh lệch bằng 0, CI xanh, phép đo vô nghĩa.\n\
         Đọc doc-comment của test này trước khi sửa."
    );
}

/// Mọi `--config` mà một workflow được phép truyền. `$bootstrapCfg` là tệp tạm do chính
/// `ci.yml` ghi ra lúc đo `.msi`.
const ALLOWED_CONFIG_OVERLAYS: [&str; 3] = [
    "src-tauri/tauri.nofonts.conf.json",
    "src-tauri/tauri.release.conf.json",
    "$bootstrapCfg",
];

const RELEASE_OVERLAY: &str = "src-tauri/tauri.release.conf.json";

fn repo_root() -> PathBuf {
    manifest_dir()
        .parent()
        .expect("src-tauri has a parent directory")
        .to_path_buf()
}

fn workflow_files() -> Vec<PathBuf> {
    let dir = repo_root().join(".github").join("workflows");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|e| e.expect("directory entry").path())
        .filter(|p| matches!(p.extension().and_then(|x| x.to_str()), Some("yml" | "yaml")))
        .collect();
    files.sort();
    files
}

/// Dòng không phải comment; `#` đầu dòng là comment YAML.
fn code_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect()
}

/// Giá trị đứng sau mỗi `--config` trên một dòng, chấp nhận cả `--config x` lẫn
/// `'--config', 'x'`.
fn config_arguments(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("--config") {
        rest = &rest[at + "--config".len()..];
        let value: String = rest
            .trim_start_matches(|c: char| c == '\'' || c == '"' || c == ',' || c.is_whitespace())
            .chars()
            .take_while(|c| !c.is_whitespace() && !matches!(c, '\'' | '"' | ',' | ')'))
            .collect();
        out.push(value);
    }
    out
}

fn manifest_dict_file_names() -> Vec<String> {
    let path = repo_root().join("dict-manifest.toml");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    raw.lines()
        .filter_map(|l| l.trim().strip_prefix("url"))
        .map(|rest| {
            let url = rest
                .split('"')
                .nth(1)
                .unwrap_or_else(|| panic!("`url` line without a quoted value: {rest}"));
            url.rsplit('/')
                .next()
                .expect("url has a last segment")
                .to_owned()
        })
        .collect()
}

fn manifest_removed_names() -> Vec<String> {
    let path = repo_root().join("dict-manifest.toml");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut in_removed = false;
    let mut names = Vec::new();
    for line in raw.lines().map(str::trim) {
        if line.starts_with('[') {
            in_removed = line == "[[removed]]";
        } else if in_removed
            && let Some(rest) = line
                .strip_prefix("name")
                .map(str::trim_start)
                .and_then(|r| r.strip_prefix('='))
            && let Some(v) = rest.split('"').nth(1)
        {
            names.push(v.to_owned());
        }
    }
    names
}

/// Từ điển chỉ vào bản cài qua lớp phủ này, và lớp phủ chỉ làm ĐÚNG việc đó.
///
/// Lớp phủ là một map nên Tauri merge nó (RFC 7396) vào `bundle.resources` của
/// `tauri.conf.json` — thêm một khoá, không đụng khoá nào khác. Glob `*.db` đặt cả bốn
/// tệp vào `dict/`; dạng mảng sẽ đặt chúng sai chỗ.
#[test]
fn release_overlay_adds_exactly_the_manifest_dictionary_files_under_dict() {
    let conf = read_json("tauri.release.conf.json");
    let root = conf.as_object().expect("overlay is a JSON object");
    assert_eq!(
        root.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["bundle"]
    );
    let bundle = root["bundle"].as_object().expect("`bundle` is an object");
    assert_eq!(
        bundle.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["createUpdaterArtifacts", "resources"],
        "lớp phủ release chỉ được thêm `bundle.resources` và `bundle.createUpdaterArtifacts` (AD-74); mọi khoá khác đổi bản đem đi phát hành"
    );
    assert_eq!(
        bundle["createUpdaterArtifacts"],
        serde_json::json!(true),
        "gói cập nhật phải được ký ở lượt dựng release (AD-74)"
    );

    let resources = bundle["resources"]
        .as_object()
        .expect("`bundle.resources` must be an object map, an array would drop the files in the wrong place");
    assert_eq!(
        resources.len(),
        1,
        "lớp phủ release có đúng một dòng nối từ điển; thấy {resources:?}"
    );
    assert_eq!(
        resources.get("resources/dict/*.db"),
        Some(&serde_json::json!("dict/")),
        "từ điển phải tới `$RESOURCE/dict/<tệp>.db` (AD-25)"
    );

    let names = manifest_dict_file_names();
    assert_eq!(
        names.first().map(String::as_str),
        Some("dict-core.db"),
        "`[base]` đứng đầu manifest và là dict-core.db"
    );
    let unique: std::collections::BTreeSet<_> = names.iter().collect();
    assert_eq!(
        unique.len(),
        names.len(),
        "tên tệp trong manifest không được trùng: {names:?}"
    );
    for removed in manifest_removed_names() {
        assert!(
            !names.contains(&format!("dict-{removed}.db")),
            "lớp `{removed}` ở [[removed]] nhưng manifest vẫn còn url của nó"
        );
    }
    assert!(names.iter().all(|n| n.ends_with(".db")));
}

#[test]
fn base_config_never_carries_the_dictionary() {
    let conf = read_json("tauri.conf.json");
    let resources = conf["bundle"]["resources"]
        .as_object()
        .expect("`bundle.resources` is an object map");
    for (source, target) in resources {
        let target = target.as_str().expect("resource targets are strings");
        assert!(
            !source.ends_with(".db")
                && !source.split(['/', '\\']).any(|part| part == "dict")
                && !target.starts_with("dict"),
            "`tauri.conf.json` mang `{source}` → `{target}`: từ điển chỉ vào qua lớp phủ release, \
             nếu không mọi build (dev, ci, e2e) phải có 373 MB"
        );
    }
}

#[test]
fn only_release_workflow_listens_to_tags_and_only_to_v_tags() {
    let mut tag_filters: Vec<(String, String)> = Vec::new();
    for path in workflow_files() {
        let raw =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        for line in code_lines(&raw) {
            let trimmed = line.trim();
            if trimmed.starts_with("tags:") || trimmed.starts_with("tags-ignore:") {
                tag_filters.push((name.clone(), trimmed.to_string()));
            }
        }
        let lines = code_lines(&raw);
        if let Some(at) = lines.iter().position(|l| l.trim() == "push:") {
            let next = lines.get(at + 1).map(|l| l.trim()).unwrap_or("");
            assert!(
                next.starts_with("branches:") || next.starts_with("tags:"),
                "`push:` trong {name} phải mang bộ lọc `branches:` hoặc `tags:` ngay dưới; push trần \
                 chạy cả trên tag `dict-*` — thấy `{next}`"
            );
        }
    }
    assert_eq!(
        tag_filters,
        vec![("release.yml".to_string(), "tags: ['v*']".to_string())],
        "chỉ release.yml được nghe tag, và chỉ `v*` (không khớp `dict-v*`, `dict-raw-v*`)"
    );
}

#[test]
fn release_workflow_passes_the_release_overlay_to_every_tauri_build() {
    let path = repo_root()
        .join(".github")
        .join("workflows")
        .join("release.yml");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let builds: Vec<&str> = code_lines(&raw)
        .into_iter()
        .filter(|l| l.contains("npx tauri build"))
        .collect();
    assert_eq!(
        builds.len(),
        2,
        "release.yml dựng một lần mỗi nền tảng (macOS .dmg, Windows .msi); thấy {builds:?}"
    );
    for line in builds {
        assert_eq!(
            config_arguments(line),
            vec![RELEASE_OVERLAY.to_owned()],
            "mọi `tauri build` trong release.yml phải truyền `--config {RELEASE_OVERLAY}` và không \
             lớp phủ nào khác: `{line}`"
        );
    }
}

#[test]
fn release_workflow_renames_both_installers_to_thoixao_before_hashing_and_upload() {
    let path = repo_root()
        .join(".github")
        .join("workflows")
        .join("release.yml");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let lines = code_lines(&raw);
    let at = |needle: &str| {
        lines
            .iter()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("release.yml thiếu dòng chứa `{needle}`"))
    };
    let hashing = at("node scripts/release-checksums.mjs");
    let upload = at("gh release create");
    for needle in [
        "mv \"${DMGS[0]}\" \"release-files/thoixao_${DMG_BASE#*_}\"",
        "mv \"${MSIS[0]}\" \"release-files/thoixao_${MSI_BASE#*_}\"",
        "DMGS=(release-files/thoixao_*.dmg)",
        "MSIS=(release-files/thoixao_*.msi)",
    ] {
        assert!(
            at(needle) < hashing && hashing < upload,
            "`{needle}` phải đứng trước `release-checksums.mjs` và `gh release create`: \
             GitHub đổi tên asset có dấu cách hoặc dấu tiếng Việt, nên tên trong \
             SHA256SUMS.txt và INSTALL.md chỉ khớp tệp tải về khi bản cài đã mang tên `thoixao_…`"
        );
    }
}

#[test]
fn every_workflow_config_overlay_is_an_allowed_one() {
    let mut seen = 0usize;
    for file in workflow_files() {
        let raw =
            fs::read_to_string(&file).unwrap_or_else(|e| panic!("read {}: {e}", file.display()));
        for line in code_lines(&raw) {
            for value in config_arguments(line) {
                seen += 1;
                assert!(
                    ALLOWED_CONFIG_OVERLAYS.contains(&value.as_str()),
                    "{}: `--config {value}` không thuộc danh sách lớp phủ được phép {ALLOWED_CONFIG_OVERLAYS:?}",
                    file.display()
                );
            }
        }
    }
    assert!(
        seen >= 4,
        "ci.yml truyền hai `--config` và release.yml hai; chỉ thấy {seen} — bộ quét đã mù"
    );
}

/// The one allowed `TAURI_CONFIG`: a debug build with the `wdio` feature, pointed at the e2e Vite
/// port so a running `tauri dev` on 1420 does not block it. It changes no shipped configuration.
const E2E_DEV_URL_BUILD: &str = r#""test:e2e": "TAURI_CONFIG='{\"build\":{\"devUrl\":\"http://localhost:1421\"}}' cargo build --locked --features wdio --manifest-path src-tauri/Cargo.toml && "#;

#[test]
fn no_workflow_or_script_sets_tauri_config() {
    let package_json = repo_root().join("package.json");
    let mut files = workflow_files();
    files.push(package_json.clone());
    files.push(repo_root().join(".githooks").join("pre-push"));
    let mut exempted = 0usize;
    for file in files {
        let raw =
            fs::read_to_string(&file).unwrap_or_else(|e| panic!("read {}: {e}", file.display()));
        for line in code_lines(&raw) {
            let rest = match line.trim_start().strip_prefix(E2E_DEV_URL_BUILD) {
                Some(rest) if file == package_json => {
                    exempted += 1;
                    rest
                }
                _ => line,
            };
            assert!(
                !rest.contains("TAURI_CONFIG"),
                "{}: `TAURI_CONFIG` merge cấu hình ngoài các lớp phủ `--config` đã canh: `{line}`",
                file.display()
            );
        }
    }
    assert_eq!(
        exempted, 1,
        "miễn trừ `test:e2e` không còn khớp dòng nào của package.json: gỡ `E2E_DEV_URL_BUILD`"
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
//  Móc chuyển hướng `$APPDATA` của bộ e2e — AD-45, Story 1.22 AC2
// ═════════════════════════════════════════════════════════════════════════════════

/// Chính sách CHUNG của hai móc e2e, kiểm ở **mọi** bộ feature.
///
/// Hàm đó cố ý KHÔNG bị `cfg` gác, đúng để ca này chạy cả trong `cargo test` mặc định mà
/// hook `pre-push` gọi. Thứ bị gác là phép **đọc** biến môi trường, không phải luật.
/// Một chính sách dùng chung cho cả `$APPDATA` lẫn thư mục gốc Library, vì hai móc khác
/// nhau ở **cái gì bị chuyển hướng**, không ở **giá trị nào hợp lệ**.
#[test]
fn the_dir_override_rejects_everything_that_is_not_an_absolute_path() {
    use std::ffi::OsStr;
    use thoixao_lib::absolute_dir_override_from_raw as parse;

    assert_eq!(parse(None), None, "không đặt biến ⇒ không chuyển hướng");

    assert_eq!(
        parse(Some(OsStr::new(""))),
        None,
        "chuỗi RỖNG là một lượt đặt hỏng. Nó phải trả None chứ không được coi là một \
         đường dẫn — nhưng cũng đừng đọc kết quả này thành 'rỗng thì an toàn': ở chỗ gọi \
         nó rơi về `$APPDATA` thật, và đó chính là lý do bộ lái phải TỰ KIỂM rằng kho \
         nằm trong thư mục tạm sau mỗi lượt chạy."
    );

    assert_eq!(
        parse(Some(OsStr::new("e2e-data"))),
        None,
        "đường dẫn TƯƠNG ĐỐI bị từ chối, không được phân giải. Nó phân giải theo thư mục \
         làm việc của tiến trình con — thứ bộ lái đặt, không thứ người viết ca test nghĩ \
         — nên nó đẻ một `global.db` ở một chỗ bất kỳ trong kho mà không ai báo."
    );

    let abs = if cfg!(windows) {
        r"C:\Temp\aura-e2e"
    } else {
        "/tmp/aura-e2e"
    };
    assert_eq!(
        parse(Some(OsStr::new(abs))),
        Some(std::path::PathBuf::from(abs)),
        "đường dẫn tuyệt đối là ca DUY NHẤT được nhận"
    );
}

/// Phép **đọc** biến môi trường chỉ tồn tại sau `all(debug_assertions, feature = "wdio")`.
///
/// 🔴 Vì sao một ca đọc MÃ NGUỒN chứ không phải một ca hành vi: hai lớp gác của AD-45 là
/// một tính chất **lúc biên dịch**, và một nhị phân test chỉ chạy được đúng một bộ feature
/// mỗi lượt — nó không tự quan sát được bộ feature kia. Đọc nguồn là cách duy nhất khẳng
/// định cả hai nhánh cùng lúc, và nó chạy ở **mọi** bộ feature.
#[test]
fn the_env_read_lives_only_behind_debug_assertions_and_the_wdio_feature() {
    const GUARD: &str = r#"#[cfg(all(debug_assertions, feature = "wdio"))]"#;

    // 🔴 Danh sách này phải mọc theo MỌI móc e2e mới. Một móc thứ ba không có tên ở đây là
    // một đường ghi vào dữ liệu thật của người chạy mà không bất biến nào canh — đúng cách
    // bề mặt THỨ HAI (thư mục gốc Library) đã lọt qua AC2 và chỉ lộ ra ở lượt đọc mã của C2.
    const ENV_NAMES: [&str; 3] = [
        "THOIXAO_E2E_DATA_DIR",
        "THOIXAO_E2E_LIBRARY_ROOT",
        "THOIXAO_E2E_PICK_FILE",
    ];

    let path = manifest_dir().join("src/lib.rs");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

    for name in ENV_NAMES {
        // Tên biến xuất hiện ĐÚNG MỘT LẦN trong toàn bộ mã sản phẩm. Hai chỗ khai cùng một
        // tên là hai chỗ có thể trôi khỏi nhau, và chỗ trôi sẽ ghi vào dữ liệu thật.
        //
        // ⚠️ `_DATA_DIR` là tiền tố của chính nó chứ không của tên kia, và hai tên không
        // chứa nhau, nên phép đếm chuỗi con ở đây không chồng lấn. Thêm một móc tên
        // `THOIXAO_E2E_DATA_DIR_2` sẽ làm phép đếm này sai — đừng đặt tên như vậy.
        let occurrences = src.matches(name).count();
        assert_eq!(
            occurrences, 1,
            "`{name}` phải xuất hiện đúng MỘT lần trong `src/lib.rs`, thấy {occurrences}."
        );
    }

    // Mỗi lần **dùng** hằng đó trong MÃ phải đứng sau một dòng gác
    // `all(debug_assertions, wdio)`.
    //
    // ⚠️ Giới hạn ghi thẳng: dòng chú thích bị bỏ qua. Doc-comment của `AD-45` và của
    // `data_dir_override` nhắc tên hằng bằng văn xuôi, và một ca bắt cả văn xuôi sẽ đỏ vì
    // một câu giải thích — tức nó dạy người đọc rằng cách cho xanh là **xoá lời giải
    // thích**. Bộ lọc dưới đây thô (`//` ở đầu dòng đã trim); nó bỏ sót một lời gọi nhét
    // sau `/* … */` trên cùng dòng, và đó là một hình dạng mã không tồn tại trong tệp này.
    let lines: Vec<&str> = src.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if !line.contains("E2E_DATA_DIR_ENV")
            && !line.contains("E2E_LIBRARY_ROOT_ENV")
            && !line.contains("E2E_PICK_FILE_ENV")
            && !line.contains("E2E_UPDATE_ENDPOINT_ENV")
        {
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") || trimmed.starts_with('*') {
            continue;
        }
        let window_start = i.saturating_sub(40);
        let guarded = lines[window_start..i]
            .iter()
            .any(|earlier| earlier.trim() == GUARD);
        assert!(
            guarded,
            "dòng {} nhắc một hằng móc e2e mà không có `{GUARD}` ở trên trong 40 dòng \
             gần nhất:\n  {}\n\n\
             AD-45 đòi HAI lớp gác và cần cả hai. Bỏ `feature = \"wdio\"` để lại một \
             biến môi trường đọc được trong MỌI bản debug — tức mọi lượt `tauri dev` của \
             người khác — và một biến như vậy chuyển hướng kho dữ liệu mà không ai bấm \
             gì. Nếu bạn tới đây để nới nó: đừng, hãy hỏi trước.",
            i + 1,
            line.trim()
        );
    }
}

/// Story 6.18 (task 2, Quyết định 5) — `nfr-bench` không được lọt vào `default`, và command
/// bàn đo chỉ được đăng ký sau đúng một dòng gác `#[cfg(feature = "nfr-bench")]`.
///
/// 🔴 Không gate nào canh vế này trước hôm nay: `[features]` của `Cargo.toml` KHÔNG khai
/// `default = [...]` (AGENTS.md, `src-tauri/AGENTS.md`), nên hôm nay ca này xanh chỉ vì
/// KHÔNG AI đã thêm feature vào một mảng `default` chưa tồn tại — im lặng, không có gì
/// cưỡng chế nó ở lại như vậy.
///
/// ⚠️ Đo tay 2026-09-14: gỡ `#[cfg(feature = "nfr-bench")]` khỏi CHÍNH dòng đăng ký trong
/// `generate_handler!` (giữ nguyên dòng gác trên `mod nfr_bench` ở trên) làm `cargo test
/// --locked` (bộ feature rỗng) ĐỎ ngay ở bước biên dịch (`E0433: cannot find module
/// nfr_bench`), vì `mod nfr_bench` chính nó cũng đứng sau `cfg` riêng. Đó vẫn là một lượt
/// ĐỎ hợp lệ cho AC — `cargo test --locked --test config_invariants` thoát khác 0 — nhưng
/// nó đỏ ở LỖI BIÊN DỊCH của CẢ CRATE, không ở một assertion đọc được. Ca dưới đây bắt
/// đúng lỗ hổng THẬT SỰ im lặng: ai đó thêm `nfr-bench` vào `default` (khiến `mod
/// nfr_bench` biên dịch được dưới bộ feature mặc định) RỒI gỡ dòng gác trên chính lời gọi
/// đăng ký — tổ hợp đó biên dịch sạch và phơi command ra bảng lệnh IPC thật; chỉ đọc mã
/// mới bắt được nó.
#[test]
fn nfr_bench_is_absent_from_default_and_its_command_is_cfg_gated() {
    let cargo_path = manifest_dir().join("Cargo.toml");
    let cargo = fs::read_to_string(&cargo_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", cargo_path.display()));

    // Vế 1 — `default = [...]` (nếu một ngày có ai thêm nó vào `[features]`) không được
    // liệt `nfr-bench`. Quét khối từ dòng bắt đầu bằng `default = [` tới dòng đóng `]`, bỏ
    // dòng chú thích, để một mô tả bằng văn xuôi nhắc tên feature không tự đỏ oan.
    let mut in_default_array = false;
    let mut default_block = String::new();
    for line in cargo.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        if !in_default_array {
            if trimmed.starts_with("default") && trimmed.contains('[') {
                in_default_array = true;
                default_block.push_str(trimmed);
                default_block.push('\n');
                if trimmed.contains(']') {
                    in_default_array = false;
                }
            }
            continue;
        }
        default_block.push_str(trimmed);
        default_block.push('\n');
        if trimmed.contains(']') {
            in_default_array = false;
        }
    }
    assert!(
        !default_block.contains("nfr-bench"),
        "`Cargo.toml` liệt `nfr-bench` vào một mảng `default` -- bản phát hành thường sẽ \
         mang command bàn đo. Giới hạn Ice ký 2026-09-02 (giữ nguyên qua Story 6.18 Quyết \
         định 5): feature này KHÔNG được nằm trong `default`.\n{default_block}"
    );

    // Vế 2 — dòng đăng ký command trong `generate_handler!` phải có ĐÚNG một dòng gác
    // `#[cfg(feature = "nfr-bench")]` ngay bên trên nó (bỏ dòng chú thích ở giữa).
    let lib_path = manifest_dir().join("src/lib.rs");
    let lib_src = fs::read_to_string(&lib_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", lib_path.display()));
    const REGISTRATION: &str = "nfr_bench::nfr_bench_mark_and_wait_phase,";
    const GUARD: &str = r#"#[cfg(feature = "nfr-bench")]"#;
    let lines: Vec<&str> = lib_src.lines().collect();
    let registration_line = lines
        .iter()
        .position(|line| line.trim() == REGISTRATION)
        .unwrap_or_else(|| {
            panic!(
                "`src/lib.rs` không còn dòng đăng ký `{REGISTRATION}` trong \
                 `generate_handler!` -- cập nhật `REGISTRATION` cho khớp hình dạng mới \
                 CÙNG LƯỢT, không xoá ca này."
            )
        });
    let nearest_substantive_line_above = lines[..registration_line]
        .iter()
        .rev()
        .map(|earlier| earlier.trim())
        .find(|t| !t.is_empty() && !t.starts_with("//"));
    let guarded = nearest_substantive_line_above == Some(GUARD);
    assert!(
        guarded,
        "dòng đăng ký `{REGISTRATION}` trong `generate_handler!` không có `{GUARD}` ngay \
         trên nó -- bản mặc định (feature rỗng) sẽ phơi command bàn đo ra bảng lệnh IPC \
         thật. Đây là lớp gác THỨ HAI, độc lập với `default` không mang feature: một dòng \
         `cfg` bị xoá tay không đổi gì ở vế 1 phía trên."
    );
}

/// The bench probe commands are registered only under the `nfr-bench`
/// guard, and live inside the `mod nfr_bench` that is itself gated.
#[test]
fn the_bench_probe_commands_are_cfg_gated_and_live_inside_the_bench_module() {
    const GUARD: &str = r#"#[cfg(feature = "nfr-bench")]"#;
    const REGISTRATIONS: [&str; 2] = [
        "nfr_bench::nfr_bench_e7_put_marker,",
        "nfr_bench::nfr_bench_e7_start,",
    ];
    let lib_path = manifest_dir().join("src/lib.rs");
    let lib_src = fs::read_to_string(&lib_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", lib_path.display()));
    let lines: Vec<&str> = lib_src.lines().collect();
    for registration in REGISTRATIONS {
        let at = lines
            .iter()
            .position(|line| line.trim() == registration)
            .unwrap_or_else(|| panic!("`src/lib.rs` no longer registers `{registration}`"));
        let above = lines[..at]
            .iter()
            .rev()
            .map(|l| l.trim())
            .find(|t| !t.is_empty() && !t.starts_with("//"));
        assert_eq!(
            above,
            Some(GUARD),
            "`{registration}` is not directly under `{GUARD}`: a default build would expose it"
        );
    }

    let module_start = lines
        .iter()
        .position(|line| line.trim() == "mod nfr_bench {")
        .expect("`mod nfr_bench {` not found in src/lib.rs");
    assert_eq!(
        lines[..module_start]
            .iter()
            .rev()
            .map(|l| l.trim())
            .find(|t| !t.is_empty() && !t.starts_with("//")),
        Some(GUARD),
        "`mod nfr_bench` lost its cfg guard"
    );
    let module_end = lines
        .iter()
        .enumerate()
        .skip(module_start)
        .find(|(_, line)| **line == "}")
        .map(|(i, _)| i)
        .expect("end of `mod nfr_bench` not found");
    for name in [
        "fn nfr_bench_e7_put_marker",
        "fn nfr_bench_e7_start",
        "OpenWorkState",
    ] {
        let inside = lines[module_start..module_end]
            .iter()
            .any(|l| l.contains(name));
        assert!(
            inside,
            "`{name}` is not inside `mod nfr_bench` of src/lib.rs"
        );
        let outside = lines[..module_start]
            .iter()
            .chain(lines[module_end..].iter())
            .any(|l| {
                let t = l.trim();
                !t.starts_with("//") && t.contains(name) && !t.contains("nfr_bench::")
            });
        assert!(
            name == "OpenWorkState" || !outside,
            "`{name}` also appears outside `mod nfr_bench` of src/lib.rs"
        );
    }
}

/// The dummy API key exists only in the `nfr-bench` build of
/// `keychain::read`; the default `read` is the real keychain call and carries the negated guard.
#[test]
fn the_dummy_api_key_stub_is_cfg_gated_and_the_default_read_is_the_real_keychain_call() {
    let path = manifest_dir().join("src/core/aiconfig/keychain.rs");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let lines: Vec<&str> = src.lines().collect();
    const SIGNATURE: &str =
        "pub(crate) fn read() -> Result<Option<ApiKeySecret>, KeychainUnavailable> {";
    let defs: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.trim() == SIGNATURE)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        defs.len(),
        2,
        "`keychain::read` must have exactly two cfg-selected definitions"
    );
    let guard_of = |at: usize| -> &str {
        lines[..at]
            .iter()
            .rev()
            .map(|l| l.trim())
            .find(|t| !t.is_empty() && !t.starts_with("///") && !t.starts_with("//"))
            .unwrap_or("")
    };
    assert_eq!(
        guard_of(defs[0]),
        r#"#[cfg(feature = "nfr-bench")]"#,
        "stub definition lost its guard"
    );
    assert_eq!(
        guard_of(defs[1]),
        r#"#[cfg(not(feature = "nfr-bench"))]"#,
        "real definition lost its negated guard"
    );

    let stub_body: String = lines[defs[0]..defs[1]].join("\n");
    assert!(
        stub_body.contains("ApiKeySecret::new("),
        "stub must return a dummy key"
    );
    assert!(
        !stub_body.contains("entry()"),
        "stub must never touch the OS keychain"
    );
    let real_source = lines[defs[1]..].join("\n");
    let real_body = boundary_scan::code_lines(&real_source)
        .map(|(_, line)| line)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        real_body.contains("read_account(KeyAccount::Main)"),
        "default read must select the main account"
    );
    assert!(
        real_body.contains("match entry(account)?.get_password()"),
        "account accessor must read the real keychain"
    );
    assert!(
        !real_body.contains("dummy"),
        "default `read` must not carry the dummy key"
    );
    assert_eq!(
        src.matches("dummy-api-key").count(),
        1,
        "the dummy key literal must appear exactly once"
    );
}

/// Bộ lái e2e và mã Rust phải khai **cùng một** tên biến.
///
/// 🔴 Đây là ca đắt nhất của nhóm này, vì chỗ trôi hỏng **IM LẶNG và theo hướng tệ nhất**:
/// đổi tên ở Rust mà quên `wdio.conf.mjs` thì móc chuyển hướng ngừng có tác dụng, bộ e2e
/// quay lại ghi thẳng vào `global.db` THẬT của người chạy, và **mọi ca vẫn xanh** — vì
/// một kho thật cũng là một kho mở được. Không có ca này thì lượt hồi quy đó không có
/// một cổng nào chặn.
#[test]
fn the_e2e_runner_and_the_rust_side_name_the_same_variables() {
    const ENV_NAMES: [&str; 3] = [
        "THOIXAO_E2E_DATA_DIR",
        "THOIXAO_E2E_LIBRARY_ROOT",
        "THOIXAO_E2E_UPDATE_ENDPOINT",
    ];

    let path = manifest_dir().join("..").join("e2e").join("wdio.conf.mjs");
    let conf = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

    for name in ENV_NAMES {
        assert!(
            conf.contains(name),
            "`e2e/wdio.conf.mjs` không nhắc `{name}`.\n\n\
             Nếu vừa đổi tên biến ở `src/lib.rs`, đổi luôn ở đó. Bỏ qua ca này nghĩa là bộ \
             e2e ghi vào dữ liệu THẬT của người chạy trong khi mọi ca vẫn xanh — `global.db` \
             với biến thứ nhất, `~/Documents/ThoiXao/` với biến thứ hai."
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────────
// Story 3.10b (AD-48) — hộp thoại chọn tệp gọi TỪ RUST
// ─────────────────────────────────────────────────────────────────────────────────

/// Mọi tệp `.rs` dưới `src-tauri/src/**`, đường dẫn tuyệt đối.
fn all_src_rust_files() -> Vec<PathBuf> {
    let root = manifest_dir().join("src");
    boundary_scan::rust_sources(&root)
        .into_iter()
        .map(|(rel, _)| root.join(rel))
        .collect()
}

/// 🔴 **`tauri_plugin_dialog::init()` PHẢI được đăng ký, và `tauri_plugin_fs::init()` PHẢI
/// vắng mặt — trong CÙNG một phép kiểm**, vì đây là đúng cặp mệnh đề AD-48 §Rule ③ đặt
/// ra: hộp thoại chọn tệp gọi từ Rust cần plugin dialog `init()` (thiếu ⇒ `DialogExt::
/// dialog()` panic ⇒ `panic = "abort"` giết cả tiến trình), nhưng plugin `fs` bắc cầu theo
/// nó **không được** `init()` (có mặt trong cây phụ thuộc khác hẳn có mặt trên bề mặt IPC —
/// `scripts/check-deps.mjs` Kiểm 1 canh vế cây, ca này canh vế mã nguồn).
///
/// ⚠️ Không đọc `Cargo.lock`/`cargo tree` — hai thứ đó nói crate có mặt trong CÂY, không
/// nói gì về việc `init()` có được GỌI hay không. Chỉ `grep` trên chính mã nguồn mới trả
/// lời đúng câu hỏi này.
#[test]
fn the_dialog_plugin_is_registered_and_the_fs_plugin_is_never_initialized() {
    let files = all_src_rust_files();
    boundary_scan::assert_population_floor(
        RS_FLOOR_FOR_DIALOG_CHECK,
        files.len(),
        "RS_FLOOR_FOR_DIALOG_CHECK",
        "tệp .rs dưới src-tauri/src/**",
    );

    let mut dialog_init_registered = false;
    let mut fs_init_sites: Vec<String> = Vec::new();

    for file in &files {
        let text =
            fs::read_to_string(file).unwrap_or_else(|e| panic!("doc {}: {e}", file.display()));
        for (i, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim_start();
            if line.starts_with("//") {
                continue; // Cùng luật `glossary_boundary.rs::code_lines` — bỏ dòng CHÚ THÍCH thuần.
            }
            if line.contains("tauri_plugin_dialog::init()") {
                dialog_init_registered = true;
            }
            if line.contains("tauri_plugin_fs::init") {
                fs_init_sites.push(format!("{}:{}", file.display(), i + 1));
            }
        }
    }

    assert!(
        dialog_init_registered,
        "khong tim thay `.plugin(tauri_plugin_dialog::init())` o bat ky dau trong \
         src-tauri/src/** -- thieu no thi `DialogExt::dialog()` panic ngay lot goi dau \
         tien (goi thang `state::<Dialog<R>>()`, khong `try_state`), va `panic = \"abort\"` \
         giet ca tien trinh. Xem `lib.rs`."
    );
    assert!(
        fs_init_sites.is_empty(),
        "`tauri_plugin_fs::init` xuat hien o: {fs_init_sites:?} -- AD-48 §Rule ③ cam TUYET \
         DOI: crate fs co mat trong cay phu thuoc (bac cau qua tauri-plugin-dialog) nhung \
         KHONG duoc goi `init()` o bat ky dau. Goi no se phoi mot be mat IPC moi (lenh \
         `fs:*`) ma khong mot dong ACL nao trong `capabilities/main.json` khai bao."
    );
}

/// Sàn quần thể RIÊNG cho ca trên, trên `src-tauri/src/**` — cùng khuôn `RS_FLOOR` của
/// `glossary_boundary.rs`.
const RS_FLOOR_FOR_DIALOG_CHECK: usize = 144;

/// 🔴 **P1 (vòng rà ba lớp 2026-08-25) — `MutexGuard` của `OpenWorkState` KHÔNG được sống
/// xuyên qua `blocking_save_file()`/`blocking_pick_file()`.** Hộp thoại hệ điều hành có
/// thể mở NHIỀU PHÚT; giữ khoá đó suốt lượt chờ chặn MỌI lệnh khác cần `OpenWorkState`,
/// gồm cả đường flush AD-35 (trần cứng 5s, KHÔNG reset bởi phím gõ).
///
/// Kiểm CẤU TRÚC trên chính mã nguồn (không có cửa sổ Tauri thật trong `cargo test` để đo
/// hành vi lúc chạy): trong thân MỖI hàm `wire::glossary_export_tier`/`wire::
/// glossary_open_import_preview`, dòng khoá `OpenWorkState` (`work_state.lock()` gán vào
/// `guard`) phải đứng SAU dòng gọi `blocking_save_file()`/`blocking_pick_file()` tương
/// ứng — không đứng trước. `work_tier_is_open()` (khoá-đọc-nhả trong một biểu thức, gọi
/// TRƯỚC dialog) không tính, vì nó không để một `MutexGuard` nào sống ra khỏi chính nó.
#[test]
fn the_open_work_mutex_guard_in_the_dialog_wires_is_acquired_after_the_blocking_call_not_before() {
    let path = manifest_dir().join("src/commands/glossary.rs");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

    let cases: [(&str, &str, &str); 2] = [
        (
            "glossary_export_tier",
            "pub fn glossary_export_tier(\n        app: tauri::AppHandle,",
            ".blocking_save_file()",
        ),
        (
            "glossary_open_import_preview",
            "pub fn glossary_open_import_preview(\n        app: tauri::AppHandle,",
            ".blocking_pick_file()",
        ),
    ];

    for (name, fn_start_marker, dialog_call) in cases {
        let fn_start = text.find(fn_start_marker).unwrap_or_else(|| {
            panic!(
                "khong tim thay chu ky ham `{name}` (`{fn_start_marker}`) trong commands/glossary.rs \
                 -- chu ky da doi? cap nhat marker cua ca test nay CUNG LUOT."
            )
        });
        // Than ham ket thuc o dau ham TIEP THEO (hoac cuoi tep) -- ca hai ham deu la
        // #[tauri::command] lien tiep trong `pub mod wire`, nen cat toi dau dong trong
        // `#[tauri::command]` KE TIEP sau diem bat dau la du de chua tron than ham nay.
        let after_start = &text[fn_start + fn_start_marker.len()..];
        let fn_end_rel = after_start
            .find("#[tauri::command")
            .unwrap_or(after_start.len());
        let body = &after_start[..fn_end_rel];

        let dialog_idx = body.find(dialog_call).unwrap_or_else(|| {
            panic!(
                "khong tim thay `{dialog_call}` trong than ham `{name}` -- ham khong con mo hop \
                 thoai o day? cap nhat ca test nay CUNG LUOT voi bat ky lan sua cau truc nao."
            )
        });
        let lock_idx = body.find(".lock()").unwrap_or_else(|| {
            panic!(
                "khong tim thay `.lock()` nao trong than ham `{name}` -- ham khong con doc lai \
                 `OpenWorkState` SAU hop thoai? day dung la vi pham P1 neu that, hoac ca test nay \
                 can cap nhat neu hinh dang doi co chu."
            )
        });

        assert!(
            lock_idx > dialog_idx,
            "trong than ham `{name}`: `.lock()` (offset {lock_idx}) dung TRUOC `{dialog_call}` \
             (offset {dialog_idx}) -- MutexGuard cua OpenWorkState dang song xuyen qua loi goi \
             hop thoai CHAN, dung P1 da vim. Khoa OpenWorkState phai la MOT bieu thuc rieng \
             (qua `work_tier_is_open()`) TRUOC dialog, roi khoa LAI, MOI, SAU dialog."
        );
    }
}

/// Sibling for the two convention dialog wires: `OpenWorkState` is read only through `with_open`,
/// which must come after the blocking dialog call, and no `.lock()` may precede that call.
#[test]
fn the_open_work_state_in_the_convention_dialog_wires_is_read_after_the_blocking_call_not_before() {
    let path = manifest_dir().join("src/commands/convention.rs");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

    let cases: [(&str, &str, &str); 2] = [
        (
            "convention_export_tier",
            "pub fn convention_export_tier<R: tauri::Runtime>(",
            ".blocking_save_file()",
        ),
        (
            "convention_open_import_preview",
            "pub fn convention_open_import_preview<R: tauri::Runtime>(",
            ".blocking_pick_file()",
        ),
    ];

    for (name, fn_start_marker, dialog_call) in cases {
        let fn_start = text
            .find(fn_start_marker)
            .unwrap_or_else(|| panic!("`{name}` signature (`{fn_start_marker}`) not found"));
        let after_start = &text[fn_start + fn_start_marker.len()..];
        let body = &after_start[..after_start
            .find("#[tauri::command")
            .unwrap_or(after_start.len())];

        let dialog_idx = body
            .find(dialog_call)
            .unwrap_or_else(|| panic!("`{dialog_call}` not found in `{name}`"));
        let with_open_idx = body
            .find("with_open(")
            .unwrap_or_else(|| panic!("`with_open(` not found in `{name}`"));
        assert!(
            with_open_idx > dialog_idx,
            "`{name}`: `with_open` (offset {with_open_idx}) precedes `{dialog_call}` (offset {dialog_idx})"
        );
        if let Some(lock_idx) = body.find(".lock()") {
            assert!(
                lock_idx > dialog_idx,
                "`{name}`: `.lock()` (offset {lock_idx}) precedes `{dialog_call}` (offset {dialog_idx})"
            );
        }
    }
}

/// 🔴 **SIBLING của [`the_open_work_mutex_guard_in_the_dialog_wires_is_acquired_after_the_blocking_call_not_before`]
/// ngay trên, cho hai vỏ hộp thoại của Story 4.5 — spec 4.5 §Always đòi đúng câu này ("the
/// new shells need a sibling case there, not an exemption"), không mở rộng mảng `cases` của
/// ca kia sang một tệp KHÁC.**
///
/// `prompt_set_export`/`prompt_set_open_import_preview` (`src/commands/promptset.rs::wire`)
/// đọc tên gợi ý cho hộp thoại LƯU qua hai hàm TỰ CHỨA (`global_row_name`/`work_row_name`) —
/// `.lock()` của chúng KHÔNG nằm trong thân hai hàm này, nên `.lock()` ĐẦU TIÊN tìm được
/// trong CHÍNH thân mỗi hàm phải đứng SAU lời gọi hộp thoại tương ứng.
#[test]
fn the_open_work_mutex_guard_in_the_promptset_dialog_wires_is_acquired_after_the_blocking_call_not_before()
 {
    let path = manifest_dir().join("src/commands/promptset.rs");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

    let cases: [(&str, &str, &str); 2] = [
        (
            "prompt_set_export",
            "pub fn prompt_set_export(\n        app: tauri::AppHandle,",
            ".blocking_save_file()",
        ),
        (
            "prompt_set_open_import_preview",
            "pub fn prompt_set_open_import_preview(\n        app: tauri::AppHandle,",
            ".blocking_pick_file()",
        ),
    ];

    for (name, fn_start_marker, dialog_call) in cases {
        let fn_start = text.find(fn_start_marker).unwrap_or_else(|| {
            panic!(
                "khong tim thay chu ky ham `{name}` (`{fn_start_marker}`) trong \
                 commands/promptset.rs -- chu ky da doi? cap nhat marker cua ca test nay CUNG LUOT."
            )
        });
        let after_start = &text[fn_start + fn_start_marker.len()..];
        let fn_end_rel = after_start
            .find("#[tauri::command")
            .unwrap_or(after_start.len());
        let body = &after_start[..fn_end_rel];

        let dialog_idx = body.find(dialog_call).unwrap_or_else(|| {
            panic!(
                "khong tim thay `{dialog_call}` trong than ham `{name}` -- ham khong con mo hop \
                 thoai o day? cap nhat ca test nay CUNG LUOT voi bat ky lan sua cau truc nao."
            )
        });
        let lock_idx = body.find(".lock()").unwrap_or_else(|| {
            panic!(
                "khong tim thay `.lock()` nao trong than ham `{name}` -- ham khong con doc lai \
                 `OpenWorkState` SAU hop thoai? day dung la vi pham P1 neu that, hoac ca test nay \
                 can cap nhat neu hinh dang doi co chu."
            )
        });

        assert!(
            lock_idx > dialog_idx,
            "trong than ham `{name}`: `.lock()` (offset {lock_idx}) dung TRUOC `{dialog_call}` \
             (offset {dialog_idx}) -- MutexGuard cua OpenWorkState dang song xuyen qua loi goi \
             hop thoai CHAN, dung P1. Doc ten goi y cho hop thoai qua mot ham TU CHUA \
             (`global_row_name`/`work_row_name`), khong inline `.lock()` truc tiep trong than \
             vo, roi khoa LAI, MOI, SAU dialog cho luot ghi that."
        );
    }
}

/// Một hàng của [`blocking_wire_cases`]: `(đường dẫn tương đối, tiền tố chữ ký, vì sao vỏ đó
/// CHẶN)`. Chữ ký giữ NGUYÊN xuống dòng và thụt lề, vì bốn trong các vỏ trùng tên với hàm
/// thuần cùng tệp (`create_work_from_text` · `create_work_from_file` ·
/// `confirm_import_with_encoding` · `confirm_bilingual_import`) và chỉ tham số đầu
/// (`        app: tauri::AppHandle`, tám dấu cách) mới phân biệt được vỏ với lõi.
type BlockingWireCase = (&'static str, &'static str, &'static str);

/// 🔴 **MỘT nguồn sự thật cho danh sách vỏ CHẶN.**
/// [`the_blocking_wires_run_off_the_main_thread`] đọc nó để kiểm thuộc tính;
/// [`the_blocking_wires_gate_reads_more_than_one_file`] và
/// [`every_command_bearing_file_is_classified_with_measured_attribute_counts`] DẪN XUẤT tập
/// tệp / số hàng từ nó, không chép tay. Bản chép tay đã TRÔI một lần: danh sách tệp của ca
/// thứ hai bỏ sót `commands/chapter.rs` suốt từ Story 5.8 tới 2026-09-15.
///
/// Toàn bộ lý lẽ — tiêu chí một vỏ vào danh sách, giới hạn thật của cổng, ba lần mở rộng —
/// nằm ở doc-comment của [`the_blocking_wires_run_off_the_main_thread`], ca mà mảng này phục
/// vụ; đừng chép nó xuống đây thành bản thứ hai.
fn blocking_wire_cases() -> &'static [BlockingWireCase] {
    // Moi vo CHAN phai mang `(async)` NGAY TREN chu ky cua no. Cot thu hai la chu ky, cot thu
    // ba noi vi sao vo do dat tieu chi -- de mot luot doc sau khong phai suy lai.
    &[
        (
            "src/commands/dict.rs",
            "pub fn quick_lookup(app: tauri::AppHandle,",
            "runs at every keystroke; a one-letter query sorts a large slice of the pinyin index",
        ),
        (
            "src/commands/aitranslate.rs",
            "pub fn quick_translation_purge<R: tauri::Runtime>(",
            "waits on the writer for a DELETE and then a VACUUM that rewrites the whole file",
        ),
        (
            "src/commands/aiconfig.rs",
            "pub fn quick_ai_config_get(\n        app: tauri::AppHandle,",
            "probes the OS keychain and may wait for permission",
        ),
        (
            "src/commands/aiconfig.rs",
            "pub fn quick_ai_config_save_key(\n        app: tauri::AppHandle,",
            "writes the OS keychain and may wait for permission",
        ),
        (
            "src/commands/aiconfig.rs",
            "pub fn quick_ai_config_delete_key(\n        app: tauri::AppHandle,",
            "deletes from the OS keychain and may wait for permission",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_export_tier(\n        app: tauri::AppHandle,",
            "mo hop thoai luu -- `blocking_save_file()` chan vong lap su kien",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_open_import_preview(\n        app: tauri::AppHandle",
            "mo hop thoai chon tep -- `blocking_pick_file()` chan vong lap su kien",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_marks_for_chapter(\n        app: tauri::AppHandle",
            "chay Matcher tren TRON van ban mot Chuong, moi luot mo Chuong va moi luot gop/tach",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_pending_candidates<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "goi `suggest_han_viet_batch` cho MOI ung vien cho, o moi luot doc hang cho",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_rescan_import_candidates<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "quet lai MOI Chuong cua Tac pham, vai giay tren mot Tac pham lon",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_confirm_import(\n        app: tauri::AppHandle",
            "chan tren `WriteTicket::wait()` qua tron vong ghi cua mot lo nhap co the toi 16 MiB",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_lookup_term(\n        app: tauri::AppHandle",
            "nap TRON bang glossary_entry ca hai tang (`load_tier`), o MOI luot go trong dai Them nhanh",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_tm_suggestions(\n        app: tauri::AppHandle,",
            "doc cac hang TM ca hai tang roi gap phon/gian, chi phi scale theo kich thuoc TM",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_context_translation(\n        app: tauri::AppHandle,",
            "quet moi segment cua Tac pham (`source_text` khong co chi muc) khi mo mot hang bang cho",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_list_entries(\n        app: tauri::AppHandle",
            "nap TRON bang glossary_entry ca hai tang (`load_tier`) roi dung mot Vec co toan bo Glossary",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_scan_chapter<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "matches every sentence of the open Chapter, cost scales with Chapter size",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_scan_chapter_progress<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "the same whole-Chapter match as `convention_scan_chapter`, with a progress channel",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_scan_segments<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "reads the listed sentences from disk and matches them, cost scales with the list",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_scan_suggestions<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "matches a whole batch of suggestions and loads a Glossary snapshot, cost scales with the batch",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_export_tier<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "opens the save dialog, `blocking_save_file()` blocks the event loop the dialog waits on",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_open_import_preview<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "opens the pick dialog, `blocking_pick_file()` blocks the event loop the dialog waits on",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_confirm_import<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "one transaction over every row of the plan, holding the pending slot for the whole write",
        ),
        (
            "src/commands/convention.rs",
            "pub fn convention_cancel_import<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "locks the pending slot `convention_confirm_import` holds for its whole write",
        ),
        (
            "src/commands/segment/wire.rs",
            "pub fn convention_replace_chapter<R: tauri::Runtime>(\n    app: tauri::AppHandle<R>",
            "one transaction over every selected sentence of the Chapter, holding the Work lock for the whole write",
        ),
        (
            "src/commands/segment/wire.rs",
            "pub fn tm_fuzzy_matches<R: tauri::Runtime>(\n    app: tauri::AppHandle<R>",
            "quet TOAN BO cap TM ca hai tang (Dice tren n-gram), chi phi scale theo kich thuoc TM",
        ),
        (
            "src/commands/segment/wire.rs",
            "pub fn tm_concordance<R: tauri::Runtime>(\n    app: tauri::AppHandle<R>",
            "doc TOAN BO cap TM ca hai tang roi loc chuoi con, chi phi scale theo kich thuoc TM",
        ),
        (
            "src/commands/segment/wire.rs",
            "pub fn save_segment_targets(\n    app: tauri::AppHandle,",
            "luot ghi cua Editor, no theo tran cung 5 giay NGAY TRONG luc go; giu MutexGuard cua OpenWorkState qua tron hai luot ghi",
        ),
        (
            "src/commands/segment/wire.rs",
            "pub fn save_chapter_position(\n    app: tauri::AppHandle,",
            "no theo hen gio 500 ms moi luot con tro doi, tuc cung nhip voi duong go",
        ),
        (
            "src/commands/tm.rs",
            "pub fn tm_list_pairs<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "doc TOAN BO cap TM ca hai tang roi loc, nhom va sap xep, chi phi scale theo kich thuoc TM",
        ),
        (
            "src/commands/tm.rs",
            "pub fn tm_export_counts<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "doc TOAN BO cap cua mot tang hai lan de dem cap xuat, chi phi scale theo kich thuoc TM",
        ),
        (
            "src/commands/tm.rs",
            "pub fn tm_delete_others<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "mot DELETE moi nguon goc phia nguoi khac tren moi kho, co the xoa hang chuc nghin cap",
        ),
        (
            "src/commands/tm.rs",
            "pub fn tm_export_tier<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "hop thoai LUU chan (blocking_save_file), tren luong chinh la bi dung vong lap su kien ma hop thoai dang cho",
        ),
        (
            "src/commands/tm.rs",
            "pub fn tm_open_import_preview<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "hop thoai CHON chan (blocking_pick_file), cung ly do voi xuat",
        ),
        (
            "src/commands/tm.rs",
            "pub fn tm_confirm_import<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "ghi mot giao dich cho moi cap cua lo nhap (toi 64 MiB TMX), giu PendingTmxImportState suot luot ghi",
        ),
        (
            "src/commands/tm.rs",
            "pub fn tm_cancel_import<R: tauri::Runtime>(app: tauri::AppHandle<R>",
            "khoa `PendingTmxImportState`, mutex ma `tm_confirm_import` giu suot luot ghi",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_rescan(app: tauri::AppHandle",
            "quet MOI .atproj trong goc (I/O dong bo) roi ghi qua `store::Writer` -- AC1 doi giao \
             dien con bam/go duoc suot luot tren mot thu vien lon",
        ),
        (
            "src/commands/export.rs",
            "pub fn export_choose_file(",
            "native Save As blocks the event loop with blocking_save_file",
        ),
        (
            "src/commands/export.rs",
            "pub fn export_docx_two_column(\n        app: tauri::AppHandle",
            "doc moi segment cua pham vi (ca Tac pham) roi ghi mot tep .docx xuong dia",
        ),
        (
            "src/commands/export.rs",
            "pub fn export_docx_one_block(\n        app: tauri::AppHandle",
            "doc moi segment cua pham vi (ca Tac pham) roi ghi mot tep .docx xuong dia",
        ),
        (
            "src/commands/export.rs",
            "pub fn export_text(\n        app: tauri::AppHandle",
            "doc moi segment cua pham vi (ca Tac pham) roi ghi mot tep .md hoac .txt xuong dia",
        ),
        (
            "src/commands/export.rs",
            "pub fn export_copy_text(\n        app: tauri::AppHandle",
            "doc moi segment cua pham vi (ca Tac pham) roi dung chu thuan cho clipboard",
        ),
        (
            "src/commands/export.rs",
            "pub fn reviewer_import_open_preview(\n        app: tauri::AppHandle",
            "mo hop thoai chon tep -- `blocking_pick_file()` chan vong lap su kien, roi doc va phan tich ca tep",
        ),
        (
            "src/commands/export.rs",
            "pub fn reviewer_import_confirm(\n        app: tauri::AppHandle",
            "ghi mot giao dich cho moi Chuong cua tep, giu PendingReviewerImportState suot luot ghi",
        ),
        (
            "src/commands/export.rs",
            "pub fn reviewer_harvest_refresh(\n        app: tauri::AppHandle",
            "chay lai thu hoach thuat ngu tren ban reviewer va ghi hang cho ung vien xuong global.db va project.db",
        ),
        (
            "src/commands/export.rs",
            "pub fn reviewer_import_cancel(app: tauri::AppHandle",
            "khoa `PendingReviewerImportState`, mutex ma `reviewer_import_confirm` giu suot luot ghi",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_choose_root(app: tauri::AppHandle",
            "mo hop thoai chon thu muc -- `blocking_pick_folder()` chan vong lap su kien",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_pick_import_files(\n        app: tauri::AppHandle",
            "hop thoai CHON tep chan (blocking_pick_files), cung ly do voi chon thu muc",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_forget_orphan(\n        app: tauri::AppHandle",
            "mot luot ghi qua `store::Writer` -- cung nhom voi hai vo tren, khong tach rieng \
             'nang'/'nhe'",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_relocate_orphan(\n        app: tauri::AppHandle",
            "mo hop thoai chon thu muc (`blocking_pick_folder()`) roi quet lai goc Library",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_rebuild_index(app: tauri::AppHandle",
            "doc lai moi `.atproj` va `project.db` cua goc Library, xoa roi nap lai chi muc",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_open_work_folder(\n        app: tauri::AppHandle",
            "goi he dieu hanh mo trinh quan ly tep -- I/O dong bo",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_delete_work(app: tauri::AppHandle",
            "dong Store roi `remove_dir_all` mot thu muc `.atproj` va dung lai chi muc -- I/O dong bo",
        ),
        (
            "src/commands/library.rs",
            "pub fn library_search(\n        app: tauri::AppHandle",
            "chay CA HAI chi muc FTS5 (unicode61 + trigram) roi HOP ket qua, va nhanh trigram \
             con qua mot buoc xac minh chuoi con o Rust tren toan bo ung vien -- Story 5.9, \
             khong doi bi coi la 'chi mot SELECT nhe' nhu `library_list_works`",
        ),
        (
            "src/commands/lifecycle.rs",
            "pub fn set_chapter_status(\n        app: tauri::AppHandle",
            "buoc 4 cua khuon bon buoc (`reindex_library`) la mot luot quet TOAN BO thu muc \
             goc Library, chay SAU luot ghi -- Story 5.4",
        ),
        (
            "src/commands/lifecycle.rs",
            "pub fn set_chapters_status(\n        app: tauri::AppHandle",
            "cung ly do `set_chapter_status` ngay tren -- reindex sau luot dat trang thai nhieu Chuong",
        ),
        (
            "src/commands/lifecycle.rs",
            "pub fn refresh_after_chapter_started(app: tauri::AppHandle",
            "cung ly do `set_chapter_status` ngay tren -- reindex sau luot ghi dau tien chuyen Chuong sang Dang dich",
        ),
        (
            "src/commands/lifecycle.rs",
            "pub fn set_work_status_override(\n        app: tauri::AppHandle",
            "cung ly do `set_chapter_status` ngay tren -- reindex sau moi luot ghi trang thai",
        ),
        (
            "src/commands/chapter.rs",
            "pub fn rename_chapter(\n        app: tauri::AppHandle",
            "buoc 4 (`finish_with_reindex`) la mot luot quet TOAN BO thu muc goc Library, chay \
             SAU luot ghi -- Story 5.8",
        ),
        (
            "src/commands/chapter.rs",
            "pub fn move_chapter(\n        app: tauri::AppHandle",
            "cung ly do `rename_chapter` ngay tren -- reindex sau moi luot to chuc Chuong",
        ),
        (
            "src/commands/chapter.rs",
            "pub fn merge_chapters(\n        app: tauri::AppHandle",
            "cung ly do `rename_chapter` ngay tren -- reindex sau moi luot gop nhieu Chuong",
        ),
        (
            "src/commands/chapter.rs",
            "pub fn delete_chapter(\n        app: tauri::AppHandle",
            "cung ly do `rename_chapter` ngay tren -- reindex sau moi luot xoa Chuong, va xoa ca thu muc `.atproj` khi Tac pham het Chuong",
        ),
        (
            "src/commands/chapter.rs",
            "pub fn split_chapter_at_segment(\n        app: tauri::AppHandle",
            "cung ly do `rename_chapter` ngay tren -- reindex sau moi luot to chuc Chuong",
        ),
        (
            "src/commands/chapter.rs",
            "pub fn update_chapter_origin(\n        app: tauri::AppHandle",
            "cung ly do `rename_chapter` ngay tren -- reindex sau moi luot ghi xuat xu, Story 6.15",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn create_work_from_text(\n    app: tauri::AppHandle",
            "quet TOAN BO goc Library: `reindex_library` -> `Indexer::rebuild(root)` duyet het \
             thu muc goc sau moi luot tao. KHONG phai mang -- hinh Blob de `blocks` rong nen \
             luot tai anh khong voi toi duoc (buoc rot `blocks` chi chay tren duong HTML/URL, \
             `core/segment/pipeline.rs:1554-1560`; 🔵 SUA 2026-09-15 vong ra 3 -- cho nay tung \
             tro `:702`, la dong khoi tao `Flow` DUNG CHUNG cho ca ba hinh)",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn create_work_from_file(\n    app: tauri::AppHandle",
            "doc TRON tep toi 100 MB (`MAX_IMPORT_BYTES`, `core/segment/import.rs:82`, kiem o \
             `:684`) cong giai nen `.docx`, roi tron pipeline va `reindex_library`",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn preview_import_encoding_from_file<R: tauri::Runtime>(\n    app: tauri::AppHandle<R>",
            "cung tran 100 MB qua `import_file` -- doc TRON tep cong giai nen `.docx` ngay o \
             luot XEM TRUOC, truoc khi nguoi dung xac nhan bat cu dieu gi",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn confirm_import_with_encoding<R: tauri::Runtime>(\n    app: tauri::AppHandle<R>",
            "MANG, TUAN TU: `create_work` -> `prepare_chapter_images:975` -> \
             `fetch_and_write_one_asset:1402` -> `webimport::fetch:1282`, moi anh cho toi \
             `REQUEST_TIMEOUT` 20 giay (`core/webimport/fetcher.rs:85`) ⇒ N anh tren mot host \
             chet la N x 20 giay, va suot khoang do vo nay giu khoa `PendingImportSourceState`",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn preview_bilingual_import_from_file(\n    app: tauri::AppHandle",
            "doc TRON tep toi 100 MB qua `import_bilingual_file` (`core/segment/import.rs:737` \
             -> `std::fs::read` o `:763`), cung tran `MAX_IMPORT_BYTES`",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn preview_docx_import(\n    app: tauri::AppHandle",
            "doc TRON tep `.docx` toi 100 MB cong giai nen zip o luot MO xem truoc, roi `.lock()` \
             PendingImportSourceState",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn switch_docx_import_shape(\n    app: tauri::AppHandle",
            "`.lock()` PendingImportSourceState, cung mutex ma confirm (async) giu khi tai anh, \
             cong dung lai ca hai hinh dang tu ban cat",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn confirm_bilingual_import(\n    app: tauri::AppHandle",
            "tron pipeline cong mot lo chen `segment` cong cac luot ghi dia, roi \
             `reindex_library`. KHONG phai mang: nhanh song ngu dat `blocks: None` \
             (`core/segment/pipeline.rs:1011`) va `prepare_chapter_images` bo qua dung nhung \
             Chuong do (`commands/project/work_creation.rs`, `let Some(blocks) = ... else { continue }`)",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn preview_import_encoding_from_text(\n    app: tauri::AppHandle",
            "`.lock()` PendingImportSourceState tren luong chinh; \
             confirm_import_with_encoding/confirm_bilingual_import (`(async)`) giu khoa do XUYEN \
             SUOT toi N x 20 giay khi dang tai anh (REQUEST_TIMEOUT), nen mot vo dong bo goi \
             `.lock()` trong cua so do chan LUONG CHINH toi khi luot kia xong",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn rebuild_bilingual_import_preview(\n    app: tauri::AppHandle",
            "cung ly do preview_import_encoding_from_text ngay tren -- `.lock()` \
             PendingImportSourceState tren luong chinh, cung mutex ma confirm_import_with_encoding/ \
             confirm_bilingual_import co the giu toi N x 20 giay",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn rebuild_url_import_preview(\n    app: tauri::AppHandle",
            "cung ly do preview_import_encoding_from_text ngay tren -- doc \
             PendingImportSourceState qua pending_destination tren luong chinh, cung mutex ma mot \
             luot xac nhan (async) co the giu toi N x 20 giay; 0 loi goi mang CUA CHINH VO NAY \
             khong doi duoc dieu do",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn remove_url_import_item(\n    app: tauri::AppHandle",
            "cung ly do preview_import_encoding_from_text ngay tren -- doc \
             PendingImportSourceState qua current_pending_destination tren luong chinh, cung mutex \
             ma mot luot xac nhan (async) co the giu toi N x 20 giay; 0 loi goi mang CUA CHINH \
             VO NAY khong doi duoc dieu do",
        ),
        (
            "src/commands/promptset.rs",
            "pub fn prompt_set_export(\n        app: tauri::AppHandle",
            "mo hop thoai luu -- `blocking_save_file()` chan vong lap su kien, Story 4.5",
        ),
        (
            "src/commands/promptset.rs",
            "pub fn prompt_set_open_import_preview(\n        app: tauri::AppHandle",
            "mo hop thoai chon tep -- `blocking_pick_file()` chan vong lap su kien, Story 4.5",
        ),
        (
            "src/commands/promptset.rs",
            "pub fn prompt_set_export_many(\n        app: tauri::AppHandle",
            "mo hop thoai chon thu muc -- `blocking_pick_folder()` chan vong lap su kien, roi ghi N tep",
        ),
        (
            "src/commands/aiconfig.rs",
            "pub fn ai_config_get<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "do keychain he dieu hanh (`keychain::configured()`), co the cho hop thoai mo khoa/cap quyen -- Story 11.7 lo B",
        ),
        (
            "src/commands/aiconfig.rs",
            "pub fn ai_config_save_key(\n        app: tauri::AppHandle,",
            "ghi keychain he dieu hanh, co the cho hop thoai mo khoa/cap quyen -- Story 11.7 lo B",
        ),
        (
            "src/commands/aiconfig.rs",
            "pub fn ai_config_delete_key(app: tauri::AppHandle, tier: AiConfigTier)",
            "xoa khoi keychain he dieu hanh, cung ly do `ai_config_save_key` -- Story 11.7 lo B",
        ),
        (
            "src/commands/shortcuts.rs",
            "pub fn shortcuts_export<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "hop thoai LUU chan (blocking_save_file), tren luong chinh la bi dung vong lap su kien ma hop thoai dang cho",
        ),
        (
            "src/commands/shortcuts.rs",
            "pub fn shortcuts_import<R: tauri::Runtime>(\n        app: tauri::AppHandle<R>",
            "hop thoai CHON chan (blocking_pick_file), cung ly do voi xuat",
        ),
        (
            "src/commands/aiprompt.rs",
            "pub fn ai_prompt_assemble(\n        app: tauri::AppHandle",
            "doc TOAN BO Chuong dang mo roi khop Glossary cho tung segment -- luot quet N hang, Story 11.7 lo B",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn open_work<R: tauri::Runtime>(\n    app: tauri::AppHandle<R>",
            "mo `.atproj` that: `Store::open` (di tru kem sao luu ca tep, luong checkpoint, pool doc) -- Story 11.7 lo B",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn tier2_block_set_kept(\n    app: tauri::AppHandle",
            "`pending_destination` khoa `PendingImportSourceState`, cung mutex ma mot luot xac nhan `(async)` giu toi N x 20 giay -- Story 11.7 lo B",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn tier2_block_confirm_range(\n    app: tauri::AppHandle",
            "cung ly do `tier2_block_set_kept` ngay tren -- `pending_destination`",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn estimate_import_glossary(\n    app: tauri::AppHandle",
            "chay lai TRON pipeline nhap roi dem n-gram tren moi Chuong (tuyen tinh theo kich thuoc tai lieu), cong tra tu dien o che do exact",
        ),
        (
            "src/commands/project/wire.rs",
            "pub fn preview_chapter_detail(\n    app: tauri::AppHandle",
            "cung ly do `tier2_block_set_kept` ngay tren -- `pending_destination`",
        ),
        (
            "src/commands/glossary.rs",
            "pub fn glossary_cancel_import(app: tauri::AppHandle",
            "khoa `PendingImportState`, mutex ma `glossary_confirm_import` giu suot luot ghi hang loat -- Story 11.7 lo B",
        ),
    ]
}

/// 🔴 **Mọi vỏ CHẶN có hàng trong [`blocking_wire_cases`] phải chạy ngoài luồng chính —
/// thiếu `(async)` là TREO ỨNG DỤNG.** 🔵 **SỬA 2026-09-15 (AI-4)** — câu này từng mở bằng
/// *"Năm vỏ CHẶN"*, con số của lần mở thứ nhất. Câu mới cố ý KHÔNG mang số: con số ấy đã cũ
/// **bốn** lần (2 → 5 → 7 → 18 → 24 là bốn bước chuyển), và số duy nhất đáng tin là số đếm
/// được từ chính mảng — `COMMAND_FILE_CENSUS` giữ nó ở cột thứ tư và assert nó, nên không
/// dòng văn xuôi nào cần chép lại.
/// 🔵 **SỬA 2026-09-15 (vòng rà 3)** — câu này vừa tuyên bố "cố ý KHÔNG mang số" vừa viết
/// **24** ba chữ sau đó, tức là tự dựng lại đúng cái nguồn thứ hai mà nó nói đang gỡ bỏ; và
/// nó đếm "ba lần" trên một dãy năm phần tử, trong khi doc-comment ngay dưới gọi lượt này là
/// *MỞ LẦN TƯ*. Đã bỏ con số khỏi văn xuôi và sửa ba thành bốn.
///
/// 🔵 **MỞ RỘNG 2026-08-25 (vòng rà Epic 3) — ca này trước đây tên
/// `the_dialog_wires_run_off_the_main_thread` và chỉ canh HAI vỏ hộp thoại.** Lượt rà tìm ra
/// ba vỏ nữa cùng lớp lỗi mà Story 3.10b bỏ sót, nên danh sách mở từ 2 lên 5 và tên ca nói
/// đúng mệnh đề nó canh. ⚠️ **MỘT ca, MỘT danh sách, MỘT con số** — không tách thành cổng thứ
/// hai: `deferred-work.md` đã ghi đúng món nợ *"hai bản chép cây `src-tauri/src/**` kèm hai
/// hằng sàn phải đồng bộ bằng tay"*, và một lượt xét lại rất dễ chỉ chạm một nửa.
///
/// **Tiêu chí một vỏ vào danh sách này — viết ra thay vì chọn từng ca:**
/// ① nó **chặn** trên một lượt chờ (hộp thoại hệ điều hành, `WriteTicket::wait()`), hoặc
/// ② chi phí của nó **scale theo kích thước tài liệu hoặc tập dữ liệu**.
/// Các vỏ còn lại ở lại đồng bộ; đừng rải `(async)` cho chúng "cho nhất quán".
/// 🔵 **SỬA 2026-09-15 (AI-4)** — câu này từng nói **TÁM** vỏ còn lại, con số của lần mở thứ
/// hai và chỉ đúng trong phạm vi `commands/glossary.rs` lúc đó. Số vỏ đồng bộ còn lại trên
/// toàn cây là tổng cột `plain` của `COMMAND_FILE_CENSUS` — đọc nó từ bảng, đừng chép đi đâu.
///
/// 🔵 **MỞ LẦN HAI 2026-08-25 (vòng rà bước 4), từ năm lên BẢY — và lý do đáng nhớ hơn hai vỏ.**
/// Bản trước của chính doc-comment này khai *"Mười vỏ còn lại … tra/ghi MỘT hàng"*, một con số
/// **chưa ai đếm**. Đếm thật: `core/glossary/store.rs` có **sáu** chỗ `load_tier` (nạp trọn bảng
/// một tầng), và hai trong số đó nằm dưới vỏ vẫn đồng bộ — `glossary_lookup_term`
/// (`resolve_term_for_quick_add:787`, chạy ở **mỗi lượt gõ**) và `glossary_list_entries`
/// (`list_all_entries:922`). ⇒ Một story sinh ra để giết đúng lớp rot *"tiêu đề nói một số, bảng
/// dưới nói số khác"* đã tái sản xuất nó ngay trong bản vá của chính nó.
/// ⚠️ Con số **tám** (nay đã dời khỏi câu trên — xem 🔵 AI-4 ở đó) thì ĐÃ đếm, và phạm vi của
/// nó là **`commands/glossary.rs` mà thôi**: tám vỏ đồng bộ còn lại CỦA TỆP ẤY không chạm một
/// phép nạp trọn bảng nào (`load_tier` · `list_all_entries` · `pending_candidates`), truy
/// từng thân hàm thuần 2026-08-25. Nó chưa bao giờ là một con số về toàn cây.
///
/// ⚠️ **GIỚI HẠN THẬT của cổng này và của chính bản vá — ghi ra thay vì làm tròn lên (bắt ở
/// vòng rà 2026-08-25).** `(async)` đưa THÂN HÀM ra khỏi luồng chính, nhưng cả năm vỏ vẫn
/// **giữ `MutexGuard` của `OpenWorkState` xuyên suốt** phần việc đó. Một vỏ ĐỒNG BỘ khác gọi
/// `.lock()` trong cửa sổ ấy sẽ chặn **luồng chính** cho tới khi lượt kia xong ⇒ ca xấu nhất
/// KHÔNG đổi; thứ đổi là ca thường (webview không phát thêm lệnh Glossary nào trong lúc đó thì
/// nó vẽ bình thường, trước đây thì đứng hẳn). Và cổng này đọc **văn bản nguồn**: nó khẳng định
/// thuộc tính CÓ MẶT, nó không chạy một phép đo luồng nào — một lượt chặn mới len vào qua một
/// lời gọi lồng bên trong sẽ đi qua nó mà không một dòng đỏ. Cả hai vế đã ghi nợ có chủ ở
/// `deferred-work.md`.
///
/// Tauri chạy một `#[tauri::command]` ĐỒNG BỘ trên luồng chính. `blocking_save_file()` /
/// `blocking_pick_file()` chặn ở đó, tức chặn đúng vòng lặp sự kiện mà hộp thoại đang chờ
/// ⇒ bế tắc. Đo 2026-08-25 trên cửa sổ thật: macOS báo *"Open and Save Panel Service
/// (thoixao) (Not Responding)"*, ứng dụng đứng hẳn.
///
/// `#[tauri::command(async)]` trên một hàm đồng bộ cho `sync_threadpool`
/// (`tauri-macros-2.6.3/src/command/wrapper.rs:264`), tức một luồng khác luồng chính.
///
/// ⚠️ **Vì sao đây phải là một CỔNG chứ không một chú thích:** gỡ đúng bảy ký tự `(async)`
/// đi qua trọn `cargo test`, trọn `npm run build`, và trọn mười một cổng — lỗi chỉ lộ ra
/// khi một người thật bấm nút, dưới dạng một ứng dụng đứng, không dưới dạng một ca đỏ. Đây
/// chính là lớp lỗi mà `AGENTS.md` gọi tên: một bộ test xanh không chứng minh chỗ nối được
/// canh.
///
/// 🔵 **MỞ LẦN BA 2026-08-27 (Story 5.3) — danh sách `cases` đổi hình dạng, từ `(sig, why)`
/// đọc trên MỘT tệp cứng thành `(tệp, sig, why)` đọc trên NHIỀU tệp.** Bản trước viết cứng
/// `src/commands/glossary.rs` (`let path = manifest_dir().join("src/commands/glossary.rs")`)
/// — một vỏ CHẶN ở tệp KHÁC không được canh, và Story 5.3 vừa tạo đúng một tệp như thế
/// (`commands/library.rs`, ba vỏ CHẶN mới: hộp thoại chọn thư mục + hai lượt ghi qua
/// `store::Writer` trên một thư viện có thể lớn). Hình dạng mới chép khuôn
/// [`the_write_tickets_are_must_use_and_the_lint_that_gives_it_teeth_is_denied`] (cùng tệp,
/// xa hơn xuống dưới) — ca đó đã đọc nhiều hơn một tệp từ trước.
///
/// 🔵 **MỞ LẦN TƯ 2026-09-15 (AI-4), từ 18 lên 24 — và ba thay đổi về HÌNH DẠNG.**
/// ① `commands/project/wire.rs`, tệp có nhiều lời gọi mạng nhất Epic 6, chưa từng có một hàng nào
/// ở đây; sáu vỏ nhập của nó vào danh sách. ② Mảng `cases` dọn ra [`blocking_wire_cases`] để
/// ca "đọc nhiều hơn một tệp" DẪN XUẤT tập tệp thay vì chép tay (bản chép tay đã trôi: nó bỏ
/// sót `chapter.rs`). ③ Ba assert đếm `(async)` theo tệp rời khỏi đây sang
/// [`every_command_bearing_file_is_classified_with_measured_attribute_counts`], nơi giữ MỘT
/// bảng số cho cả **mười một** tệp mang lệnh — ba con số viết cứng ở đây chỉ canh ba tệp và
/// là bản sao thứ hai của cùng phép đo. Vế chiều ÂM ở lại, nhưng đọc số từ bảng đó.
///
/// 🔵 **SỬA 2026-09-15 (AI-4) — câu `sync_threadpool` phía trên là SAI, giữ lại và đính chính
/// tại chỗ.** `(async)` trên một hàm đồng bộ KHÔNG đưa thân hàm vào một "sync threadpool":
/// macro sinh `body_async` (`tauri-macros-2.6.3/src/command/wrapper.rs:361-396`) →
/// `respond_async_serialized` (`tauri-2.11.5/src/ipc/mod.rs:343`) →
/// `respond_async_serialized_inner` (`:371`) → `async_runtime::spawn` (`:375`) →
/// **`tokio::spawn` trên runtime ĐA LUỒNG** (`async_runtime.rs:103-113`). Chuỗi
/// `"sync_threadpool"` ở `wrapper.rs:264` chỉ được `tracing::debug_span!` ở `:278` đọc — một
/// nhãn log, không điều khiển gì; `spawn_blocking` (`async_runtime.rs:290`) không nằm trên
/// đường này. Kết luận của cổng không đổi (thân hàm rời luồng chính), chỉ tên cơ chế đổi.
#[test]
fn the_blocking_wires_run_off_the_main_thread() {
    for &(rel, sig, why) in blocking_wire_cases() {
        let path = manifest_dir().join(rel);
        let text =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

        let idx = text.find(sig).unwrap_or_else(|| {
            panic!(
                "khong tim thay chu ky `{sig}` trong `{rel}` -- chu ky da doi? cap nhat ca test \
                 nay CUNG LUOT."
            )
        });
        // DONG ngay TRUOC chu ky phai LA thuoc tinh `(async)`.
        //
        // ⚠️ Lui theo DONG, khong cat mot cua so N byte: doc-comment cua tep nay la tieng Viet
        // CO DAU, nen `&text[idx - N..idx]` co the roi vao giua mot ky tu UTF-8 nhieu byte va
        // ca test chet bang mot thong diep noi ve `byte index ... is not a char boundary` thay
        // vi noi ve mieng vo dang thieu `(async)`. Lui theo dong thi khong co canh do.
        let before = text[..idx]
            .lines()
            .rev()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("");
        assert!(
            before == "#[tauri::command(async)]",
            "vo tai `{rel}` (chu ky `{sig}`) KHONG mang `#[tauri::command(async)]` -- lenh dong \
             bo chay tren LUONG CHINH, va no CHAN o day: {why}. ⇒ TREO UNG DUNG (do 2026-08-25 \
             tren cua so that, nhanh hop thoai). Dong doc duoc ngay truoc chu ky: {before:?}"
        );
    }

    // Doi chung chieu AM, THEO TUNG TEP: TONG SO `(async)` cua tep phai dung bang so da khai,
    // de mot lan sua tuong lai khong rai them thuoc tinh do khap tep ma khong ai biet.
    //
    // ⚠️ **No canh SO LUONG, khong canh DANH TINH.** Voi `project.rs` bang khai 8 `(async)`
    // trong khi `cases` chi co 6 hang, nen DOI `(async)` tu mot vo sang mot vo khac cung tep
    // van di qua vong nay. Thu bat duoc viec do la vong `cases` ngay TREN: no doc dong ngay
    // truoc TUNG chu ky. Hai vong la hai menh de khac nhau, khong phai mot vong doi chung hai
    // lan.
    //
    // 🔵 AI-4 -- con so KHONG con viet cung o day. No doc tu COMMAND_FILE_CENSUS, bang duy
    // nhat giu phep dem cho ca muoi mot tep mang lenh; ba so cung truoc kia la ban sao thu hai
    // cua cung phep do va chi phu ba tep. Ca nay va
    // `every_command_bearing_file_is_classified_with_measured_attribute_counts` dung CHUNG
    // `count_command_attrs`, nen mot cach viet thuoc tinh la se PANIC -- nhung vong nay chi
    // doc NAM tep co hang trong `cases`, nen mot cach viet la o `cleanup.rs`/`config.rs`/
    // `dict.rs`/`pinned.rs`/`segment.rs`/`lib.rs` chi panic o ca census, khong o day.
    let case_files: std::collections::BTreeSet<&str> = blocking_wire_cases()
        .iter()
        .map(|&(rel, _, _)| rel)
        .collect();
    for rel in case_files {
        let (_, measured_async) = count_command_attrs(rel);
        let declared = census_row(rel).unwrap_or_else(|| {
            panic!(
                "`{rel}` co hang trong `cases` nhung KHONG co trong COMMAND_FILE_CENSUS -- hai \
                 danh sach da lech. Them tep vao bang do CUNG LUOT."
            )
        });
        assert_eq!(
            measured_async, declared.2,
            "so `#[tauri::command(async)]` trong `{rel}` dem duoc {measured_async}, \
             COMMAND_FILE_CENSUS khai {}. Them mot vo CHAN moi thi them no vao \
             `blocking_wire_cases()` CUNG LUOT (kem mot cau noi vi sao no dat tieu chi) roi cap \
             nhat bang; con lai la mot lan rai thuoc tinh khong co ly do.",
            declared.2
        );
    }
}

/// **THÊM Story 5.3.** Đối chứng CHIỀU RỘNG của cổng ngay trên: nó phải THẬT SỰ đọc nhiều hơn
/// một tệp, không chỉ chấp nhận cú pháp `(tệp, sig, why)` rồi vẫn ngầm trỏ về một tệp DUY
/// NHẤT. Một cổng "mở rộng" mà tất cả các hàng của `cases` trỏ về CÙNG một tệp là một cổng
/// vẫn MÙ với đúng tệp mà story này vừa tạo — bài học nguyên văn của
/// [`the_blocking_wires_run_off_the_main_thread`]'s doc-comment (mở lần ba).
///
/// 🔵 **SỬA 2026-09-15 (AI-4) — tập tệp DẪN XUẤT từ [`blocking_wire_cases`], không chép tay
/// nữa.** Bản chép tay ở đây đã TRÔI đúng lớp lỗi mà ca này sinh ra để bắt: nó liệt kê ba tệp
/// và bỏ sót `commands/chapter.rs`, vốn có năm hàng trong `cases` — **bốn** từ Story 5.8
/// (`rename_chapter` · `move_chapter` · `merge_chapters` ·
/// `split_chapter_at_segment`) và hàng thứ năm (`update_chapter_origin`) từ Story 6.15. Một danh sách
/// chép tay dùng để chứng minh một danh sách khác không bị chép sai thì tự nó vô nghĩa.
/// Hai tệp `chapter.rs` và `project.rs` được GHIM đích danh — `chapter.rs` vì nó là tệp đã
/// rơi ra một lần, `project.rs` vì nó là tệp AI-4 vừa đưa vào và là tệp mà bảng đếm ở
/// [`every_command_bearing_file_is_classified_with_measured_attribute_counts`] KHÔNG thể nói
/// thay: bảng đó biết `project.rs` có 8 vỏ `(async)`, nó không biết vỏ NÀO.
#[test]
fn the_blocking_wires_gate_reads_more_than_one_file() {
    let distinct_files: std::collections::BTreeSet<&str> = blocking_wire_cases()
        .iter()
        .map(|&(rel, _, _)| rel)
        .collect();
    assert!(
        distinct_files.len() > 1,
        "cong the_blocking_wires_run_off_the_main_thread phai doc NHIEU HON MOT tep -- nhan {} \
         tep: {distinct_files:?}",
        distinct_files.len()
    );
    for pinned in ["src/commands/chapter.rs", "src/commands/project/wire.rs"] {
        assert!(
            distinct_files.contains(pinned),
            "`{pinned}` KHONG con hang nao trong `blocking_wire_cases()` -- tep nay duoc GHIM \
             dich danh (xem doc-comment). Xoa het hang cua no nghia la go canh khoi dung cho \
             da tung trot mot lan. Nhan duoc: {distinct_files:?}"
        );
    }
    for rel in distinct_files {
        assert!(
            manifest_dir().join(rel).is_file(),
            "`{rel}` khong ton tai -- danh sach tep cua cong nay da lech khoi thuc te"
        );
    }
}

/// Đếm thuộc tính `#[tauri::command…]` trong MỘT tệp nguồn, trả `(plain, async)`.
///
/// 🔴 **PHÂN LOẠI mọi dòng, và PANIC trên một cách viết lạ.** Bản trước (`count_async_attrs`,
/// một closure sống trong [`the_blocking_wires_run_off_the_main_thread`]) chỉ đếm dòng bắt
/// đầu bằng `#[tauri::command(async)]` và bỏ qua mọi thứ khác trong im lặng — nên một lệnh
/// mới viết `#[tauri::command(rename_all = "snake_case")]` không làm đỏ một con số nào, và
/// lời hứa của bảng đếm ("một lệnh mới làm cổng đỏ") là sai với mọi cách viết có tham số.
/// Ở đây mọi dòng bắt đầu bằng `#[tauri::command` phải rơi vào ĐÚNG một trong hai cách viết
/// đã biết; cách thứ ba dừng cả bộ test và nêu đích danh tệp cùng số dòng, để người đọc
/// quyết định nó thuộc cột nào — thay vì để máy đoán.
///
/// Đếm theo DÒNG và bỏ dòng chú thích thuần, cùng luật `glossary_boundary.rs::code_lines`:
/// `text.matches(...)` trần đếm cả chuỗi nằm TRONG doc-comment của chính các vỏ (chúng nói
/// *về* `(async)`), nên nó trả nhiều hơn thật.
fn count_command_attrs(rel: &str) -> (usize, usize) {
    let path = manifest_dir().join(rel);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    count_command_attrs_in(rel, &text)
}

fn count_command_attrs_in(rel: &str, text: &str) -> (usize, usize) {
    let (mut plain, mut asyncs) = (0usize, 0usize);
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with("//") || !line.starts_with("#[tauri::command") {
            continue;
        }
        match line {
            "#[tauri::command]" => plain += 1,
            "#[tauri::command(async)]" => asyncs += 1,
            // 🔵 SUA 2026-09-15 (AI-4, vong ra 3) -- nhanh nay truoc do khai MOI dong khong
            // khop la "mot cach viet thuoc tinh la". Do 2026-09-15: `#[tauri::command] pub fn
            // f() {}` la Rust HOP LE voi thuoc tinh QUEN, chi khac o cho no khong dung mot
            // minh tren dong; thong diep cu gui nguoi doc di tim mot dang thuoc tinh Tauri
            // khong ton tai. Tach hai ca ra, vi cach sua cua chung khac nhau.
            other
                if other.starts_with("#[tauri::command]")
                    || other.starts_with("#[tauri::command(async)]") =>
            {
                panic!(
                    "`{rel}:{}` co thuoc tinh lenh KHONG dung mot minh tren dong: {other:?}\n\n\
                     Cach viet thuoc tinh thi QUEN -- phan duoi dong moi la van de. \
                     `count_command_attrs_in` phan loai theo DONG, nen mot chu ky (hoac mot \
                     chu thich) nam cung dong lam lech CA HAI cot. Dua chu ky xuong dong duoi.",
                    i + 1
                )
            }
            other => panic!(
                "`{rel}:{}` mang mot cach viet thuoc tinh KHONG nam trong hai cach da biet \
                 (`#[tauri::command]` / `#[tauri::command(async)]`): {other:?}\n\n\
                 Bang COMMAND_FILE_CENSUS chia lenh thanh DUNG hai cot, nen mot cach viet thu \
                 ba khong the vao bang ma khong co nguoi phan loai. Quyet dinh no chay tren \
                 luong nao, roi mo rong ham nay CUNG LUOT -- dung im lang bo qua, vi do chinh \
                 la lo hong bat o vong ra 1.",
                i + 1
            ),
        }
    }
    (plain, asyncs)
}

/// Một hàng của [`COMMAND_FILE_CENSUS`]: `(đường dẫn tương đối, plain, async, số hàng trong
/// [`blocking_wire_cases`], ghi chú)`.
type CommandFileCensusRow = (&'static str, usize, usize, usize, &'static str);

/// 🔴 **Mọi tệp MANG lệnh dưới `src-tauri/src/**`, kèm phép đếm ĐÃ ĐO — một dây bẫy, KHÔNG
/// phải một lập luận an toàn.**
///
/// Tổng hiện tại là tổng các cột `plain`/`async` của bảng này, và là con số DUY NHẤT đáng
/// tin; các dòng CẬP NHẬT bên dưới là nhật ký từng lượt đổi, mỗi dòng đúng tại thời điểm của
/// nó, không phải tổng hôm nay. `commands/mod.rs` KHÔNG mang lệnh nào nên không có hàng ở đây.
///
/// 🔵 **CẬP NHẬT 2026-09-16 (Story 4.2)** — `commands/aiconfig.rs` MỚI ra đời (ba vỏ, cùng
/// khuôn `commands/cleanup.rs`: `mod wire` lồng trong CÙNG tệp, không đường `.rs` riêng). Đếm
/// lại: **56 plain / 26 async** trên **mười hai** tệp. `commands/mod.rs` nay khai **mười một**
/// `pub mod`.
///
/// 🔵 **CẬP NHẬT 2026-09-17 (Story 4.3)** — `commands/aiconfig.rs` thêm hai vỏ (`ai_config_save_key`·
/// `ai_config_delete_key`, khoá API trong keychain, FR65/FR67/NFR11) — vẫn không tệp `.rs` mới,
/// vẫn mười hai tệp mang lệnh. Đếm lại: **58 plain / 26 async**.
///
/// 🔵 **CẬP NHẬT 2026-09-17 (Story 4.4, Phase 2)** — `commands/promptset.rs` MỚI ra đời (năm
/// vỏ, cùng khuôn `commands/aiconfig.rs`: `mod wire` lồng trong CÙNG tệp). Đếm lại: **63
/// plain / 26 async** trên **mười ba** tệp. `commands/mod.rs` nay khai **mười hai** `pub mod`.
///
/// 🔵 **CẬP NHẬT 2026-09-17 (Story 4.5)** — `commands/promptset.rs` thêm bốn vỏ (xuất/mở-xem-
/// trước/xác nhận/huỷ một lượt nhập `.prompt.md`, FR79/NFR9/AD-48): hai `(async)` (mở hộp
/// thoại) cộng hai plain (giao dịch một hàng, tức thời). Vẫn không tệp `.rs` mới, vẫn mười ba
/// tệp mang lệnh. Đếm lại: **65 plain / 28 async**.
///
/// 🔵 **CẬP NHẬT 2026-09-18 (Story 4.7, Phase 2)** — `commands/aiprompt.rs` MỚI ra đời (hai
/// vỏ plain, Decision 2 spec 4.7: lắp ráp + ghi bản ghi phiên · đọc lại bản ghi đó — không vỏ
/// nào `(async)`, cả hai chỉ đọc/ghi `Store` và một `Mutex` trong phiên, không mở hộp thoại
/// hệ điều hành nào). Đếm lại: **67 plain / 28 async** trên **mười bốn** tệp. `commands/mod.rs`
/// nay khai **mười ba** `pub mod` (⚠️ SỬA 2026-09-18, lượt rà soát build: bản đầu ghi "mười
/// hai" — sai, đếm lại thật `grep -c "^pub mod " src-tauri/src/commands/mod.rs` cho **13**,
/// đúng bằng mười hai tệp cũ cộng `aiprompt` mới; con số cũ mâu thuẫn với chính hunk thêm
/// `pub mod aiprompt;` của dòng ngay trên).
///
/// 🔵 **CẬP NHẬT 2026-09-21 (Story 4.8, Phase 2)** — `commands/aitranslate.rs` MỚI ra đời (hai
/// vỏ plain — `ai_translate_segment` là một `async fn` LITERAL đầu tiên trong kho, viết
/// `#[tauri::command]` TRẦN nên `count_command_attrs_in` (đọc VĂN BẢN dòng thuộc tính, không
/// đọc `asyncness` chữ ký) xếp nó vào cột `plain`; `ai_translate_cancel` bơm một `AtomicU64`).
/// `commands/segment.rs` thêm MỘT vỏ plain (`promote_ai_translation`, AD-47①/③): 14 → 15. Đếm
/// lại: **70 plain / 28 async** trên **mười lăm** tệp. `commands/mod.rs` nay khai **mười bốn**
/// `pub mod`.
///
/// 🔵 **CẬP NHẬT 2026-09-21 (Story 4.9, Phase 2)** — `commands/aitranslate.rs` thêm MỘT vỏ plain
/// nữa: `ai_translate_batch` (dịch theo lô, FR73/AD-22) — cùng lý do `ai_translate_segment` ở
/// trên, một `async fn` LITERAL viết `#[tauri::command]` TRẦN vẫn đếm là `plain` (văn bản dòng
/// thuộc tính, không đọc `asyncness`). Không tệp mới, không hàng `mod` mới, không hàng
/// `blocking_wire_cases()` mới (không `(async)` nào đổi). Đếm lại: **71 plain / 28 async** trên
/// **mười lăm** tệp — 70 + 1 = 71.
///
/// `commands/library.rs` thêm MỘT vỏ plain nữa: `library_list_orphans` (đọc thuần danh sách
/// mồ côi, không `(async)` — cùng lý do `library_list_works`). Không tệp mới, không hàng
/// `blocking_wire_cases()` mới. Đếm lại: **72 plain / 28 async** trên **mười lăm** tệp.
///
/// Ba vỏ của `commands/project/wire.rs`
/// (`preview_import_encoding_from_text` · `rebuild_bilingual_import_preview` ·
/// `remove_url_import_item`) chuyển `plain` → `(async)`: cả ba `.lock()` `PendingImportSourceState`
/// trên luồng chính trong khi `confirm_import_with_encoding`/`confirm_bilingual_import` (đã
/// `(async)`) có thể giữ đúng mutex đó tới N × 20 giây khi đang tải ảnh — đối xứng khoá với hai
/// vỏ xác nhận, không phải một quy tắc nghiệp vụ mới. Không tệp mới, không hàng `mod` mới. Đếm
/// lại: **69 plain / 31 async** trên **mười lăm** tệp — 72 − 3 = 69, 28 + 3 = 31.
///
/// 🔵 **CẬP NHẬT 2026-09-30 (Story 11.7, lô B)** — rà lại toàn bộ 70 vỏ plain theo tiêu chí AI-4
/// D4 (mạng · đọc nguyên tệp/nguyên Library · quét N hàng · keychain · khoá mà một bên giữ lâu
/// hơn có thể ghim), rà theo CẤU TRÚC, chưa bấm giờ. Chín vỏ đổi sang `(async)`: ba vỏ keychain
/// của `aiconfig.rs`, `ai_prompt_assemble` (đọc cả Chương), `open_work` (mở `.atproj`),
/// `tier2_block_set_kept`/`tier2_block_confirm_range`/`preview_chapter_detail` (khoá
/// `PendingImportSourceState` qua `pending_destination`, cùng mutex Quyết định 13 của 11.6) và
/// `glossary_cancel_import` (khoá `PendingImportState` mà `glossary_confirm_import` giữ suốt lượt
/// ghi). `prompt_set_export_many` là vỏ `(async)` mới. Đếm lại: **61 plain / 41 async**.
/// Các vỏ plain còn lại được rà là nhẹ theo cấu trúc (một hàng, một `Mutex`, một `AtomicU64`,
/// hoặc đọc chỉ mục Library đã dựng sẵn) trừ hai nhóm để lại có chủ: các vỏ đọc/ghi
/// `OpenWorkState` (một bên `(async)` giữ guard lâu hơn vẫn ghim được luồng chính — món nợ
/// thu hẹp phạm vi guard riêng, lật `(async)` không chữa được) và `segment.rs`/`chapter.rs`
/// (đường flush của editor, AD-35, cần đo trước khi lật vì `(async)` bỏ thứ tự tuần tự của luồng
/// chính).
///
/// **Cột `why` là một LỜI KHAI CÓ CHỦ, CHƯA ĐO — không phải một phán quyết an toàn (D5).**
/// Một tệp 0 `(async)` ghi ở đây nghĩa là: *chưa ai đo, và đây là người nhận trách nhiệm đo*.
/// Nó KHÔNG nói "các vỏ này an toàn khi chạy đồng bộ". `commands/segment/wire.rs` cố ý để
/// TRỐNG: `commands/segment/import.rs` mang một chú thích nói rằng thời gian CPU trong
/// closure ghi chặn MỌI lượt ghi khác của tiến trình — một lời khai "nhẹ" ở đây sẽ mâu thuẫn với nó.
///
/// **Cột `cases` giữ số hàng của tệp đó trong [`blocking_wire_cases`].** Không có nó, xoá một
/// hàng `cases` đi qua mọi cổng: số `(async)` trong mã nguồn không đổi, nên phép đếm vẫn
/// xanh, và vỏ mất người canh trong im lặng. Với `project.rs` hai con số cố ý LỆCH (9 hàng /
/// 11 `(async)`): `start_url_import` và `reload_url_import_item`
/// mang `(async)` từ Story 6.7 và không có hàng — đúng cái lỗ mà cột `async` bịt.
const COMMAND_FILE_CENSUS: [CommandFileCensusRow; 23] = [
    (
        "src/commands/aiconfig.rs",
        5,
        6,
        6,
        "Quick auto opt-in validates dedicated fields and writes one fixed configuration row, matching plain field-save commands. Quick get/save/delete key share the existing blocking keychain classification; quick field saves write three fixed rows, matching main field saves. MOT PHAN DA DO (Story 11.7 lo B). Ba vo cham keychain (`ai_config_get` do keychain, `ai_config_save_key`, `ai_config_delete_key`) da `(async)`. Ba vo (`ai_config_save_field`/`ai_config_save_fields`/`ai_config_clear_override`) ghi/xoa hang cau hinh, khong keychain; chua ai do chi phi cua chung -- chu: Dev.",
    ),
    (
        "src/commands/aiprompt.rs",
        1,
        1,
        1,
        "MOT PHAN DA DO (Story 11.7 lo B). `ai_prompt_assemble` doc TOAN BO Chuong nen da `(async)`; `ai_prompt_read_record` chi doc mot `Mutex` trong phien (0 dia, 0 mang), nhe theo cau truc -- chua ai do chi phi -- chu: Dev.",
    ),
    (
        "src/commands/aitranslate.rs",
        23,
        1,
        1,
        "Activity snapshot reads only an app-lifetime Mutex, with no disk or network I/O. CHUA DO -- chu: Dev. Nam vo dich (hai o Story 4.8 Phase 2, mot o Story 4.9 Phase 2, mot gui lai prompt da lap o Story 12-12, mot gui lai mot luot da ghi o Story 4-15): \
         `ai_translate_segment`, `ai_translate_batch`, `ai_translate_resend` va `ai_translate_resend_call` deu la `async fn` LITERAL -- than moi \
         ham tu spawn mot luong cua ho boi blocking roi `Handle::block_on` BEN TRONG luong do \
         (xem doc-comment dau `commands/aitranslate.rs`), nen khong ham nao giu `OpenWorkState` \
         xuyen mot luot goi mang co the dai hang chuc giay; `ai_translate_cancel` chi bom mot \
         `AtomicU64`, dung CHUNG cho ca lot dich mot segment lan mot lo. Ca bon la vo \
         `#[tauri::command]` PLAIN ve mat CHU KY thuoc tinh -- `count_command_attrs_in` doc VAN \
         BAN dong thuoc tinh, khong doc `asyncness` cua chu ky ham, nen mot `async fn` mang \
         `#[tauri::command]` tran (khong `(async)`) roi vao cot `plain` dung nhu mot ham dong \
         bo; chua ai do chi phi cua chung tren mot lan sinh dai hoac mot lo nhieu cau. \
         `ai_config_test_connection` cung la `async fn` literal (than tu spawn luong blocking, \
         khong giu `OpenWorkState` xuyen luot goi mang), nen roi vao cot `plain`; \
         `ai_config_test_connection_cancel` chi bom mot `AtomicU64` rieng cua lan kiem tra ket noi; \
         `ai_context_reference_translate` la `async fn` literal cung co che, `ai_context_reference_cancel` chi bom `AtomicU64` khi `run_id` khop luot dang chay (mot `Mutex<Option<u64>>` ngan, khong doc/ghi Store); `quick_ai_config_test_connection` uses the same blocking worker as the main connection test; quick cancellation only updates its independent generation. `quick_translation_lookup` doc mot hang theo chi muc UNIQUE `source_hash` (chua do). `quick_translate_blocks` la `async fn` literal cung co che voi `ai_context_reference_translate` (mot luot goi mang cho toi da `QUICK_BATCH_MAX_BLOCKS` khoi, chua do); `quick_translation_lookup_many` doc mot hang theo chi muc UNIQUE cho moi chu, trong mot lan doc (chua do). `quick_translation_stats` va `quick_translation_count_older` la mot truy van COUNT/GROUP BY tren bang nho cung `metadata` hai tep (chua do); `quick_translation_purge` la `(async)` vi chan tren `WriteTicket::wait` qua DELETE roi VACUUM. `ai_config_list_models` va `quick_ai_config_list_models` la `async fn` literal cung co che voi `ai_config_test_connection` (than tu spawn luong blocking, khong giu `OpenWorkState` xuyen luot goi mang); hai lenh `_cancel` chi bom `AtomicU64` rieng cua lan tai danh sach; `ai_config_stored_models` va `quick_ai_config_stored_models` doc mot hang `ai_model_list` theo khoa chinh (chua do).",
    ),
    (
        "src/commands/proofread.rs",
        9,
        0,
        0,
        "CHUA DO -- chu: Dev. `ai_proofread_segment` la `async fn` literal chay cung co che spawn_blocking cua `ai_translate_segment` (khong giu `OpenWorkState` xuyen luot goi mang); `ai_proofread_cancel` chi bom mot `AtomicU64`. Nam vo ghi nho \"khong phai loi\" la plain: moi vo mot cau INSERT/DELETE/SELECT tren bang nho `proof_ignore`/`proof_scan`, tuc thoi.",
    ),
    ("src/commands/chapter.rs", 5, 6, 6, ""),
    (
        "src/commands/genre.rs",
        4,
        0,
        0,
        "CHUA DO -- chu: Dev. Bon vo doc hoac ghi mot hang nho cua bang `genre` trong `global.db` (29 hang gieo, nguoi dung them it); `genre_delete` them mot lan COUNT tren `library_work`, chua ai do chi phi cua chung.",
    ),
    ("src/commands/shortcuts.rs", 0, 2, 2, ""),
    (
        "src/commands/convention.rs",
        9,
        8,
        8,
        "`convention_scan_chapter`, its progress twin, `convention_scan_segments` and `convention_scan_suggestions` copy what they need under the lock and match after releasing it; `convention_export_tier` and `convention_open_import_preview` open a blocking file dialog, `convention_confirm_import` writes the whole import plan in one transaction and `convention_cancel_import` locks the slot that write holds, so all four are `(async)`; the five rule shells list, add, edit, delete or switch one row and the four `convention_ignore_*` shells run one INSERT, DELETE or SELECT on the Work's `convention_ignore` table, and all stay synchronous so they never interleave with `convention_accept`.",
    ),
    (
        "src/commands/cleanup.rs",
        5,
        0,
        0,
        "CHUA DO -- chu: Dev. Nam vo doc/ghi luat lam sach; chua ai do chi phi cua chung tren \
         mot bo luat lon.",
    ),
    (
        "src/commands/attribution.rs",
        2,
        0,
        0,
        "CHUA DO -- chu: Dev. Hai vo doc/ghi mot hang ten nguoi dich trong `global.db`.",
    ),
    (
        "src/commands/config.rs",
        3,
        0,
        0,
        "CHUA DO -- chu: Dev. Ba vo doc/ghi cau hinh trong `global.db`.",
    ),
    (
        "src/commands/dict.rs",
        4,
        1,
        1,
        "MOT PHAN DA DO. `quick_lookup` chay o moi phim go nen da `(async)`. Bon vo con lai chua ai \
         do o TANG VO -- chu: Dev.",
    ),
    ("src/commands/export.rs", 8, 9, 9, ""),
    ("src/commands/glossary.rs", 10, 11, 11, ""),
    ("src/commands/library.rs", 4, 9, 9, ""),
    ("src/commands/lifecycle.rs", 1, 4, 4, ""),
    (
        "src/commands/update.rs",
        4,
        0,
        0,
        "CHUA DO -- chu: Dev. `update_check`, `update_download` va `update_install` la `async fn` \
         literal (mang hoac spawn_blocking, khong giu khoa nao qua await); `update_open_release_page` \
         chi dung URL da kiem roi goi `open_url`, khong cho.",
    ),
    (
        "src/commands/pinned.rs",
        3,
        0,
        0,
        "CHUA DO -- chu: Dev. Ba vo ghim muc tra cuu.",
    ),
    (
        "src/commands/project/wire.rs",
        4,
        19,
        17,
        "cancel_image_download them plain -- chi bom mot AtomicU64, khong doc/ghi Store, cung lop voi ai_translate_cancel. cancel_import_glossary_estimate them plain -- cung mot AtomicU64.",
    ),
    (
        "src/commands/promptset.rs",
        13,
        3,
        3,
        "Hai vo `prompt_set_choice_get`/`prompt_set_choice_set` doc/ghi MOT cot cua `work` -- tuc thoi, khong `(async)`. MOT PHAN DA DO (Story 4.5, Story 11.7 lo B). Nam vo Story 4.4 (liet ke/tao/doi ten/sua than/xoa) VAN CHUA DO -- chu: Dev, chua ai do chi phi cua chung tren mot thu vien prompt lon. Hai vo Story 4.5 (`prompt_set_confirm_import`/`prompt_set_cancel_import`) khong `(async)` co chu -- mot giao dich MOT hang la tuc thoi. Ba `(async)` (`prompt_set_export`, `prompt_set_export_many`, `prompt_set_open_import_preview`) mo hop thoai he dieu hanh, cung lop voi cac vo Glossary o tren. Bon vo chi dan Proofreader (Story 9-14: hai lenh ghi lua chon, mot lenh hau qua cua xoa; Story 9-15: lenh doc lua chon) plain: moi vo doc/ghi MOT cot `work` hoac MOT hang `config_value`, lenh doc them mot lan liet ke bo proofread cua hai tang, tuc thoi, CHUA DO -- chu: Dev.",
    ),
    // `segment/wire.rs` -- o ghi chu DE TRONG co chu dinh (D5, va Task list AI-4 noi ro "the
    // `segment.rs` note dropped"). Ly do nam o doc-comment cua bang, khong o day: chinh nhom
    // tep do mang mot chu thich o `segment/import.rs` (thoi gian CPU trong closure ghi chan
    // MOI luot ghi khac) mau thuan voi bat ky loi khai "nhe" nao.
    // 🔵 SUA 2026-09-21 (Story 4.8, Phase 2) -- 14 → 15: `promote_ai_translation` (vo PLAIN,
    // mot cau `UPDATE` tuc thoi) them vao.
    // Four `(async)` shells here: `tm_fuzzy_matches` and `tm_concordance` each read every pair of
    // both TM tiers; `save_segment_targets` and `save_chapter_position` ride the typing timers.
    // `accept_tm_fuzzy` and `accept_tm_exact` are plain: one pair read by id, then one `UPDATE`.
    // `ai_proofread_accept` and `ai_proofread_revert` are plain: one text splice, then one `UPDATE`.
    // `convention_replace_chapter` is `(async)`: one transaction over every selected sentence.
    ("src/commands/segment/wire.rs", 22, 5, 5, ""),
    // `tm_list_pairs` is `(async)`: it reads every pair of both TM tiers. `tm_delete_others` is
    // `(async)`: it runs one DELETE per others-side origin in each of two stores.
    // The other three act on the copies of one row, a few statements each.
    ("src/commands/tm.rs", 6, 7, 7, ""),
    (
        "src/lib.rs",
        4,
        0,
        0,
        "CHUA DO -- chu: Dev. Bon vo: `confirm_exit_flush`, va ba lenh `nfr_bench_*` chi ton tai \
         duoi `#[cfg(feature = \"nfr-bench\")]` (mark_and_wait_phase, e7_put_marker, e7_start). \
         Phep dem nay doc VAN BAN NGUON nen no dem ca ba trong MOI ban dung, co hay khong co `--features \
         nfr-bench` -- do la ly do cong nay cho cung mot phan quyet o ca hai ban dung.",
    ),
];

fn census_row(rel: &str) -> Option<&'static CommandFileCensusRow> {
    COMMAND_FILE_CENSUS.iter().find(|row| row.0 == rel)
}

/// 🔴 **Dây bẫy CẤU TRÚC: một lệnh mới, một cách viết lệnh mới, hay cả một tệp mới không thể
/// đi qua trong im lặng.**
///
/// [`the_blocking_wires_run_off_the_main_thread`] canh theo DANH SÁCH: nó nói được vỏ NÀO
/// phải `(async)`, nhưng nó mù với mọi TỆP không có hàng nào.
///
/// **Chứng minh bằng phép đo, và bằng một phép đo THẬT SỰ TÁCH được hai ca** — đo
/// 2026-09-15: thêm vào `commands/cleanup.rs` (0 hàng trong `cases`) một vỏ mới, **thuộc tính
/// và chữ ký trên HAI dòng**:
/// ```ignore
/// #[tauri::command]
/// pub fn ai4_probe_cleanup() {}
/// ```
/// ⇒ `the_blocking_wires_run_off_the_main_thread ... ok`, còn ca này `FAILED` với
/// `cleanup.rs dem duoc 6 plain / 0 (async), … khai 5 plain / 0 (async)`.
///
/// 🔵 **SỬA 2026-09-15 (vòng rà 3) — phép đo ghi ở đây trước đó viết vỏ thăm dò trên MỘT
/// dòng (`#[tauri::command] pub fn ai4_probe_cleanup() {}`), và như thế nó KHÔNG tái lập
/// được kết quả vừa nêu.** Đo lại cả hai cách viết: dạng một dòng cũng làm ca này đỏ, nhưng
/// đỏ ở lỗ ② (`… KHONG dung mot minh tren dong`, `count_command_attrs_in` panic), **không
/// phải** ở lỗ ① (phép so số). Tức là lỗ ① chưa từng có một phép đo hợp lệ đứng sau nó cho
/// tới lượt rà này. Một phép đối chứng đỏ ở SAI nhánh không chứng minh nhánh kia.
/// ⚠️ Phép đo được viết ở đây TRƯỚC đó — gỡ `(async)` khỏi `reload_url_import_item` — KHÔNG
/// tách được hai ca: `project.rs` có hàng trong `cases`, nên vòng đối chứng chiều ÂM của cổng
/// kia cũng đọc số của tệp đó từ bảng này và cũng đỏ. Nó vẫn là bằng chứng rằng bảng bắt được
/// một hồi quy KHÔNG CÓ TÊN trong `cases`, nhưng nó không chứng minh được vế "cổng kia mù".
///
/// Ba lỗ mà ca này bịt: ① một lệnh mới trong một tệp đã phân loại; ② một cách viết thuộc
/// tính lạ (`count_command_attrs` panic, nêu tệp và dòng); ③ cả một tệp `commands/*.rs` mới
/// mang lệnh mà không ai khai.
///
/// ⚠️ **Nó KHÔNG chứng minh gì về an toàn luồng.** Nó đếm văn bản nguồn. Một vỏ `(async)` vẫn
/// có thể giữ khoá xuyên suốt, và một lượt chặn mới len vào qua một lời gọi lồng bên trong đi
/// qua nó không một dòng đỏ — cùng giới hạn đã ghi ở doc-comment cổng kia.
#[test]
fn every_command_bearing_file_is_classified_with_measured_attribute_counts() {
    let mut rows_per_file: std::collections::BTreeMap<&str, usize> = COMMAND_FILE_CENSUS
        .iter()
        .map(|row| (row.0, 0usize))
        .collect();
    for &(rel, _, _) in blocking_wire_cases() {
        *rows_per_file.entry(rel).or_insert(0) += 1;
    }

    for &(rel, want_plain, want_async, want_rows, why) in &COMMAND_FILE_CENSUS {
        // 🔵 THEM 2026-09-15 (AI-4, vong ra 3) -- cot `why` truoc do bi huy vao `_`, nen
        // KHONG assert nao doc no. Doc-comment cua bang khai rang mot tep 0 `(async)` phai
        // mang mot LOI KHAI CO CHU (D5) va rang `segment.rs` co y de TRONG; ca hai menh de
        // ay khong co gi cuong che. Mot hang 0-async moi voi `""` di qua trong im lang.
        // `segment.rs` la ngoai le DUY NHAT va duoc neu dich danh, de mot ngoai le thu hai
        // phai di qua cho nay.
        if want_async == 0 {
            let deliberately_empty = rel == "src/commands/segment/wire.rs";
            assert_eq!(
                why.is_empty(),
                deliberately_empty,
                "`{rel}` co 0 `(async)`. D5 doi mot LOI KHAI CO CHU o cot `why` (chua ai do, \
                 va day la nguoi nhan trach nhiem do) -- tru `src/commands/segment/wire.rs`, co y \
                 de TRONG vi chinh tep do mang chu thich 🔴 mau thuan voi mot loi khai \"nhe\". \
                 Hang nay dang {}.",
                if why.is_empty() {
                    "TRONG"
                } else {
                    "co ghi chu"
                }
            );
        }
        let (plain, asyncs) = count_command_attrs(rel);
        assert_eq!(
            (plain, asyncs),
            (want_plain, want_async),
            "`{rel}` dem duoc {plain} plain / {asyncs} (async), COMMAND_FILE_CENSUS khai \
             {want_plain} plain / {want_async} (async).\n\n\
             Mot lenh MOI, hoac mot vo vua bi go/them `(async)`. Bang nay la mot day bay: no \
             KHONG tu biet ai dung. Phan loai vo do -- neu no CHAN (chan tren mot luot cho, \
             hoac chi phi scale theo kich thuoc tai lieu/tap du lieu) thi cho no `(async)` VA \
             mot hang trong `blocking_wire_cases()`; neu khong thi sua con so o day va noi vi \
             sao."
        );
        assert_eq!(
            rows_per_file[rel], want_rows,
            "`{rel}` co {} hang trong `blocking_wire_cases()`, COMMAND_FILE_CENSUS khai \
             {want_rows}. Xoa mot hang `cases` khong lam doi mot con so `(async)` nao trong ma \
             nguon, nen khong cot nao khac bat duoc -- cot nay bat.",
            rows_per_file[rel]
        );
    }

    // ③ Quet CA CAY -- mot vong dem DOC LAP voi bang tren, khong phai mot phep cong lai cac
    // so vua assert. No tra loi hai cau: tep nao MANG lenh ma khong ai khai, va tong tren
    // TOAN CAY co bang tong da khai khong.
    //
    // Dung lai `all_src_rust_files()` (Story 3.10b). 🔵 SUA 2026-09-15 (AI-4) -- cau truoc
    // noi "ba ban chep", mot con so chua ai dem. Dem that 2026-09-15: **muoi chin** dinh
    // nghia `fn walk(` trong `src-tauri/tests/**` (grep tren toan thu muc), khong phai ba.
    // Ly le khong doi: dung lai, dung them ban nao nua.
    let root = manifest_dir();
    let files = all_src_rust_files();
    // 🔴 SAN QUAN THE, cung khuon cho goi anh em o `:817` va `RS_FLOOR` cua
    // `glossary_boundary.rs`: neu cay quet tra ve rong (sai duong dan, mot lan doi bo cuc),
    // vong duoi khong tim thay gi va ca test XANH OAN -- dung lop "rong im lang" ma
    // `AGENTS.md` goi la lop loi trung tam cua kho nay.
    boundary_scan::assert_population_floor(
        RS_FLOOR_FOR_DIALOG_CHECK,
        files.len(),
        "RS_FLOOR_FOR_DIALOG_CHECK",
        "tep .rs duoi src-tauri/src/**",
    );

    let (mut tree_plain, mut tree_async) = (0usize, 0usize);
    let mut unclassified: Vec<String> = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            // Windows tra `\`; bang tren viet `/`. Khong chuan hoa thi CI Windows do oan.
            .replace('\\', "/");
        let text =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let (plain, asyncs) = count_command_attrs_in(&rel, &text);
        tree_plain += plain;
        tree_async += asyncs;
        if plain + asyncs > 0 && census_row(&rel).is_none() {
            unclassified.push(format!("{rel} ({plain} plain / {asyncs} async)"));
        }
    }
    assert!(
        unclassified.is_empty(),
        "cac tep sau MANG `#[tauri::command…]` nhung khong co hang trong COMMAND_FILE_CENSUS: \
         {unclassified:?}\n\n\
         Mot tep lenh MOI khong duoc di qua trong im lang. Them hang cho no, kem phep dem thuc \
         va -- neu no 0 `(async)` -- mot loi khai CO CHU theo D5 (chua do, ai se do), khong \
         phai mot phan quyet an toan."
    );
    assert_eq!(
        (tree_plain, tree_async),
        (149, 92),
        "dem tren TOAN `src-tauri/src/**` duoc {tree_plain} plain / {tree_async} (async), khai \
         149/92.\n\n\
         Con so nay dem doc lap voi bang tren. Lech o day trong khi tung hang o tren van khop \
         nghia la co lenh nam ngoai mui khai -- nhung mot tep MOI thi assert `unclassified` \
         ngay tren da bat roi, nen truong hop con lai la mot tep DA khai bi doi ten hoac doi \
         cho, va ca hai con so can dem lai."
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// P5 (vòng rà bốn lớp, 2026-08-27) — thứ tự ưu tiên của `resolve_library_root` không có gì
// canh; đảo hai khối `if` vẫn xanh toàn bộ `cargo test` vì `library_root_override()` trả
// `None` trong một bản dựng test thường (feature `wdio` tắt) -- nhánh e2e không chạy được
// để dựng một ca HÀNH VI. Đây là một cổng quét NGUỒN, đúng khuôn hai ca ngay trên.
// ═════════════════════════════════════════════════════════════════════════════════

/// Cắt đúng THÂN HÀM `resolve_library_root` ra khỏi `commands/project/mod.rs` -- không quét cả
/// tệp, để một chuỗi trùng tên ở một hàm KHÁC không làm ca này đỏ/xanh oan.
fn resolve_library_root_body() -> String {
    let path = manifest_dir().join("src/commands/project/mod.rs");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let start = text
        .find("pub fn resolve_library_root<R: tauri::Runtime>(")
        .unwrap_or_else(|| {
            panic!(
                "khong tim thay `pub fn resolve_library_root<R: tauri::Runtime>(` trong {}",
                path.display()
            )
        });
    let after_start = &text[start..];
    // Hàm này ở mức thụt lề 0 (module-level) -- dấu đóng hàm là một dòng chỉ chứa `}`,
    // khác dấu đóng một khối `if`/`match` bên trong (chúng đều thụt lề).
    let close_needle = "\n}\n";
    let end = after_start
        .find(close_needle)
        .unwrap_or_else(|| panic!("khong tim thay dau dong ham cua `resolve_library_root`"));
    after_start[..end].to_owned()
}
/// Vị từ THUẦN: `Ok(())` khi mọi `needle` xuất hiện trong `body` theo ĐÚNG thứ tự đã cho
/// (so vị trí byte của lần khớp ĐẦU TIÊN); `Err(lý do)` nếu không. Tách ra để cổng thật VÀ
/// đối chứng dương/âm dưới đây gọi CHUNG một hàm -- hai bên không thể trôi khỏi nhau.
fn needles_appear_in_order(body: &str, needles: &[&str]) -> Result<(), String> {
    let mut last_pos: Option<usize> = None;
    let mut last_needle = "";
    for needle in needles {
        let Some(pos) = body.find(needle) else {
            return Err(format!("khong tim thay `{needle}`"));
        };
        if let Some(last) = last_pos
            && pos <= last
        {
            return Err(format!(
                "`{needle}` (vi tri byte {pos}) khong dung SAU `{last_needle}` (vi tri byte {last})"
            ));
        }
        last_pos = Some(pos);
        last_needle = needle;
    }
    Ok(())
}

/// **Cổng thật.** Thứ tự ưu tiên là một bất biến VIẾT THÀNH LỜI (doc-comment của chính
/// `resolve_library_root`, và §Always của `5-3-quet-lai-thu-muc.md`: "móc e2e
/// `library_root_override()` giữ thứ tự ưu tiên đầu tiên, trước cả giá trị người dùng cấu
/// hình") -- lý do: bộ e2e dựng cửa sổ THẬT, và nếu một `library_root` sống sót từ một phiên
/// chạy tay trước đó bị đọc TRƯỚC móc e2e, bộ e2e sẽ ghi vào thư mục Library thật của người
/// chạy.
///
/// 🔵 **SỬA (2026-08-27, vòng rà THỨ HAI P2) — needle thứ hai đổi tên, KHÔNG đổi mệnh đề.**
/// `resolve_library_root` nay là một VỎ MỎNG chỉ gọi `resolve_library_root_from(override,
/// configured, default)` (xem P2 — tách hàm THUẦN để có phép kiểm HÀNH VI, thứ cổng nguồn
/// này không thay thế được, chỉ bổ sung: cổng này canh THỨ TỰ TRONG VỎ — ai đó viết lại vỏ
/// bằng tay mà đảo thứ tự đối số vẫn phải bị bắt — còn hành vi THẬT của phép ưu tiên nằm ở
/// `commands::project::tests::resolve_library_root_from_*`). `load_global_config(store)`
/// không còn xuất hiện TRỰC TIẾP trong thân `resolve_library_root` nữa — nó nằm bên trong
/// `resolve_configured_library_root(store)`, hàm THUẦN mới. Needle đổi theo, thứ tự ưu tiên
/// (bất biến thật) thì không đổi.
#[test]
fn resolve_library_root_checks_the_e2e_override_before_the_configured_value_before_the_default() {
    let body = resolve_library_root_body();
    let needles = [
        "library_root_override()",
        "resolve_configured_library_root(store)",
        "default_library_root(app)",
    ];
    needles_appear_in_order(&body, &needles).unwrap_or_else(|reason| {
        panic!(
            "thu tu uu tien trong `resolve_library_root` sai: {reason}. Bat bien duoc ghi trong \
             doc-comment cua chinh ham do va trong story 5.3 (§Always) -- xem \
             `commands/project/mod.rs::resolve_library_root`."
        )
    });
}

/// **Đối chứng dương** — đảo thứ tự trên một chuỗi dựng tay: vị từ PHẢI bắt được, độc lập
/// với nội dung cây nguồn hôm nay (cùng khuôn `a_hand_built_call_or_declaration_line_is_caught`
/// của `library_index_boundary.rs`).
#[test]
fn the_order_predicate_would_actually_flag_a_reversed_order() {
    let reversed_body = "fn resolve_library_root() {
    resolve_library_root_from(
        default_library_root(app),
        resolve_configured_library_root(store),
        library_root_override(),
    )
}";
    let needles = [
        "library_root_override()",
        "resolve_configured_library_root(store)",
        "default_library_root(app)",
    ];
    assert!(
        needles_appear_in_order(reversed_body, &needles).is_err(),
        "vi tu KHONG bat duoc mot chuoi dung tay co thu tu DAO NGUOC -- cong nay dang mu"
    );
}

/// **Đối chứng âm** — thứ tự ĐÚNG trên một chuỗi dựng tay không được báo lỗi oan.
#[test]
fn the_order_predicate_does_not_flag_the_correct_order() {
    let correct_body = "fn resolve_library_root() {
    resolve_library_root_from(
        library_root_override(),
        resolve_configured_library_root(store),
        default_library_root(app),
    )
}";
    let needles = [
        "library_root_override()",
        "resolve_configured_library_root(store)",
        "default_library_root(app)",
    ];
    assert!(
        needles_appear_in_order(correct_body, &needles).is_ok(),
        "vi tu bao loi OAN tren mot chuoi co thu tu DUNG"
    );
}

/// 🔴 **Vé ghi phải mang `#[must_use]`, VÀ `unused_must_use` phải ở mức `deny` — ba vế, một
/// cổng** (Cụm C, C5, Ice chốt 2026-08-25).
///
/// **Vì sao cổng này tồn tại, đo được chứ không suy:** bản vá C5 gồm hai vế — thuộc tính trên
/// hai kiểu vé, và `[lints.rust] unused_must_use = "deny"` trong `Cargo.toml` nâng cảnh báo
/// thành lỗi biên dịch. Đo 2026-08-25, mỗi lượt khôi phục ngay: gỡ dòng `deny` khỏi
/// `Cargo.toml` ⇒ `cargo test --locked` **703 xanh, 0 đỏ**; gỡ `#[must_use]` khỏi
/// `WriteTicket` ⇒ cũng **703 xanh, 0 đỏ**, exit 0. ⇒ Trước khi có ca này, **cả hai vế của
/// bản vá có thể biến mất mà không một dòng đỏ nào** — vì hôm nay 0 chỗ trong kho thả một vé,
/// nên không có chỗ nào cho lint nổ. Doctest `compile_fail` ở `WriteTicket` canh đúng **cơ
/// chế** Rust trên một kiểu THẾ THÂN (kiểu thật là `pub(crate)`, doctest luôn biên dịch như
/// một crate ngoài nên không gọi tới được) — nó không canh chỗ nối tới mã sản phẩm. Ca này
/// canh đúng chỗ nối đó.
///
/// ⚠️ **Giới hạn thật, ghi ra thay vì làm tròn lên:** cổng này đọc **văn bản nguồn**. Nó
/// khẳng định thuộc tính CÓ MẶT và dòng lint CÓ MẶT; nó không chứng minh một vé bị thả sẽ đỏ
/// — vế đó do chính trình biên dịch giữ, và chỉ nổ khi có một chỗ thả thật. Nó cũng KHÔNG
/// bắt được ca `let ticket = …?;` rồi để biến rơi khỏi phạm vi: không lint nào trong Rust hôm
/// nay bắt ca đó (xem doc-comment của `WriteTicket`).
#[test]
fn the_write_tickets_are_must_use_and_the_lint_that_gives_it_teeth_is_denied() {
    // Ba vế đi CÙNG NHAU, MỘT ca, MỘT danh sách -- tách thành ba cổng thì một lượt xét lại
    // rất dễ chỉ chạm một vế, đúng khuôn "MOT ca, MOT danh sach" mà
    // `the_blocking_wires_run_off_the_main_thread` ngay trên đã đặt.
    let cases = [
        (
            "src/core/store/writer.rs",
            "#[must_use]\npub(crate) struct WriteTicket<T> {",
            "the mot ve ghi da xep hang doi -- tha no la tha TRON ket qua commit/rollback va \
             moi `StoreError` di cung",
        ),
        (
            "src/core/glossary/candidate_store.rs",
            "#[must_use]\npub(crate) struct ImportScanWriteTicket {",
            "vo boc mien Glossary boc mot `WriteTicket` ben trong -- phai mang lai dung rang \
             buoc, khong thua huong tu kieu ben trong no",
        ),
    ];

    for (rel, needle, why) in cases {
        let path = manifest_dir().join(rel);
        let text =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        assert!(
            text.contains(needle),
            "`{rel}` khong con mang `{needle}` -- {why}. Kho KHONG co cong `cargo fmt` (da \
             grep `.githooks/pre-push`), nen ca nay so khop CHUOI NGUYEN VAN nhieu dong -- MOT \
             lan dinh dang lai VO Y (cach thut, xuong dong) se lam ca do voi mot cau doc nhu \
             mot hoi quy that. Doc TRUOC KHI SUA: neu `{rel}` mo (hoac mot `git diff`) cho \
             thay `#[must_use]` VAN CON tren dong ngay truoc struct -- chi khac dinh dang/\
             khoang trang -- thi day KHONG phai bug, cap nhat chuoi moc `needle` o tren cho \
             khop hinh dang moi va CUNG LUOT do (khong sua rieng phan chu ky). Neu `#[must_use]` \
             THAT SU bi go khoi kieu thi do LA bug -- dung sua ca test cho het do, khoi phuc \
             thuoc tinh."
        );
    }

    // Ve thu ba: thuoc tinh khong co rang neu lint van la warn-by-default. Doc `Cargo.toml`
    // va bo dong chu thich -- khoi chu thich ngay tren muc `[lints.rust]` CO nhac lai chuoi
    // `unused_must_use`, nen mot phep `contains` tran se xanh oan khi dong that bi comment ra.
    let cargo_path = manifest_dir().join("Cargo.toml");
    let cargo = fs::read_to_string(&cargo_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", cargo_path.display()));
    let has_deny = cargo
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .any(|l| l == r#"unused_must_use = "deny""#);
    assert!(
        has_deny,
        "`Cargo.toml` khong con dong `unused_must_use = \"deny\"` o muc `[lints.rust]` (dong \
         bi comment ra cung tinh la khong con). Thieu no thi `#[must_use]` tren hai kieu ve \
         chi con la mot CANH BAO -- exit 0 tren mot san pham dang hong, dung thu ma \
         AGENTS.md cam. Da do (2026-08-25): go rieng dong nay (giu `#[must_use]` tren ca hai \
         kieu) khong lam `cargo build`/`cargo test` do o cho nao khac -- con so ca test tong \
         cua bo se doi theo tung lan repo them/bot ca, nen KHONG neu mot con so co dinh o day \
         de tranh dung lop rot ma chinh mon no dang canh."
    );
}

/// 🔴 **Cụm F ④ (2026-08-26, sửa vòng rà 1) — `commands/glossary.rs` phải gọi
/// `guarded_dict_layers` DÙNG CHUNG ở CẢ HAI vỏ `glossary_marks_for_chapter`/
/// `glossary_pending_candidates` TRƯỚC khi rơi về `&empty_layers`.**
///
/// Trước bản vá cụm F, cả hai vỏ tự viết `layers.as_deref().unwrap_or(&empty_layers)` mà
/// KHÔNG qua `guarded_dict_layers` — gộp "chưa từng `app.manage`" (lỗi cấu hình `setup()`,
/// đáng chẩn đoán) với "đã quản lý nhưng rỗng" (AD-25, bình thường) vào MỘT nhánh im lặng,
/// đúng anti-pattern mà doc-comment của `commands/project/glossary_scan.rs::guarded_dict_layers` gọi tên
/// hai ngày TRƯỚC nó. Hình dạng ĐÚNG (vòng rà 1, Ice chốt) là một COMBINATOR, không một
/// khối `match`/`if let` viết tay: `guarded_dict_layers(...).unwrap_or(&empty_layers)` —
/// một khối `match` ở đây có nhánh để gõ nhầm mà 0 phép kiểm nào chạy qua (vỏ `wire::`
/// không gọi được từ `tests/**`), còn một combinator thì không có nhánh nào để đảo.
///
/// **Vì sao cổng này là một phép so CẤU TRÚC, không phải một chuỗi literal.** Bản đầu của
/// cổng này so `code_only.contains("unwrap_or(&empty_layers)")` — literal, gắn chết tên
/// biến `empty_layers`. Cùng anti-pattern dưới một tên biến KHÁC (`unwrap_or(&empty)` —
/// đúng tên mà ba chỗ hợp lệ ở `commands/dict.rs` dùng, xem `dict.rs:61-64`) đi lọt hoàn
/// toàn. Cổng dưới đây neo vào `layers.as_deref()` — lời gọi DUY NHẤT biến `Option<&Store<
/// DictLayers>>` (từ `try_state`) thành `Option<&DictLayers>`, bất kể chỗ gọi sau đó rơi về
/// đâu bằng tên biến gì — và đòi MỌI câu lệnh chứa cụm đó cũng phải chứa `guarded_dict_
/// layers(` trong cùng câu lệnh. Đổi tên biến `empty_layers` thành bất cứ gì không né được
/// cổng này; chỉ có cách BỎ hẳn `guarded_dict_layers(` mới né được, và đó chính là điều cấm.
///
/// **Đã sửa (vòng rà 1) ba khuyết tật của bản đầu:**
/// (a) bộ lọc chỉ bỏ dòng mở đầu bằng `//`, sót dòng mở đầu bằng `*` của một khối `/* … */`
/// — một chú thích khối nhắc chuỗi cấm sẽ làm cổng đỏ oan. Khuôn đúng chép từ `:625` cùng
/// tệp: lọc CẢ `//` lẫn `*`.
/// (b) phép so literal ở trên.
/// (c) `call_count >= 2` lỏng hơn cần thiết — đổi `== 2`, đúng khuôn đếm TUYỆT ĐỐI của
/// [`the_blocking_wires_run_off_the_main_thread`] ngay trên (một cổng đếm `>=` không bắt
/// được việc thêm một chỗ gọi THỨ BA lặng lẽ mà quên xoá một trong hai chỗ cũ).
///
/// **Đối chứng GỠ-CHỖ-NỐI (§Boundaries cụm F):** đổi MỘT trong hai vỏ từ
/// `guarded_dict_layers(...).unwrap_or(&empty_layers)` sang `layers.as_deref().unwrap_or(&empty)`
/// (bỏ hẳn `guarded_dict_layers(`, đổi cả tên biến fallback để chứng minh cổng không neo
/// vào TÊN BIẾN) ⇒ ca này phải ĐỎ, nêu đích danh câu lệnh vi phạm.
#[test]
fn commands_glossary_uses_the_shared_guarded_dict_layers_helper_not_a_bare_unwrap_or_empty() {
    let path = manifest_dir().join("src/commands/glossary.rs");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

    // ⚠️ Chỉ dòng MÃ, không phải toàn văn bản: chú thích cạnh hai chỗ gọi (2026-08-26) tự
    // NHẮC TỚI đúng cụm bị canh để giải thích lý do -- một phép `contains` toàn văn bản sẽ
    // tự bắt nhầm chính lời giải thích đó. Cùng kỷ luật mà `glossary_boundary.rs::only_
    // glossary_and_schema_may_name_glossary_tables` dùng cho `FORBIDDEN_TABLES`. Lọc CẢ
    // `//` lẫn `*` (khuôn `:625` cùng tệp) -- bỏ sót `*` để lọt một khối `/* … */`.
    //
    // 🔴 P4 (vòng rà 2, 2026-08-26) -- bộ lọc trên chỉ loại dòng MỞ ĐẦU bằng `//`/`*`, không
    // cắt một chú thích CUỐI DÒNG (`code; // ghi chú`). Vì các dòng được nối bằng MỘT
    // KHOẢNG TRẮNG (`join(" ")`), KHÔNG bằng một DÒNG MỚI, phần sau `//` của một chú thích
    // cuối dòng không hề bị che -- nó dán THẲNG vào câu lệnh kế tiếp qua đúng một dấu cách,
    // tức vừa có thể tạo ra một trận khớp GIẢ (chữ trong chú thích vô tình ghép với mã xung
    // quanh thành một chuỗi trùng khớp) vừa có thể NUỐT một vi phạm thật (một `;` nằm trong
    // văn bản chú thích cắt sai một câu lệnh của `violations` bên dưới thành hai mảnh,
    // không mảnh nào tự đủ để bị bắt). Cắt phần cuối dòng bắt đầu từ `//` trước khi nối --
    // ⚠️ giới hạn ghi thẳng: đây là một phép cắt THÔ (không hiểu chuỗi ký tự chứa hai dấu
    // gạch chéo liền nhau bên trong dấu nháy kép), an toàn cho tệp này vì đã đo (grep tìm
    // chuỗi mã mang hai dấu gạch chéo liền nhau trong dấu nháy kép trên `commands/
    // glossary.rs` -- 0 kết quả).
    let code_only: String = text
        .lines()
        .map(str::trim_start)
        .filter(|l| !l.starts_with("//") && !l.starts_with('*'))
        .map(|l| l.find("//").map_or(l, |idx| &l[..idx]))
        .collect::<Vec<_>>()
        .join(" ");

    let call_count = code_only.matches("guarded_dict_layers(").count();
    assert_eq!(
        call_count, 3,
        "`commands/glossary.rs` goi `guarded_dict_layers(` {call_count} lan trong PHAN MA -- \
         can DUNG BA, mot cho `glossary_marks_for_chapter`, mot cho `glossary_pending_\
         candidates` (Cum F ④) va mot cho `glossary_rescan_import_candidates`. Khac ba (thieu hoac thua) nghia la mot vo dang doc DictLayers \
         khong qua ham dung chung, mat chan doan dung be mat goi ma `guarded_dict_layers` \
         them vao, hoac mot chо goi thu tu lang le xen vao ma khong ai xet lai con so nay."
    );

    // 🔴 Phép so CẤU TRÚC: MỌI câu lệnh (cắt bởi `;`, sau khi đã gộp mọi dòng thành MỘT
    // chuỗi phẳng ở trên -- nên một lời gọi trải nhiều dòng qua rustfmt vẫn nằm TRỌN trong
    // một "câu lệnh" ở đây) chứa `layers.as_deref()` -- điểm DUY NHẤT biến `Option<&DictLayers>`
    // ra khỏi `try_state` -- cũng phải chứa `guarded_dict_layers(`. Neo vào lời gọi đó, KHÔNG
    // neo vào tên biến `empty_layers`/`empty` mà chỗ gọi rơi về.
    let violations: Vec<&str> = code_only
        .split(';')
        .filter(|stmt| stmt.contains("layers.as_deref()") && !stmt.contains("guarded_dict_layers("))
        .collect();
    assert!(
        violations.is_empty(),
        "{} cau lenh goi `layers.as_deref()` (diem DUY NHAT mo `Option<&DictLayers>` tu \
         `try_state`) ma KHONG qua `guarded_dict_layers(` truoc khi roi ve gia tri du phong:\n{}\n\n\
         Day dung la anti-pattern ma doc-comment cua `commands/project/glossary_scan.rs::guarded_dict_layers` \
         da goi ten: gop ca \"DictLayers chua tung duoc quan ly\" (loi setup(), dang chan doan) \
         voi \"da quan ly nhung rong\" (AD-25, binh thuong) vao MOT nhanh im lang -- du chо goi \
         roi ve gia tri du phong duoi ten bien nao. Dung `guarded_dict_layers(...).unwrap_or(&empty_layers)`.",
        violations.len(),
        violations.join("\n---\n")
    );
}

/// 🔴 **P3 (vòng rà 2, 2026-08-26) — cổng trên KHÔNG canh tham số `surface`.** Hoán hai
/// literal (`"marks_for_chapter"` sang chỗ gọi của `glossary_pending_candidates` và ngược
/// lại) giữ nguyên `call_count == 2` VÀ giữ nguyên phép so cấu trúc ở trên (cả hai vẫn gọi
/// `guarded_dict_layers(` trên một câu lệnh chứa `layers.as_deref()`) — cổng phía trên XANH,
/// trong khi mục đích của tham số `surface` (chẩn đoán `eprintln!` nêu ĐÚNG bề mặt đang gọi,
/// §Boundaries cụm F: *"không in `[import_scan]` cho một lượt `marks_for_chapter`"*) đã hỏng
/// hoàn toàn — một chẩn đoán trỏ sai tên hàm còn tệ hơn không chẩn đoán.
///
/// Khuôn đọc-nguồn chép từ `the_blocking_wires_run_off_the_main_thread` ngay trên trong tệp
/// này: tìm chữ ký vỏ `wire::` bằng marker, cắt thân hàm tới `#[tauri::command` KẾ TIẾP (hoặc
/// hết tệp), rồi khẳng định literal ĐÚNG nằm TRONG thân hàm đó — không phải "literal có mặt ở
/// đâu đó trong tệp" (phép `contains` toàn văn bản sẽ xanh dù hai literal đã hoán chỗ, vì cả
/// hai vẫn tồn tại TRONG TỆP, chỉ sai VỊ TRÍ).
///
/// **Đối chứng GỠ-CHỖ-NỐI:** hoán hai literal ⇒ ca này phải ĐỎ, nêu đích danh vỏ nào mang
/// literal sai.
#[test]
fn the_guarded_dict_layers_surface_literal_names_the_wire_it_actually_sits_in() {
    let path = manifest_dir().join("src/commands/glossary.rs");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));

    let cases: [(&str, &str, &str); 2] = [
        (
            "glossary_marks_for_chapter",
            "pub fn glossary_marks_for_chapter(
        app: tauri::AppHandle",
            "\"marks_for_chapter\"",
        ),
        (
            "glossary_pending_candidates",
            "pub fn glossary_pending_candidates<R: tauri::Runtime>(
        app: tauri::AppHandle<R>",
            "\"pending_candidates\"",
        ),
    ];

    for (name, fn_start_marker, expected_literal) in cases {
        let fn_start = text.find(fn_start_marker).unwrap_or_else(|| {
            panic!(
                "khong tim thay chu ky vo `{name}` (`{fn_start_marker}`) trong commands/glossary.rs \
                 -- chu ky da doi? cap nhat marker cua ca test nay CUNG LUOT."
            )
        });
        let after_start = &text[fn_start + fn_start_marker.len()..];
        let fn_end_rel = after_start
            .find("#[tauri::command")
            .unwrap_or(after_start.len());
        let body = &after_start[..fn_end_rel];

        assert!(
            body.contains("guarded_dict_layers("),
            "than vo `{name}` khong con goi `guarded_dict_layers(` -- chu ky da doi, hoac cong \
             nay can cap nhat CUNG LUOT voi bat ky lan sua cau truc nao."
        );
        assert!(
            body.contains(expected_literal),
            "than vo `{name}` goi `guarded_dict_layers(...)` nhung KHONG mang literal \
             {expected_literal} trong chinh than no -- tham so `surface` da bi hoan/sua sai, \
             mat het gia tri chan doan ma tham so do duoc them vao de dat (Cum F ④, vong ra 2 P3)."
        );
    }
}

fn release_workflow_text() -> String {
    let path = repo_root()
        .join(".github")
        .join("workflows")
        .join("release.yml");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Code lines of the job `name` (from `  name:` at two-space indent to the next job).
fn release_job_lines(raw: &str, name: &str) -> Vec<String> {
    let header = format!("  {name}:");
    let mut in_job = false;
    let mut out = Vec::new();
    let mut in_jobs = false;
    for line in code_lines(raw) {
        if line.trim_end() == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job_header =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_job_header {
            in_job = line.trim_end() == header;
            continue;
        }
        if in_job {
            out.push(line.to_owned());
        }
    }
    out
}

fn permission_keys(lines: &[String]) -> Vec<String> {
    let at = lines.iter().position(|l| l.trim() == "permissions:");
    let Some(at) = at else { return Vec::new() };
    let indent = lines[at].len() - lines[at].trim_start().len();
    lines[at + 1..]
        .iter()
        .take_while(|l| l.len() - l.trim_start().len() > indent)
        .map(|l| l.trim().to_owned())
        .collect()
}

#[test]
fn only_the_publish_job_may_write_contents() {
    let raw = release_workflow_text();
    let publish = release_job_lines(&raw, "publish");
    let build = release_job_lines(&raw, "build");
    assert!(
        !publish.is_empty() && !build.is_empty(),
        "release.yml lost its build/publish jobs"
    );

    let publish_perms = permission_keys(&publish);
    assert!(
        publish_perms.contains(&"contents: write".to_owned()),
        "job `publish` phải tự khai `contents: write`; thấy {publish_perms:?}"
    );
    assert!(
        publish_perms
            .iter()
            .all(|p| p == "contents: write" || p == "actions: read"),
        "job `publish` chỉ được thêm `actions: read` ngoài `contents: write`; thấy {publish_perms:?}"
    );
    assert!(
        !permission_keys(&build).iter().any(|p| p.contains("write")),
        "job `build` không được có quyền ghi"
    );

    let top: Vec<&str> = code_lines(&raw)
        .into_iter()
        .take_while(|l| l.trim_end() != "jobs:")
        .collect();
    let at = top
        .iter()
        .position(|l| l.trim() == "permissions:")
        .expect("release.yml has a workflow-level `permissions:`");
    assert_eq!(top.get(at + 1).map(|l| l.trim()), Some("contents: read"));
    assert_eq!(
        raw.matches("contents: write").count(),
        1,
        "`contents: write` chỉ được xuất hiện một lần, ở job `publish`"
    );
}

#[test]
fn publish_job_needs_build_and_runs_only_on_v_tags() {
    let publish = release_job_lines(&release_workflow_text(), "publish");
    let trimmed: Vec<&str> = publish.iter().map(|l| l.trim()).collect();
    assert!(
        trimmed.contains(&"needs: build"),
        "`publish` phải `needs: build`"
    );
    assert!(
        trimmed.contains(&"if: github.ref_type == 'tag' && startsWith(github.ref_name, 'v')"),
        "`publish` phải bị chặn trên tag `v*`, workflow_dispatch không được tạo release"
    );
}

#[test]
fn publish_refuses_unless_ci_succeeded_on_the_same_commit_before_creating_the_release() {
    let publish = release_job_lines(&release_workflow_text(), "publish");
    let position = |needle: &str| publish.iter().position(|l| l.contains(needle));
    let list = position("gh run list --workflow ci.yml --commit \"$GITHUB_SHA\"")
        .expect("`publish` phải tra `ci.yml` trên đúng `$GITHUB_SHA`");
    let verdict = position(r#"select(.status == "completed" and .conclusion == "success")"#)
        .expect("`publish` phải đòi một run `ci.yml` completed + success");
    let create = position("gh release create").expect("`publish` tạo release");
    assert!(
        list < verdict && verdict < create,
        "kiểm CI xanh phải đứng trước `gh release create`"
    );
}

#[test]
fn release_command_pins_notes_file_verify_tag_and_latest_without_clobber() {
    let raw = release_workflow_text();
    let creates: Vec<&str> = code_lines(&raw)
        .into_iter()
        .filter(|l| l.contains("gh release create"))
        .collect();
    assert_eq!(
        creates.len(),
        1,
        "đúng một lệnh `gh release create`; thấy {creates:?}"
    );
    let line = creates[0];
    for flag in [
        "--notes-file \"$RUNNER_TEMP/release/release-body.md\"",
        "--verify-tag",
        "--latest",
    ] {
        assert!(
            line.contains(flag),
            "lệnh tạo release thiếu `{flag}`: `{line}`"
        );
    }
    for banned in ["--clobber", "--draft"] {
        assert!(
            !line.contains(banned),
            "lệnh tạo release có `{banned}`: `{line}`"
        );
    }
    assert!(
        !code_lines(&raw).iter().any(|l| l.contains("--clobber")),
        "release.yml không được dùng `--clobber`"
    );
}

#[test]
fn publish_computes_checksums_before_creating_the_release_and_attaches_them() {
    let publish = release_job_lines(&release_workflow_text(), "publish");
    let position = |needle: &str| publish.iter().position(|l| l.contains(needle));
    let sums = position("node scripts/release-checksums.mjs --notes .github/release-notes.md")
        .expect("`publish` phải chạy `scripts/release-checksums.mjs` với ghi chú tĩnh");
    let create = position("gh release create").expect("`publish` tạo release");
    for installer in [r#""${DMGS[0]}""#, r#""${MSIS[0]}""#] {
        assert!(
            publish[sums].contains(installer),
            "lệnh tính checksum thiếu {installer}: `{}`",
            publish[sums]
        );
    }
    assert!(
        sums < create,
        "tính checksum phải đứng trước `gh release create`"
    );
    assert!(
        publish[create].contains("SHA256SUMS.txt"),
        "lệnh tạo release phải đính `SHA256SUMS.txt`: `{}`",
        publish[create]
    );
}

/// Positional arguments of a release-workflow command line; a flag outside `value_flags` and
/// `bare_flags` panics instead of being guessed at.
fn positional_arguments(tokens: &[&str], value_flags: &[&str], bare_flags: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i];
        if value_flags.contains(&t) {
            i += 2;
        } else if bare_flags.contains(&t) {
            i += 1;
        } else if t.starts_with("--") {
            panic!("cờ chưa biết `{t}` trong lệnh release: thêm nó vào danh sách cờ của test");
        } else {
            out.push(t.to_string());
            i += 1;
        }
    }
    out
}

#[test]
fn publish_checksum_command_passes_a_size_report_for_every_os() {
    let publish = release_job_lines(&release_workflow_text(), "publish");
    let line = publish
        .iter()
        .find(|l| l.contains("node scripts/release-checksums.mjs"))
        .expect("`publish` phải chạy `scripts/release-checksums.mjs`");
    for os in ["macOS", "Windows"] {
        let pair = format!("--sizes size-reports/nfr6-sizes-{os}/sizes.json");
        assert!(
            line.contains(&pair),
            "lệnh checksum thiếu báo cáo kích thước của {os} (`{pair}`): mục NFR6 sẽ mất khỏi ghi chú phát hành: `{line}`"
        );
    }
}

#[test]
fn every_release_asset_has_a_checksum() {
    let publish = release_job_lines(&release_workflow_text(), "publish");
    let tokens_after = |marker: &str, from: &str| -> Vec<String> {
        let line = publish
            .iter()
            .find(|l| l.contains(marker))
            .unwrap_or_else(|| panic!("`publish` thiếu lệnh `{marker}`"));
        let at = line
            .find(from)
            .unwrap_or_else(|| panic!("`{from}` không có trong `{line}`"));
        line[at + from.len()..]
            .split_whitespace()
            .map(str::to_string)
            .collect()
    };
    let sums_tokens = tokens_after(
        "node scripts/release-checksums.mjs",
        "release-checksums.mjs",
    );
    let sums_refs: Vec<&str> = sums_tokens.iter().map(String::as_str).collect();
    let hashed: std::collections::BTreeSet<String> =
        positional_arguments(&sums_refs, &["--notes", "--out-dir", "--sizes"], &[])
            .into_iter()
            .collect();
    let create_tokens = tokens_after("gh release create", "gh release create");
    let create_refs: Vec<&str> = create_tokens.iter().map(String::as_str).collect();
    let mut positional = positional_arguments(
        &create_refs,
        &["--title", "--notes-file", "--notes"],
        &["--verify-tag", "--latest"],
    );
    assert!(!positional.is_empty(), "`gh release create` thiếu tag");
    positional.remove(0);
    let attached: std::collections::BTreeSet<String> = positional.into_iter().collect();
    let mut expected = hashed.clone();
    expected.insert(r#""$RUNNER_TEMP/release/SHA256SUMS.txt""#.to_string());
    let unhashed: Vec<_> = attached.difference(&expected).collect();
    assert!(
        unhashed.is_empty(),
        "asset đính vào release nhưng không có checksum trong SHA256SUMS.txt: {unhashed:?}"
    );
    let unattached: Vec<_> = expected.difference(&attached).collect();
    assert!(
        unattached.is_empty(),
        "tệp có checksum (hoặc SHA256SUMS.txt) nhưng không đính vào release: {unattached:?}"
    );
}

#[test]
fn release_notes_state_the_build_is_not_signed_or_notarized() {
    let path = repo_root().join(".github").join("release-notes.md");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    assert!(
        text.contains("không được ký số và không được notarize"),
        "ghi chú phát hành phải nói thẳng bản cài không ký số và không notarize"
    );
}

#[test]
fn install_guide_keeps_its_sections_checksum_commands_and_every_image() {
    let root = repo_root();
    let guide_path = root.join("INSTALL.md");
    let guide = fs::read_to_string(&guide_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", guide_path.display()));
    let script = fs::read_to_string(root.join("scripts").join("release-checksums.mjs"))
        .expect("read scripts/release-checksums.mjs");

    assert!(
        guide.contains("không được ký số và không được notarize"),
        "INSTALL.md phải nói thẳng bản cài không ký số và không notarize"
    );
    for heading in ["\n## macOS\n", "\n## Windows\n"] {
        assert!(
            guide.contains(heading),
            "INSTALL.md thiếu phần `{}`",
            heading.trim()
        );
    }
    for step in ["More info", "Run anyway", "Open Anyway", "Keep"] {
        assert!(guide.contains(step), "INSTALL.md thiếu bước `{step}`");
    }
    assert_eq!(
        guide.matches("đừng mở tệp").count(),
        2,
        "INSTALL.md phải nói cách xử lý khi hash lệch ở cả phần macOS lẫn Windows"
    );

    for template in [
        "shasum -a 256 ${mac}",
        "shasum -a 256 -c --ignore-missing SHA256SUMS.txt",
        "Get-FileHash .\\\\${win} -Algorithm SHA256",
    ] {
        assert!(
            script.contains(template),
            "scripts/release-checksums.mjs không còn dòng `{template}`; INSTALL.md phải đổi theo"
        );
    }
    let version = read_json("tauri.conf.json")["version"]
        .as_str()
        .expect("tauri.conf.json mang `version`")
        .to_string();
    for command in [
        format!("shasum -a 256 thoixao_{version}_universal.dmg"),
        "shasum -a 256 -c --ignore-missing SHA256SUMS.txt".to_string(),
        format!("Get-FileHash .\\thoixao_{version}_x64_en-US.msi -Algorithm SHA256"),
    ] {
        assert!(
            guide.lines().any(|l| l == command),
            "INSTALL.md thiếu dòng lệnh checksum `{command}` đúng chữ của releaseBody() và đúng \
             phiên bản {version} của tauri.conf.json"
        );
    }

    let mut images = 0;
    for line in guide.lines() {
        let mut rest = line;
        while let Some(at) = rest.find("](") {
            let after = &rest[at + 2..];
            let Some(end) = after.find(')') else { break };
            let target = &after[..end];
            if rest[..at].contains("![") && !target.starts_with("http") {
                images += 1;
                assert!(
                    root.join(target).is_file(),
                    "INSTALL.md trỏ tới ảnh không có thật: `{target}`"
                );
            }
            rest = &after[end..];
        }
    }
    assert!(images > 0, "INSTALL.md không có ảnh nào");
    let dir = root.join("install-guide");
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("directory entry").path();
        if path.extension().and_then(|x| x.to_str()) != Some("png") {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("utf-8 name");
        assert!(
            guide.contains(&format!("](install-guide/{name})")),
            "ảnh `install-guide/{name}` không được INSTALL.md dẫn tới"
        );
    }

    let notes = fs::read_to_string(root.join(".github").join("release-notes.md"))
        .expect("read .github/release-notes.md");
    assert!(
        notes.contains("https://github.com/vannamhh/ThoiXao/blob/master/INSTALL.md"),
        "ghi chú phát hành phải liên kết tới INSTALL.md"
    );
    assert!(
        !notes.contains("sẽ có ở một bản phát hành sau"),
        "ghi chú phát hành còn câu hứa hướng dẫn ở bản sau"
    );
}

#[test]
fn version_check_precedes_every_tauri_build_and_macos_builds_universal() {
    let raw = release_workflow_text();
    let lines = code_lines(&raw);
    let check = lines
        .iter()
        .position(|l| l.contains("node scripts/check-release-version.mjs"))
        .expect("release.yml phải chạy scripts/check-release-version.mjs");
    let builds: Vec<(usize, &&str)> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains("npx tauri build"))
        .collect();
    assert!(!builds.is_empty());
    for (at, line) in &builds {
        assert!(
            check < *at,
            "bước kiểm phiên bản phải đứng trước mọi `tauri build`: `{line}`"
        );
    }
    let mac: Vec<&str> = builds
        .iter()
        .map(|(_, l)| **l)
        .filter(|l| l.contains("dmg"))
        .collect();
    assert_eq!(
        mac.len(),
        1,
        "đúng một dòng `tauri build` macOS; thấy {mac:?}"
    );
    assert!(
        mac[0].contains("--target universal-apple-darwin"),
        "dòng `tauri build` macOS phải mang `--target universal-apple-darwin`: `{}`",
        mac[0]
    );
    // tauri-cli 2.11.4 deletes bundle/macos/*.app after packing the .dmg unless `app` is
    // requested too, and the inspect step reads that .app.
    assert!(
        mac[0].contains("--bundles app,dmg"),
        "dòng `tauri build` macOS phải xin `--bundles app,dmg`, không thì `.app` bị xoá sau khi \
         đóng `.dmg` và bước kiểm bản cài thấy 0 `.app`: `{}`",
        mac[0]
    );
}

#[test]
fn bundle_resources_never_rename_a_file_because_msi_keeps_the_source_name() {
    for rel in ["tauri.conf.json", "tauri.release.conf.json"] {
        let conf = read_json(rel);
        let resources = conf["bundle"]["resources"]
            .as_object()
            .unwrap_or_else(|| panic!("`bundle.resources` của {rel} là một map"));
        for (source, target) in resources {
            let target = target.as_str().expect("resource targets are strings");
            let source_name = source.rsplit('/').next().unwrap_or(source);
            let ok = if source_name.contains('*') {
                target.ends_with('/')
            } else {
                target.rsplit('/').next() == Some(source_name)
            };
            assert!(
                ok,
                "{rel} mang `{source}` → `{target}`: trình đóng gói MSI của tauri-cli 2.11.4 bỏ tên \
                 tệp ở đích và giữ tên nguồn, nên `.msi` cài ra tên khác `.app`; glob trỏ vào thư \
                 mục, tệp đơn giữ đúng tên nguồn — đổi tên thì đổi ở tệp nguồn"
            );
        }
    }
}

#[test]
fn data_removal_guide_keeps_the_files_and_gate_commands_it_relies_on() {
    let root = repo_root();
    let guide = fs::read_to_string(root.join("DATA-REMOVAL.md")).expect("read DATA-REMOVAL.md");
    let package = fs::read_to_string(root.join("package.json")).expect("read package.json");

    for needle in [
        "[[removed]]",
        "dict-manifest.toml",
        "NOTICE.txt",
        "inspect-release",
        "assets/licenses",
        "FR112",
        "FR36",
        "AD-25",
        "HVTĐTD",
    ] {
        assert!(guide.contains(needle), "DATA-REMOVAL.md thiếu `{needle}`");
    }
    for script in ["check:dict-manifest", "check:dict"] {
        assert!(
            guide.contains(&format!("npm run {script}")),
            "DATA-REMOVAL.md thiếu lệnh `npm run {script}`"
        );
        assert!(
            package.contains(&format!("\"{script}\":")),
            "package.json không còn script `{script}` mà DATA-REMOVAL.md gọi"
        );
    }
    for file in [
        "scripts/inspect-release.mjs",
        "scripts/fetch-dicts.mjs",
        "NOTICE.txt",
        "dict-manifest.toml",
    ] {
        assert!(
            root.join(file).is_file(),
            "DATA-REMOVAL.md dựa vào `{file}` nhưng tệp không còn"
        );
    }
}

#[test]
fn the_quick_translation_purge_days_fall_back_to_thirty_unless_a_positive_integer() {
    use thoixao_lib::core::scope::store::{
        DEFAULT_QUICK_TRANSLATION_PURGE_DAYS, parse_quick_translation_purge_days,
    };
    assert_eq!(DEFAULT_QUICK_TRANSLATION_PURGE_DAYS, 30);
    for raw in [
        None,
        Some(""),
        Some("  "),
        Some("0"),
        Some("-3"),
        Some("2.5"),
        Some("abc"),
    ] {
        assert_eq!(parse_quick_translation_purge_days(raw), 30, "{raw:?}");
    }
    assert_eq!(parse_quick_translation_purge_days(Some("7")), 7);
    assert_eq!(parse_quick_translation_purge_days(Some(" 7 ")), 7);
}

const UPDATE_ENDPOINT: &str =
    "https://github.com/vannamhh/ThoiXao/releases/latest/download/latest.json";

fn minisign_key_id(pubkey_b64: &str) -> String {
    use base64::Engine as _;
    let raw = base64::engine::general_purpose::STANDARD
        .decode(pubkey_b64.trim())
        .expect("pubkey must be base64");
    let text = String::from_utf8(raw).expect("pubkey decodes to text");
    let mut lines = text.lines();
    let comment = lines.next().expect("untrusted comment line");
    let key_line = lines.next().expect("key line");
    assert!(
        comment.starts_with("untrusted comment: minisign public key: "),
        "{comment}"
    );
    assert!(
        key_line.starts_with("RW"),
        "a minisign Ed25519 key starts with `RW`: {key_line}"
    );
    comment
        .rsplit(' ')
        .next()
        .expect("key id after the comment")
        .to_owned()
}

#[test]
fn updater_config_carries_the_real_pubkey_one_endpoint_and_passive_install() {
    let conf = read_json("tauri.conf.json");
    let updater = &conf["plugins"]["updater"];
    assert_eq!(
        updater["endpoints"],
        serde_json::json!([UPDATE_ENDPOINT]),
        "AD-74: exactly one endpoint, on github.com"
    );
    assert_eq!(updater["windows"]["installMode"], "passive");
    assert_eq!(
        conf["plugins"].as_object().map(|o| o.len()),
        Some(1),
        "the updater is the only configured plugin"
    );

    let pubkey = updater["pubkey"].as_str().expect("`pubkey` is required");
    let id = minisign_key_id(pubkey);
    assert_eq!(id.len(), 16, "{id}");

    let fixture_pub = fs::read_to_string(manifest_dir().join("tests/fixtures/update/test-key.pub"))
        .expect("fixture public key");
    assert_ne!(
        id,
        minisign_key_id(&fixture_pub),
        "the bundled key must not be the test key whose private half signed the fixtures"
    );
}

#[test]
fn no_capability_grants_an_updater_permission() {
    let dir = manifest_dir().join("capabilities");
    let mut seen = 0;
    for entry in fs::read_dir(&dir).expect("capabilities dir") {
        let path = entry.expect("entry").path();
        let text = fs::read_to_string(&path).expect("read capability");
        seen += 1;
        assert!(
            !text.contains("updater:"),
            "{} grants the webview a plugin command (AD-74 Rule 2)",
            path.display()
        );
    }
    assert_eq!(seen, 1, "scan population: capabilities/main.json");
}

#[test]
fn release_build_steps_receive_the_signing_secrets() {
    let build = release_job_lines(&release_workflow_text(), "build");
    let builds: Vec<usize> = build
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains("npx tauri build"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        builds.len(),
        2,
        "scan population: macOS and Windows build steps"
    );
    for at in builds {
        let step_start = build[..at]
            .iter()
            .rposition(|l| l.trim_start().starts_with("- name:"))
            .expect("step header");
        let step = &build[step_start..=at];
        for secret in [
            "TAURI_SIGNING_PRIVATE_KEY",
            "TAURI_SIGNING_PRIVATE_KEY_PASSWORD",
        ] {
            let want = format!("{secret}: ${{{{ secrets.{secret} }}}}");
            assert!(
                step.iter().any(|l| l.trim() == want),
                "`{}` lacks `{want}`: the package would ship unsigned",
                build[step_start]
            );
        }
    }
}

#[test]
fn publish_renames_then_writes_latest_json_then_hashes_then_creates_the_release() {
    let publish = release_job_lines(&release_workflow_text(), "publish");
    let find = |needle: &str| {
        publish
            .iter()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("`publish` lacks `{needle}`"))
    };
    let renames: Vec<usize> = publish
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            l.trim_start().starts_with("mv ") && (l.contains("TARS[0]") || l.contains("MSIS[0]"))
        })
        .map(|(i, _)| i)
        .collect();
    assert!(
        renames.len() >= 4,
        "tar, tar.sig, msi, msi.sig are renamed: {renames:?}"
    );
    let latest = find("node scripts/release-latest-json.mjs");
    let sums = find("node scripts/release-checksums.mjs");
    let create = find("gh release create");
    assert!(
        renames.iter().all(|&r| r < latest),
        "latest.json must name the renamed files"
    );
    assert!(
        latest < sums && sums < create,
        "latest.json, then checksums, then the release"
    );

    for token in [
        r#""${TARS[0]}""#,
        r#""${TARS[0]}.sig""#,
        r#""${MSIS[0]}.sig""#,
        r#""$RUNNER_TEMP/release/latest.json""#,
    ] {
        for (what, at) in [("checksums", sums), ("gh release create", create)] {
            assert!(
                publish[at].contains(token),
                "{what} lacks {token}: `{}`",
                publish[at]
            );
        }
    }
    assert!(
        publish[latest].contains(r#"--darwin "${TARS[0]}""#)
            && publish[latest].contains(r#"--windows "${MSIS[0]}""#),
        "latest.json is built from the renamed files: `{}`",
        publish[latest]
    );
    assert!(
        !publish[create].contains("--clobber"),
        "AD-74: no asset is overwritten after the release exists"
    );
}
