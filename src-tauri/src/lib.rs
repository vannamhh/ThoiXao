//! Crate root của ThoiXao.
//!
//! Bố cục `lib.rs` + `main.rs` là quy ước của chính framework Tauri v2, và nó là
//! điều kiện để `tests/` `use thoixao_lib::…` được. Đừng viết test vào `main.rs`.
//!
//! ⚠️ `mod core` là module miền của dự án, KHÔNG phải crate `core` của Rust.
//! Trong crate này luôn viết `crate::core::…`; đừng viết `use core::…` — nó nhập
//! nhằng với crate chuẩn.

pub mod commands;
pub mod core;
pub mod ports;

/// Tên biến môi trường bật Kiểm 3 của Story 1.2 (phạm vi asset protocol).
///
/// Bật thì ứng dụng chạy self-check trong webview, in kết quả ra stdout rồi **thoát
/// với mã 0/1**. Đó là thứ Story 1.3 gắn vào pipeline được; một phép kiểm chỉ hiện
/// kết quả trên màn hình thì không cưỡng chế được gì.
///
/// ⚠️ Móc này **chỉ tồn tại trong bản debug** (`#[cfg(debug_assertions)]`). Nó đóng
/// toàn bộ cửa sổ rồi thoát tiến trình — một móc như vậy không có việc gì trong bản
/// phát hành, và mã self-check phía frontend cũng không vào bundle release
/// (`App.vue` chỉ `import()` động khi `VITE_SCOPE_SELFTEST=1`). Hai đầu phải đối xứng.
pub const SCOPE_SELFTEST_ENV: &str = "AURA_SCOPE_SELFTEST";

/// Tên event mà self-check của frontend phát về. Khớp với `src/selftest/scopeCheck.ts`.
pub const SCOPE_SELFTEST_EVENT: &str = "selftest:scope-check";

/// Tên tệp kho toàn cục dưới `$APPDATA`. Xem [`open_global_store`].
const GLOBAL_DB_FILE: &str = "global.db";

/// Tên tệp chỉ mục Library dẫn xuất dưới `$APPDATA` — Story 5.2. Xem [`open_library_index`].
const LIBRARY_INDEX_DB_FILE: &str = "library-index.db";
const QUICK_TRANSLATION_DB_FILE: &str = "quick-translation.db";

/// Tên biến môi trường chỉ `$APPDATA` của tiến trình này sang một thư mục khác — **chỉ e2e**.
///
/// 🔴 Giá trị là **chính thư mục dữ liệu**, không phải thư mục cha của nó:
/// `app_data_dir()` của Tauri là `data_dir()/<định danh bundle>`, còn biến này **thay thế
/// trọn** kết quả đó. Nên `global.db` nằm thẳng trong giá trị được đặt. Bản đầu của phép
/// tự kiểm ở `e2e/wdio.conf.mjs` nối thêm định danh vào và ĐỎ ngay lượt chạy thật đầu
/// tiên, dù móc hoạt động đúng — ghi ra đây để lượt sau không mất một vòng vì cùng lý do.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// VÌ SAO MÓC NÀY TỒN TẠI
/// ─────────────────────────────────────────────────────────────────────────────
/// Bộ lái e2e dựng một cửa sổ **thật**, nên nó đọc và ghi đúng `$APPDATA` mà ứng dụng
/// thật của người chạy dùng. Story 1.21 ghi phím tắt xuống `global.db`
/// (`ScopeKind::Shortcut`), nên một ca gán phím **sửa cấu hình thật của người chạy**. Đo
/// được ở lượt dựng: một lượt chẩn đoán để lại `⌥⌘K` trên `layout.toggle_source`, và
/// lượt sau đọc nó thành trạng thái đầu rồi ĐỎ với một câu đổ lỗi cho sản phẩm — tức một
/// bộ đo tự làm hỏng phép đo của chính nó.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO MỘT BIẾN MÔI TRƯỜNG ĐỌC TRONG RUST, CHỨ KHÔNG PHẢI CHỈ `HOME`
/// ─────────────────────────────────────────────────────────────────────────────
/// Cách rẻ hơn là đổi `HOME` của tiến trình con. Đo trên chính cây phụ thuộc đang ghim
/// *(2026-08-11)*, và nó **chỉ đúng một nửa**:
///
/// | Nền tảng | `dirs::data_dir()` đi qua | Đổi được bằng biến môi trường? |
/// |---|---|---|
/// | macOS   | `home_dir()/Library/Application Support`, `home_dir()` đọc `$HOME` trước | **CÓ** |
/// | Windows | `known_folder(FOLDERID_RoamingAppData)` — Known Folder API | **KHÔNG** |
///
/// `dirs-sys-0.5.0` gọi thẳng Shell API trên Windows và **bỏ qua** `%APPDATA%`. Nên một
/// bản vá chỉ đổi `HOME` là một bản vá **chạy trên macOS và hỏng im lặng trên Windows** —
/// đúng lớp lệch nền tảng NFR14 tồn tại để chặn, và hôm nay nửa Windows không có đường
/// nghiệm thu nào để phát hiện ra. Móc này phân giải **giống hệt nhau** trên hai nền tảng.
///
/// ⚠️ Chặn bằng ĐÚNG HAI LỚP của AD-45, cùng khuôn với chính plugin WebDriver:
/// `debug_assertions` **và** `feature = "wdio"`. Bản phát hành không có một dòng mã nào
/// đọc biến này — [`data_dir_override`] ở nhánh `not(...)` trả thẳng `None`. Một móc chỉ
/// hiển thị trong bản debug **và** chỉ khi bật feature là một móc không phải là bề mặt
/// tấn công; một móc chỉ có `debug_assertions` thì có.
#[cfg(all(debug_assertions, feature = "wdio"))]
pub const E2E_DATA_DIR_ENV: &str = "THOIXAO_E2E_DATA_DIR";

/// Tên biến môi trường chỉ **thư mục gốc Library** sang một thư mục khác — **chỉ e2e**.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO CẦN BIẾN THỨ HAI — `$APPDATA` KHÔNG phải bề mặt dữ liệu thật duy nhất
/// ─────────────────────────────────────────────────────────────────────────────
/// Phát hiện 2026-08-11 (Story 1.22, C2): [`E2E_DATA_DIR_ENV`] đóng đúng **một** đường ghi.
/// Thư mục gốc Library đi một đường **hoàn toàn khác** — `app.path().document_dir()` ⇒
/// `~/Documents/ThoiXao/`, phân giải ở `commands::project::default_library_root`
/// (AD-23, scope động). Nên một bàn đo tạo Tác phẩm sẽ ghi vào thư mục **Documents THẬT**
/// của người chạy, tức tái lập nguyên vẹn lớp lỗi mà [`E2E_DATA_DIR_ENV`] vừa đóng, chỉ ở
/// một thư mục khác.
///
/// ⚠️ Đây là lý do biến này ra đời **TRƯỚC** fixture đầu tiên tạo Tác phẩm, không sau: bề
/// mặt thứ hai tìm ra bằng cách đọc mã, không bằng cách mất dữ liệu một lần nữa.
///
/// Hai biến chứ không một, vì hai kho là **hai vai khác nhau** trong AD-7 — `global.db` là
/// nguồn sự thật của tầng Global, `.atproj/` là nguồn sự thật của một Tác phẩm — và ranh
/// giới sở hữu ở đó là **cứng**. Gộp chúng vào một biến là dạy người đọc rằng chúng cùng
/// một chỗ.
///
/// Chặn bằng ĐÚNG HAI LỚP của AD-45, giống hệt [`E2E_DATA_DIR_ENV`].
#[cfg(all(debug_assertions, feature = "wdio"))]
pub const E2E_LIBRARY_ROOT_ENV: &str = "THOIXAO_E2E_LIBRARY_ROOT";

/// Chính sách CHUNG của các móc e2e, tách khỏi phép **đọc** biến môi trường.
///
/// Tách ra vì hai lý do đo được, không phải vì gu kiến trúc:
/// 1. `std::env::set_var` là `unsafe` từ edition 2024, và một ca test đặt biến môi trường
///    còn đua với mọi ca chạy song song trong cùng nhị phân. Hàm thuần thì test được mà
///    không chạm tiến trình.
/// 2. Nó **không** bị `cfg` gác, nên chính sách được kiểm ở **mọi** bộ feature — kể cả bộ
///    mặc định mà `cargo test` của hook pre-push chạy. Thứ bị gác là phép đọc, không phải
///    luật.
///
/// 🔴 **Đường dẫn tương đối bị TỪ CHỐI, không phải được phân giải.** Một đường tương đối
/// phân giải theo thư mục làm việc của tiến trình con — thứ bộ lái đặt, không thứ người
/// viết ca test nghĩ — nên nó sẽ đẻ một `global.db` ở một chỗ bất kỳ trong kho mà không
/// ai báo. Rỗng cũng bị từ chối: một biến đặt thành chuỗi rỗng là một lượt đặt hỏng, và
/// coi nó như *"không đặt"* là im lặng nuốt một lỗi cấu hình.
pub fn absolute_dir_override_from_raw(raw: Option<&std::ffi::OsStr>) -> Option<std::path::PathBuf> {
    let raw = raw?;
    if raw.is_empty() {
        return None;
    }
    let path = std::path::PathBuf::from(raw);
    if path.is_absolute() { Some(path) } else { None }
}

/// Đọc [`E2E_DATA_DIR_ENV`] rồi áp [`absolute_dir_override_from_raw`].
///
/// Nhánh `not(...)` trả `None` **theo kiểu**, nên bản phát hành không có đường mã nào
/// chạm biến môi trường đó.
#[cfg(all(debug_assertions, feature = "wdio"))]
fn data_dir_override() -> Option<std::path::PathBuf> {
    absolute_dir_override_from_raw(std::env::var_os(E2E_DATA_DIR_ENV).as_deref())
}

#[cfg(not(all(debug_assertions, feature = "wdio")))]
fn data_dir_override() -> Option<std::path::PathBuf> {
    None
}

/// Đọc [`E2E_LIBRARY_ROOT_ENV`] rồi áp [`absolute_dir_override_from_raw`].
///
/// `pub(crate)` vì chỗ dùng là `commands::project::default_library_root` — mọi phép **đọc**
/// biến môi trường của bộ e2e cố ý sống chung ở tệp này, sau cùng một cặp `cfg`. Rải chúng
/// ra từng module là làm bất biến *"chỉ tồn tại sau hai lớp gác"* thành một thứ phải kiểm
/// ở N chỗ.
#[cfg(all(debug_assertions, feature = "wdio"))]
pub(crate) fn library_root_override() -> Option<std::path::PathBuf> {
    absolute_dir_override_from_raw(std::env::var_os(E2E_LIBRARY_ROOT_ENV).as_deref())
}

#[cfg(not(all(debug_assertions, feature = "wdio")))]
pub(crate) fn library_root_override() -> Option<std::path::PathBuf> {
    None
}

/// Replaces the updater endpoint with a local fake (e2e only).
#[cfg(all(debug_assertions, feature = "wdio"))]
pub const E2E_UPDATE_ENDPOINT_ENV: &str = "THOIXAO_E2E_UPDATE_ENDPOINT";

#[cfg(all(debug_assertions, feature = "wdio"))]
pub(crate) fn update_endpoint_override() -> Option<tauri::Url> {
    std::env::var(E2E_UPDATE_ENDPOINT_ENV)
        .ok()
        .and_then(|raw| raw.parse().ok())
}

#[cfg(not(all(debug_assertions, feature = "wdio")))]
pub(crate) fn update_endpoint_override() -> Option<tauri::Url> {
    None
}

/// Absolute path of the file `prompt_set_open_import_preview` reads instead of the OS dialog (e2e only).
#[cfg(all(debug_assertions, feature = "wdio"))]
pub const E2E_PICK_FILE_ENV: &str = "THOIXAO_E2E_PICK_FILE";

#[cfg(all(debug_assertions, feature = "wdio"))]
pub(crate) fn pick_file_override() -> Option<std::path::PathBuf> {
    absolute_dir_override_from_raw(std::env::var_os(E2E_PICK_FILE_ENV).as_deref())
}

#[cfg(not(all(debug_assertions, feature = "wdio")))]
pub(crate) fn pick_file_override() -> Option<std::path::PathBuf> {
    None
}

/// Nhãn cửa sổ duy nhất — khớp `tauri.conf.json::windows[0].label`.
const MAIN_WINDOW_LABEL: &str = "main";

/// Tên event forward-tới-JS khi người dùng kéo-thả tệp vào cửa sổ — Story 1.15, Quyết
/// định #1(b). Khớp `src/modes/libraryImport.ts::DRAG_DROP_EVENT`.
pub const DRAG_DROP_EVENT: &str = "aura://file-dropped";

/// Tên event yêu cầu webview flush bản dịch chưa lưu **trước khi cửa sổ đóng** — Story 2.3,
/// AD-35 vế (e). Khớp `src/panels/editorPanelState.ts::EXIT_FLUSH_EVENT`.
pub const EXIT_FLUSH_EVENT: &str = "aura://flush-before-exit";

/// Trần thời gian chờ webview flush xong lúc thoát. Story 2.3, Quyết định #4.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 CON SỐ NÀY CHỌN BẰNG MỘT PHÉP TRỪ, KHÔNG BẰNG CẢM GIÁC
/// ─────────────────────────────────────────────────────────────────────────────
/// Sau lượt chờ này, đường thoát **vẫn còn phải trả tiếp** [`Tuning::close_truncate_budget`]
/// (**2 000 ms**) cho lượt TRUNCATE ở `Store::close`. Doc-comment của con số đó ghi thẳng vì
/// sao nó có trần: `scripts/check-scope.mjs` và `check-scope-bundled.mjs` chạy nhị phân **với
/// timeout cứng** rồi đọc dòng `VERDICT:`, nên một đường đóng chậm làm **hai cổng của Story
/// 1.2/1.3 đỏ vì tầng ghi dữ liệu** — không vì phạm vi mà chúng canh.
///
/// ⇒ tổng xấu nhất = **1 200 + 2 000 = 3 200 ms**, dưới mọi timeout của hai cổng đó. Nới con số
/// này là ăn vào ngân sách của chúng, nên đọc `Tuning::close_truncate_budget` trước khi đổi.
///
/// ⚠️ Hết trần ⇒ **ghi chẩn đoán rồi đóng**, không treo. Một webview treo không được quyền làm
/// ứng dụng không đóng được — cùng luật mà [`Store::close`] đã giữ ở tầng dưới.
const EXIT_FLUSH_BUDGET: std::time::Duration = std::time::Duration::from_millis(1_200);

/// Chốt bắt tay giữa `WindowEvent::CloseRequested` và webview — Story 2.3, AD-35 vế (e).
///
/// `Condvar` chứ không một vòng quay có `sleep`: lượt chờ phải **thức ngay** khi webview trả
/// lời, vì con số dưới trần là thời gian người dùng nhìn một cửa sổ chưa đóng.
#[derive(Default)]
pub struct ExitFlush {
    /// `true` ⇒ webview đã báo flush xong, **hoặc** trần đã hết và ta quyết định đóng.
    ready: std::sync::Mutex<bool>,
    signal: std::sync::Condvar,
    /// 🔴 Cái bắt tay ĐÃ được mở — code review 2026-08-13.
    ///
    /// Chốt [`ExitFlush::ready`] một mình **không đủ**: nó chỉ bật *sau* khi webview trả lời
    /// hoặc trần hết, nên một lệnh đóng thứ hai tới **trước** mốc đó vẫn thấy `false` và đi
    /// trọn nhánh mở bắt tay lần nữa — `emit` lần hai *(webview chạy listener hai lượt)* và
    /// một **luồng chờ thứ hai**. Lượt thứ hai của webview về đích trước ⇒ `release()` đánh
    /// thức **cả hai** luồng ⇒ `destroy()` trong khi lô ghi gốc có thể chưa chạm WAL.
    ///
    /// Cờ này giành quyền **mở** bắt tay đúng một lần. Nó là `AtomicBool` chứ không một
    /// `Mutex` nữa vì `swap` cho ta *"kiểm và giành"* trong một phép — hai lệnh đóng tới cùng
    /// lúc trên hai luồng vẫn chỉ một lượt thắng.
    armed: std::sync::atomic::AtomicBool,
}

impl ExitFlush {
    /// Webview đã flush xong — đánh thức lượt chờ.
    pub fn release(&self) {
        let mut ready = self
            .ready
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *ready = true;
        self.signal.notify_all();
    }

    /// Chờ tối đa `budget`. Trả `true` nếu webview đã trả lời, `false` nếu hết trần.
    fn wait(&self, budget: std::time::Duration) -> bool {
        let ready = self
            .ready
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (ready, timeout) = self
            .signal
            .wait_timeout_while(ready, budget, |done| !*done)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // ⚠️ `drop` tường minh, KHÔNG `let _ =`: `let _ =` trên một guard khoá nhả nó **ngay
        // tại đó**, và `#[deny(let_underscore_lock)]` của rustc chặn đúng nhầm lẫn ấy. Ở đây
        // nhả ngay là ĐÚNG — ta chỉ cần cờ, và giữ khoá thêm là chặn `release()` kế tiếp.
        drop(ready);
        !timeout.timed_out()
    }
}

/// A drag entered the window; the payload is the number of files being dragged. Matches `src/modes/libraryImport.ts`.
///
/// 🔴 Vì sao cần một event RIÊNG cho việc này, thay vì để webview tự bắt `dragenter` của
/// DOM: `drag_drop_enabled` mặc định `true` ở Tauri v2 (`tauri.conf.json` không override),
/// nghĩa là bộ xử lý kéo-thả tầng **hệ điều hành** giành lấy thao tác và webview **không
/// bao giờ** thấy `dragenter`/`dragover`/`dragleave` của DOM. Vùng kéo-thả vì thế không
/// có một tín hiệu trực quan nào — người dùng không biết vùng đó còn sống. Lỗi tìm ra ở
/// lượt code review 2026-08-06.
///
/// ⚠️ Đi cùng đường với [`DRAG_DROP_EVENT`] — cùng `on_window_event`, **0** permission
/// mới, 0 phụ thuộc mới.
pub const DRAG_ENTER_EVENT: &str = "aura://file-drag-enter";

/// Thao tác kéo đã **rời** cửa sổ hoặc bị huỷ. Khớp `src/modes/libraryImport.ts`.
pub const DRAG_LEAVE_EVENT: &str = "aura://file-drag-leave";

/// Thư mục con của `$RESOURCE` chứa các tệp `.db` từ điển. Xem [`open_dict_layers`].
///
/// 🔴 Đây là một **THƯ MỤC**, không phải một danh sách tên tệp — và khác biệt đó là cả
/// FR36: tập lớp là **mọi** tệp `*.db` tìm thấy trong nó, nên *"gỡ một lớp = xoá một file"*
/// đúng theo nghĩa đen. `tests/dict_boundary.rs::the_layer_set_never_hardcodes_a_db_filename`
/// canh vế đó bằng máy.
const DICT_RESOURCE_DIR: &str = "dict";

// ─────────────────────────────────────────────────────────────────────────────
// Bàn đo release `nfr-bench` (gốc Story 5.14, đổi tên trung tính Story 6.18 Quyết định 5)
// — bề mặt TẠM, bị loại khỏi bản phát hành thường.
// ─────────────────────────────────────────────────────────────────────────────
//
// Ice cho phép 2026-09-02 một command feature-gated để bàn đo có thể điều khiển đúng app
// release (khong wdio/debug). Hai dieu giu no khong thanh duong san pham:
//
// 1. `nfr-bench` khong nam trong `default`, nen `generate_handler!` cua ban phat
//    hanh thuong khong co ten command nay.
// 2. Command tu choi moi phase-file nam ngoai HOME nhap `/tmp/thoixao-nfr-bench-*/home`.
//    No chi doc mot tep ten co dinh trong HOME do, va chi ghi marker vao `global.db` cung
//    HOME. Khong mo cong, khong them dependency, khong doi CSP/ATS, khong cham thu vien that.
//
// Native `eval` khong doc duoc closure Vue trong isolated world cua WKWebView. Vi vay no chi
// bam tab THAT cua san pham, doi DOM THAT dat dung dang roi goi LAI command de xac nhan. Marker
// `reading` mang dem DOM 50.000/0, vi mot marker chi "da sang Reading" khong chung minh duoc
// full-run va frontier da tach rieng (review 2026-09-02, spec 5.14).
#[cfg(feature = "nfr-bench")]
mod nfr_bench {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, TryLockError};
    use std::thread;
    use std::time::{Duration, Instant};

    use tauri::Manager as _;

    use crate::core::scope;
    use crate::core::store::Store;

    const PHASE_FILE: &str = ".thoixao-nfr-bench-phase";
    const SCRATCH_PREFIX: &str = "thoixao-nfr-bench-";
    const MARKER_PREFIX: &str = "__nfr_bench_";
    const MARKER_SUFFIX: &str = "__";
    const MAX_MARKER_VALUE_BYTES: usize = 16 * 1024;
    const LOCK_WATCH_MAX_REPORTED_WINDOWS: usize = 400;
    /// Tên Tác phẩm mặc định — lịch sử Story 5.14 (một fixture SQL thô, một Tác phẩm duy
    /// nhất). Story 6.18 Quyết định 5 tổng quát hoá: `AURA_NFR_BENCH_WORK_NAME` cho bàn đo
    /// khác trỏ đúng Tác phẩm của NÓ mà không sửa mã — 6.18 tự mở "NFR Story 6.18 Work 00"
    /// (Tác phẩm mà `story_6_18_library.rs` cũng đưa về `not_started` cho hình dạng
    /// frontier, xem doc-comment tệp đó).
    const DEFAULT_WORK_NAME: &str = "5.14 Fixture";
    /// Số segment kỳ vọng ở Reading pha `full`, lịch sử Story 5.14 (một Tác phẩm tổng hợp
    /// 50.000 segment). `AURA_NFR_BENCH_READING_FULL_SEGMENTS` cho 6.18 (một Tác phẩm thật
    /// 100 Chương × 10 segment = 1.000, xem Design Notes "Reading runs over the open Work
    /// only") nạp đúng giá trị của NÓ mà không sửa mã.
    const DEFAULT_READING_FULL_SEGMENTS: usize = 50_000;
    /// Trần liveness của bộ điều phối pha. 600 s là mặc định cũ; biến môi trường cho phép
    /// bàn đo nới nó khi đang ĐO chính thời gian một pha, thay vì để một `die` ở 600 s biến
    /// "chưa xong trong 600 s" thành "không tới Reading" — hai mệnh đề khác nhau.
    /// Chỉ đọc trong build có feature `nfr-bench`.
    const PHASE_WAIT_BUDGET_DEFAULT_SECS: u64 = 600;

    /// Đọc `AURA_NFR_BENCH_WORK_NAME`, mặc định [`DEFAULT_WORK_NAME`] — giữ 5.14 chạy y
    /// nguyên không cần đặt biến môi trường mới.
    fn bench_target_work_name() -> String {
        std::env::var("AURA_NFR_BENCH_WORK_NAME").unwrap_or_else(|_| DEFAULT_WORK_NAME.to_owned())
    }

    /// Đọc `AURA_NFR_BENCH_WORKS`, mặc định 1 — số Tác phẩm mà lượt quay lại Library
    /// (`back-library`) phải thấy TRONG grid trước khi chấp nhận marker. Story 5.14: một
    /// fixture tổng hợp, đúng 1. Story 6.18: 50, đặt qua biến môi trường của `run.sh`.
    fn bench_target_work_count() -> usize {
        std::env::var("AURA_NFR_BENCH_WORKS")
            .ok()
            .and_then(|raw| raw.parse::<usize>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(1)
    }

    /// Đọc `AURA_NFR_BENCH_READING_FULL_SEGMENTS`, mặc định [`DEFAULT_READING_FULL_SEGMENTS`].
    /// Một giá trị không phải số nguyên dương bị bỏ qua (đọc như vắng mặt), không panic —
    /// cùng khuôn khoan dung của `phase_wait_budget`.
    fn bench_reading_full_segments() -> usize {
        std::env::var("AURA_NFR_BENCH_READING_FULL_SEGMENTS")
            .ok()
            .and_then(|raw| raw.parse::<usize>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(DEFAULT_READING_FULL_SEGMENTS)
    }

    /// Số lớp từ điển đã nạp — tín hiệu §Always spec 6.18 đòi trước mẫu ĐẦU TIÊN ("The run
    /// is invalid unless the probe reads a loaded-layer count > 0"). Đọc qua state đã
    /// `app.manage(...)` ở `open_dict_layers`, không tự quét `$RESOURCE` lần hai.
    fn loaded_layer_count(app: &tauri::AppHandle) -> usize {
        app.try_state::<crate::core::dict::DictLayers>()
            .map(|layers| layers.layers().len())
            .unwrap_or(0)
    }

    fn phase_wait_budget() -> Duration {
        let secs = std::env::var("AURA_NFR_BENCH_PHASE_BUDGET_SECS")
            .ok()
            .and_then(|raw| raw.parse::<u64>().ok())
            .filter(|secs| *secs > 0)
            .unwrap_or(PHASE_WAIT_BUDGET_DEFAULT_SECS);
        Duration::from_secs(secs)
    }

    fn bench_home() -> Result<PathBuf, String> {
        let raw_home: OsString =
            std::env::var_os("HOME").ok_or_else(|| "nfr-bench HOME is absent".to_owned())?;
        let home = PathBuf::from(raw_home);
        let canonical_home = home
            .canonicalize()
            .map_err(|err| format!("nfr-bench cannot canonicalize HOME: {err}"))?;
        let scratch = canonical_home
            .parent()
            .ok_or_else(|| "nfr-bench HOME has no scratch parent".to_owned())?;
        let scratch_name = scratch
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| "nfr-bench scratch name is not utf-8".to_owned())?;
        if !scratch_name.starts_with(SCRATCH_PREFIX) {
            return Err(format!(
                "nfr-bench refuses HOME outside scratch prefix: {}",
                canonical_home.display()
            ));
        }
        Ok(canonical_home)
    }

    fn phase_path() -> Result<PathBuf, String> {
        let home = bench_home()?;
        let path = home.join(PHASE_FILE);
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|err| format!("nfr-bench cannot inspect phase file: {err}"))?;
        if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
            return Err(
                "nfr-bench phase file must be one regular file under scratch HOME".to_owned(),
            );
        }
        Ok(path)
    }

    fn read_phase(path: &Path) -> Result<String, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|err| format!("nfr-bench cannot read phase file: {err}"))?;
        let phase = raw.trim();
        match phase {
            "library" | "reading-full" | "reading-frontier" | "back-library" | "discard" => {
                Ok(phase.to_owned())
            }
            _ => Err(format!(
                "nfr-bench phase is outside the reviewed state machine: {phase:?}"
            )),
        }
    }

    fn marker_key(marker: &str) -> Result<String, String> {
        match marker {
            "usable" | "invalid" | "reading" | "back_library" | "e7_probe_done"
            | "e7_probe_error" | "e7_progress" => {
                Ok(format!("{MARKER_PREFIX}{marker}{MARKER_SUFFIX}"))
            }
            _ => Err(format!(
                "nfr-bench marker is outside the reviewed allowlist: {marker:?}"
            )),
        }
    }

    fn put_marker(app: &tauri::AppHandle, marker: &str, value: &str) -> Result<(), String> {
        if value.len() > MAX_MARKER_VALUE_BYTES {
            return Err("nfr-bench marker exceeds the reviewed byte limit".to_owned());
        }
        serde_json::from_str::<serde_json::Value>(value)
            .map_err(|err| format!("nfr-bench marker is not JSON: {err}"))?;
        let store = app
            .try_state::<Store>()
            .ok_or_else(|| "nfr-bench global store was not managed".to_owned())?;
        scope::save_value(&store, "app_config", &marker_key(marker)?, value)
            .map_err(|err| format!("nfr-bench cannot persist marker: {err}"))
    }

    fn open_the_one_fixture_through_product_wire(app: &tauri::AppHandle) -> Result<(), String> {
        let target_name = bench_target_work_name();
        let indexer = app
            .try_state::<crate::core::library::indexer::Indexer>()
            .ok_or_else(|| "nfr-bench library index was not managed".to_owned())?;
        let report = indexer
            .list_works(crate::core::library::indexer::WorkQuery::default())
            .map_err(|err| format!("nfr-bench cannot list indexed fixture: {err}"))?;
        let ids: Vec<&str> = report
            .works
            .iter()
            .filter(|work| work.name == target_name)
            .map(|work| work.work_id.as_str())
            .collect();
        let [work_id] = ids.as_slice() else {
            return Err(format!(
                "nfr-bench requires exactly one indexed {target_name:?}, found {}",
                ids.len()
            ));
        };
        // Gọi đúng vỏ `open_work` của sản phẩm, không tự chép `find_work`/swap state
        // trong harness. Do đọc từ Library và Reading phản ánh cùng luồng thực tế.
        crate::commands::project::wire::open_work(app.clone(), (*work_id).to_owned())
            .map(|_| ())
            .map_err(|err| format!("nfr-bench cannot open indexed fixture: {err:?}"))
    }

    fn eval_reading(
        app: &tauri::AppHandle,
        expected_status: &str,
        expected_segments: usize,
    ) -> Result<(), String> {
        let window = app
            .get_webview_window(super::MAIN_WINDOW_LABEL)
            .ok_or_else(|| "nfr-bench main window is absent".to_owned())?;
        let script = format!(
            r#"(function pollStory514Reading() {{
  const tabs = document.querySelectorAll('.mode-tab');
  const tab = tabs.item(2);
  if (!(tab instanceof HTMLElement)) {{ setTimeout(pollStory514Reading, 25); return; }}
  if (!tab.classList.contains('on')) {{ tab.click(); }}
  const status = document.querySelector('[data-reading-status]');
  const segments = document.querySelectorAll('[data-reading-segment]').length;
  const frontier = document.querySelector('[data-reading-frontier-kind]');
  if (status instanceof HTMLElement && status.dataset.readingStatus === '{expected_status}' &&
      segments === {expected_segments} && frontier instanceof HTMLElement) {{
    const bridge = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (typeof bridge === 'function') {{
      bridge('nfr_bench_mark_and_wait_phase', {{
        marker: 'reading',
        value: JSON.stringify({{ status: '{expected_status}', segments, frontier: frontier.dataset.readingFrontierKind }}),
        after: 'ack',
      }}).catch(function () {{}});
    }}
    return;
  }}
  setTimeout(pollStory514Reading, 25);
}})();"#,
        );
        window
            .eval(&script)
            .map_err(|err| format!("nfr-bench cannot evaluate Reading DOM probe: {err}"))
    }

    fn eval_back_library(app: &tauri::AppHandle) -> Result<(), String> {
        let window = app
            .get_webview_window(super::MAIN_WINDOW_LABEL)
            .ok_or_else(|| "nfr-bench main window is absent".to_owned())?;
        let target_name = bench_target_work_name();
        let expected_works = bench_target_work_count();
        // Mã hoá bằng `serde_json` thay vì nối chuỗi trần: tên Tác phẩm đi vào literal JS,
        // và một dấu nháy đơn/backslash trong tên (không xảy ra hôm nay, nhưng không giả định)
        // không được phép thoát khỏi literal đó.
        let target_name_json = serde_json::to_string(&target_name)
            .map_err(|err| format!("nfr-bench cannot encode target work name: {err}"))?;
        let script = format!(
            r#"(function pollNfrBenchLibrary() {{
  const tabs = document.querySelectorAll('.mode-tab');
  const tab = tabs.item(0);
  if (!(tab instanceof HTMLElement)) {{ setTimeout(pollNfrBenchLibrary, 25); return; }}
  if (!tab.classList.contains('on')) {{ tab.click(); }}
  const grid = document.querySelector('[data-library-grid]');
  const cells = grid ? grid.querySelectorAll('[data-library-work-cell]') : [];
  const targetName = {target_name_json};
  let found = null;
  if (cells.length === {expected_works}) {{
    for (const cell of cells) {{
      const name = cell.querySelector('.work-name');
      if (name instanceof HTMLElement && name.textContent.trim() === targetName) {{ found = name; break; }}
    }}
  }}
  if (found instanceof HTMLElement) {{
    const bridge = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (typeof bridge === 'function') {{
      bridge('nfr_bench_mark_and_wait_phase', {{
        marker: 'back_library',
        value: JSON.stringify({{ works: cells.length, work_name: found.textContent.trim() }}),
        after: 'ack',
      }}).catch(function () {{}});
    }}
    return;
  }}
  setTimeout(pollNfrBenchLibrary, 25);
}})();"#,
        );
        window
            .eval(&script)
            .map_err(|err| format!("nfr-bench cannot evaluate Library DOM probe: {err}"))
    }

    /// 🔴 Vòng chờ này KHÔNG được chạy trên luồng phục vụ command.
    ///
    /// Đo 2026-09-02: khi `nfr_bench_mark_and_wait_phase` (một `pub fn` đồng bộ) gọi thẳng
    /// hàm này, lời gọi `usable` của probe giữ luôn luồng ấy suốt cả trần. `eval_reading` bơm
    /// được script, nhưng script phải `invoke` NGƯỢC LẠI mới đánh dấu được — mà lời gọi thứ
    /// hai không bao giờ tới lượt. Nó tự khoá, và vì nút thắt nằm TRƯỚC lượt dựng DOM nên hỏng
    /// y hệt nhau ở fixture 50.000 segment lẫn fixture 0 segment (3.586.916 ms và 586.480 ms).
    ///
    /// Cả 57 command khác của dự án cũng là `pub fn` — điều đó KHÔNG bào chữa: không cái nào
    /// chờ quá một nhịp. Cùng hình dạng với mục AI-7 (`blocking_pick_file` treo cửa sổ).
    fn wait_for_phases(app: &tauri::AppHandle, path: &Path) -> Result<String, String> {
        let started = Instant::now();
        let budget = phase_wait_budget();
        let mut last_phase = String::new();
        loop {
            if started.elapsed() > budget {
                return Err(format!(
                    "nfr-bench phase controller exceeded the {}-second liveness budget",
                    budget.as_secs()
                ));
            }
            let phase = read_phase(path)?;
            if phase != last_phase {
                match phase.as_str() {
                    "library" => {}
                    "reading-full" => eval_reading(app, "content", bench_reading_full_segments())?,
                    "reading-frontier" => eval_reading(app, "frontier-only", 0)?,
                    "back-library" => eval_back_library(app)?,
                    "discard" => return Ok("discard".to_owned()),
                    _ => {
                        return Err("nfr-bench phase escaped allowlist after validation".to_owned());
                    }
                }
                last_phase = phase;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Chạy bộ điều phối pha trên luồng RIÊNG. Lỗi được ghi thành marker `invalid` để lượt
    /// hỏng vẫn để lại dấu vết thay vì im lặng — probe không còn `await` được nó nữa.
    fn spawn_phase_controller(app: tauri::AppHandle, path: PathBuf) {
        thread::spawn(move || {
            if let Err(detail) = wait_for_phases(&app, &path) {
                let payload = serde_json::json!({
                    "epoch_ms": 0,
                    "detail": detail,
                })
                .to_string();
                let _ = put_marker(&app, "invalid", &payload);
            }
        });
    }

    /// Command duy nhat cua feature bench. `after = ack` chi duoc phep cho marker do script
    /// native tao; `usable` la loi goi duy nhat duoc phep giu mo state machine cua runner.
    #[tauri::command]
    pub fn nfr_bench_mark_and_wait_phase(
        app: tauri::AppHandle,
        marker: String,
        value: String,
        after: String,
    ) -> Result<String, String> {
        let path = phase_path()?;
        match marker.as_str() {
            "usable" => {
                if after != "library" || read_phase(&path)? != "library" {
                    return Err(
                        "nfr-bench usable marker may start only from the library phase".to_owned(),
                    );
                }
                open_the_one_fixture_through_product_wire(&app)?;
                // §Always spec 6.18: "invalid unless the probe reads a loaded-layer count > 0
                // before the first sample" — ghi con số vào CHÍNH marker mà harness đã đọc để
                // xác nhận usable, để `run.sh` từ chối trước mẫu đầu tiên bằng đúng giá trị
                // sản phẩm đã nạp, không một lượt IPC dò thêm. Không tự chặn Ở ĐÂY: 5.14 vẫn
                // chạy 0 lớp (lịch sử), và §I/O Matrix gọi đây là HARNESS từ chối, không phải
                // command.
                let layer_count = loaded_layer_count(&app);
                let mut augmented: serde_json::Value = serde_json::from_str(&value)
                    .map_err(|err| format!("nfr-bench usable marker is not JSON: {err}"))?;
                if let serde_json::Value::Object(ref mut map) = augmented {
                    map.insert("layers".to_owned(), serde_json::json!(layer_count));
                }
                put_marker(&app, &marker, &augmented.to_string())?;
                // Trả về NGAY để luồng command rảnh phục vụ lời gọi `reading`/`back_library`
                // mà script native sắp phát. Bộ điều phối pha sống trên luồng riêng của nó.
                spawn_phase_controller(app.clone(), path);
                Ok("library".to_owned())
            }
            "invalid" => {
                if after != "done" {
                    return Err("nfr-bench invalid marker must terminate its probe".to_owned());
                }
                put_marker(&app, &marker, &value)?;
                Ok("done".to_owned())
            }
            "reading" => {
                if after != "ack" {
                    return Err(
                        "nfr-bench Reading marker may only acknowledge native DOM".to_owned()
                    );
                }
                put_marker(&app, &marker, &value)?;
                Ok("ack".to_owned())
            }
            "back_library" => {
                if after != "ack" {
                    return Err(
                        "nfr-bench Library marker may only acknowledge native DOM".to_owned()
                    );
                }
                put_marker(&app, &marker, &value)?;
                Ok("ack".to_owned())
            }
            _ => Err(format!(
                "nfr-bench marker is outside the reviewed allowlist: {marker:?}"
            )),
        }
    }

    struct LockWatch {
        stop: Arc<AtomicBool>,
        join: thread::JoinHandle<LockWatchReport>,
    }

    struct LockWatchReport {
        windows_us: Vec<u64>,
        open_at_stop: bool,
        max_gap_us: u64,
        state_missing: bool,
    }

    /// `Poisoned` counts as unlocked: the guard is gone, only the data is suspect.
    fn open_work_is_held(app: &tauri::AppHandle) -> Option<bool> {
        let state = app.try_state::<crate::commands::project::OpenWorkState>()?;
        let held = matches!(state.inner().try_lock(), Err(TryLockError::WouldBlock));
        Some(held)
    }

    fn run_lock_watch(app: tauri::AppHandle, stop: Arc<AtomicBool>) -> LockWatchReport {
        let mut report = LockWatchReport {
            windows_us: Vec::new(),
            open_at_stop: false,
            max_gap_us: 0,
            state_missing: false,
        };
        let mut window_start: Option<Instant> = None;
        let mut last_poll = Instant::now();
        loop {
            let now = Instant::now();
            report.max_gap_us = report
                .max_gap_us
                .max(now.duration_since(last_poll).as_micros() as u64);
            last_poll = now;
            match open_work_is_held(&app) {
                None => report.state_missing = true,
                Some(true) => {
                    window_start.get_or_insert(now);
                }
                Some(false) => {
                    if let Some(start) = window_start.take() {
                        report
                            .windows_us
                            .push(now.duration_since(start).as_micros() as u64);
                    }
                }
            }
            if stop.load(Ordering::Acquire) {
                if let Some(start) = window_start.take() {
                    report.open_at_stop = true;
                    report
                        .windows_us
                        .push(Instant::now().duration_since(start).as_micros() as u64);
                }
                return report;
            }
            thread::yield_now();
        }
    }

    fn spawn_lock_watch(app: tauri::AppHandle) -> LockWatch {
        let stop = Arc::new(AtomicBool::new(false));
        let join = {
            let stop = Arc::clone(&stop);
            thread::spawn(move || run_lock_watch(app, stop))
        };
        LockWatch { stop, join }
    }

    fn finish_lock_watch(watch: LockWatch) -> Result<LockWatchReport, String> {
        watch.stop.store(true, Ordering::Release);
        watch
            .join
            .join()
            .map_err(|_| "nfr-bench lock watcher thread panicked".to_owned())
    }

    struct Round {
        hold_us: u64,
        sum_us: u64,
        windows: usize,
        wall_ms: u64,
        flags: u8,
        max_poll_gap_us: u64,
        outcome: String,
    }

    impl Round {
        fn to_json(&self) -> serde_json::Value {
            serde_json::json!({
                "h": self.hold_us,
                "s": self.sum_us,
                "w": self.windows,
                "t": self.wall_ms,
                "f": self.flags,
                "g": self.max_poll_gap_us,
                "o": self.outcome,
            })
        }
    }

    fn measure_round(
        app: &tauri::AppHandle,
        stage: &str,
        action: impl FnOnce() -> String,
    ) -> Result<Round, String> {
        put_marker(
            app,
            "e7_progress",
            &serde_json::json!({ "stage": stage }).to_string(),
        )?;
        let watch = spawn_lock_watch(app.clone());
        let started = Instant::now();
        let outcome = action();
        let wall_ms = started.elapsed().as_millis() as u64;
        let report = finish_lock_watch(watch)?;
        let mut flags = 0u8;
        flags |= u8::from(report.windows_us.len() > LOCK_WATCH_MAX_REPORTED_WINDOWS);
        flags |= u8::from(report.open_at_stop) << 1;
        flags |= u8::from(report.state_missing) << 2;
        Ok(Round {
            hold_us: report.windows_us.iter().copied().max().unwrap_or(0),
            sum_us: report.windows_us.iter().sum(),
            windows: report.windows_us.len(),
            wall_ms,
            flags,
            max_poll_gap_us: report.max_gap_us,
            outcome,
        })
    }

    fn outcome_of<T, E: std::fmt::Debug>(result: &Result<T, E>) -> String {
        match result {
            Ok(_) => "ok".to_owned(),
            Err(err) => {
                let debug = format!("{err:?}");
                let code = debug.split('"').nth(1).unwrap_or(&debug);
                format!("rejected:{code}").chars().take(60).collect()
            }
        }
    }

    const E7_ROUNDS: usize = 20;
    const E7_BATCH_SIZE: usize = 100;
    const E7_PROMPT_SET: &str = "E7 R4 TM prompt";
    const E7_PROMPT_BODY: &str =
        "Translate the sentence to Vietnamese.\n{{tm_similar_segments}}\n{{source_segment}}";

    /// Drives the six measured commands through their real wire shells on this thread, so a
    /// stalled webview cannot hold up the measurement.
    fn run_e7_probe(app: &tauri::AppHandle) -> Result<serde_json::Value, String> {
        use crate::commands::{aiconfig, aiprompt, aitranslate, chapter, promptset, segment, tm};
        use crate::core::aiconfig::{AiConfigField, AiConfigTier};
        use crate::core::promptset::{PromptSetKind, PromptSetTier};
        use tauri::ipc::Channel;

        let ipc = |what: &str, err: &dyn std::fmt::Debug| format!("{what}: {err:?}");
        for (field, value) in [
            (AiConfigField::Provider, "e7-r4-bench"),
            (AiConfigField::Endpoint, "http://127.0.0.1:1/v1"),
            (AiConfigField::Model, "e7-r4-bench-model"),
            (AiConfigField::Temperature, "0.3"),
            (AiConfigField::MaxTokens, "256"),
        ] {
            aiconfig::wire::ai_config_save_field(
                app.clone(),
                AiConfigTier::Global,
                field,
                value.to_owned(),
            )
            .map_err(|e| ipc("ai_config_save_field", &e))?;
        }
        promptset::wire::prompt_set_create(
            app.clone(),
            PromptSetTier::Global,
            PromptSetKind::Translate,
            E7_PROMPT_SET.to_owned(),
            E7_PROMPT_BODY.to_owned(),
        )
        .map_err(|e| ipc("prompt_set_create", &e))?;
        let chapters =
            chapter::wire::list_chapters(app.clone()).map_err(|e| ipc("list_chapters", &e))?;
        let [only_chapter] = chapters.as_slice() else {
            return Err(format!(
                "expected exactly one Chapter, got {}",
                chapters.len()
            ));
        };
        chapter::wire::open_chapter(app.clone(), only_chapter.chapter_id)
            .map_err(|e| ipc("open_chapter", &e))?;
        let loaded = segment::wire::read_open_chapter_segments(app.clone(), Some(false))
            .map_err(|e| ipc("read_open_chapter_segments", &e))?;
        let live: Vec<_> = loaded
            .segments
            .iter()
            .filter(|s| s.retired_at.is_none())
            .collect();
        let ids: Vec<i64> = live.iter().map(|s| s.id).collect();
        let sources: Vec<String> = live.iter().map(|s| s.source_text.clone()).collect();
        let distinct: std::collections::BTreeSet<&String> = sources.iter().collect();
        let population = serde_json::json!({
            "segments": live.len(),
            "empty_targets_before_prefill": live.iter().filter(|s| s.target_text.is_empty()).count(),
            "distinct_sources": distinct.len(),
        });
        if ids.len() < E7_BATCH_SIZE {
            return Err(format!(
                "Chapter holds {} segments, the batch needs {E7_BATCH_SIZE}",
                ids.len()
            ));
        }
        let batch_ids: Vec<i64> = ids[..E7_BATCH_SIZE].to_vec();

        let control = measure_round(app, "control", || {
            thread::sleep(Duration::from_secs(1));
            "ok".to_owned()
        })?;

        let assembled =
            aiprompt::wire::ai_prompt_assemble(app.clone(), Some(E7_PROMPT_SET.to_owned()), ids[0])
                .map_err(|e| ipc("ai_prompt_assemble", &e))?;
        let prompt_has_tm = assembled.ledger.tm.kind == "searched";
        let prompt_tm_similar_count = assembled.ledger.tm.similar_segments.as_ref().map(Vec::len);

        let mut details = serde_json::Map::new();
        let mut commands = serde_json::Map::new();
        for label in [
            "tm_concordance",
            "tm_list_pairs",
            "read_open_chapter_segments",
            "ai_translate_segment",
            "ai_prompt_assemble",
            "ai_translate_batch",
        ] {
            let mut rounds = Vec::with_capacity(E7_ROUNDS);
            for round in 0..E7_ROUNDS {
                let stage = format!("{label} r{round}");
                let segment_id = ids[(round * 7) % ids.len()];
                let measured = match label {
                    "tm_concordance" => {
                        let query: String = sources[(round * 11) % sources.len()]
                            .chars()
                            .take(4)
                            .collect();
                        measure_round(app, &stage, || {
                            let result = segment::wire::tm_concordance(app.clone(), query);
                            if round == 0 {
                                if let Ok(found) = &result {
                                    details.insert(
                                        "concordance_hits_round_1".to_owned(),
                                        found.hits.len().into(),
                                    );
                                }
                            }
                            outcome_of(&result)
                        })?
                    }
                    "tm_list_pairs" => measure_round(app, &stage, || {
                        let result = tm::wire::tm_list_pairs(
                            app.clone(),
                            "all".to_owned(),
                            "both".to_owned(),
                            String::new(),
                            None,
                        );
                        if round == 0 {
                            if let Ok(listed) = &result {
                                details.insert(
                                    "list_pairs_total_round_1".to_owned(),
                                    listed.total_pairs.into(),
                                );
                            }
                        }
                        outcome_of(&result)
                    })?,
                    "read_open_chapter_segments" => measure_round(app, &stage, || {
                        let result =
                            segment::wire::read_open_chapter_segments(app.clone(), Some(true));
                        if round == 0 {
                            if let Ok(read) = &result {
                                let filled = read
                                    .segments
                                    .iter()
                                    .filter(|s| !s.target_text.is_empty())
                                    .count();
                                details.insert(
                                    "prefill_filled_after_round_1".to_owned(),
                                    filled.into(),
                                );
                            }
                        }
                        outcome_of(&result)
                    })?,
                    "ai_translate_segment" => measure_round(app, &stage, || {
                        let result = tauri::async_runtime::block_on(
                            aitranslate::wire::ai_translate_segment(
                                app.clone(),
                                segment_id,
                                Some(E7_PROMPT_SET.to_owned()),
                                Channel::new(|_| Ok(())),
                            ),
                        );
                        outcome_of(&result)
                    })?,
                    "ai_prompt_assemble" => measure_round(app, &stage, || {
                        let result = aiprompt::wire::ai_prompt_assemble(
                            app.clone(),
                            Some(E7_PROMPT_SET.to_owned()),
                            segment_id,
                        );
                        outcome_of(&result)
                    })?,
                    _ => measure_round(app, &stage, || {
                        let result =
                            tauri::async_runtime::block_on(aitranslate::wire::ai_translate_batch(
                                app.clone(),
                                aitranslate::AiTranslateScope::Selection {
                                    segment_ids: batch_ids.clone(),
                                },
                                Some(E7_PROMPT_SET.to_owned()),
                                Channel::new(|_| Ok(())),
                            ));
                        outcome_of(&result)
                    })?,
                };
                rounds.push(measured.to_json());
            }
            commands.insert(label.to_owned(), serde_json::Value::Array(rounds));
        }

        Ok(serde_json::json!({
            "rounds": E7_ROUNDS,
            "batch_size": E7_BATCH_SIZE,
            "population": population,
            "prompt_has_tm": prompt_has_tm,
            "prompt_tm_similar_count": prompt_tm_similar_count,
            "control": control.to_json(),
            "commands": commands,
            "details": details,
        }))
    }

    static E7_PROBE_STARTED: AtomicBool = AtomicBool::new(false);

    /// Runs the whole R-4 measurement on a background thread; the result lands in marker `e7_probe_done`.
    #[tauri::command]
    pub fn nfr_bench_e7_start(app: tauri::AppHandle) -> Result<(), String> {
        bench_home()?;
        if E7_PROBE_STARTED.swap(true, Ordering::AcqRel) {
            return Err("nfr-bench e7 probe was already started".to_owned());
        }
        thread::spawn(move || match run_e7_probe(&app) {
            Ok(result) => {
                let _ = put_marker(&app, "e7_probe_done", &result.to_string());
            }
            Err(detail) => {
                let _ = put_marker(
                    &app,
                    "e7_probe_error",
                    &serde_json::json!({ "detail": detail }).to_string(),
                );
            }
        });
        Ok(())
    }

    /// Lets the probe record its completion or failure in the marker table.
    #[tauri::command]
    pub fn nfr_bench_e7_put_marker(
        app: tauri::AppHandle,
        marker: String,
        value: String,
    ) -> Result<(), String> {
        bench_home()?;
        match marker.as_str() {
            "e7_probe_done" | "e7_probe_error" | "e7_progress" => put_marker(&app, &marker, &value),
            _ => Err(format!(
                "nfr-bench e7 marker is outside the reviewed allowlist: {marker:?}"
            )),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(debug_assertions)]
    let selftest = std::env::var(SCOPE_SELFTEST_ENV).as_deref() == Ok("1");

    // ─────────────────────────────────────────────────────────────────────────────
    // Bộ lái cửa sổ THẬT — Ice chốt 2026-08-11
    // ─────────────────────────────────────────────────────────────────────────────
    // Máy chủ W3C WebDriver nhúng, chạy TRONG webview của sản phẩm. Nó tồn tại để bàn
    // đo chạy tay của Epic 1 có một đường nghiệm thu bằng máy — và quan trọng hơn, để
    // lớp lỗi ĐẶC THÙ ENGINE nghiệm thu được: khuyết tật hạng cao nhất của lượt code
    // review Story 1.21 là *"WKWebView không đặt tiêu điểm cho `<button>`"*, và không bộ
    // chạy nào trong Chrome tái lập nổi nó.
    //
    // 🔴 HAI lớp gác, và cần cả hai — chúng gác hai thứ khác nhau:
    //   1. `feature = "wdio"` (KHÔNG trong `default`) giữ `axum`/`tokio` khỏi **cây phụ
    //      thuộc**, tức khỏi nhị phân phát hành. `check-deps.mjs` Kiểm 1b canh vế này.
    //   2. `debug_assertions` giữ nó khỏi **bản release** kể cả khi ai đó bật feature.
    // Bỏ lớp 1 mà giữ lớp 2 vẫn nhét một máy chủ HTTP vào cây của bản phát hành; bỏ lớp
    // 2 mà giữ lớp 1 thì một lượt `cargo build --release --features wdio` mở cổng 4445
    // trên máy người dùng. Cùng khuôn đối xứng mà `SCOPE_SELFTEST_ENV` đã dựng ở Story
    // 1.2 — hai đầu phải khớp.
    //
    // ⚠️ Plugin khai `permissions = []` và phơi **0** invoke command (đo trên
    // `permissions/default.toml` của chính crate 1.3.0), nên nó KHÔNG cần một mục nào
    // trong `capabilities/`. Hai bất biến của `tests/config_invariants.rs` —
    // `capabilities_directory_holds_exactly_the_one_reviewed_file` và
    // `main_capability_grants_the_minimum_and_no_plugin_permission` — giữ nguyên nghĩa
    // gốc, không bị nới một chữ nào.
    #[cfg(all(debug_assertions, feature = "wdio"))]
    let builder = tauri::Builder::default().plugin(tauri_plugin_wdio_webdriver::init());
    #[cfg(not(all(debug_assertions, feature = "wdio")))]
    let builder = tauri::Builder::default();

    // ─────────────────────────────────────────────────────────────────────────────
    // 🔴 Story 3.10b — HỘP THOẠI CHỌN TỆP GỌI TỪ RUST (AD-48 nhánh (a))
    // ─────────────────────────────────────────────────────────────────────────────
    // BẮT BUỘC, kể cả khi chỉ Rust gọi `DialogExt::dialog()`: hàm đó gọi thẳng
    // `self.state::<Dialog<R>>()` — `state()`, KHÔNG `try_state()` — nên thiếu `.plugin(...)`
    // ở đây làm lệnh xuất/nhập Glossary PANIC ngay lượt gọi đầu tiên, và `panic = "abort"`
    // biến nó thành cái chết của cả tiến trình: không unwind, không `Drop`, không cơ hội
    // flush WAL. Không gác `cfg` nào — hộp thoại chạy ở CẢ debug lẫn release.
    //
    // 🔴 KHÔNG gọi `tauri_plugin_fs::init()` ở đây, và không ở bất kỳ đâu trong
    // `src-tauri/src/**` (AD-48 §Rule ③, `tests/config_invariants.rs` canh mệnh đề này bằng
    // `grep` trên chính mã nguồn). Crate `tauri-plugin-fs` có mặt trong CÂY PHỤ THUỘC (bắc
    // cầu qua `tauri-plugin-dialog`, xem `Cargo.toml`) nhưng KHÔNG có mặt trên BỀ MẶT IPC —
    // hai điều khác hẳn nhau. Không `init()` ⇒ `window.try_fs_scope()` trả `None` (bọc
    // `if let Some(...)` trong chính plugin dialog, không panic) ⇒ **0** lệnh `fs:*` phơi ra
    // webview, và `capabilities/main.json` không cần sửa một chữ (command của plugin CHƯA
    // đăng ký thì không cần ACL).
    let builder = builder.plugin(tauri_plugin_dialog::init());
    // No `opener:*` permission is granted; `open_js_links_on_click(false)` drops the
    // plugin's link-click script.
    let builder = builder.plugin(
        tauri_plugin_opener::Builder::new()
            .open_js_links_on_click(false)
            .build(),
    );
    // Called from Rust only (AD-74 Rule 2): no `updater:*` permission is granted.
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    let builder = builder
        // ─────────────────────────────────────────────────────────────────────────
        // 🔴 BỀ MẶT IPC ĐẦU TIÊN CỦA DỰ ÁN — Story 1.8
        // ─────────────────────────────────────────────────────────────────────────
        // ⚠️ **Không** thêm mục ACL vào `capabilities/main.json` cho hai command này.
        // Trong Tauri v2, command do **chính ứng dụng** khai không cần quyền — ACL canh
        // command của **plugin**. `tests/config_invariants.rs` khoá tệp đó ở đúng năm
        // quyền, và nới nó ra là nới đúng thứ AD-23 tồn tại để siết.
        //
        // ⚠️ Tên trên dây là tên hàm, nên đường dẫn trỏ vào module `wire` — xem
        // `commands/config.rs`.
        .invoke_handler(tauri::generate_handler![
            crate::commands::config::wire::bootstrap_config,
            crate::commands::config::wire::put_config,
            crate::commands::config::wire::delete_config,
            crate::commands::project::wire::create_work_from_text,
            crate::commands::project::wire::create_work_from_file,
            // Story 6.3 (FR126) -- man xem truoc bang ma: hai vo doc (dan tay/tep, doc byte
            // cua nguon DUNG MOT LAN, cat vao PendingImportSourceState) cong mot vo xac nhan
            // (clone tu o dang cho, goi `create_work` voi bang ma da chon).
            crate::commands::project::wire::preview_import_encoding_from_text,
            crate::commands::project::wire::preview_import_encoding_from_file,
            crate::commands::project::wire::confirm_import_with_encoding,
            crate::commands::project::wire::estimate_import_glossary,
            crate::commands::project::wire::cancel_import_glossary_estimate,
            // Story 6.16 (FR115) -- nhap tai lieu song ngu hai cot (.csv/.tsv): mot vo xem
            // truoc (doc tep MOT LAN, cat vao PendingImportSourceState -- TAI DUNG, khong mot
            // hop thu ba) cong mot vo xac nhan (clone tu o dang cho, goi `create_work`).
            crate::commands::project::wire::preview_bilingual_import_from_file,
            crate::commands::project::wire::preview_docx_import,
            crate::commands::project::wire::switch_docx_import_shape,
            // Dung lai xem truoc tren nguon DANG CHO (doi cot/tieu de/mau) -- khong doc lai tep.
            crate::commands::project::wire::rebuild_bilingual_import_preview,
            crate::commands::project::wire::confirm_bilingual_import,
            // Story 6.7 (FR122) -- nhap tu URL bang danh sach link. Ba vo: tai tuan tu
            // (async), tai lai DUNG MOT muc (async), bo mot muc (khong async -- 0 mang).
            // Xac nhan TAI DUNG `confirm_import_with_encoding` o tren, khong mot vo moi.
            crate::commands::project::wire::start_url_import,
            crate::commands::project::wire::reload_url_import_item,
            crate::commands::project::wire::remove_url_import_item,
            crate::commands::project::wire::rebuild_url_import_preview,
            // Cancels an in-flight image-download pass. Not async -- just an AtomicU64,
            // no Store I/O.
            crate::commands::project::wire::cancel_image_download,
            // Story 6.8 (NFR19, AD-41) -- doc nhat ky domain cua ca phien chay, cho Cai dat
            // > Quyen rieng tu. Khong async -- doc mot Mutex<Vec<_>> trong bo nho, 0 mang.
            crate::commands::project::wire::list_domain_log,
            // Story 6.9 (FR123) -- sua ranh gioi BOC bang ban phim: hai vo ghi
            // Tier2BlockOverridesState roi tra lai UrlImportBatchWire TUOI, khong async -- 0
            // mang, chi doi state trong bo nho roi chay lai chuoi pipeline that.
            crate::commands::project::wire::tier2_block_set_kept,
            crate::commands::project::wire::tier2_block_confirm_range,
            // Story 6.15 (FR128/AD-43) -- ghi mot luot sua tay xuat xu (bon o) vao
            // ChapterOriginOverridesState, theo CHUONG -- khong async, 0 mang.
            crate::commands::project::wire::set_chapter_origin_override,
            // Story 6.10a -- con tro *Chuong dang chon*: mot lenh IPC MOI dung lai chi tiet
            // tang 2/3 cho Chuong thu k khi con tro doi (`⌥←`/`⌥→`). Khong async -- byte da
            // tai song trong UrlImportItemsState (AD-41), chi chay lai chuoi pipeline trong
            // bo nho, 0 mang.
            crate::commands::project::wire::preview_chapter_detail,
            // Story 6.5 -- luat lam sach luc nhap (FR124, AD-18). Nam vo: liet hai tang da
            // hop nhat · them · sua · xoa · bat/tat -- bon vo sau dinh tuyen theo tier nguoi
            // dung chon, danh tinh mot luat la CAP (tier, id).
            crate::commands::cleanup::wire::cleanup_list_rules,
            crate::commands::cleanup::wire::cleanup_add_rule,
            crate::commands::cleanup::wire::cleanup_edit_rule,
            crate::commands::cleanup::wire::cleanup_delete_rule,
            crate::commands::cleanup::wire::cleanup_set_enabled,
            crate::commands::convention::wire::convention_list_rules,
            crate::commands::convention::wire::convention_add_rule,
            crate::commands::convention::wire::convention_edit_rule,
            crate::commands::convention::wire::convention_delete_rule,
            crate::commands::convention::wire::convention_set_enabled,
            crate::commands::convention::wire::convention_scan_chapter,
            crate::commands::convention::wire::convention_scan_chapter_progress,
            crate::commands::convention::wire::convention_scan_segments,
            crate::commands::convention::wire::convention_scan_suggestions,
            crate::commands::convention::wire::convention_ignore_add,
            crate::commands::convention::wire::convention_ignore_list,
            crate::commands::convention::wire::convention_ignore_remove,
            crate::commands::convention::wire::convention_ignore_clear,
            crate::commands::convention::wire::convention_export_tier,
            crate::commands::convention::wire::convention_open_import_preview,
            crate::commands::convention::wire::convention_confirm_import,
            crate::commands::convention::wire::convention_cancel_import,
            // Story 5.7 -- mo lai mot `.atproj` DA CO tren dia (FR12). `work_id`, KHONG mot
            // duong dan he tep -- `atproj_path` phan giai o Rust tu `library-index.db` qua
            // `Indexer::find_work`.
            crate::commands::project::wire::open_work,
            // Story 5.3 — "Quet lai thu muc" (FR99). Ba vo, ca ba `(async)` -- xem
            // doc-comment cua `commands::library`.
            crate::commands::library::wire::library_rescan,
            crate::commands::library::wire::library_choose_root,
            crate::commands::library::wire::library_pick_import_files,
            crate::commands::library::wire::library_classify_import_paths,
            crate::commands::library::wire::library_forget_orphan,
            crate::commands::library::wire::library_relocate_orphan,
            crate::commands::library::wire::library_rebuild_index,
            crate::commands::library::wire::library_open_work_folder,
            crate::commands::library::wire::library_delete_work,
            crate::commands::library::wire::library_index_rebuilt_at,
            // Story 5.4 -- "Bon trang thai vong doi" (FR5/FR6). Doc thuan, khong `(async)`.
            crate::commands::library::wire::library_list_works,
            // Doc thuan danh sach mo coi, cung khuon library_list_works.
            crate::commands::library::wire::library_list_orphans,
            // Story 5.9 -- "Tim kiem full-text xuyen Library" (FR8). `(async)` -- chay CA HAI
            // chi muc FTS5 roi hop ket qua, nhanh trigram con xac minh chuoi con o Rust.
            crate::commands::library::wire::library_search,
            // Story 5.4 -- ba lenh vong doi. `read_work_lifecycle` doc thuan; hai lenh ghi
            // mang `(async)` (buoc reindex la mot luot quet dia toan bo) -- xem doc-comment
            // cua `commands::lifecycle::wire`.
            crate::commands::lifecycle::wire::read_work_lifecycle,
            crate::commands::lifecycle::wire::set_chapter_status,
            crate::commands::lifecycle::wire::set_chapters_status,
            crate::commands::lifecycle::wire::refresh_after_chapter_started,
            crate::commands::lifecycle::wire::set_work_status_override,
            crate::commands::chapter::wire::read_open_chapter,
            // Story 2.11 — chuyen Chuong trong Workspace (FR26). RUST quyet Chuong ke
            // (Quyet dinh #3(a), Ice ky 2026-08-18): webview chi noi HUONG, va luat "ke la
            // gi" — so sanh bo doi `(ord, id)`, khong `ord + 1` — o lai mot cho.
            crate::commands::chapter::wire::open_adjacent_chapter,
            // Story 5.7 -- danh sach Chuong (AC2) va mo mot Chuong dich danh (AC3). Danh
            // sach KHONG mang `source_text`; `open_chapter` doi con tro SAU khi truy van
            // thanh cong, dung khuon `open_adjacent_chapter`.
            crate::commands::chapter::wire::list_chapters,
            crate::commands::export::wire::export_scope_summary,
            crate::commands::export::wire::export_choose_file,
            crate::commands::export::wire::export_docx_two_column,
            crate::commands::export::wire::export_docx_one_block,
            crate::commands::export::wire::export_text,
            crate::commands::export::wire::export_copy_text,
            crate::commands::export::wire::export_preview,
            crate::commands::export::wire::reviewer_import_open_preview,
            crate::commands::export::wire::reviewer_import_confirm,
            crate::commands::export::wire::reviewer_import_cancel,
            crate::commands::export::wire::reviewer_harvest_refresh,
            crate::commands::export::wire::alignment_open,
            crate::commands::export::wire::review_diff,
            crate::commands::export::wire::alignment_join,
            crate::commands::export::wire::alignment_skip,
            crate::commands::export::wire::alignment_unjoin,
            crate::commands::export::wire::review_skip_change,
            crate::commands::segment::wire::review_accept_change,
            crate::commands::segment::wire::ai_proofread_accept,
            crate::commands::segment::wire::ai_proofread_revert,
            crate::commands::segment::wire::convention_accept,
            crate::commands::segment::wire::convention_replace_chapter,
            crate::commands::segment::wire::convention_revert,
            crate::commands::attribution::wire::translator_name_get,
            crate::commands::attribution::wire::translator_name_save,
            crate::commands::chapter::wire::open_chapter,
            // Story 5.8 -- "To chuc lai Chuong sau khi nhap" (FR15, AD-32). Bon vo, ca bon
            // `(async)` -- buoc 4 quet toan bo thu muc goc Library, xem doc-comment cua
            // `commands::chapter::wire`.
            crate::commands::chapter::wire::rename_chapter,
            crate::commands::chapter::wire::move_chapter,
            crate::commands::chapter::wire::merge_chapters,
            crate::commands::chapter::wire::delete_chapter,
            crate::commands::chapter::wire::delete_chapter_preview,
            crate::commands::chapter::wire::split_chapter_at_segment,
            // Story 6.15 (FR128/AD-43) -- sua bon o xuat xu tu danh sach Chuong. `(async)`,
            // cung khuon bon vo Story 5.8 ngay tren -- di qua finish_with_reindex.
            crate::commands::chapter::wire::update_chapter_origin,
            crate::commands::dict::wire::read_han_viet,
            crate::commands::dict::wire::lookup_dictionary,
            crate::commands::dict::wire::quick_lookup,
            crate::commands::dict::wire::list_dict_sources,
            crate::commands::dict::wire::read_dict_license_text,
            // Story 1.20 — muc da ghim, pham vi TOAN UNG DUNG (`global.db`, Ice ky lai
            // 2026-08-11): khong ton tai duong mo lai mot `.atproj`, nen mot bo ghim o
            // `project.db` khong co duong nao de doc toi sau khi dong app.
            crate::commands::pinned::wire::list_pinned_entries,
            crate::commands::pinned::wire::pin_entry,
            crate::commands::pinned::wire::unpin_entry,
            // Story 2.1 — tach segment TUONG MINH cho Chuong da co tren dia
            // (`segment_count = 0` cua moi Chuong Epic 1). Chuong MOI nhap duoc tach tu
            // dong trong `create_work`, cung giao dich; lenh nay chi phuc vu duong cu.
            crate::commands::segment::wire::split_chapter_into_segments,
            // Story 2.2 — nap segment cua Chuong dang mo len Panel Editor. Doc theo
            // `(chapter_id, ord)`, tuc dung index `idx_segment_chapter_ord` cua buoc 5.
            crate::commands::segment::wire::read_open_chapter_segments,
            // Story 5.12 — "Che do doc chi doc phan da xong" (FR120). Doi ten tai cho tu
            // `read_reading_chapter` (Story 5.11): mot LUOT DOC (`ReadingRun`), khong con mot
            // Chuong don. Doc thuan, khong `(async)`, cung hang vo truoc.
            crate::commands::segment::wire::read_reading_run,
            // Story 5.13 -- marker ben vung khi doc (FR119).
            crate::commands::segment::wire::mark_reading_segment,
            crate::commands::segment::wire::list_reading_marks,
            crate::commands::segment::wire::unmark_reading_segment,
            crate::commands::segment::wire::clear_reading_marks,
            // Story 2.3 — duong FLUSH cua AD-35. MOT lo, MOT giao dich, `prepare_cached`
            // mot lan; cham dung hai cot (`target_text` + `updated_at`). Auto-save KHONG
            // doi trang thai va KHONG tao `SegmentVersion` (AD-31 hang 1).
            crate::commands::segment::wire::save_segment_targets,
            // Story 5.7 -- vi tri lam viec cua moi Chuong (AC4/AC6). Nhip ghi RIENG
            // (`positionFlush.ts`), KHONG mang bao dam AD-35: mat mot luot la mat MOT LOI
            // NHAC, khong mat cong viec.
            crate::commands::segment::wire::save_chapter_position,
            // Story 2.5 — may trang thai AD-31. Mot lenh RIENG: `save_segment_targets`
            // khong doi mot dong, va cau `UPDATE` cua no van cham dung hai cot (AC8).
            // Thao tac ROI RAC ghi NGAY (AD-35), khong di qua bo dem go 2s/5s.
            crate::commands::segment::wire::confirm_segment,
            // Story 2.5c — co CAT BO cau khoi ban dich (FR133), buoc di tru 8. MOT vo cho
            // HAI lenh cua `CommandRegistry` (`editor.omit_segment` · `editor.restore_segment`):
            // chung khac nhau o dung mot boolean, xem doc-comment cua vo. Cung hang voi
            // `confirm_segment`: thao tac ROI RAC ghi NGAY, khong qua bo dem go 2s/5s.
            crate::commands::segment::wire::set_segment_omitted,
            crate::commands::segment::wire::set_segment_paragraph_end,
            // Story 2.6 — duong DOC lich su phien ban (FR101), buoc di tru 10. Doc theo
            // `(segment_id, created_at DESC)`, tuc dung index `idx_segment_version_segment_created`
            // ma chinh buoc 10 dung -- index toi CUNG LUOT voi duong doc bien minh cho no.
            // 🔴 Lenh nay KHONG tu choi mot segment da ve huu: no DOC, va AC4 doi lich su cua
            // mot segment ve huu van tra lai duoc. Ba lenh GHI o tren thi nguoc lai.
            crate::commands::segment::wire::read_segment_history,
            // Story 2.6 — duong KHOI PHUC (AC2). Thao tac ROI RAC ghi NGAY, khong qua bo dem
            // go 2s/5s. 🔴 KHONG `INSERT` mot hang `segment_version` nao (chu ky #1(a)):
            // AD-31 giu nguyen SAU hang, va phien ban "thu sau" cua mockup sinh o luot XAC
            // NHAN ke tiep. 🔴 `force = false` o luot goi dau: neu no ve voi
            // `needs_confirmation` thi KHONG mot byte nao da duoc ghi.
            crate::commands::segment::wire::restore_segment_version,
            // Story 2.8 — GOP va TACH tuong minh (FR78, AD-5). Thao tac ROI RAC ghi NGAY.
            // 🔴 "Ve huu + tao moi", KHONG sua tai cho — va dung doc AD-32 (gop/tach CHUONG)
            // thanh luat cua hai lenh nay: no noi NGUOC LAI, giu nguyen `segment.id`.
            // 🔴 KHONG `INSERT` mot hang `segment_version` nao cho luot ve huu: AD-31 §bang
            // may trang thai co mot hang viet thang "Ve huu do gop/tach (AD-5) | ve huu |
            // khong tao", va AC3 doi segment moi bat dau voi lich su RONG.
            // ⚠️ Ca hai TRA VE hang moi day du (chu ky #4(a)): moc so sanh cua AD-47 ① song o
            // webview, va segment moi mang mot `id` chua tung co trong mang do.
            crate::commands::segment::wire::merge_segments,
            crate::commands::segment::wire::split_segment,
            // Story 3.3 -- "Them nhanh thuat ngu" (FR48). Ba lenh, khuon hai lop
            // (`commands::glossary`): tra hai tang (khong loc is_confirmed) roi them/sua mot
            // muc nhap tay theo TANG nguoi dung chon. Day la cho DAU TIEN `OpenWork.scope`
            // duoc doc trong ma san pham, dong `deferred-work.md §*Deferred from: 1-13-duong-tra-cuu-giu-nguyen-bat-dong-giua-cac-nguon (2026-08-05)*`.
            crate::commands::glossary::wire::glossary_lookup_term,
            crate::commands::glossary::wire::glossary_add_term,
            crate::commands::glossary::wire::glossary_update_term,
            // Story 3.4 -- khop thuat ngu theo ngon ngu (FR50/FR51). Nhan `text`/`source_lang`
            // lam tham so (khong tu doc `chapter` tu dia) -- xem doc-comment cua ham thuan.
            // Ham nong Jieba KHONG nam o day; no mac vao duong mo Chuong o tren.
            crate::commands::glossary::wire::glossary_marks_for_chapter,
            // Story 3.5 -- quet ung vien khi nhap tai lieu (FR47). Vo IPC CHI-DOC, cho goi
            // san pham DAU TIEN cua `core::glossary::pending_candidates` (Story 3.2 dung, 0
            // cho goi cho toi luot nay).
            crate::commands::glossary::wire::glossary_pending_candidates,
            crate::commands::glossary::wire::glossary_rescan_import_candidates,
            crate::commands::glossary::wire::glossary_import_scan_unfinished,
            // Story 3.6 -- trang thai cho chot va dai moc chot lan dau gap (FR114). Chot ban
            // dich cho mot muc CHO CHOT, va nhan mot ung vien thanh mot muc Glossary. Vo IPC
            // GHI dau tien cua `confirm_translation` (gian tiep) va `approve_candidate`.
            crate::commands::glossary::wire::glossary_confirm_pending_translation,
            crate::commands::glossary::wire::glossary_unconfirm_translation,
            crate::commands::glossary::wire::glossary_tm_suggestions,
            crate::commands::glossary::wire::glossary_approve_candidate,
            // Story 3.8 -- duyet hang loat mot phim (FR53/FR55). Vo IPC GHI dau tien cua
            // `reject_candidate` (Story 3.2 dung, 0 cho goi cho toi luot nay) -- lop phu
            // moi Nhan/Bo tung ung vien bang phim, ORDER BY tan suat giam dan.
            crate::commands::glossary::wire::glossary_reject_candidate,
            // Story 3.9 -- quan ly Glossary (FR49). Ba vo moi: liet ke CA HAI tang (mang co
            // `is_shadowed` do Rust tinh, khong lap lai quy tac "Tac pham thang" o
            // TypeScript) · xoa mot muc (ke ca da chot) · day mot muc tang Tac pham len tang
            // Toan cuc (INSERT global TRUOC, DELETE work SAU -- hai kho khong co giao dich
            // chung).
            crate::commands::glossary::wire::glossary_list_entries,
            crate::commands::glossary::wire::glossary_count_entries,
            crate::commands::glossary::wire::glossary_delete_term,
            crate::commands::glossary::wire::glossary_promote_term_to_global,
            // Story 3.10b -- hop thoai chon tep noi vao xuat/nhap CSV/TSV (AD-48). Bon vo:
            // xuat (mot nhip, mo hop thoai LUU) · mo-va-xem-truoc mot luot nhap (nhip mot, mo
            // hop thoai CHON, ke hoach da phan tich O LAI RUST trong PendingImportState) ·
            // xac nhan (nhip hai, nhan ban do quyet dinh) · huy lo dang treo. Khong mot lenh
            // fs:*/dialog:* nao phoi ra JavaScript -- webview chi dispatch bon lenh nay.
            crate::commands::glossary::wire::glossary_export_tier,
            crate::commands::glossary::wire::glossary_open_import_preview,
            crate::commands::glossary::wire::glossary_confirm_import,
            crate::commands::glossary::wire::glossary_cancel_import,
            // Story 4.2 -- cau hinh nha cung cap AI (FR68, AD-18). Ba vo: doc nam truong hai
            // tang da phan giai · ghi mot truong o mot tang (gia tri kiem TRUOC khi mo giao
            // dich) · tra mot truong tang Tac pham ve ke thua.
            crate::commands::aiconfig::wire::ai_config_get,
            crate::commands::aiconfig::wire::ai_config_save_field,
            crate::commands::aiconfig::wire::ai_config_save_fields,
            crate::commands::aiconfig::wire::ai_config_clear_override,
            // Story 4.3 -- khoa API trong keychain he dieu hanh (FR65/FR67, NFR11). Hai vo
            // them: ghi khoa (chi tang Global, gia tri khong bao gio doc lai qua IPC) · xoa
            // khoa (xoa khi khong co entry nao van la thanh cong). Tang Tac pham bi tu choi
            // TAI DAY, khong chi an di tren webview.
            crate::commands::aiconfig::wire::ai_config_save_key,
            crate::commands::aiconfig::wire::ai_config_delete_key,
            crate::commands::aiconfig::wire::quick_ai_config_get,
            crate::commands::aiconfig::wire::quick_ai_config_set_auto,
            crate::commands::aitranslate::wire::ai_translate_activity,
            crate::commands::aiconfig::wire::quick_ai_config_save_fields,
            crate::commands::aiconfig::wire::quick_ai_config_save_key,
            crate::commands::aiconfig::wire::quick_ai_config_delete_key,
            crate::commands::aitranslate::wire::quick_ai_config_test_connection,
            crate::commands::aitranslate::wire::quick_ai_config_test_connection_cancel,
            crate::commands::aitranslate::wire::ai_config_test_connection,
            crate::commands::aitranslate::wire::ai_config_test_connection_cancel,
            crate::commands::aitranslate::wire::ai_config_list_models,
            crate::commands::aitranslate::wire::ai_config_stored_models,
            crate::commands::aitranslate::wire::ai_config_list_models_cancel,
            crate::commands::aitranslate::wire::quick_ai_config_list_models,
            crate::commands::aitranslate::wire::quick_ai_config_stored_models,
            crate::commands::aitranslate::wire::quick_ai_config_list_models_cancel,
            crate::commands::update::wire::update_check,
            crate::commands::update::wire::update_download,
            crate::commands::update::wire::update_install,
            crate::commands::update::wire::update_open_release_page,
            crate::commands::genre::wire::genre_list,
            crate::commands::genre::wire::genre_create,
            crate::commands::genre::wire::genre_rename,
            crate::commands::genre::wire::genre_delete,
            // Story 4.4 -- bo prompt theo the loai (FR69, AD-18). Nam vo: liet ke hai tang da
            // phan giai (Quyet dinh #1 -- ca bo, theo ten, hang Global bi che van hien) · tao
            // mot bo o mot tang · doi ten · sua than · xoa. Canh bao dau ngoac (Quyet dinh #3)
            // di tren day nhu DU LIEU cua lot tao/sua, khong bao gio nhu mot IpcError.
            crate::commands::promptset::wire::prompt_set_list,
            crate::commands::promptset::wire::prompt_set_create,
            crate::commands::promptset::wire::prompt_set_rename,
            crate::commands::promptset::wire::prompt_set_update_body,
            crate::commands::promptset::wire::prompt_set_delete,
            crate::commands::promptset::wire::prompt_set_proofread_choice_get,
            crate::commands::promptset::wire::prompt_set_proofread_choice_set_global,
            crate::commands::promptset::wire::prompt_set_proofread_choice_set_work,
            crate::commands::promptset::wire::prompt_set_proofread_delete_consequence,
            crate::commands::promptset::wire::prompt_set_choice_get,
            crate::commands::promptset::wire::prompt_set_choice_set,
            // Story 4.5 -- xuat/nhap mot bo prompt qua tep `.prompt.md` (FR79, NFR9, AD-48).
            // Bon vo: xuat (mot nhip, mo hop thoai LUU) · mo-va-xem-truoc mot luot nhap (nhip
            // mot, mo hop thoai CHON -- KHONG hoi tang truoc, phan loai san cho CA HAI tang,
            // ke hoach o lai Rust trong PendingPromptImportState) · xac nhan (nhip hai, nhan
            // tang nguoi dung chon o man xem truoc cong quyet dinh va cham) · huy lo dang
            // treo. Khong mot lenh fs:*/dialog:* nao phoi ra JavaScript.
            crate::commands::promptset::wire::prompt_set_export,
            crate::commands::promptset::wire::prompt_set_export_many,
            crate::commands::promptset::wire::prompt_set_open_import_preview,
            crate::commands::promptset::wire::prompt_set_confirm_import,
            crate::commands::promptset::wire::prompt_set_cancel_import,
            // Story 4.7 -- prompt inspector (FR71, AD-14). Hai vo, dung Decision 2 (hai nhip
            // tach rieng): lap rap tu Chuong dang mo roi GHI ban ghi DUY NHAT cua phien ·
            // DOC LAI ban ghi do, khong lap rap gi. Seam duy nhat ngoai `core/ai/**` duoc
            // Decision 1 (spec 4.7) mien tru khoi `tests/ai_boundary.rs` -- xem doc-comment
            // dau `commands/aiprompt.rs`.
            crate::commands::aiprompt::wire::ai_prompt_assemble,
            crate::commands::aiprompt::wire::ai_prompt_read_record,
            // Story 4.8, Phase 2 -- dich MOT segment voi ket qua chay dan (FR72/FR74, AD-22).
            // Hai vo: `ai_translate_segment` la `async fn` LITERAL dau tien trong kho (xem
            // doc-comment dau `commands/aitranslate.rs` cho co che `Future: Send`), goi lai
            // producer cua Story 4.7 (Quyet dinh 2, spec 4.8) roi chay qua mot `Channel<String>`
            // -- KHONG mot `emit`/`listen` nao tren duong nay (AD-22). `ai_translate_cancel` bom
            // the he len MOT, dung hinh dang `commands::project::ImportScanGeneration`.
            crate::commands::aitranslate::wire::ai_translate_segment,
            crate::commands::aitranslate::wire::ai_translate_cancel,
            crate::commands::aitranslate::wire::ai_translate_resend,
            // Story 4.9, Phase 2 -- dich THEO LO cac segment da chon, huy giua chung (FR73,
            // AD-22, Quyet dinh 1/2/4). `ai_translate_batch` la `async fn` LITERAL thu hai cung
            // co che `Future: Send`, chay qua MOT `Channel<AiTranslateBatchEventWire>` -- moi
            // khung mang `segment_id` cua chinh cau no thuoc ve, khong mot Channel thu hai nao
            // cho tung cau. Dung CHUNG `ai_translate_cancel`/`AiTranslateGeneration` voi luot
            // dich mot segment o tren -- mot bo dem cho ca tien trinh, bat dau lo nay SUPERSEDE
            // mot luot don dang chay va nguoc lai.
            crate::commands::aitranslate::wire::ai_translate_batch,
            crate::commands::aitranslate::wire::ai_translate_resend_call,
            crate::commands::aitranslate::wire::ai_context_reference_translate,
            crate::commands::aitranslate::wire::ai_context_reference_cancel,
            crate::commands::aitranslate::wire::quick_translation_lookup,
            crate::commands::aitranslate::wire::quick_translate_blocks,
            crate::commands::aitranslate::wire::quick_translation_lookup_many,
            crate::commands::aitranslate::wire::quick_translation_stats,
            crate::commands::aitranslate::wire::quick_translation_count_older,
            crate::commands::aitranslate::wire::quick_translation_purge,
            crate::commands::glossary::wire::glossary_context_translation,
            crate::commands::proofread::wire::ai_proofread_segments,
            crate::commands::proofread::wire::ai_proofread_cancel,
            crate::commands::proofread::wire::ai_proofread_ignore_add,
            crate::commands::proofread::wire::ai_proofread_decision_skip,
            crate::commands::proofread::wire::ai_proofread_decision_counts,
            crate::commands::proofread::wire::ai_proofread_ignore_list,
            crate::commands::proofread::wire::ai_proofread_ignore_remove,
            crate::commands::proofread::wire::ai_proofread_ignore_clear,
            crate::commands::proofread::wire::ai_proofread_scan_record,
            // Story 4.8, Phase 2 -- luot PROMOTE mot ket qua AI vao Editor qua `⌘⇧↵` (AD-47①/③).
            // Ghi RIENG cua duong nay, khong tai dung `save_segment_targets`: no di qua
            // `write_non_user_target`, dat `target_text`, hai cot moc va
            // `translation_origin = TRANSLATION_ORIGIN_OTHER` trong MOT cau `UPDATE` (AD-50).
            crate::commands::segment::wire::promote_ai_translation,
            crate::commands::segment::wire::tm_fuzzy_matches,
            crate::commands::segment::wire::accept_tm_fuzzy,
            crate::commands::segment::wire::accept_tm_exact,
            crate::commands::segment::wire::tm_concordance,
            crate::commands::tm::wire::tm_list_pairs,
            crate::commands::tm::wire::tm_count_pairs,
            crate::commands::tm::wire::tm_only_mine_get,
            crate::commands::tm::wire::tm_only_mine_set,
            crate::commands::tm::wire::tm_export_counts,
            crate::commands::tm::wire::tm_update_pair_target,
            crate::commands::tm::wire::tm_delete_pair,
            crate::commands::tm::wire::tm_delete_others,
            crate::commands::tm::wire::tm_push_pair_to_global,
            crate::commands::shortcuts::wire::shortcuts_export,
            crate::commands::shortcuts::wire::shortcuts_import,
            crate::commands::tm::wire::tm_export_tier,
            crate::commands::tm::wire::tm_open_import_preview,
            crate::commands::tm::wire::tm_confirm_import,
            crate::commands::tm::wire::tm_cancel_import,
            // Story 2.3 — nua thu hai cua cai bat tay AD-35 ve (e): webview bao "flush xong,
            // dong di". Xem `wire_exit_flush`.
            confirm_exit_flush,
            // Ice cho phep 2026-09-02 (Story 5.14), doi ten trung tinh Story 6.18 Quyet dinh
            // 5: command chi co trong feature bench release `nfr-bench`. Ban mac dinh khong
            // mang ten nay, mot cong moi, hay dependency moi.
            #[cfg(feature = "nfr-bench")]
            nfr_bench::nfr_bench_mark_and_wait_phase,
            #[cfg(feature = "nfr-bench")]
            nfr_bench::nfr_bench_e7_put_marker,
            #[cfg(feature = "nfr-bench")]
            nfr_bench::nfr_bench_e7_start,
        ])
        .setup(move |app| {
            #[cfg(debug_assertions)]
            if selftest {
                wire_scope_selftest(app.handle());
            }

            manage_startup_stores(app);
            open_dict_layers(app);
            open_work_slot(app);
            wire_drag_drop(app);
            // Story 2.3 — AD-35 vế (e). `manage` PHẢI chạy trước `wire_exit_flush`: hook đó
            // đọc state ra bằng `try_state`, và một state chưa quản lý làm nó bỏ qua lượt
            // chặn (có chẩn đoán) thay vì chặn một cửa sổ không ai mở lại được.
            {
                use tauri::Manager as _;
                app.manage(ExitFlush::default());
            }
            wire_exit_flush(app);
            std::thread::spawn(crate::core::matching::warm);
            Ok(())
        });

    // ⚠️ `build(ctx)?.run(callback)` thay cho `run(ctx)`, và phép đổi này KHÔNG có tác
    // dụng phụ nào: `Builder::run` trong `tauri-2.11.5/src/app.rs:2449-2452` **chính là**
    // `self.build(context)?.run(|_, _| {})`. Thứ duy nhất thêm vào là callback dưới đây.
    let mut context = tauri::generate_context!();
    context.package_info_mut().name = crate::core::DISPLAY_NAME.to_owned();
    let app =
        tauri::Builder::build(builder, context).expect("error while building tauri application");

    app.run(|handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            run_exit_close(handle);
        }
    });
}

/// The close path of `RunEvent::Exit`. Windows reaches it from the updater's `on_before_exit`
/// too, because the plugin leaves with `std::process::exit(0)` and no `Exit` event follows.
pub(crate) fn run_exit_close(handle: &tauri::AppHandle) {
    close_global_store(handle);
    close_dict_layers(handle);
    close_open_work(handle);
    close_library_index(handle);
    close_quick_translation(handle);
}

/// Mở `$APPDATA/global.db` và đưa nó vào state của ứng dụng (AD-11, AC3).
///
/// ─────────────────────────────────────────────────────────────────────────────
/// VÌ SAO MỞ Ở `setup()` CHỨ KHÔNG PHẢI LÚC DÙNG LẦN ĐẦU
/// ─────────────────────────────────────────────────────────────────────────────
/// AC3 nói *"`global.db` **khi khởi tạo**"*. Và mở sớm làm một `$APPDATA` không ghi được
/// lộ ra **ngay lúc khởi động** thay vì lúc người dùng đang gõ dở một câu — đó là toàn
/// bộ khác biệt giữa một thông báo khó chịu và một đoạn công sức đã mất.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 MỞ KHO TRƯỢT ⇒ GHI CHẨN ĐOÁN RÕ RỒI **ĐI TIẾP**, KHÔNG CHẶN KHỞI ĐỘNG
/// ─────────────────────────────────────────────────────────────────────────────
/// Hai lý do, và lý do thứ hai là thứ sẽ đỏ ngay hôm nay nếu làm khác:
/// 1. ⚠️ **Cập nhật Story 1.8 — lý do này nay đã ĐỔI, và mệnh lệnh thì không.** Lúc viết,
///    chưa có bề mặt nào để **nói** với người dùng, nên một `return Err(…)` ở đây làm cửa
///    sổ không mở và người dùng nhận đúng thứ tệ nhất: im lặng. Nay đã có bề mặt —
///    `commands::config::bootstrap_config` trả `store.open_failed` khi `try_state` rỗng,
///    và `src/App.vue` vẽ nó thành một dải báo lỗi **không chặn**. Nên việc *"đi tiếp"* ở
///    đây từ hôm nay là **đúng** thay vì chỉ là ít tệ nhất: ứng dụng lên bằng cấu hình mặc
///    định và nói ra rằng nó không đọc được kho, thay vì không lên.
/// 2. `scripts/check-scope.mjs` và `check-scope-bundled.mjs` chạy nhị phân rồi đọc dòng
///    `VERDICT:`. Một `setup()` trả `Err` làm **hai cổng của Story 1.2/1.3 đỏ** vì tầng
///    ghi dữ liệu, không vì phạm vi mà chúng canh.
///
/// ⚠️ Chuỗi chẩn đoán viết KHÔNG DẤU: `scripts/check-i18n.mjs` Kiểm A quét
/// `src-tauri/**/*.rs` và `lib.rs` **không** nằm trong danh sách miễn trừ.
fn open_global_store(dir: &std::path::Path) -> Option<crate::core::store::Store> {
    if let Err(err) = std::fs::create_dir_all(dir) {
        eprintln!("store[global] cannot create {}: {err}", dir.display());
        return None;
    }

    let spec = crate::core::store::StoreSpec::global(dir.join(GLOBAL_DB_FILE));
    match crate::core::store::Store::open(spec) {
        Ok(store) => Some(store),
        Err(err) => {
            // `Display` của `StoreError` mang sẵn tên kho và lỗi thô. Story 1.8 nối cùng
            // giá trị đó lên giao diện qua `IpcError`; ở đây nó ra stderr.
            eprintln!("store[global] open failed, running without a data layer: {err}");
            None
        }
    }
}

/// Paths the startup sequence works from; nothing in it touches an `AppHandle`.
pub struct StartupInputs {
    /// Platform `data_dir()`, the parent of every identifier-named directory.
    pub data_dir: Option<std::path::PathBuf>,
    /// `app_data_dir()` of the running identifier.
    pub app_data_dir: Option<std::path::PathBuf>,
    pub document_dir: Option<std::path::PathBuf>,
    pub data_dir_override: Option<std::path::PathBuf>,
    pub library_root_override: Option<std::path::PathBuf>,
}

pub struct StartupStores {
    pub global: Option<crate::core::store::Store>,
    pub library_index: Option<crate::core::library::indexer::Indexer>,
    pub quick_translation: Option<crate::core::quick_translation::QuickTranslationStore>,
}

/// AD-73 Rule 1: copy legacy `$APPDATA` -> open global store -> rename the default Library
/// folder -> open the index and run its first `rebuild` -> open quick translation.
pub fn open_startup_stores(inputs: StartupInputs) -> StartupStores {
    let dir = match (inputs.data_dir_override, inputs.app_data_dir) {
        (Some(dir), _) => {
            // Chuoi khong dau: `check-i18n.mjs` Kiem A quet `lib.rs`.
            println!("store[global] data dir override: {}", dir.display());
            Some(dir)
        }
        (None, Some(new_dir)) => Some(match inputs.data_dir {
            Some(data_dir) => crate::core::identity_migration::migrate_app_data(
                &data_dir.join(crate::core::identity_migration::LEGACY_IDENTIFIER),
                &new_dir,
            ),
            None => new_dir,
        }),
        (None, None) => {
            eprintln!("store[global] cannot resolve the app data directory");
            None
        }
    };
    let Some(dir) = dir else {
        return StartupStores {
            global: None,
            library_index: None,
            quick_translation: None,
        };
    };

    let global = open_global_store(&dir);

    if let Some(documents) = inputs.document_dir.as_deref()
        && crate::commands::project::library_root_is_default(
            inputs.library_root_override.as_deref(),
            global.as_ref(),
        )
    {
        crate::commands::project::migrate_default_library_root(documents);
    }

    let library_index = open_library_index(
        &dir,
        global.as_ref(),
        inputs.library_root_override,
        inputs.document_dir.as_deref(),
    );
    let quick_translation = open_quick_translation(&dir);

    StartupStores {
        global,
        library_index,
        quick_translation,
    }
}

fn manage_startup_stores(app: &tauri::App) {
    use tauri::Manager as _;

    let resolver = app.path();
    let stores = open_startup_stores(StartupInputs {
        data_dir: resolver.data_dir().ok(),
        app_data_dir: resolver.app_data_dir().ok(),
        document_dir: resolver.document_dir().ok(),
        data_dir_override: data_dir_override(),
        library_root_override: library_root_override(),
    });
    if let Some(store) = stores.global {
        app.manage(store);
    }
    if let Some(indexer) = stores.library_index {
        app.manage(indexer);
    }
    if let Some(store) = stores.quick_translation {
        app.manage(store);
    }
}

/// `RunEvent::Exit` ⇒ TRUNCATE lần cuối rồi dừng các luồng của kho (AD-12, AC4).
///
/// ⚠️ Đây là đường DUY NHẤT trong bản release mà `.db-wal` được cắt về 0. Nó có trần
/// thời gian (`Tuning::close_truncate_budget`) vì `AppHandle::exit` đi **qua vòng lặp sự
/// kiện** (`tauri-2.11.5/src/app.rs:574-580`) — nghĩa là móc self-check `#[cfg(debug_assertions)]`
/// cũng chạy callback này, và một `close()` treo ở đây làm `check:scope` /
/// `check:scope:bundled` đỏ vì một lý do không liên quan tới phạm vi chúng canh.
///
/// Vẫn còn hở, và ghi thẳng ra thay vì đánh dấu đạt: `panic = "abort"` nghĩa là một
/// lần thoát cứng **không** đi qua đây. Xem `deferred-work.md`.
fn close_global_store(handle: &tauri::AppHandle) {
    use tauri::Manager as _;

    if let Some(store) = handle.try_state::<crate::core::store::Store>() {
        store.close();
    }
}

/// Mở **tập lớp từ điển** dưới `$RESOURCE/dict/` và đưa nó vào state (Story 1.13, AC3/AC4).
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO MỞ Ở `setup()` CHỨ KHÔNG PHẢI Ở PHÍM ĐẦU TIÊN NGƯỜI DÙNG GÕ
/// ─────────────────────────────────────────────────────────────────────────────
/// Mở một lớp là mở một **pool kết nối SQLite**. Làm việc đó lúc tra cứu lần đầu là đặt N
/// lượt mở tệp lên đúng đường nóng của NFR1 *(100 ms đầu-cuối, backend giữ ≤ 10 ms)* — một
/// hình dạng **chắc chắn** vỡ ngân sách đó, và vỡ đúng vào lần tra đầu tiên của mỗi phiên,
/// tức đúng ấn tượng đầu tiên. Mở một lần lúc khởi động là cùng khuôn [`open_global_store`].
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 KHÔNG CÓ LỚP NÀO LÀ MỘT TRẠNG THÁI **BÌNH THƯỜNG CÓ TÊN**
/// ─────────────────────────────────────────────────────────────────────────────
/// `src-tauri/resources/dict/` hôm nay **rỗng** trong git *(không tệp `.db` nào — AD-25)*
/// và `tauri.conf.json` không mang thư mục đó: từ điển chỉ vào bản cài qua lớp phủ
/// `tauri.release.conf.json` mà `release.yml` truyền. Nên mọi bản dựng không phải release
/// (dev, `ci.yml`, e2e) lên với **không lớp nào**, và đó **không** phải một lỗi — nó là chính hình dạng FR36
/// đòi hỏi: *"gỡ một lớp = xoá một file"*, và trường hợp giới hạn của mệnh đề đó là **gỡ
/// hết**.
///
/// [`DictLayers::open`] vì thế **không bao giờ** trả lỗi; thứ nó trả về là một tập lớp
/// rỗng cộng một danh sách `skipped` **có tên**. Ở đây danh sách đó ra stderr; Story 1.17
/// nối nó lên giao diện qua bề mặt IPC của Panel Lookup.
///
/// ⚠️ Chuỗi chẩn đoán viết **KHÔNG DẤU** — cùng bài học `lib.rs:99-100`:
/// `scripts/check-i18n.mjs` Kiểm A quét `src-tauri/**/*.rs` và tệp này không được miễn trừ.
fn open_dict_layers(app: &tauri::App) {
    use tauri::Manager as _;

    // Không ghép chuỗi bằng tay — `app.path()` là đường duy nhất, và đây là chỗ NFR14
    // (hành vi tương đương hai nền tảng) hỏng đầu tiên nếu ai đó tự dựng đường dẫn.
    let dir = match app.path().resource_dir() {
        Ok(dir) => dir.join(DICT_RESOURCE_DIR),
        Err(err) => {
            // ⚠️ Vẫn phải `app.manage(...)` một tập lớp — RỖNG là được, nhưng CHƯA quản lý
            // thì không: một chỗ gọi sau này lấy `DictLayers` ra từ state (vd. một
            // `#[tauri::command]` của Story 1.17) mà state trống hẳn sẽ panic thay vì đọc
            // một tập lớp rỗng có tên.
            eprintln!("dict[layers] cannot resolve the resource directory: {err}");
            app.manage(crate::core::dict::DictLayers::empty());
            return;
        }
    };

    let layers = crate::core::dict::DictLayers::open(&dir);

    // Một dòng cho **mỗi** lớp bị bỏ qua: `SkipReason` mang sẵn đường dẫn và lý do, nên
    // người đọc stderr biết **tệp nào** và **vì sao**, không phải *"từ điển không lên"*.
    for skipped in layers.skipped() {
        eprintln!(
            "dict[layers] skipping {}: {}",
            skipped.path.display(),
            skipped.reason
        );
    }
    eprintln!(
        "dict[layers] {} layer(s) loaded from {}",
        layers.layers().len(),
        dir.display()
    );

    app.manage(layers);
}

/// `RunEvent::Exit` ⇒ đóng **mọi** tệp từ điển đang mở (NFR14, FR112).
///
/// 🔴 Vế này **không** bỏ được, và lý do không phải là gọn gàng: trên Windows một tệp
/// còn mở là một tệp **không thay được** — tức một bản cập nhật không ghi đè nổi
/// `dict-*.db`, và **FR112** *(chính sách gỡ bỏ dữ liệu)* đứng trên đúng khả năng xoá được
/// tệp. Cùng bài học NFR14 đã học ở [`close_global_store`].
///
/// Vẫn còn hở, và ghi thẳng ra thay vì đánh dấu đạt: `panic = "abort"` nghĩa là một lần
/// thoát cứng **không** đi qua đây. Cùng món nợ đã ghi cho [`close_global_store`].
fn close_dict_layers(handle: &tauri::AppHandle) {
    use tauri::Manager as _;

    if let Some(layers) = handle.try_state::<crate::core::dict::DictLayers>() {
        layers.close();
    }
}

/// Đăng ký state cho kho **thứ hai** — Tác phẩm đang mở (Story 1.15, Task 7).
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO ĐÂY LÀ MỘT KHO **THỨ HAI**, KHÔNG PHẢI MỘT NHÁNH CỦA KHO TOÀN CỤC
/// ─────────────────────────────────────────────────────────────────────────────
/// `global.db` mở **một lần** ở `setup()` và sống suốt vòng đời tiến trình
/// ([`open_global_store`]). `.atproj/project.db` mở/đóng theo thao tác của người dùng —
/// **N** Tác phẩm có thể mở rồi đóng trong một phiên, không phải một lần lúc khởi động.
/// ⇒ state ở đây là `Mutex<Option<OpenWork>>` (rỗng lúc khởi động), không phải
/// `OpenWork` trần — mọi `#[tauri::command]` sau này lấy nó qua `try_state`, cùng khuôn
/// [`crate::commands::config`].
///
/// ⚠️ **Hệ quả đã biết, ghi ra thay vì giấu** (`deferred-work.md`): mở một kho thứ hai
/// nghĩa là **luồng checkpoint thứ hai + pool đọc thứ hai** (4 kết nối nữa) mỗi khi một
/// Tác phẩm mở — sáu số `Tuning` vẫn TẠM (chủ: Story 2.4), chưa cái nào được đo với hai
/// kho cùng chạy song song. Và mục `Checkpointer::shutdown()` của `deferred-work.md`
/// (treo lửng lúc thoát) đổi từ "vô hại" sang "rủi ro thật" đúng từ story này: đây là
/// story ĐẦU TIÊN khởi động lại một kho (mở Tác phẩm khác) mà không thoát tiến trình.
fn open_work_slot(app: &tauri::App) {
    use tauri::Manager as _;
    app.manage(crate::commands::project::OpenWorkState::new(None));
    app.manage(crate::core::update::PendingUpdate::default());
    app.manage(crate::commands::project::ImportScanGeneration::default());
    app.manage(crate::commands::project::ImageDownloadGeneration::default());
    app.manage(crate::commands::project::ImportEstimateGeneration::default());
    // Story 3.10b (AD-48) -- lo nhap Glossary dang TREO giua nhip mot va nhip hai. Quan ly
    // canh OpenWorkState vi lo dang treo o tang Work phai chet cung Tac pham dang mo no --
    // xem close_open_work.
    app.manage(crate::commands::glossary::PendingImportState::new(None));
    app.manage(crate::commands::tm::PendingTmxImportState::new(None));
    app.manage(crate::commands::export::PendingReviewerImportState::new(
        None,
    ));
    // Story 4.5 (AD-48) -- lo nhap bo prompt dang TREO giua nhip mot va nhip hai. Quan ly
    // canh OpenWorkState cung ly do PendingImportState cua Glossary ngay tren -- nua Tac
    // pham cua lo (neu co) phai chet cung Tac pham dang mo no, xem close_open_work.
    app.manage(crate::commands::promptset::PendingPromptImportState::new(
        None,
    ));
    // Story 4.7 (FR71, AD-14) -- ban ghi prompt DA LAP RAP DUY NHAT cua PHIEN, khong theo
    // Tac pham dang mo (Decision 2 + Boundaries spec 4.7: "no new table -- per-session
    // managed state only"). Cung hinh dang Mutex<Option<T>> tran voi OpenWorkState/
    // PendingPromptImportState ngay tren. Don o close_open_work khi doi Tac pham -- xem
    // doc-comment o do vi sao (segment_id/chapter_id la khoa hang cua MOT project.db, hai
    // Tac phan khac nhau co the trung so ngau nhien).
    app.manage(crate::commands::aiprompt::LastAssembledPromptState::new(
        None,
    ));
    // Story 4.8, Phase 2 (AD-22) -- bo dem the he dung cho HUY giua chung mot luot dich AI
    // dang chay, dung hinh dang ImportScanGeneration o tren (Arc<AtomicU64>, `.manage` MOT
    // LAN cho ca PHIEN, khong theo Tac pham dang mo -- mot luot dich con dang chay khi nguoi
    // dung dong Tac pham van phai huy duoc sach, khong phai mot rang buoc voi OpenWorkState).
    app.manage(crate::commands::aiprompt::AiCallRecordsState::default());
    app.manage(crate::commands::aitranslate::AiTranslateGeneration::default());
    app.manage(crate::commands::aitranslate::ConnectionCheckGeneration::default());
    app.manage(crate::commands::aitranslate::QuickConnectionCheckGeneration::default());
    app.manage(crate::commands::aitranslate::ModelListGeneration::default());
    app.manage(crate::commands::aitranslate::QuickModelListGeneration::default());
    app.manage(crate::commands::aitranslate::QuickTranslateGeneration::default());
    app.manage(crate::commands::proofread::ProofreadGeneration::default());
    app.manage(crate::commands::convention::ConventionMatcherState::default());
    // Plan of a convention import between preview and confirm; a Work-tier plan dies with the Work
    // it was classified against (close_open_work, replace_open_work).
    app.manage(crate::commands::convention::ConventionPendingImportState::new(None));
    // Story 6.3 (FR126) -- nguon dang cho cua man xem truoc bang ma (Task list spec 6.3:
    // "byte cua nguon doc DUNG MOT LAN"). Cung khuon PendingImportState ngay tren; khong
    // rang buoc nao voi OpenWork (mot luot xem truoc chua tung tao Tac pham nao).
    app.manage(crate::commands::project::PendingImportSourceState::new(
        None,
    ));
    // Story 6.7 (FR122) -- trang thai tung muc cua danh sach URL dang nhap, song CANH
    // PendingImportSourceState (Task list spec 6.7: "trang thai tung muc song canh
    // PendingImportSource trong bo nho"). Dong bo hai o nay la viec cua
    // commands::project::sync_pending_from_url_items, khong phai mot rang buoc lap o day.
    app.manage(crate::commands::project::UrlImportItemsState::new(None));
    // Story 6.8 (NFR19, AD-41) -- nhat ky domain THO cua CA PHIEN CHAY ung dung, khong theo
    // Tac pham dang mo (§Always spec 6.8: "song theo phien chay ung dung"). `&tauri::App`
    // chi co o `setup` -- day la nguyen nhan dung phia doi tuong luc chay ket luan ra dung
    // pham vi la PHIEN CHAY, khong phai mot cau chon tuy y. `.manage` DUNG MOT LAN o day,
    // khong o dau khac trong toan crate.
    app.manage(crate::core::webimport::DomainLogState::new(Vec::new()));
    // Story 6.9 (FR123) -- trang thai giu/loai khoi tang 2 nguoi dung dat bang tay, song CANH
    // UrlImportItemsState (chi co nghia khi mot lot xem truoc URL dang mo). Vec RONG la trang
    // thai "chua ai sua gi" -- khong can mot Option boc ngoai, xem doc-comment
    // Tier2BlockOverridesState.
    app.manage(crate::commands::project::Tier2BlockOverridesState::new(
        Vec::new(),
    ));
    // Story 6.15 (FR128/AD-43) -- xuat xu NGUOI DUNG go de theo Chuong, song CANH
    // Tier2BlockOverridesState -- cung ly do Vec RONG la trang thai "chua ai sua gi".
    app.manage(crate::commands::project::ChapterOriginOverridesState::new(
        Vec::new(),
    ));
    app.manage(crate::commands::project::AppendInProgressState::new(
        std::collections::HashSet::new(),
    ));
}

/// Mở `$APPDATA/library-index.db` và đưa nó vào state — **Story 5.2**, cùng khuôn
/// [`open_global_store`].
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 CHỈ HAI DÒNG CHẠM `Indexer`/`app.manage` — MỌI THỨ KHÁC LÀ HẠ TẦNG ĐÃ CÓ
/// ─────────────────────────────────────────────────────────────────────────────
/// `crate::core::library::indexer::Indexer::open(...)` (nhánh không-di-trú của AD-8) rồi
/// `app.manage(indexer)` — đúng khuôn `Ok(store) => { app.manage(store); }` của
/// [`open_global_store`]. `lib.rs` không tự dựng `StoreSpec::library_index` hay gọi
/// `StoreKind::LibraryIndex` ở đâu khác — cổng ranh giới của `tests/library_index_boundary.rs`
/// chỉ miễn trừ `core/library/indexer.rs` (chỗ gọi) và điểm khai `core/store/mod.rs`.
///
/// 🔵 **CẬP NHẬT (vòng rà ba lớp, P3)** — đoạn này từng tránh đánh vần đủ hai định danh trên
/// để giữ một ca test xanh (`the_forbidden_needles_appear_in_exactly_the_two_exempt_files_and_nowhere_else`
/// từng quét TOÀN VĂN không lọc comment, nên một dòng doc-comment nhắc `StoreKind::LibraryIndex`
/// ở đây sẽ bị đếm là "tệp thứ ba"). Đó là uốn tài liệu sản phẩm để giữ test xanh — đúng thứ
/// luật (a) của kho cấm. Ca test đó nay dùng LẠI đúng vị từ đã lọc comment mà cổng chính
/// (Phần 2) dùng, nên đoạn này được viết lại cho nói thẳng.
///
/// Mở trượt ⇒ ghi chẩn đoán rồi ĐI TIẾP, không chặn khởi động — cùng lý do
/// [`open_global_store`]: một chỉ mục hỏng vẫn để `.atproj` trên đĩa nguyên vẹn (AD-8, "xoá
/// chỉ mục là thao tác an toàn" áp cả chiều "chỉ mục không mở được").
///
/// ─────────────────────────────────────────────────────────────────────────────
/// LƯỢT `rebuild` ĐẦU TIÊN CHẠY NGAY Ở ĐÂY — vì sao không đợi một lệnh IPC
/// ─────────────────────────────────────────────────────────────────────────────
/// §Manual checks của story 5.2: *"xoá `library-index.db` bằng tay, mở lại ứng dụng: chỉ mục
/// dựng lại"* — chỗ DUY NHẤT tự động dựng lại chỉ mục sau khi tệp bị xoá là lúc khởi động; nay
/// Story 5.3 CỘNG THÊM một lệnh IPC "quét lại" (`commands::library::wire::library_rescan`), nên
/// đây không còn là đường DUY NHẤT gọi `rebuild`, chỉ là đường ĐẦU TIÊN mỗi phiên.
/// `resolve_library_root` tự xử lý cả móc e2e (AD-45), nên nhánh debug/release không rẽ ở đây.
fn open_library_index(
    dir: &std::path::Path,
    global: Option<&crate::core::store::Store>,
    library_root_override: Option<std::path::PathBuf>,
    documents: Option<&std::path::Path>,
) -> Option<crate::core::library::indexer::Indexer> {
    if let Err(err) = std::fs::create_dir_all(dir) {
        eprintln!(
            "store[library-index] cannot create {}: {err}",
            dir.display()
        );
        return None;
    }

    match crate::core::library::indexer::Indexer::open(dir.join(LIBRARY_INDEX_DB_FILE)) {
        Ok(indexer) => {
            // 🔴 `resolve_library_root_at` cùng thứ tự ưu tiên với `resolve_library_root`:
            // lượt quét lúc khởi động phải nhìn CÙNG một thư mục gốc mà người dùng bấm "quét
            // lại" sẽ nhìn sau đó.
            match crate::commands::project::resolve_library_root_at(
                library_root_override,
                global,
                documents,
            ) {
                // Phan quyet Ice #1 (2026-08-27) -- co mo coi song o `library_orphan`
                // (global.db), nen `rebuild` can cung `global` vua fetch o tren.
                Ok(root) => match indexer.rebuild(&root, global) {
                    // Vòng rà ba lớp, P7 — `RebuildOutcome` không còn bị vứt: xung đột
                    // `work_id`/entry bị bỏ qua phải có ÍT NHẤT một dòng chẩn đoán.
                    Ok(outcome) => outcome.log_if_notable("startup"),
                    Err(err) => {
                        eprintln!("store[library-index] initial rebuild failed: {err}");
                    }
                },
                Err(err) => {
                    // `IpcError` không mang `Display` (AD-21: nó chở dữ liệu máy đọc, không
                    // một câu) — `{err:?}` là chẩn đoán, không phải văn bản hiển thị.
                    eprintln!("store[library-index] cannot resolve the library root: {err:?}");
                }
            }
            Some(indexer)
        }
        Err(err) => {
            eprintln!("store[library-index] open failed, running without an index: {err}");
            None
        }
    }
}

/// `RunEvent::Exit` ⇒ đóng Tác phẩm đang mở (nếu có), cùng khuôn [`close_global_store`].
///
/// ⚠️ Trên Windows một tệp `project.db` còn mở là một `remove_dir_all` thất bại (NFR14) —
/// đúng lớp lỗi mà [`close_global_store`] đã học, áp y hệt cho kho thứ hai.
///
/// Vẫn còn hở, và ghi thẳng ra thay vì đánh dấu đạt: `panic = "abort"` nghĩa là một lần
/// thoát cứng **không** đi qua đây — cùng món nợ đã ghi cho [`close_global_store`].
fn close_open_work(handle: &tauri::AppHandle) {
    use tauri::Manager as _;

    crate::commands::project::clear_per_work_state(handle);
    if let Some(records) = handle.try_state::<crate::commands::aiprompt::AiCallRecordsState>() {
        crate::commands::aiprompt::clear_call_records_on_work_close(&records);
    }

    if let Some(state) = handle.try_state::<crate::commands::project::OpenWorkState>() {
        let mut guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(open) = guard.take() {
            // Runs only on RunEvent::Exit, so this forbid (which has no inverse) never meets
            // a reopen of the same Work; replace_open_work does not forbid on a switch.
            use tauri::Manager as _;
            let assets_dir = open.dir.join("assets");
            if let Err(err) = handle
                .asset_protocol_scope()
                .forbid_directory(&assets_dir, true)
            {
                eprintln!(
                    "project[scope] khong thu hoi duoc asset_protocol_scope cho {}: {err}",
                    assets_dir.display()
                );
            }
            open.store.close();
        }
    }
}

fn open_quick_translation(
    dir: &std::path::Path,
) -> Option<crate::core::quick_translation::QuickTranslationStore> {
    if let Err(err) = std::fs::create_dir_all(dir) {
        eprintln!(
            "store[quick-translation] cannot create {}: {err}",
            dir.display()
        );
        return None;
    }
    match crate::core::quick_translation::QuickTranslationStore::open(
        dir.join(QUICK_TRANSLATION_DB_FILE),
    ) {
        Ok(store) => Some(store),
        Err(err) => {
            eprintln!("store[quick-translation] open failed, quick translation reports it: {err}");
            None
        }
    }
}

fn close_quick_translation(handle: &tauri::AppHandle) {
    use tauri::Manager as _;

    if let Some(store) = handle.try_state::<crate::core::quick_translation::QuickTranslationStore>()
    {
        store.close();
    }
}

/// `RunEvent::Exit` ⇒ đóng `library-index.db` — Story 5.2, cùng khuôn [`close_global_store`].
fn close_library_index(handle: &tauri::AppHandle) {
    use tauri::Manager as _;

    if let Some(indexer) = handle.try_state::<crate::core::library::indexer::Indexer>() {
        indexer.close();
    }
}

/// Nối `WindowEvent::DragDrop` gốc tới một event JS — Story 1.15, Quyết định #1(b).
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO ĐÂY LÀ ĐƯỜNG DUY NHẤT, VÀ VÌ SAO NÓ CẦN **ĐÚNG 0** PERMISSION MỚI
/// ─────────────────────────────────────────────────────────────────────────────
/// `WebviewWindow::on_window_event` đăng ký một callback THẲNG trên dispatcher runtime —
/// hoàn toàn KHÔNG đi qua hệ thống invoke/ACL/capabilities (đó không phải một
/// `#[tauri::command]`). Mũi thăm dò của Task 0 (đọc mã nguồn `tauri-runtime-2.11.3` và
/// `tauri-2.11.5` đã ghim, xem story `1-15…md` §Debug Log References) xác nhận: nhận
/// `WindowEvent::DragDrop` ở đây cần 0 permission — không phải "ba permission hiện có có
/// đủ không", câu hỏi đó không áp dụng cho đường này.
///
/// `app.emit(...)` **CÓ** đi qua hệ thống event, và đó là chỗ `core:event:default` (đã
/// cấp từ Story 1.2) thật sự cần — để JS *nghe* được, không phải để Rust *nhận* được.
///
/// Rust chỉ chuyển tiếp **đường dẫn**, **không đọc nội dung tệp** — AD-1/AD-16 đòi mọi
/// nội dung ngoài do Rust phân tích; phía JS gọi lại `create_work_from_file` với đường
/// dẫn này, và Rust đọc tệp ở đó (`core::segment::import::import_file`), không phải ở
/// đây.
fn wire_drag_drop(app: &tauri::App) {
    use tauri::Emitter as _;
    use tauri::Manager as _;

    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        eprintln!("drag-drop: main window not found, drag-drop import disabled");
        return;
    };

    let handle = app.handle().clone();
    window.on_window_event(move |event| {
        let tauri::WindowEvent::DragDrop(drag) = event else {
            return;
        };

        // ⚠️ `DragDropEvent` là `#[non_exhaustive]` — nhánh `_` bắt buộc, và nó cũng là
        // chỗ `Over` rơi vào: `Over` bắn liên tục theo từng chuyển động chuột, forward nó
        // qua IPC là một trận lụt event không ai dùng tới (`Enter` đã đủ để bật cờ).
        let result = match drag {
            tauri::DragDropEvent::Drop { paths, .. } => {
                let payload: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
                handle.emit(DRAG_DROP_EVENT, payload)
            }
            tauri::DragDropEvent::Enter { paths, .. } => handle.emit(DRAG_ENTER_EVENT, paths.len()),
            tauri::DragDropEvent::Leave => handle.emit(DRAG_LEAVE_EVENT, ()),
            _ => return,
        };

        if let Err(err) = result {
            eprintln!("drag-drop: emit failed: {err}");
        }
    });
}

/// Nối `WindowEvent::CloseRequested` tới một lượt flush ở webview — Story 2.3, **AD-35 vế (e)**.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 LỖ ĐÃ ĐO: TRƯỚC STORY NÀY, KHÔNG HOOK NÀO Ở WEBVIEW CHẠY TRƯỚC `RunEvent::Exit`
/// ─────────────────────────────────────────────────────────────────────────────
/// Đường thoát cũ: `app.run(|_, RunEvent::Exit| { close_global_store · close_dict_layers ·
/// close_open_work })`, và [`close_open_work`] `take()` `OpenWork` rồi `store.close()`. Một
/// `beforeunload` ở webview **không được nối**, và `WindowEvent::CloseRequested` **không được
/// nghe** *(chỉ `DragDrop`)*. ⇒ vế (e) của AD-35 là một **lỗ thật**, không một dòng chữ.
///
/// **Vì sao đường này chứ không một `beforeunload` gọi `invoke`** (Quyết định #4, Ice ký):
/// `invoke()` là **bất đồng bộ** và `RunEvent::Exit` **không chờ** ai. Một lượt flush phát ở
/// `beforeunload` có thể vẫn đang bay khi `store.close()` chạy — tức đúng lớp *"trông như đã
/// lưu"*. Đường dưới đây **chặn lượt đóng**, rồi mới cho nó đi tiếp.
///
/// ⚠️ Hạ tầng đã có nguyên vẹn và nó cần **ĐÚNG 0** permission ACL mới:
/// `WebviewWindow::on_window_event` đăng ký callback **thẳng** trên dispatcher runtime, hoàn
/// toàn không đi qua hệ thống invoke/ACL/capabilities. [`wire_drag_drop`] là tiền lệ, và
/// `tests/config_invariants.rs` khoá `capabilities/main.json` ở đúng năm quyền — **đừng nới**.
/// `app.emit(...)` thì **có** đi qua hệ thống event, và đó là chỗ `core:event:default` (cấp từ
/// Story 1.2) đã đủ.
///
/// ⚠️ **`destroy()` chứ không `close()`.** `close()` phát lại `CloseRequested`, tức lượt chặn
/// dưới đây tự bắt chính nó và ứng dụng không bao giờ đóng. `destroy()` đi thẳng.
///
/// 🔴 **MÓN NỢ KẾ THỪA, không đóng ở story này:** `panic = "abort"` nghĩa là một lần thoát
/// **cứng** không đi qua đây — cùng món nợ đã ghi cho [`close_global_store`] và
/// [`close_open_work`]. Đường này phủ lượt đóng **bình thường**, và đó là thao tác người dùng
/// chắc chắn nhất trong danh sách của AC3.
fn wire_exit_flush(app: &tauri::App) {
    use tauri::Emitter as _;
    use tauri::Manager as _;

    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        eprintln!("exit-flush: main window not found, flush-on-exit disabled");
        return;
    };

    let handle = app.handle().clone();
    let flush_window = window.clone();
    window.on_window_event(move |event| {
        let tauri::WindowEvent::CloseRequested { api, .. } = event else {
            return;
        };

        let Some(state) = handle.try_state::<ExitFlush>() else {
            // Khong quan ly duoc trang thai ⇒ KHONG chan luot dong. Mot loi cau hinh
            // `setup()` khong duoc bien thanh mot cua so khong dong duoc.
            eprintln!("exit-flush: ExitFlush state missing, closing without a flush");
            return;
        };

        // 🔴 Da xong bat tay (webview tra loi, hoac tran het) ⇒ di tiep. `destroy()` khong
        // phat lai `CloseRequested`, nhung mot lenh dong thu hai tu he dieu hanh (bam nut hai
        // lan) thi co — va chan no lan nua la bat dau mot vong cho thu hai.
        if *state
            .ready
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            return;
        }

        // 🔴 Bat tay DANG chay ⇒ van CHAN, nhung khong mo mot cai thu hai. Code review
        // 2026-08-13.
        //
        // ⚠️ `return` o day KHONG duoc bo `prevent_close()` di. Luot dong thu hai ma di thang
        // la cua so bien mat NGAY, trong khi lo ghi cua luot thu nhat con dang bay — dung
        // dieu ma ca duong nay ton tai de chan. Luong cho cua luot dau van la cho DUY NHAT
        // quyet dinh thoi diem dong, va no se `destroy()` khi webview tra loi hoac het tran.
        if state.armed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            api.prevent_close();
            return;
        }

        api.prevent_close();

        if let Err(err) = handle.emit(EXIT_FLUSH_EVENT, ()) {
            // Khong phat duoc event ⇒ webview khong bao gio tra loi ⇒ dung cho, dong ngay.
            // Cho het tran o day la bat nguoi dung nhin mot cua so treo khong ly do.
            eprintln!("exit-flush: emit failed ({err}) — closing without a flush");
            state.release();
            let _ = flush_window.destroy();
            return;
        }

        // Cho o mot LUONG RIENG: callback nay chay tren luong su kien cua cua so, va chan no
        // la chan chinh cai duong ma `release()` phai di qua de danh thuc ta.
        let waiter = handle.clone();
        let closing = flush_window.clone();
        std::thread::spawn(move || {
            let Some(state) = waiter.try_state::<ExitFlush>() else {
                let _ = closing.destroy();
                return;
            };
            if !state.wait(EXIT_FLUSH_BUDGET) {
                eprintln!(
                    "exit-flush: webview did not confirm within {} ms — closing anyway",
                    EXIT_FLUSH_BUDGET.as_millis()
                );
                // Dat co TRUOC khi `destroy()`: mot lenh dong thu hai phai di tiep, khong
                // mo mot vong cho thu hai.
                state.release();
            }
            let _ = closing.destroy();
        });
    });
}

/// Nghe kết quả Kiểm 3 từ webview, in ra stdout, rồi thoát với mã tương ứng.
///
/// Chỉ nối khi `AURA_SCOPE_SELFTEST=1`, và chỉ tồn tại trong bản debug.
#[cfg(debug_assertions)]
fn wire_scope_selftest(handle: &tauri::AppHandle) {
    use tauri::{Listener as _, Manager as _};

    let app = handle.clone();
    handle.listen(SCOPE_SELFTEST_EVENT, move |event| {
        let payload = event.payload();

        // Đọc verdict từ JSON đã parse, KHÔNG so chuỗi con trên payload thô: một
        // `detail` chứa đúng chuỗi đó, hay một serializer chèn khoảng trắng
        // (`{"verdict": "PASS"}`), là đủ để mã thoát nói ngược lại dòng in ra.
        let parsed = serde_json::from_str::<serde_json::Value>(payload).ok();

        let text = parsed
            .as_ref()
            .and_then(|v| v.get("text").and_then(|t| t.as_str()).map(str::to_owned))
            .unwrap_or_else(|| payload.to_owned());

        // Không parse được ⇒ FAIL. Một payload không đọc được không bao giờ là "đạt".
        let verdict_is_pass = parsed
            .as_ref()
            .and_then(|v| v.get("verdict").and_then(|t| t.as_str()))
            .map(|v| v == "PASS")
            .unwrap_or(false);

        println!("{text}");

        let code = if verdict_is_pass { 0 } else { 1 };
        for (_, window) in app.webview_windows() {
            let _ = window.close();
        }
        app.exit(code);
    });
}

/// Webview đã flush xong bản dịch chưa lưu ⇒ cho cửa sổ đóng. Story 2.3, **AD-35 vế (e)**.
///
/// Nửa thứ hai của cái bắt tay mà [`wire_exit_flush`] mở. Nó **không** tự đóng cửa sổ: lượt
/// `destroy()` sống ở luồng chờ, để đúng một chỗ quyết định thời điểm đóng dù đường nào tới
/// trước — webview trả lời, hay trần [`EXIT_FLUSH_BUDGET`] hết.
///
/// ⚠️ **Không** thêm mục ACL vào `capabilities/main.json`. Trong Tauri v2, command do **chính
/// ứng dụng** khai không cần quyền — ACL canh command của **plugin**. `tests/config_invariants.rs`
/// khoá tệp đó ở đúng năm quyền.
///
/// ⚠️ `try_state`, không `state()` — cùng lý do mọi vỏ `wire` khác: state có thể chưa từng được
/// `app.manage` (lỗi cấu hình `setup()`), và `panic = "abort"` giết cả tiến trình nếu ta thẳng
/// tay `.unwrap()`. Một lượt gọi vào chỗ trống là một no-op, không một lần sập.
#[tauri::command]
fn confirm_exit_flush(app: tauri::AppHandle) {
    use tauri::Manager as _;

    if let Some(state) = app.try_state::<ExitFlush>() {
        state.release();
    }
}

// ═════════════════════════════════════════════════════════════════════════════════
// 🔴 LƯỚI CHO CÁI BẮT TAY LÚC THOÁT — Story 2.3 · AC17 · code review 2026-08-13
// ═════════════════════════════════════════════════════════════════════════════════
//
// Vì sao `#[cfg(test)]` trong nguồn chứ không một tệp ở `tests/`: `ExitFlush::wait` và trường
// `armed` đều **riêng tư**, và mở chúng ra `pub` chỉ để một test integration với tới được là
// nới bề mặt công khai vì một lý do không phải sản phẩm. Tiền lệ đã có: `core/dict/mod.rs` và
// `commands/project/mod.rs`.
//
// 🔴 Vì sao lưới này tồn tại: trước lượt review, cơ chế đồng thời **mới và phức tạp nhất** của
// story — một `Condvar` bắt tay qua biên IPC — được nghiệm thu bằng **doc-comment**. Cả hai
// khuyết tật mà review tìm ra *(lượt `CloseRequested` thứ hai đẻ luồng chờ thứ hai; `release()`
// sớm đánh thức nhầm)* đều là thứ một lưới máy bắt được, và không lưới nào có mặt.
#[cfg(test)]
mod exit_flush_tests {
    use super::ExitFlush;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    /// Webview trả lời **trước** khi ai kịp chờ ⇒ lượt chờ không được ngủ một mili-giây nào.
    ///
    /// Đây là ca thường nhất của đường thoát: tập chờ rỗng, `flushEditorNow()` trả `clean`
    /// ngay, và `confirm_exit_flush` chạy trước khi luồng chờ kịp vào `wait`.
    #[test]
    fn a_release_that_lands_first_is_not_lost() {
        let flush = ExitFlush::default();
        flush.release();

        let began = Instant::now();
        assert!(
            flush.wait(Duration::from_secs(5)),
            "`wait` bao het tran trong khi `release()` da chay TRUOC no ⇒ co `ready` dang bi \
             bo qua, va moi luot dong cua so se ngoi het 1 200 ms khong ly do"
        );
        assert!(
            began.elapsed() < Duration::from_secs(1),
            "`wait` ngu {:?} du co da bat san ⇒ no dang cho mot luot `notify` se khong bao \
             gio toi, tuc mot cuoc dua thuc-mat (lost wakeup)",
            began.elapsed()
        );
    }

    /// Không ai trả lời ⇒ hết trần, và hàm trả `false` để chỗ gọi biết mà **ghi chẩn đoán**.
    ///
    /// ⚠️ Trần thật là 1 200 ms; ca này lái bằng một số nhỏ — cùng luật *"tham số hoá, đừng
    /// `sleep`"* mà `Tuning` thu nhỏ đã đặt cho tầng kho.
    #[test]
    fn a_silent_webview_hits_the_budget_instead_of_hanging() {
        let flush = ExitFlush::default();

        let began = Instant::now();
        let confirmed = flush.wait(Duration::from_millis(60));

        assert!(
            !confirmed,
            "`wait` bao DA DUOC XAC NHAN trong khi khong ai goi `release()`. Mot webview treo \
             se duoc doc thanh 'da flush xong', va cua so dong khi chu chua cham WAL"
        );
        assert!(
            began.elapsed() >= Duration::from_millis(60),
            "`wait` ve sau {:?}, ngan hon tran da cho ⇒ tran khong duoc ton trong, tuc luot \
             flush luc thoat bi cat ngan",
            began.elapsed()
        );
    }

    /// Lượt trả lời tới từ **một luồng khác** — đúng hình dạng thật: `confirm_exit_flush` chạy
    /// trên luồng lệnh của Tauri, còn `wait` sống trên luồng mà `wire_exit_flush` đẻ ra.
    #[test]
    fn a_release_from_another_thread_wakes_the_waiter_early() {
        let flush = Arc::new(ExitFlush::default());
        let confirmer = Arc::clone(&flush);

        let handle = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            confirmer.release();
        });

        let began = Instant::now();
        let confirmed = flush.wait(Duration::from_secs(5));
        let waited = began.elapsed();
        handle.join().expect("luong xac nhan panic");

        assert!(
            confirmed,
            "`wait` khong thay luot `release()` tu luong khac"
        );
        assert!(
            waited < Duration::from_secs(1),
            "`wait` ngoi het {:?} du da duoc danh thuc sau ~40 ms ⇒ `Condvar` khong danh thuc \
             duoc, va nguoi dung nhin mot cua so chua dong suot tran 1 200 ms",
            waited
        );
    }

    /// 🔴 Ca của code review 2026-08-13 — **cái bắt tay chỉ được mở ĐÚNG MỘT LẦN**.
    ///
    /// Đường hỏng mà nó đóng: `ready` chỉ bật *sau* khi webview trả lời, nên một lệnh đóng thứ
    /// hai tới trước mốc đó thấy `ready == false` và đi trọn nhánh mở bắt tay lần nữa —
    /// `emit` lần hai *(webview chạy listener hai lượt)* cộng một **luồng chờ thứ hai**. Lượt
    /// thứ hai của webview về đích trước ⇒ `release()` đánh thức **cả hai** ⇒ `destroy()` khi
    /// lô ghi gốc còn đang bay.
    ///
    /// ⚠️ Ca này khẳng định **giao thức**, không khẳng định `AtomicBool::swap` chạy đúng: thứ
    /// đáng khoá là *"lượt đầu tiên giành được quyền, mọi lượt sau thì không"*, vì đó là mệnh
    /// đề mà `wire_exit_flush` đứng lên.
    #[test]
    fn only_the_first_close_request_arms_the_handshake() {
        let flush = ExitFlush::default();

        assert!(
            !flush.armed.swap(true, Ordering::SeqCst),
            "luot dong DAU TIEN khong gianh duoc quyen mo bat tay ⇒ khong luot flush nao se chay"
        );
        assert!(
            flush.armed.swap(true, Ordering::SeqCst),
            "luot dong THU HAI cung gianh duoc quyen ⇒ `emit` lan hai va mot luong cho thu hai. \
             Day la dung khuyet tat ma code review 2026-08-13 tim ra"
        );
        assert!(
            flush.armed.swap(true, Ordering::SeqCst),
            "luot dong thu BA phai cho ra cung phan quyet voi luot thu hai"
        );

        // Và cờ `armed` KHÔNG được kéo theo `ready`: chúng trả lời hai câu hỏi khác nhau —
        // *"đã mở bắt tay chưa"* và *"đã xong bắt tay chưa"*. Trộn hai cái là dựng lại đúng
        // lỗ vừa vá.
        assert!(
            !*flush
                .ready
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            "`armed` bat da keo `ready` bat theo ⇒ luot dong ke tiep se di thang qua ca hai chot"
        );
    }
}
