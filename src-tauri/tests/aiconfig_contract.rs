//! Hành vi hai tầng của cấu hình nhà cung cấp AI — Story 4.2, FR68, `core/scope/kinds.rs:175`
//! — I/O & Edge-Case Matrix ở tầng LỆNH (`commands::aiconfig`).
//!
//! ⚠️ Tệp riêng có chủ ý, đúng khuôn `cleanup_contract.rs`/`glossary_contract.rs`.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! BỐN LUẬT CỦA TỆP NÀY — thừa kế nguyên vẹn từ `cleanup_contract.rs`/`project_contract.rs`
//! ─────────────────────────────────────────────────────────────────────────────
//! 1. **Mỗi ca một thư mục tạm riêng** (pid + `AtomicU64`).
//! 2. **Drop `Store`/`OpenWork` TRƯỚC khi xoá thư mục** — Windows từ chối xoá tệp đang mở.
//! 3. Không `sleep` dài.
//! 4. Không ca nào treo khi nó trượt.

#[path = "support/key_provider.rs"]
mod key_provider_support;
use key_provider_support::bind_main_key;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};

use keyring_core::api::{CredentialApi, CredentialStoreApi};

use thoixao_lib::commands::aiconfig::{
    AiConfigFieldValue, AiConfigTierWire, AiNotReadyReason, ai_config_clear_field,
    ai_config_clear_override, ai_config_delete_key, ai_config_get, ai_config_save_field,
    ai_config_save_fields, ai_config_save_key,
};
use thoixao_lib::commands::project::{OpenWork, create_work};
use thoixao_lib::core::aiconfig::{AiConfigField, AiConfigTier, validate_field};
use thoixao_lib::core::i18n::MessageKey;
use thoixao_lib::core::scope::{ScopeResolver, WorkScope};
use thoixao_lib::core::segment::pipeline::{ChapterInput, PipelineShape};
use thoixao_lib::core::store::{Store, StoreSpec};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

// ═════════════════════════════════════════════════════════════════════════════════
// Story 4.3 — mock-store keychain: cài MỘT LẦN cho cả nhị phân, TRƯỚC LƯỢT CHẠM ĐẦU
// TIÊN (không chỉ trước lượt `set` đầu tiên) — xem dòng đỏ ở Phase 3,
// `4-3-phases-2026-09-17.md`, và Design Notes của `spec-4-3-api-key-trong-keychain.md`.
// ═════════════════════════════════════════════════════════════════════════════════

/// Chép NGUYÊN VĂN hai hằng của `core/aiconfig/keychain.rs` — module đó chỉ khai
/// `KEYCHAIN_SERVICE`/`KEYCHAIN_ACCOUNT` `private` (không cả `pub(crate)`), và tệp test
/// này là một CRATE KHÁC nên không với tới được dù có nới lên `pub(crate)`.
///
/// ⚠️ Đây là một chuỗi TRÙNG LẶP có chủ, không phải một lỗ hổng bị bỏ sót: nếu hai bên
/// lệch nhau, ca "keychain từ chối trả lời"/"yêu cầu tầng Work bị chặn TRƯỚC khi chạm
/// keychain" bên dưới tự lộ — chúng sẽ bơm lỗi vào một entry mock KHÁC entry mà mã sản
/// phẩm mở, nên một khẳng định "phải thấy `keychain_unavailable`" sẽ ĐỎ (không quan sát
/// được lỗi đã bơm) thay vì lặng lẽ không kiểm gì cả.
const KEYCHAIN_SERVICE: &str = "com.ztavi.thoixao";
const LEGACY_KEYCHAIN_SERVICE: &str = "com.auratranslate.desktop";
const KEYCHAIN_ACCOUNT: &str = "ai_provider_api_key";

static FAIL_NEXT_SET: AtomicBool = AtomicBool::new(false);
static FAIL_NEXT_DELETE: AtomicBool = AtomicBool::new(false);

/// The mock keychain store is process-global with one fixed account. `ai_config_get` probes
/// the keychain on every call and that probe consumes a pending one-shot error, so every case
/// that calls it, or touches, asserts on or injects into the key, must hold this lock.
static KEYCHAIN_KEY_TEST_LOCK: Mutex<()> = Mutex::new(());

static SECRET_READS: AtomicUsize = AtomicUsize::new(0);
static SEARCHES: AtomicUsize = AtomicUsize::new(0);
static INNER_MOCK: OnceLock<Arc<keyring_core::mock::Store>> = OnceLock::new();

/// Wraps a mock credential and counts `get_secret` calls.
/// `as_any` returns the inner mock so `set_error` can still downcast.
#[derive(Debug)]
struct CountingCred(keyring_core::Entry);

impl CredentialApi for CountingCred {
    fn set_secret(&self, secret: &[u8]) -> keyring_core::Result<()> {
        if FAIL_NEXT_SET.swap(false, Ordering::SeqCst) {
            return Err(keyring_core::Error::Invalid(
                "mock".into(),
                "set refused".into(),
            ));
        }
        self.0.set_secret(secret)
    }
    fn get_secret(&self) -> keyring_core::Result<Vec<u8>> {
        SECRET_READS.fetch_add(1, Ordering::SeqCst);
        self.0.get_secret()
    }
    fn delete_credential(&self) -> keyring_core::Result<()> {
        if FAIL_NEXT_DELETE.swap(false, Ordering::SeqCst) {
            return Err(keyring_core::Error::Invalid(
                "mock".into(),
                "delete refused".into(),
            ));
        }
        self.0.delete_credential()
    }
    fn get_credential(&self) -> keyring_core::Result<Option<Arc<keyring_core::Credential>>> {
        self.0.get_credential().map(|_| None)
    }
    fn get_specifiers(&self) -> Option<(String, String)> {
        self.0.get_specifiers()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self.0.as_any()
    }
}

fn wrap(entry: keyring_core::Entry) -> keyring_core::Entry {
    keyring_core::Entry::new_with_credential(Arc::new(CountingCred(entry)))
}

/// Wraps `mock::Store`; its `search` drops deleted credentials and surfaces injected errors,
/// as a real store would.
#[derive(Debug)]
struct SearchableMockStore(Arc<keyring_core::mock::Store>);

impl CredentialStoreApi for SearchableMockStore {
    fn vendor(&self) -> String {
        self.0.vendor()
    }
    fn id(&self) -> String {
        self.0.id()
    }
    fn build(
        &self,
        service: &str,
        user: &str,
        modifiers: Option<&HashMap<&str, &str>>,
    ) -> keyring_core::Result<keyring_core::Entry> {
        self.0.build(service, user, modifiers).map(wrap)
    }
    fn search(&self, spec: &HashMap<&str, &str>) -> keyring_core::Result<Vec<keyring_core::Entry>> {
        SEARCHES.fetch_add(1, Ordering::SeqCst);
        let mut live = Vec::new();
        for entry in self.0.search(spec)? {
            match entry.get_password() {
                Ok(_) => live.push(wrap(entry)),
                Err(keyring_core::Error::NoEntry) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(live)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Cài mock-store CHỈ MỘT LẦN cho cả nhị phân này — PHẢI chạy trước LƯỢT CHẠM keychain
/// ĐẦU TIÊN, không chỉ trước lượt `set` đầu tiên.
///
/// 🔴 Đây là một hàng rào bắt buộc, không phải một tiện nghi: `ai_config_get`
/// (`commands/aiconfig.rs:182`) tự thăm dò `keychain::configured()` trên MỌI lượt gọi —
/// kể cả mười ca Story 4.2 sẵn có ở tệp này, vốn không đụng gì tới khoá API. Nếu máy
/// chạy suite này từng lưu một khoá THẬT qua chính ứng dụng, một nhị phân test build lại
/// (bất kỳ thay đổi nào — một tệp test bị chạm, một dependency đổi, kể cả `cargo clean`)
/// đọc lại entry đó gây treo trên hộp thoại xác thực macOS — ĐO ĐƯỢC ở Phase 2
/// (`4-3-phases-2026-09-17.md`), không phải một giả thuyết.
///
/// Thứ tự BẮT BUỘC, đọc từ nguồn đã tải: `keyring::Entry::store_status()` trước, để
/// LazyLock của crate `keyring` tự khởi tạo kho THẬT của nền tảng
/// (`keyring-4.1.6/src/v1.rs:108-121` — chỉ dựng đối tượng kho, không đọc/ghi bí mật nào
/// — đo tại `apple-native-keyring-store-1.0.1/src/keychain.rs:177-180`,
/// `Store::new_internal` không gọi một API Keychain nào), RỒI MỚI
/// `keyring_core::set_default_store` đè bằng mock. Làm ngược thứ tự vô ích:
/// `keyring::Entry::new` chỉ chạy phần khởi tạo kho THẬT đúng MỘT lần (chính `LazyLock`
/// đó) và ghi đè bất cứ mock nào đã cài trước nó
/// (`keyring-core-1.0.0/src/lib.rs:65-71`, `set_default_store` ghi đè vô điều kiện).
///
/// ⚠️ **Chưa có tiền lệ "cài một lần trước mọi test trong nhị phân" ở kho này** — không
/// tệp `tests/*.rs` nào khác dùng `std::sync::Once`/`ctor` cho việc này (đã `grep`). Thứ
/// gần nhất là các hằng `AtomicU64`/`LazyLock` dùng để CẤP PHÁT thư mục tạm riêng cho
/// từng ca, không phải để CÀI ĐẶT một trạng thái toàn cục dùng chung. `std::sync::Once`
/// (thư viện chuẩn, không thêm dependency) là lựa chọn tại chỗ cho story này.
fn install_mock_keychain_store_once() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let real_store_status = keyring::Entry::store_status();
        assert!(
            real_store_status.is_ok(),
            "kho keychain THAT khoi tao that bai ({real_store_status:?}) -- moi ca sau day \
             se cham `NoDefaultStore` thay vi mock (xem canh bao trong `keychain.rs`: mot \
             NoDefaultStore lam MOI ca sau do bao xanh ma khong kiem gi ca)"
        );

        let inner = keyring_core::mock::Store::new()
            .expect("keyring_core::mock::Store::new that bai -- khong the tao kho gia lap");
        INNER_MOCK
            .set(inner.clone())
            .expect("kho mock bao ben trong chi cai mot lan");
        keyring_core::set_default_store(Arc::new(SearchableMockStore(inner)));
    });
}

/// Bơm một lỗi DÙNG MỘT LẦN vào đúng credential mock mà mã sản phẩm mở (cùng account cố
/// định) — lượt gọi SAU ĐÓ vào `keychain::set`/`delete`/`configured` (qua bất kỳ hàm
/// thuần nào của `commands::aiconfig`) nhận lỗi này, rồi lỗi tự xoá
/// (`mock::Cred::set_error` doc-comment: "the error will then be cleared"). Dùng để mô
/// phỏng hàng I/O Matrix "Keychain refuses" mà không cần khoá/quyền thật nào trên máy.
fn inject_one_shot_keychain_error() {
    // Mỗi hàm CHẠM keychain trong tệp này tự cài mock — KHÔNG dựa vào việc một helper khác
    // (`open_global`) đã chạy trước, vì thứ tự các ca trên nhiều luồng là KHÔNG xác định
    // (review 2026-09-17: ca `a_work_tier_key_request_is_refused_...` không gọi `open_global`
    // và có thể là ca ĐẦU TIÊN chạm keychain trong cả nhị phân).
    install_mock_keychain_store_once();
    let entry = keyring_core::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)
        .expect("keyring_core::Entry::new that bai -- mock store chua duoc cai");
    let mock: &keyring_core::mock::Cred = entry
        .as_any()
        .downcast_ref()
        .expect("entry khong phai keyring_core::mock::Cred -- mock chua duoc cai truoc do");
    mock.set_error(keyring_core::Error::Invalid(
        "mock".to_owned(),
        "keychain tu choi tra loi (Story 4.3, ca gia lap that bai)".to_owned(),
    ));
}

/// Đọc trực tiếp giá trị hiện có trong mock — CHỈ test mới với được (mã sản phẩm không
/// bao giờ trả giá trị qua IPC, §Always spec 4.3). Dùng để đối chứng "Overwrite" thật sự
/// THAY giá trị tại chỗ, không tạo entry thứ hai.
fn read_raw_mock_key_value() -> Result<String, keyring_core::Error> {
    // Cùng lý do `inject_one_shot_keychain_error` tự cài mock -- xem doc-comment ở đó.
    install_mock_keychain_store_once();
    keyring_core::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)
        .expect("keyring_core::Entry::new that bai -- mock store chua duoc cai")
        .get_password()
}

/// Đếm số credential mock khớp account của khoá API — luôn phải là 0 hoặc 1: mock tái
/// dùng ĐÚNG MỘT `Cred` cho một cặp (service, user) trùng nhau
/// (`keyring-core-1.0.0/src/mock.rs::Store::build`), nên đây là bằng chứng THẬT (không
/// suy diễn) cho I/O Matrix "Overwrite an existing key": "no second entry created".
fn count_mock_key_entries() -> usize {
    // Cùng lý do `inject_one_shot_keychain_error` tự cài mock -- xem doc-comment ở đó.
    install_mock_keychain_store_once();
    INNER_MOCK
        .get()
        .expect("mock chua duoc cai")
        .search(&HashMap::from([
            ("service", KEYCHAIN_SERVICE),
            ("user", KEYCHAIN_ACCOUNT),
        ]))
        .expect("mock::Store::search that bai")
        .len()
}

/// Đưa mock về "chưa cấu hình" TRƯỚC một ca — các ca chia sẻ đúng MỘT credential (xem
/// [`KEYCHAIN_KEY_TEST_LOCK`]), nên mỗi ca phải tự dọn điểm bắt đầu thay vì giả định nó
/// sạch. "Xoá khi không có gì để xoá" là thành công (I/O Matrix), nên gọi vô điều kiện
/// là an toàn.
fn reset_key_to_not_configured() {
    // Cùng lý do `inject_one_shot_keychain_error` tự cài mock -- xem doc-comment ở đó. Đây là
    // hàm ĐẦU TIÊN mọi ca hàng khoá API gọi, nên đây thực chất là điểm cài đặt chính hôm nay --
    // nhưng KHÔNG được là điểm cài đặt DUY NHẤT: ba helper kia cũng tự cài, để không ca tương
    // lai nào tái tạo lỗ này chỉ vì nó quên gọi qua `reset_key_to_not_configured` trước.
    install_mock_keychain_store_once();
    let scratch = temp_dir("reset-key");
    let global = open_global(&scratch);
    ai_config_delete_key(Some(&global), AiConfigTier::Global)
        .expect("dat lai trang thai khoa that bai");
    drop(global);
    cleanup_dir(&scratch);
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-aiconfig-{}-{}-{}",
        std::process::id(),
        tag,
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("tao {}: {e}", dir.display()));
    dir
}

fn cleanup_dir(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

fn open_global(dir: &Path) -> Store {
    // Mọi ca của tệp này (kể cả mười ca Story 4.2 sẵn có, vốn không đụng gì tới khoá API
    // nhưng vẫn chạm keychain GIÁN TIẾP qua thăm dò `ai_config_get`) mở qua đây trước —
    // nhưng đây KHÔNG phải chỗ gọi DUY NHẤT của `install_mock_keychain_store_once`: bốn
    // helper chạm keychain trực tiếp (`inject_one_shot_keychain_error`,
    // `read_raw_mock_key_value`, `count_mock_key_entries`, `reset_key_to_not_configured`)
    // cũng tự gọi nó, vì ca `a_work_tier_key_request_is_refused_...` không mở `Store` nào
    // cả và có thể là ca ĐẦU TIÊN chạm keychain trong nhị phân này.
    install_mock_keychain_store_once();
    Store::open(StoreSpec::global(dir.join("global.db"))).expect("mo global.db")
}

/// Một `OpenWork` THẬT (Tác phẩm dựng qua đúng `create_work`) — chỉ để
/// `ai_config_save_field`/`ai_config_get`/`ai_config_clear_override` có một tầng Work mà
/// định tuyến, không cần văn bản gì đặc biệt. Khuôn chép từ `cleanup_contract.rs::open_work_real`.
fn open_work_real(documents_root: &Path) -> OpenWork {
    create_work(
        documents_root,
        "Work Stub",
        "en",
        "",
        PipelineShape::Blob(ChapterInput::AlreadyText("noi dung".to_owned())),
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
    .expect("tao OpenWork that bai")
}

fn unset_value(field: AiConfigField) -> &'static str {
    if field == AiConfigField::SystemPrompt {
        thoixao_lib::core::aiconfig::DEFAULT_SYSTEM_PROMPT
    } else {
        ""
    }
}

fn field_wire(
    fields: &[thoixao_lib::commands::aiconfig::AiConfigFieldWire],
    field: AiConfigField,
) -> &thoixao_lib::commands::aiconfig::AiConfigFieldWire {
    fields
        .iter()
        .find(|f| f.field == field.as_str())
        .unwrap_or_else(|| {
            panic!(
                "thieu truong {} trong ket qua ai_config_get",
                field.as_str()
            )
        })
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 1 — không cấu hình ở đâu cả
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn no_configuration_anywhere_renders_every_field_empty_from_global() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("no-config");
    let global = open_global(&root);

    let fields = ai_config_get(Some(&global), None)
        .expect("doc ai_config that bai")
        .fields;
    assert_eq!(
        fields.len(),
        AiConfigField::ALL.len(),
        "phai tra du nam truong, ke ca truong chua cau hinh"
    );

    for field in AiConfigField::ALL {
        let wire = field_wire(&fields, *field);
        let expected = if *field == AiConfigField::SystemPrompt {
            thoixao_lib::core::aiconfig::DEFAULT_SYSTEM_PROMPT
        } else {
            ""
        };
        assert_eq!(
            wire.value,
            expected,
            "truong {} phai rong (rieng system_prompt la mac dinh cua app) khi chua ai cau hinh",
            field.as_str()
        );
        assert_eq!(
            wire.tier,
            AiConfigTierWire::Global,
            "truong chua cau hinh phai bao tier Global (trang thai nghi)"
        );
        assert_eq!(wire.shadowed, None);
    }

    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 2 — chỉ Global, không Work mở
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn global_only_every_field_resolves_from_global() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("global-only");
    let global = open_global(&root);

    for field in AiConfigField::ALL {
        let value = match field {
            AiConfigField::Provider => "anthropic",
            AiConfigField::Endpoint => "https://api.anthropic.com",
            AiConfigField::Model => "claude",
            AiConfigField::Temperature => "0.7",
            AiConfigField::MaxTokens => "2048",
            AiConfigField::SystemPrompt => "Dich sang tieng Viet.",
        };
        ai_config_save_field(Some(&global), None, AiConfigTier::Global, *field, value)
            .unwrap_or_else(|e| panic!("luu {} that bai: {e:?}", field.as_str()));
    }

    let fields = ai_config_get(Some(&global), None)
        .expect("doc ai_config that bai")
        .fields;
    for field in AiConfigField::ALL {
        let wire = field_wire(&fields, *field);
        assert_eq!(
            wire.tier,
            AiConfigTierWire::Global,
            "moi truong phai tu Global khi khong Tac pham nao mo"
        );
        assert_eq!(
            wire.shadowed, None,
            "Global la tang duoi cung, khong the che gi ca"
        );
        assert_ne!(
            wire.value,
            "",
            "truong {} da duoc luu, khong duoc rong",
            field.as_str()
        );
    }

    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 3 — Work ghi đè ĐÚNG MỘT trường (`endpoint`) — mệnh đề trung tâm của AC1
// ═════════════════════════════════════════════════════════════════════════════════

/// Một cài đặt CẢ STRUCT (thay vì TỪNG TRƯỜNG) sẽ làm `provider`/`model`/`temperature`/
/// `max_tokens` cũng "thắng" về phía Work (rỗng, vì Work không ghi các trường đó) — ca này
/// bắt đúng lỗi đó: bốn trường còn lại PHẢI vẫn đọc được nguyên vẹn từ Global.
#[test]
fn work_overriding_only_endpoint_leaves_every_other_field_resolving_from_global() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("one-field-override");
    let global = open_global(&root);
    let opened = open_work_real(&root);

    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Provider,
        "anthropic",
    )
    .expect("luu provider global that bai");
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Endpoint,
        "https://api.anthropic.com",
    )
    .expect("luu endpoint global that bai");
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Model,
        "claude",
    )
    .expect("luu model global that bai");
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Temperature,
        "0.5",
    )
    .expect("luu temperature global that bai");
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::MaxTokens,
        "1024",
    )
    .expect("luu max_tokens global that bai");

    ai_config_save_field(
        Some(&global),
        Some(&opened),
        AiConfigTier::Work,
        AiConfigField::Endpoint,
        "https://api.self-hosted.example.com",
    )
    .expect("luu endpoint work that bai");

    let fields = ai_config_get(Some(&global), Some(&opened))
        .expect("doc ai_config that bai")
        .fields;

    let endpoint = field_wire(&fields, AiConfigField::Endpoint);
    assert_eq!(
        endpoint.tier,
        AiConfigTierWire::Work,
        "endpoint phai den tu Work"
    );
    assert_eq!(endpoint.value, "https://api.self-hosted.example.com");
    assert_eq!(
        endpoint.shadowed.as_deref(),
        Some("https://api.anthropic.com"),
        "gia tri Global bi che phai con nguyen o shadowed"
    );

    for field in [
        AiConfigField::Provider,
        AiConfigField::Model,
        AiConfigField::Temperature,
        AiConfigField::MaxTokens,
    ] {
        let wire = field_wire(&fields, field);
        assert_eq!(
            wire.tier,
            AiConfigTierWire::Global,
            "truong {} KHONG duoc bi Work che chi vi Work ghi de MOT truong khac -- day la ca \
             mot cai dat CA STRUCT se lam sai",
            field.as_str()
        );
        assert_ne!(
            wire.value,
            "",
            "truong {} phai van doc duoc tu Global",
            field.as_str()
        );
    }

    drop(opened.store);
    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 4 — lưu một ghi đè Work khi chưa Tác phẩm nào mở
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn saving_a_work_override_with_no_work_open_is_refused_and_writes_nothing() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("no-work-open");
    let global = open_global(&root);

    let err = ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Work,
        AiConfigField::Endpoint,
        "https://x.example.com",
    )
    .expect_err("phai bi tu choi khi khong Tac pham nao dang mo");
    assert_eq!(err.message_key(), MessageKey::AiConfigWorkTierUnavailable);

    let fields = ai_config_get(Some(&global), None)
        .expect("doc ai_config that bai")
        .fields;
    assert_eq!(
        field_wire(&fields, AiConfigField::Endpoint).value,
        "",
        "0 luot ghi duoc phep xay ra"
    );

    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 5..7 — mỗi trường bị từ chối TRƯỚC khi cham SQL, 0 luot ghi
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn temperature_out_of_range_is_rejected_before_any_write() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("bad-temperature");
    let global = open_global(&root);

    for bad in ["-1", "3", "abc"] {
        let err = ai_config_save_field(
            Some(&global),
            None,
            AiConfigTier::Global,
            AiConfigField::Temperature,
            bad,
        )
        .err()
        .unwrap_or_else(|| panic!("gia tri {bad:?} phai bi tu choi"));
        assert_eq!(err.message_key(), MessageKey::AiConfigInvalidValue);
    }

    let fields = ai_config_get(Some(&global), None)
        .expect("doc ai_config that bai")
        .fields;
    assert_eq!(
        field_wire(&fields, AiConfigField::Temperature).value,
        "",
        "khong gia tri nao duoc ghi"
    );

    drop(global);
    cleanup_dir(&root);
}

#[test]
fn max_tokens_not_a_positive_integer_is_rejected_before_any_write() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("bad-max-tokens");
    let global = open_global(&root);

    for bad in ["0", "-5", "1.5", "abc"] {
        let err = ai_config_save_field(
            Some(&global),
            None,
            AiConfigTier::Global,
            AiConfigField::MaxTokens,
            bad,
        )
        .err()
        .unwrap_or_else(|| panic!("gia tri {bad:?} phai bi tu choi"));
        assert_eq!(err.message_key(), MessageKey::AiConfigInvalidValue);
    }

    let fields = ai_config_get(Some(&global), None)
        .expect("doc ai_config that bai")
        .fields;
    assert_eq!(
        field_wire(&fields, AiConfigField::MaxTokens).value,
        "",
        "khong gia tri nao duoc ghi"
    );

    drop(global);
    cleanup_dir(&root);
}

#[test]
fn endpoint_not_an_absolute_url_is_rejected_before_any_write() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("bad-endpoint");
    let global = open_global(&root);

    for bad in ["localhost:11434", ""] {
        let err = ai_config_save_field(
            Some(&global),
            None,
            AiConfigTier::Global,
            AiConfigField::Endpoint,
            bad,
        )
        .err()
        .unwrap_or_else(|| panic!("gia tri {bad:?} phai bi tu choi"));
        assert_eq!(err.message_key(), MessageKey::AiConfigInvalidValue);
    }

    let fields = ai_config_get(Some(&global), None)
        .expect("doc ai_config that bai")
        .fields;
    assert_eq!(
        field_wire(&fields, AiConfigField::Endpoint).value,
        "",
        "khong gia tri nao duoc ghi"
    );

    drop(global);
    cleanup_dir(&root);
}

/// Bảng luật dùng chung với `tests/frontend/aiConfigState.test.ts`: cả hai phía đọc CÙNG tệp
/// `tests/frontend/support/ai-config-validity.json`. Một hàng mà Rust và TS không đồng ý làm đúng
/// một bên đỏ.
#[test]
fn every_row_of_the_shared_validity_table_gets_the_same_verdict_from_the_rust_rules() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/frontend/support/ai-config-validity.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("doc {}: {e}", path.display()));
    let table: serde_json::Value =
        serde_json::from_str(&text).expect("bang luat phai la JSON hop le");
    let rows = table["rows"]
        .as_array()
        .expect("bang luat phai co mang `rows`");
    assert!(
        rows.len() >= 30,
        "bang luat bi cat cut: chi con {} hang",
        rows.len()
    );

    let mut checked_max_tokens_overflow = false;
    for row in rows {
        let field_name = row["field"].as_str().expect("hang thieu `field`");
        let input = row["input"].as_str().expect("hang thieu `input`");
        let expected = row["valid"].as_bool().expect("hang thieu `valid`");
        let field: AiConfigField =
            serde_json::from_value(serde_json::Value::String(field_name.to_owned()))
                .unwrap_or_else(|e| panic!("truong {field_name:?} khong phai AiConfigField: {e}"));
        assert_eq!(
            validate_field(field, input).is_ok(),
            expected,
            "truong {field_name} voi dau vao {input:?}: bang luat noi valid={expected}"
        );
        checked_max_tokens_overflow |=
            field_name == "max_tokens" && input == "4294967296" && !expected;
    }
    assert!(
        checked_max_tokens_overflow,
        "hang tran u32 cua max_tokens phai nam trong bang luat"
    );
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 8 — trả một ghi đè Work về kế thừa
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn clearing_a_work_override_returns_the_field_to_inherited() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("clear-override");
    let global = open_global(&root);
    let opened = open_work_real(&root);

    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Endpoint,
        "https://api.anthropic.com",
    )
    .expect("luu endpoint global that bai");
    ai_config_save_field(
        Some(&global),
        Some(&opened),
        AiConfigTier::Work,
        AiConfigField::Endpoint,
        "https://local.example.com",
    )
    .expect("luu endpoint work that bai");

    let before = ai_config_get(Some(&global), Some(&opened))
        .expect("doc truoc khi xoa")
        .fields;
    assert_eq!(
        field_wire(&before, AiConfigField::Endpoint).tier,
        AiConfigTierWire::Work
    );

    ai_config_clear_override(Some(&opened), AiConfigField::Endpoint).expect("xoa ghi de that bai");

    let after = ai_config_get(Some(&global), Some(&opened))
        .expect("doc sau khi xoa")
        .fields;
    let endpoint = field_wire(&after, AiConfigField::Endpoint);
    assert_eq!(
        endpoint.tier,
        AiConfigTierWire::Global,
        "sau khi xoa, truong phai phan giai lai tu Global"
    );
    assert_eq!(endpoint.value, "https://api.anthropic.com");
    assert_eq!(endpoint.shadowed, None, "Global khong con gi de che nua");

    drop(opened.store);
    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 9 — mở lại một `.atproj` đã lưu
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn reopening_a_saved_atproj_resolves_the_work_tier_in_a_new_session() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("reopen");
    let global = open_global(&root);
    let opened = open_work_real(&root);
    let work_id = opened.meta.work_id.clone();
    let project_db = opened.dir.join("project.db");

    ai_config_save_field(
        Some(&global),
        Some(&opened),
        AiConfigTier::Work,
        AiConfigField::Model,
        "llama3",
    )
    .expect("luu model work that bai");

    // Dong phien hien tai -- gia lap dong ung dung.
    drop(opened.store);

    // Mo lai TU DAU: mot Store project.db MOI + mot ScopeResolver::with_work MOI, dung khuon
    // `commands::project::open_work` rebuild lai (khong goi thang ham do o day vi no doi
    // qua Indexer/library-index.db that -- muc tieu cua ca nay la tang doc cua chinh module
    // nay, khong phai duong mo lai toan bo).
    let reopened_store = Store::open(StoreSpec::project(project_db)).expect("mo lai project.db");
    let resolver = ScopeResolver::with_work(WorkScope { work_id });

    let reopened = OpenWork {
        dir: opened.dir,
        store: reopened_store,
        scope: resolver,
        meta: opened.meta,
        chapter_id: opened.chapter_id,
        images_saved: opened.images_saved,
        images_failed: opened.images_failed,
        source_lang_mismatch: opened.source_lang_mismatch,
        new_chapter_ids: Vec::new(),
    };

    let fields = ai_config_get(Some(&global), Some(&reopened))
        .expect("doc sau khi mo lai")
        .fields;
    let model = field_wire(&fields, AiConfigField::Model);
    assert_eq!(
        model.tier,
        AiConfigTierWire::Work,
        "tang Tac pham phai phan giai duoc o phien MOI"
    );
    assert_eq!(model.value, "llama3");

    drop(reopened.store);
    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Hàng 10 — `work_tier_available` bám `OpenWorkState`, KHÔNG một proxy chế độ UI
// ═════════════════════════════════════════════════════════════════════════════════

/// Đối chứng trực tiếp cho khuyết tật đã đo (xem doc-comment `AiConfigGetWire`): trước bản vá
/// này, `src/settingsState.ts` suy "có Tác phẩm đang mở không" từ `currentMode !== 'library'`
/// — một proxy UI KHÔNG tương đương `OpenWorkState` (`close_open_work` chỉ chạy ở
/// `RunEvent::Exit`, không IPC nào đóng một Tác phẩm). Ca này khoá `work_tier_available` vào
/// ĐÚNG MỘT nguồn: tham số `Option<&OpenWork>` của chính lượt gọi — `None` ⇒ `false`, `Some`
/// ⇒ `true`, không phụ thuộc gì khác. Không test nào TRƯỚC bản vá này gọi trực tiếp đến
/// trường này — đây là lỗ hở "0 phép kiểm nào sẽ đỏ nếu tín hiệu tầng bị sai" mà lượt vá phải
/// đóng.
#[test]
fn work_tier_available_tracks_open_work_state_not_a_ui_proxy() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("work-tier-available");
    let global = open_global(&root);

    let closed = ai_config_get(Some(&global), None).expect("doc khi chua mo Tac pham nao");
    assert!(
        !closed.work_tier_available,
        "chua mo Tac pham nao ⇒ work_tier_available phai false"
    );

    let opened = open_work_real(&root);
    let with_work = ai_config_get(Some(&global), Some(&opened)).expect("doc khi da mo Tac pham");
    assert!(
        with_work.work_tier_available,
        "co Tac pham dang mo ⇒ work_tier_available phai true"
    );

    drop(opened.store);
    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 4.3 — I/O & Edge-Case Matrix của khoá API trong keychain (Task 8/Phase 3)
// ═════════════════════════════════════════════════════════════════════════════════

// Hàng 1 — không có entry nào trong keychain
#[test]
fn no_key_anywhere_reads_as_not_configured() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-none");
    let global = open_global(&root);
    reset_key_to_not_configured();

    let result = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(
        result.key_configured,
        Some(false),
        "chua ai cau hinh khoa nao phai bao Some(false)"
    );
    assert_eq!(
        result.fields.len(),
        AiConfigField::ALL.len(),
        "nam truong plaintext van phai du"
    );

    drop(global);
    cleanup_dir(&root);
}

// Hàng 2 — lưu một khoá
#[test]
fn saving_a_key_flips_status_to_configured_and_never_returns_the_value() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-save");
    let global = open_global(&root);
    reset_key_to_not_configured();

    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-vua-luu-mot-khoa")
        .expect("luu khoa that bai");

    let result = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(
        result.key_configured,
        Some(true),
        "sau khi luu, trang thai phai la da cau hinh"
    );
    // Kiểu `AiConfigGetWire` cấu trúc không có trường nào mang giá trị khoá (§Always spec
    // 4.3), nên đây là một đối chứng THÊM chứ không phải phép kiểm DUY NHẤT của mệnh đề.
    assert!(
        !format!("{result:?}").contains("sk-vua-luu-mot-khoa"),
        "Debug cua AiConfigGetWire khong duoc mang gia tri khoa"
    );

    drop(global);
    cleanup_dir(&root);
}

// Hàng 3 — lưu một khoá rỗng hoặc chỉ khoảng trắng
#[test]
fn saving_an_empty_or_whitespace_key_is_rejected_before_any_keychain_call() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-invalid");
    let global = open_global(&root);
    reset_key_to_not_configured();

    for bad in ["", "   "] {
        // Bơm một lỗi keychain giả lập TRƯỚC: nếu `validate_key` không chặn được và mã
        // sản phẩm lỡ chạm `keychain::set`, ca này sẽ quan sát `keychain_unavailable`
        // thay vì `key_invalid_value` -- tức phép kiểm bên dưới tự lộ nếu thứ tự bị đảo.
        // `validate_key` từ chối TRƯỚC khi chạm keychain, nên lỗi bơm này KHÔNG bị tiêu
        // thụ ở đây -- nó còn nguyên cho lượt "xả" ngay dưới vòng lặp.
        inject_one_shot_keychain_error();

        let err = ai_config_save_key(Some(&global), AiConfigTier::Global, bad)
            .err()
            .unwrap_or_else(|| panic!("gia tri {bad:?} phai bi tu choi"));
        assert_eq!(
            err.message_key(),
            MessageKey::AiConfigKeyInvalidValue,
            "gia tri {bad:?} phai bao loi khong hop le -- neu bao keychain_unavailable thay vao \
             do, nghia la keychain DA bi cham truoc khi validate_key tu choi"
        );
    }

    // Xả lỗi bơm còn treo (chưa lượt chạm keychain thật nào tiêu thụ nó, đúng như ca
    // trên vừa chứng minh) bằng một lượt gọi bỏ đi -- nếu không, chính lượt gọi
    // `ai_config_get` bên dưới sẽ vô tình tiêu thụ nó và đọc thành `None` thay vì trạng
    // thái THẬT, tự làm ca này báo sai.
    let _ = ai_config_get(Some(&global), None);

    let result = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(
        result.key_configured,
        Some(false),
        "khong gia tri nao duoc ghi"
    );

    drop(global);
    cleanup_dir(&root);
}

// Hàng 4 — ghi đè một khoá đã có
#[test]
fn overwriting_an_existing_key_replaces_the_value_in_place_with_a_single_entry() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-overwrite");
    let global = open_global(&root);
    reset_key_to_not_configured();

    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-truoc")
        .expect("luu lan dau that bai");
    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-sau").expect("ghi de that bai");

    let result = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(
        result.key_configured,
        Some(true),
        "trang thai phai giu nguyen da cau hinh"
    );
    assert_eq!(
        read_raw_mock_key_value().expect("doc raw gia tri mock that bai"),
        "sk-sau",
        "gia tri phai duoc THAY tai cho, khong con gia tri cu"
    );
    assert_eq!(
        count_mock_key_entries(),
        1,
        "ghi de khong duoc tao entry thu hai"
    );

    drop(global);
    cleanup_dir(&root);
}

// Hàng 5 — xoá khoá đang có
#[test]
fn deleting_the_key_returns_status_to_not_configured() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-delete");
    let global = open_global(&root);
    reset_key_to_not_configured();
    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-se-bi-xoa")
        .expect("luu khoa that bai");

    ai_config_delete_key(Some(&global), AiConfigTier::Global).expect("xoa khoa that bai");

    let result = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(
        result.key_configured,
        Some(false),
        "sau khi xoa phai tro ve chua cau hinh"
    );

    drop(global);
    cleanup_dir(&root);
}

// Hàng 6 — xoá khi không có entry nào
#[test]
fn deleting_a_key_that_does_not_exist_is_treated_as_success() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-delete-none");
    let global = open_global(&root);
    reset_key_to_not_configured();

    ai_config_delete_key(Some(&global), AiConfigTier::Global).expect(
        "xoa mot khoa khong ton tai phai la THANH CONG (hau trang thai la trang thai yeu cau)",
    );

    let result = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(result.key_configured, Some(false));

    drop(global);
    cleanup_dir(&root);
}

// Hàng 7 — lưu khoá khi một Tác phẩm đang mở: vẫn Global, khác năm trường kia
#[test]
fn saving_the_key_while_a_work_is_open_still_writes_only_the_global_entry() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-work-open");
    let global = open_global(&root);
    let opened = open_work_real(&root);
    reset_key_to_not_configured();

    // Đối chứng: MỘT trường thường (`provider`) ghi tầng Work khi Tac pham dang mo --
    // day la hanh vi Story 4.2, dung de lam noi bat cai KHAC cua khoa API ngay ben duoi.
    ai_config_save_field(
        Some(&global),
        Some(&opened),
        AiConfigTier::Work,
        AiConfigField::Provider,
        "anthropic-work",
    )
    .expect("luu provider tang Work that bai");

    ai_config_save_key(
        Some(&global),
        AiConfigTier::Global,
        "sk-mot-khoa-cho-moi-tac-pham",
    )
    .expect("luu khoa that bai");

    let with_work = ai_config_get(Some(&global), Some(&opened)).expect("doc khi Tac pham dang mo");
    assert_eq!(
        with_work.key_configured,
        Some(true),
        "khoa phai bao da cau hinh du dang co mot Tac pham mo"
    );
    assert_eq!(
        field_wire(&with_work.fields, AiConfigField::Provider).tier,
        AiConfigTierWire::Work,
        "doi chung: provider PHAI o tang Work -- khac han khoa API, thu khong co khai niem tang"
    );

    let without_work = ai_config_get(Some(&global), None).expect("doc khi khong Tac pham nao mo");
    assert_eq!(
        without_work.key_configured,
        Some(true),
        "khoa la Global-only: dong Tac pham khong duoc lam mat trang thai da cau hinh"
    );
    assert_eq!(
        count_mock_key_entries(),
        1,
        "van dung MOT entry keychain, bat ke Tac pham nao dang mo"
    );

    drop(opened.store);
    drop(global);
    cleanup_dir(&root);
}

// Hàng 8 — một yêu cầu khoá ở tầng Tác phẩm bị chặn TẠI TẦNG LỆNH, 0 lượt chạm keychain
#[test]
fn a_work_tier_key_request_is_refused_at_the_command_layer_with_zero_keychain_interaction() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    reset_key_to_not_configured();
    let root = temp_dir("key-work-refused");
    let global = open_global(&root);

    // Bơm lỗi TRƯỚC mỗi lượt gọi: nếu tầng lệnh lỡ chạm keychain trước khi tu choi tang,
    // ca se quan sat duoc `keychain_unavailable` thay vi `key_is_global` -- day la cach
    // CHUNG MINH "khong doc, khong ghi gi" ma khong can go bo mock (mock la dung chung ca
    // nhi phan, xem doc-comment KEYCHAIN_KEY_TEST_LOCK).
    inject_one_shot_keychain_error();
    let err_save = ai_config_save_key(Some(&global), AiConfigTier::Work, "sk-khong-duoc-ghi")
        .expect_err("yeu cau tang Work phai bi tu choi");
    assert_eq!(
        err_save.message_key(),
        MessageKey::AiConfigKeyIsGlobal,
        "phai la key_is_global, KHONG phai keychain_unavailable -- neu la keychain_unavailable \
         nghia la loi bom vao DA bi cham toi, tuc tang lenh KHONG chan truoc keychain"
    );

    inject_one_shot_keychain_error();
    let err_delete = ai_config_delete_key(Some(&global), AiConfigTier::Work)
        .expect_err("yeu cau xoa tang Work phai bi tu choi");
    assert_eq!(err_delete.message_key(), MessageKey::AiConfigKeyIsGlobal);

    // Xac nhan loi bom van con nguyen (chua bi tieu thu boi hai loi tu choi tren) -- lan
    // cham THAT dau tien (tang Global) phai nhan dung loi keychain_unavailable, chung minh
    // co che bom loi hoat dong dung nhu mo ta, khong phai mot phep do vo hieu.
    let err_real_touch = ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-se-that-bai")
        .expect_err("lan cham that dau tien phai that bai vi loi da bom");
    assert_eq!(
        err_real_touch.message_key(),
        MessageKey::AiConfigKeychainUnavailable
    );

    reset_key_to_not_configured();
    cleanup_dir(&root);
}

// Hàng 9 — keychain từ chối trả lời (lượt ghi/xoá): hành động thất bại, màn hình vẫn dùng được
#[test]
fn keychain_refusing_to_answer_fails_the_action_but_keeps_the_section_usable() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-unavailable");
    let global = open_global(&root);
    reset_key_to_not_configured();

    inject_one_shot_keychain_error();
    let err = ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-that-bai")
        .expect_err("keychain tu choi tra loi phai lam hanh dong that bai");
    assert_eq!(err.message_key(), MessageKey::AiConfigKeychainUnavailable);
    assert!(
        err.retryable(),
        "mot keychain bi khoa/tu choi quyen co the thanh cong o luot bam lai"
    );
    assert!(
        err.params().is_empty(),
        "khong tham so nao duoc phep mang gia tri khoa hay mot phan cua no"
    );

    // Man hinh van dung duoc: nam truong plaintext van luu/doc binh thuong dung luc nay.
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Provider,
        "anthropic",
    )
    .expect("cai dat khac van phai luu duoc du khoa API vua that bai");
    let fields = ai_config_get(Some(&global), None)
        .expect("doc ai_config that bai")
        .fields;
    assert_eq!(
        field_wire(&fields, AiConfigField::Provider).value,
        "anthropic"
    );

    drop(global);
    cleanup_dir(&root);
}

// Hàng 9 (nhánh ĐỌC) — thăm dò thất bại phải ra `None`, KHÔNG phải `Some(false)`, và năm
// trường plaintext vẫn phải tải được — đối chứng trực tiếp cho bản sửa 2026-09-17 của Phase 2.
#[test]
fn keychain_probe_failure_on_get_surfaces_as_none_not_a_false_configured_state() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-probe-fails");
    let global = open_global(&root);
    reset_key_to_not_configured();

    inject_one_shot_keychain_error();
    let result = ai_config_get(Some(&global), None)
        .expect("ai_config_get khong duoc that bai chi vi keychain tu choi tra loi mot THAM DO");
    assert_eq!(
        result.key_configured, None,
        "tham do that bai phai ra None -- KHONG duoc doc thanh Some(false) ('da hoi, chua cau \
         hinh'), day la hai trang thai KHAC nhau (AGENTS.md: mot gia tri co the UNKNOWN nhan \
         Option/NULL, khong bao gio mot 0/false)"
    );
    assert_eq!(
        result.fields.len(),
        AiConfigField::ALL.len(),
        "nam truong plaintext van phai tai duoc du"
    );
    for field in AiConfigField::ALL {
        assert_eq!(
            field_wire(&result.fields, *field).value,
            unset_value(*field),
            "chua ai cau hinh field nay trong ca nay"
        );
    }

    drop(global);
    cleanup_dir(&root);
}

// Hàng 10 — một lỗi xảy ra trong khi keychain đang giữ một khoá không được cõng theo nó
#[test]
fn errors_around_a_configured_key_never_carry_the_key_value_or_a_prefix_of_it() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-error-redaction");
    let global = open_global(&root);
    reset_key_to_not_configured();

    const SECRET: &str = "sk-mot-chuoi-danh-dau-rat-rieng-987654321";
    ai_config_save_key(Some(&global), AiConfigTier::Global, SECRET).expect("luu khoa that bai");

    inject_one_shot_keychain_error();
    let err = ai_config_delete_key(Some(&global), AiConfigTier::Global)
        .expect_err("phai that bai vi loi da bom");
    assert_eq!(err.message_key(), MessageKey::AiConfigKeychainUnavailable);

    let err_debug = format!("{err:?}");
    assert!(
        !err_debug.contains(SECRET),
        "Debug cua IpcError khong duoc mang khoa"
    );
    assert!(
        !err_debug.contains(&SECRET[..8]),
        "Debug cua IpcError khong duoc mang mot TIEN TO cua khoa"
    );
    assert!(
        err.params().values().all(|v| !v.contains(SECRET)),
        "khong tham so nao duoc mang khoa"
    );

    let get_result = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert!(
        !format!("{get_result:?}").contains(SECRET),
        "Debug cua AiConfigGetWire khong duoc mang khoa dang duoc keychain giu"
    );

    drop(global);
    cleanup_dir(&root);
}

// AC riêng của spec 4.3 — khoá không bao giờ chạm `global.db`/`project.db` trên đĩa
#[test]
fn saving_a_key_leaves_no_trace_on_disk_in_global_db_or_project_db() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-disk-leak");
    let global = open_global(&root);
    let opened = open_work_real(&root);
    reset_key_to_not_configured();

    const SECRET: &str = "sk-kiem-tra-khong-lot-ra-dia-135790";
    ai_config_save_key(Some(&global), AiConfigTier::Global, SECRET).expect("luu khoa that bai");

    // Đóng CẢ HAI kho trước khi đọc bytes trên đĩa — WAL/SHM chỉ được đọc đáng tin khi
    // không còn kết nối nào mở (cùng luật 4 luật đầu tệp: "Drop Store/OpenWork TRUOC khi
    // xoa thu muc").
    drop(opened.store);
    drop(global);

    let mut offenders: Vec<String> = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("doc {}: {e}", dir.display()));
        for entry in entries {
            let entry = entry.unwrap_or_else(|e| panic!("duyet {}: {e}", dir.display()));
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let bytes = fs::read(&path).unwrap_or_else(|e| panic!("doc {}: {e}", path.display()));
            if bytes.windows(SECRET.len()).any(|w| w == SECRET.as_bytes()) {
                offenders.push(path.display().to_string());
            }
        }
    }

    assert!(
        offenders.is_empty(),
        "khoa API xuat hien tren dia o: {offenders:?} -- FR65/FR67/NFR11 cam tuyet doi dieu nay"
    );

    cleanup_dir(&root);
}

#[test]
fn ready_is_true_false_or_none_by_endpoint_model_and_key() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("ready-three-values");
    let global = open_global(&root);
    reset_key_to_not_configured();

    let ready = |global: &Store| {
        ai_config_get(Some(global), None)
            .expect("doc ai_config")
            .ready
    };
    let save = |field: AiConfigField, value: &str| {
        ai_config_save_field(Some(&global), None, AiConfigTier::Global, field, value)
            .expect("luu truong");
    };

    assert_eq!(ready(&global), Some(false), "endpoint va mo hinh rong");
    inject_one_shot_keychain_error();
    assert_eq!(
        ready(&global),
        Some(false),
        "endpoint va mo hinh rong thang truoc khoa khong hoi duoc"
    );

    save(AiConfigField::Endpoint, "http://localhost:11434/v1");
    assert_eq!(ready(&global), Some(false), "thieu mo hinh");

    save(AiConfigField::Model, "qwen2.5:14b");
    assert_eq!(
        ready(&global),
        Some(false),
        "du endpoint + mo hinh nhung chua co khoa"
    );

    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-ready").expect("luu khoa");
    assert_eq!(ready(&global), Some(true), "du ca ba");

    inject_one_shot_keychain_error();
    assert_eq!(
        ready(&global),
        None,
        "khoa khong hoi duoc ⇒ None, khong phai Some(false)"
    );

    reset_key_to_not_configured();
    save(AiConfigField::Provider, "anthropic");
    assert_eq!(
        ready(&global),
        Some(false),
        "nha cung cap qua mang, chua co khoa"
    );
    save(AiConfigField::Provider, "ollama");
    assert_eq!(ready(&global), Some(true), "Ollama chay khong can khoa");
    inject_one_shot_keychain_error();
    assert_eq!(
        ready(&global),
        Some(true),
        "nha cung cap cuc bo khong hoi keychain"
    );
    save(AiConfigField::Provider, "lmstudio");
    assert_eq!(ready(&global), Some(true), "LM Studio chay khong can khoa");
    save(AiConfigField::Provider, "custom");
    assert_eq!(ready(&global), Some(false), "endpoint khac van can khoa");

    drop(global);
    cleanup_dir(&root);
}

#[test]
fn not_ready_lists_each_unmet_condition_and_agrees_with_ready() {
    use AiNotReadyReason::{EndpointMissing, KeyMissing, ModelMissing};
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("not-ready-reasons");
    let global = open_global(&root);
    reset_key_to_not_configured();

    let read = |global: &Store, open: Option<&OpenWork>| {
        let wire = ai_config_get(Some(global), open).expect("doc ai_config");
        assert_eq!(
            wire.ready == Some(false),
            !wire.not_ready.is_empty(),
            "ready va not_ready phai di cung nhau"
        );
        (wire.ready, wire.not_ready)
    };
    let save = |field: AiConfigField, value: &str| {
        ai_config_save_field(Some(&global), None, AiConfigTier::Global, field, value)
            .expect("luu truong");
    };

    assert_eq!(
        read(&global, None),
        (Some(false), vec![EndpointMissing, ModelMissing])
    );

    save(AiConfigField::Provider, "ollama");
    save(AiConfigField::Endpoint, "http://localhost:11434/v1");
    assert_eq!(read(&global, None), (Some(false), vec![ModelMissing]));

    save(AiConfigField::Model, "qwen2.5:14b");
    assert_eq!(read(&global, None), (Some(true), vec![]));

    save(AiConfigField::Provider, "groq");
    assert_eq!(read(&global, None), (Some(false), vec![KeyMissing]));

    let unset_root = temp_dir("not-ready-unset-provider");
    let unset = open_global(&unset_root);
    for (field, value) in [
        (AiConfigField::Endpoint, "http://localhost:11434/v1"),
        (AiConfigField::Model, "qwen2.5:14b"),
    ] {
        ai_config_save_field(Some(&unset), None, AiConfigTier::Global, field, value)
            .expect("luu truong");
    }
    assert_eq!(read(&unset, None), (Some(false), vec![KeyMissing]));
    drop(unset);
    cleanup_dir(&unset_root);

    inject_one_shot_keychain_error();
    assert_eq!(read(&global, None), (None, vec![]));

    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-not-ready").expect("luu khoa");
    assert_eq!(read(&global, None), (Some(true), vec![]));
    reset_key_to_not_configured();

    save(AiConfigField::Provider, "ollama");
    let work = open_work_real(&root);
    ai_config_save_field(
        Some(&global),
        Some(&work),
        AiConfigTier::Work,
        AiConfigField::Provider,
        "anthropic",
    )
    .expect("ghi de nha cung cap");
    assert_eq!(read(&global, Some(&work)), (Some(false), vec![KeyMissing]));
    ai_config_clear_override(Some(&work), AiConfigField::Provider).expect("tra ve ke thua");
    assert_eq!(read(&global, Some(&work)), (Some(true), vec![]));

    drop(work);
    drop(global);
    cleanup_dir(&root);
}

#[test]
fn not_ready_reasons_serialise_as_snake_case_strings() {
    let json = serde_json::to_string(&[
        AiNotReadyReason::EndpointMissing,
        AiNotReadyReason::ModelMissing,
        AiNotReadyReason::KeyMissing,
    ])
    .expect("serialise");
    assert_eq!(
        json,
        r#"["endpoint_missing","model_missing","key_missing"]"#
    );
}

#[test]
fn test_connection_without_endpoint_or_model_or_key_invites_configuration_and_opens_no_socket() {
    use tauri::Manager as _;
    use tauri::test::{mock_builder, mock_context, noop_assets};
    use thoixao_lib::commands::aitranslate::{
        ConnectionCheckGeneration, ConnectionCheckPrep, ConnectionCheckWire,
        prepare_connection_check,
    };

    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("test-connection-not-configured");
    let global = open_global(&root);
    reset_key_to_not_configured();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.set_nonblocking(true).expect("nonblocking");
    let endpoint = format!(
        "http://127.0.0.1:{}/v1",
        listener.local_addr().unwrap().port()
    );
    let save = |field: AiConfigField, value: &str| {
        ai_config_save_field(Some(&global), None, AiConfigTier::Global, field, value)
            .expect("luu truong");
    };
    let prep = |global: &Store| {
        prepare_connection_check(Some(global), None, AiConfigTier::Global).expect("prep")
    };

    assert!(matches!(prep(&global), ConnectionCheckPrep::NotConfigured));
    save(AiConfigField::Endpoint, &endpoint);
    assert!(
        matches!(prep(&global), ConnectionCheckPrep::NotConfigured),
        "thieu mo hinh"
    );
    save(AiConfigField::Provider, "ollama");
    assert!(
        matches!(prep(&global), ConnectionCheckPrep::NotConfigured),
        "nha cung cap cuc bo khong can khoa van can mo hinh"
    );
    save(AiConfigField::Provider, "openai");
    save(AiConfigField::Model, "qwen2.5:14b");
    assert!(
        matches!(prep(&global), ConnectionCheckPrep::NotConfigured),
        "nha cung cap can khoa ma chua co khoa"
    );
    save(AiConfigField::Provider, "ollama");
    assert!(
        matches!(prep(&global), ConnectionCheckPrep::Ready(_)),
        "Ollama khong can khoa"
    );
    save(AiConfigField::Provider, "openai");
    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-test").expect("luu khoa");
    match prep(&global) {
        ConnectionCheckPrep::Ready(p) => assert_eq!(p.api_key.as_deref(), Some("sk-test")),
        ConnectionCheckPrep::NotConfigured => panic!("co du ba thu ma van moi cau hinh"),
    }
    reset_key_to_not_configured();

    // The wire command: openai with endpoint and model but no key is an invitation, no socket.
    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("app");
    app.manage(ConnectionCheckGeneration::default());
    app.manage(global);
    let outcome = tauri::async_runtime::block_on(
        thoixao_lib::commands::aitranslate::wire::ai_config_test_connection(
            app.handle().clone(),
            AiConfigTier::Global,
        ),
    );
    assert_eq!(outcome.unwrap(), ConnectionCheckWire::NotConfigured);
    assert!(
        listener.accept().is_err(),
        "an unconfigured check opened a socket"
    );
    drop(app);
    cleanup_dir(&root);
}

fn fv(field: AiConfigField, value: &str) -> AiConfigFieldValue {
    AiConfigFieldValue {
        field,
        value: value.to_owned(),
    }
}

fn preset_fields(endpoint: &str) -> Vec<AiConfigFieldValue> {
    vec![
        fv(AiConfigField::Provider, "gemini"),
        fv(AiConfigField::Endpoint, endpoint),
        fv(AiConfigField::Model, "gemini-flash-latest"),
    ]
}

#[test]
fn saving_three_fields_writes_them_at_both_tiers_and_leaves_the_others_alone() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("save-fields");
    let global = open_global(&root);
    let opened = open_work_real(&root);

    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Temperature,
        "0.3",
    )
    .expect("luu nhiet do");

    ai_config_save_fields(
        Some(&global),
        None,
        AiConfigTier::Global,
        &preset_fields(" https://global.example.com/v1 "),
    )
    .expect("luu ba truong global");
    ai_config_save_fields(
        Some(&global),
        Some(&opened),
        AiConfigTier::Work,
        &preset_fields("https://work.example.com/v1"),
    )
    .expect("luu ba truong work");

    let global_fields = ai_config_get(Some(&global), None)
        .expect("doc global")
        .fields;
    assert_eq!(
        field_wire(&global_fields, AiConfigField::Provider).value,
        "gemini"
    );
    assert_eq!(
        field_wire(&global_fields, AiConfigField::Endpoint).value,
        "https://global.example.com/v1",
        "gia tri phai duoc trim nhu ghi tung truong"
    );
    assert_eq!(
        field_wire(&global_fields, AiConfigField::Temperature).value,
        "0.3"
    );

    let work_fields = ai_config_get(Some(&global), Some(&opened))
        .expect("doc work")
        .fields;
    let endpoint = field_wire(&work_fields, AiConfigField::Endpoint);
    assert_eq!(endpoint.value, "https://work.example.com/v1");
    assert_eq!(endpoint.tier, AiConfigTierWire::Work);
    assert_eq!(
        field_wire(&work_fields, AiConfigField::Temperature).tier,
        AiConfigTierWire::Global,
        "tang Tac pham khong duoc ghi de truong nhiet do"
    );

    drop(opened.store);
    drop(global);
    cleanup_dir(&root);
}

#[test]
fn one_invalid_value_among_the_fields_writes_nothing() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("save-fields-invalid");
    let global = open_global(&root);

    let err = ai_config_save_fields(
        Some(&global),
        None,
        AiConfigTier::Global,
        &[
            fv(AiConfigField::Provider, "gemini"),
            fv(AiConfigField::Endpoint, "not a url"),
            fv(AiConfigField::Model, "gemini-flash-latest"),
        ],
    )
    .expect_err("mot gia tri hong phai bi tu choi");
    assert_eq!(err.message_key(), MessageKey::AiConfigInvalidValue);

    let fields = ai_config_get(Some(&global), None).expect("doc").fields;
    for field in AiConfigField::ALL {
        assert_eq!(
            field_wire(&fields, *field).value,
            unset_value(*field),
            "{}",
            field.as_str()
        );
    }

    drop(global);
    cleanup_dir(&root);
}

#[test]
fn an_empty_or_duplicated_field_list_is_invalid_and_writes_nothing() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("save-fields-shape");
    let global = open_global(&root);

    let empty = ai_config_save_fields(Some(&global), None, AiConfigTier::Global, &[])
        .expect_err("danh sach rong");
    assert_eq!(empty.message_key(), MessageKey::AiConfigInvalidValue);

    let duplicated = ai_config_save_fields(
        Some(&global),
        None,
        AiConfigTier::Global,
        &[
            fv(AiConfigField::Model, "a"),
            fv(AiConfigField::Provider, "openai"),
            fv(AiConfigField::Model, "b"),
        ],
    )
    .expect_err("trung truong");
    assert_eq!(duplicated.message_key(), MessageKey::AiConfigInvalidValue);

    let fields = ai_config_get(Some(&global), None).expect("doc").fields;
    for field in AiConfigField::ALL {
        assert_eq!(
            field_wire(&fields, *field).value,
            unset_value(*field),
            "{}",
            field.as_str()
        );
    }

    drop(global);
    cleanup_dir(&root);
}

#[test]
fn saving_fields_at_the_work_tier_with_no_work_open_is_refused_and_writes_nothing() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("save-fields-no-work");
    let global = open_global(&root);

    let err = ai_config_save_fields(
        Some(&global),
        None,
        AiConfigTier::Work,
        &preset_fields("https://x.example.com/v1"),
    )
    .expect_err("khong Tac pham nao dang mo");
    assert_eq!(err.message_key(), MessageKey::AiConfigWorkTierUnavailable);

    let fields = ai_config_get(Some(&global), None).expect("doc").fields;
    for field in AiConfigField::ALL {
        assert_eq!(
            field_wire(&fields, *field).value,
            unset_value(*field),
            "{}",
            field.as_str()
        );
    }

    drop(global);
    cleanup_dir(&root);
}

// ═════════════════════════════════════════════════════════════════════════════════
// system_prompt — free text kept verbatim, blank is valid, restore deletes the row
// ═════════════════════════════════════════════════════════════════════════════════

#[test]
fn the_system_prompt_validator_keeps_the_text_verbatim_and_accepts_a_blank_one() {
    for raw in [
        "",
        "  ",
        " a\n\n b \t",
        "Dich sang tieng Viet.\r\nKhong giai thich.",
    ] {
        assert_eq!(
            validate_field(AiConfigField::SystemPrompt, raw),
            Ok(raw.to_owned())
        );
    }
}

#[test]
fn a_blank_saved_system_prompt_reads_back_blank_while_a_missing_row_reads_as_the_app_default() {
    use thoixao_lib::core::aiconfig::DEFAULT_SYSTEM_PROMPT;
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("system-prompt-blank");
    let global = open_global(&root);

    let read = |global: &Store| {
        let wire = ai_config_get(Some(global), None).expect("doc ai_config");
        let field = field_wire(&wire.fields, AiConfigField::SystemPrompt).clone();
        (field, wire.default_system_prompt)
    };
    let (unset, default_text) = read(&global);
    assert_eq!(unset.value, DEFAULT_SYSTEM_PROMPT);
    assert_eq!(default_text, DEFAULT_SYSTEM_PROMPT);

    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::SystemPrompt,
        "",
    )
    .expect("luu rong");
    assert_eq!(read(&global).0.value, "");

    ai_config_clear_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::SystemPrompt,
    )
    .expect("khoi phuc mac dinh o Global");
    assert_eq!(read(&global).0.value, DEFAULT_SYSTEM_PROMPT);

    drop(global);
    cleanup_dir(&root);
}

#[test]
fn default_system_prompt_forbids_markdown() {
    assert!(thoixao_lib::core::aiconfig::DEFAULT_SYSTEM_PROMPT.contains("Không dùng Markdown"));
}

fn quick_fields(global: &Store, endpoint: &str, model: &str) {
    use thoixao_lib::commands::aiconfig::{QuickAiConfigFieldValue, quick_ai_config_save_fields};
    use thoixao_lib::core::aiconfig::QuickAiConfigField;
    quick_ai_config_save_fields(
        Some(global),
        AiConfigTier::Global,
        &[
            QuickAiConfigFieldValue {
                field: QuickAiConfigField::Provider,
                value: "openai".into(),
            },
            QuickAiConfigFieldValue {
                field: QuickAiConfigField::Endpoint,
                value: endpoint.into(),
            },
            QuickAiConfigFieldValue {
                field: QuickAiConfigField::Model,
                value: model.into(),
            },
        ],
    )
    .unwrap();
}

fn quick_entry() -> keyring_core::Entry {
    keyring_core::Entry::new(KEYCHAIN_SERVICE, "ai_quick_provider_api_key").unwrap()
}

fn deny_quick_key() {
    let entry = quick_entry();
    entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .unwrap()
        .set_error(keyring_core::Error::Invalid("mock".into(), "denied".into()));
}

#[test]
fn quick_configuration_is_global_and_keys_are_isolated_with_unknown_denials() {
    use thoixao_lib::commands::aiconfig::{
        quick_ai_config_delete_key, quick_ai_config_get, quick_ai_config_save_fields,
        quick_ai_config_save_key,
    };
    use thoixao_lib::commands::aitranslate::{
        QuickPrepareOutcome, QuickTranslateTrigger, prepare_context_reference_call,
    };
    let _lock = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let dir = temp_dir("quick-accounts");
    let global = open_global(&dir);
    reset_key_to_not_configured();
    quick_ai_config_delete_key(Some(&global), AiConfigTier::Global).unwrap();
    quick_fields(&global, "https://quick.example/v1", "quick-model");
    assert!(matches!(
        prepare_context_reference_call(Some(&global), None, "句", QuickTranslateTrigger::Manual)
            .unwrap(),
        QuickPrepareOutcome::NotConfigured
    ));
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Provider,
        "openai",
    )
    .unwrap();
    ai_config_save_key(Some(&global), AiConfigTier::Global, "main-secret").unwrap();
    assert!(matches!(
        prepare_context_reference_call(Some(&global), None, "句", QuickTranslateTrigger::Manual)
            .unwrap(),
        QuickPrepareOutcome::NotConfigured
    ));
    quick_ai_config_save_key(Some(&global), AiConfigTier::Global, "quick-secret").unwrap();
    let prepared = match prepare_context_reference_call(
        Some(&global),
        None,
        "句",
        QuickTranslateTrigger::Manual,
    )
    .unwrap()
    {
        QuickPrepareOutcome::Ready(call) => call,
        _ => panic!("quick key must configure the call"),
    };
    assert_eq!(prepared.api_key, "quick-secret");
    assert_eq!(prepared.model, "quick-model");
    assert!(prepared.temperature.is_none() && prepared.max_tokens.is_none());
    assert_eq!(read_raw_mock_key_value().unwrap(), "main-secret");
    deny_quick_key();
    let wire = quick_ai_config_get(Some(&global)).unwrap();
    assert_eq!(wire.key_configured, None);
    assert_eq!(wire.ready, None);
    deny_quick_key();
    let error = quick_ai_config_save_key(Some(&global), AiConfigTier::Global, "replacement-secret")
        .unwrap_err();
    assert_eq!(error.code(), "ai_config.keychain_unavailable");
    assert!(!format!("{error:?}").contains("secret"));
    deny_quick_key();
    assert_eq!(
        prepare_context_reference_call(Some(&global), None, "句", QuickTranslateTrigger::Manual)
            .err()
            .unwrap()
            .code(),
        "ai_config.keychain_unavailable"
    );
    deny_quick_key();
    assert!(quick_ai_config_save_fields(None, AiConfigTier::Work, &[]).is_err());
    assert!(quick_ai_config_save_key(Some(&global), AiConfigTier::Work, "x").is_err());
    assert!(quick_ai_config_delete_key(Some(&global), AiConfigTier::Work).is_err());
    assert!(
        quick_ai_config_delete_key(Some(&global), AiConfigTier::Global).is_err(),
        "Work calls must not consume the denial"
    );
    quick_ai_config_delete_key(Some(&global), AiConfigTier::Global).unwrap();
    assert_eq!(read_raw_mock_key_value().unwrap(), "main-secret");
    quick_fields(&global, "", "");
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Endpoint,
        "https://main.example/v1",
    )
    .unwrap();
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Model,
        "main-model",
    )
    .unwrap();
    let QuickPrepareOutcome::Ready(fallback) =
        prepare_context_reference_call(Some(&global), None, "句", QuickTranslateTrigger::Manual)
            .unwrap()
    else {
        panic!("main fallback ready")
    };
    assert_eq!(fallback.api_key, "main-secret");
    assert_eq!(fallback.model, "main-model");
    drop(global);
    cleanup_dir(&dir);
}

#[test]
fn partial_quick_configuration_rejects_before_either_key_read_or_fallback() {
    use thoixao_lib::commands::aiconfig::quick_ai_config_get;
    use thoixao_lib::commands::aitranslate::{
        QuickPrepareOutcome, QuickTranslateTrigger, prepare_context_reference_call,
        prepare_quick_connection_check,
    };
    let _lock = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let dir = temp_dir("quick-partial");
    let global = open_global(&dir);
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Endpoint,
        "https://main.example/v1",
    )
    .unwrap();
    ai_config_save_field(
        Some(&global),
        None,
        AiConfigTier::Global,
        AiConfigField::Model,
        "main",
    )
    .unwrap();
    for (endpoint, model) in [("https://quick.example/v1", ""), ("", "quick")] {
        quick_fields(&global, endpoint, model);
        inject_one_shot_keychain_error();
        deny_quick_key();
        assert!(matches!(
            prepare_context_reference_call(
                Some(&global),
                None,
                "句",
                QuickTranslateTrigger::Manual
            )
            .unwrap(),
            QuickPrepareOutcome::NotConfigured
        ));
        assert!(matches!(
            prepare_quick_connection_check(Some(&global)).unwrap(),
            thoixao_lib::commands::aitranslate::ConnectionCheckPrep::NotConfigured
        ));
        let wire = quick_ai_config_get(Some(&global)).unwrap();
        assert_eq!(wire.ready, Some(false));
        assert_eq!(wire.key_configured, None);
        assert!(
            matches!(
                read_raw_mock_key_value(),
                Err(keyring_core::Error::Invalid(_, _))
            ),
            "main account was read by the status read"
        );
        assert!(
            !matches!(
                quick_entry().get_password(),
                Err(keyring_core::Error::Invalid(_, _))
            ),
            "the status read of an incomplete configuration must ask the quick account"
        );
    }
    drop(global);
    cleanup_dir(&dir);
}

#[test]
fn quick_auto_requires_dedicated_fields_and_clearing_either_resets_saved_opt_in() {
    use thoixao_lib::commands::aiconfig::quick_ai_config_set_auto;
    use thoixao_lib::commands::aitranslate::{
        AiTranslateActivityWire, QuickTranslateOutcomeWire, QuickTranslateTrigger, quick_auto_gate,
    };
    use thoixao_lib::core::scope::store::load_global_config;
    let dir = temp_dir("quick-auto");
    let global = open_global(&dir);
    let idle = AiTranslateActivityWire::default();
    let gate = || quick_auto_gate(Some(&global), &idle, QuickTranslateTrigger::Auto).unwrap();
    assert!(!load_global_config(&global).unwrap().quick_translate_auto());
    assert_eq!(gate(), Some(QuickTranslateOutcomeWire::AutoOff));
    assert!(quick_ai_config_set_auto(Some(&global), AiConfigTier::Global, true).is_err());
    assert!(quick_ai_config_set_auto(Some(&global), AiConfigTier::Work, false).is_err());
    quick_fields(&global, "https://quick.example/v1", "quick-model");
    quick_ai_config_set_auto(Some(&global), AiConfigTier::Global, true).unwrap();
    assert_eq!(gate(), None);
    let active = AiTranslateActivityWire {
        revision: 1,
        active_count: 1,
    };
    assert_eq!(
        quick_auto_gate(Some(&global), &active, QuickTranslateTrigger::Auto).unwrap(),
        Some(QuickTranslateOutcomeWire::Paused)
    );
    assert_eq!(
        quick_auto_gate(Some(&global), &active, QuickTranslateTrigger::Manual).unwrap(),
        None
    );
    for (endpoint, model) in [("", "quick-model"), ("https://quick.example/v1", "")] {
        quick_fields(&global, endpoint, model);
        assert!(!load_global_config(&global).unwrap().quick_translate_auto());
        assert_eq!(gate(), Some(QuickTranslateOutcomeWire::AutoOff));
        assert!(quick_ai_config_set_auto(Some(&global), AiConfigTier::Global, true).is_err());
        quick_fields(&global, "https://quick.example/v1", "quick-model");
        assert_eq!(gate(), Some(QuickTranslateOutcomeWire::AutoOff));
        quick_ai_config_set_auto(Some(&global), AiConfigTier::Global, true).unwrap();
    }
    drop(global);
    cleanup_dir(&dir);
}

#[cfg(target_os = "macos")]
#[test]
fn configured_status_asks_the_store_to_search_and_never_reads_the_secret() {
    use thoixao_lib::commands::aiconfig::{quick_ai_config_get, quick_ai_config_save_key};
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-search-only");
    let global = open_global(&root);
    reset_key_to_not_configured();
    quick_ai_config_delete_quick_key(&global);
    ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-main")
        .expect("luu khoa chinh that bai");
    quick_ai_config_save_key(Some(&global), AiConfigTier::Global, "sk-quick")
        .expect("luu khoa nhanh that bai");

    let reads_before = SECRET_READS.load(Ordering::SeqCst);
    let searches_before = SEARCHES.load(Ordering::SeqCst);
    let main = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    let quick = quick_ai_config_get(Some(&global)).expect("doc quick that bai");

    assert_eq!(main.key_configured, Some(true));
    assert_eq!(quick.key_configured, Some(true));
    assert!(
        SEARCHES.load(Ordering::SeqCst) >= searches_before + 2,
        "ca hai lenh phai hoi bang search"
    );
    assert_eq!(
        SECRET_READS.load(Ordering::SeqCst),
        reads_before,
        "phep kiem da cau hinh khong duoc doc bi mat"
    );

    quick_ai_config_delete_quick_key(&global);
    drop(global);
    cleanup_dir(&root);
}

#[cfg(target_os = "macos")]
fn quick_ai_config_delete_quick_key(global: &Store) {
    thoixao_lib::commands::aiconfig::quick_ai_config_delete_key(Some(global), AiConfigTier::Global)
        .expect("xoa khoa nhanh that bai");
}

fn entry_in_service(service: &str) -> keyring_core::Entry {
    install_mock_keychain_store_once();
    keyring_core::Entry::new(service, KEYCHAIN_ACCOUNT).expect("tao entry that bai")
}

fn clear_both_services() {
    reset_key_to_not_configured();
    FAIL_NEXT_SET.store(false, Ordering::SeqCst);
    FAIL_NEXT_DELETE.store(false, Ordering::SeqCst);
    for service in [KEYCHAIN_SERVICE, LEGACY_KEYCHAIN_SERVICE] {
        let _ = entry_in_service(service).delete_credential();
    }
}

fn configure_main_provider(global: &Store) {
    ai_config_save_fields(
        Some(global),
        None,
        AiConfigTier::Global,
        &preset_fields("https://global.example.com/v1"),
    )
    .expect("luu ba truong global");
}

fn stored_key_via_connection_check(global: &Store) -> Result<Option<String>, ()> {
    use thoixao_lib::commands::aitranslate::{ConnectionCheckPrep, prepare_connection_check};
    match prepare_connection_check(Some(global), None, AiConfigTier::Global) {
        Ok(ConnectionCheckPrep::Ready(prepared)) => Ok(prepared.api_key),
        Ok(ConnectionCheckPrep::NotConfigured) => Ok(None),
        Err(_) => Err(()),
    }
}

// AC11 -- the key only under the legacy service: returned, written to the new service, then
// the legacy entry removed.
#[test]
fn a_key_only_under_the_legacy_service_is_returned_and_moved_to_the_new_service() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-legacy-move");
    let global = open_global(&root);
    clear_both_services();
    configure_main_provider(&global);
    bind_main_key(&global);
    entry_in_service(LEGACY_KEYCHAIN_SERVICE)
        .set_password("sk-cu")
        .expect("dat khoa cu");

    let key = stored_key_via_connection_check(&global).expect("doc khoa that bai");

    assert_eq!(key.as_deref(), Some("sk-cu"));
    assert_eq!(
        entry_in_service(KEYCHAIN_SERVICE)
            .get_password()
            .ok()
            .as_deref(),
        Some("sk-cu"),
        "khoa phai duoc ghi sang service moi"
    );
    assert!(
        matches!(
            entry_in_service(LEGACY_KEYCHAIN_SERVICE).get_password(),
            Err(keyring_core::Error::NoEntry)
        ),
        "muc cu phai bi xoa sau khi doc lai thanh cong"
    );

    clear_both_services();
    drop(global);
    cleanup_dir(&root);
}

// AC11 error handling -- a failed write to the new service or a failed delete of the old one
// only logs; the key is still returned.
#[test]
fn a_failed_write_or_delete_while_moving_the_key_still_returns_it() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-legacy-move-fails");
    let global = open_global(&root);
    clear_both_services();
    configure_main_provider(&global);
    bind_main_key(&global);

    entry_in_service(LEGACY_KEYCHAIN_SERVICE)
        .set_password("sk-cu")
        .expect("dat khoa cu");
    FAIL_NEXT_SET.store(true, Ordering::SeqCst);
    let key = stored_key_via_connection_check(&global).expect("ghi moi loi van phai tra khoa");
    assert_eq!(key.as_deref(), Some("sk-cu"));
    assert!(
        matches!(
            entry_in_service(KEYCHAIN_SERVICE).get_password(),
            Err(keyring_core::Error::NoEntry)
        ),
        "ghi moi that bai thi khong co muc moi"
    );
    assert_eq!(
        entry_in_service(LEGACY_KEYCHAIN_SERVICE)
            .get_password()
            .ok()
            .as_deref(),
        Some("sk-cu"),
        "ghi moi that bai thi muc cu phai con"
    );

    FAIL_NEXT_DELETE.store(true, Ordering::SeqCst);
    let key = stored_key_via_connection_check(&global).expect("xoa cu loi van phai tra khoa");
    assert_eq!(key.as_deref(), Some("sk-cu"));
    assert_eq!(
        entry_in_service(KEYCHAIN_SERVICE)
            .get_password()
            .ok()
            .as_deref(),
        Some("sk-cu"),
        "muc moi da duoc ghi truoc khi xoa cu loi"
    );

    clear_both_services();
    drop(global);
    cleanup_dir(&root);
}

// AC12 -- the user denies the legacy read: keychain error, nothing written or deleted, the
// next read retries.
#[test]
fn a_denied_legacy_read_is_a_keychain_error_that_writes_and_deletes_nothing() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-legacy-denied");
    let global = open_global(&root);
    clear_both_services();
    configure_main_provider(&global);
    bind_main_key(&global);
    entry_in_service(LEGACY_KEYCHAIN_SERVICE)
        .set_password("sk-cu")
        .expect("dat khoa cu");

    entry_in_service(LEGACY_KEYCHAIN_SERVICE)
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock cred")
        .set_error(keyring_core::Error::Invalid("mock".into(), "denied".into()));
    assert!(
        stored_key_via_connection_check(&global).is_err(),
        "tu choi quyen phai la loi keychain"
    );
    assert!(
        matches!(
            entry_in_service(KEYCHAIN_SERVICE).get_password(),
            Err(keyring_core::Error::NoEntry)
        ),
        "khong duoc ghi muc moi"
    );
    assert_eq!(
        entry_in_service(LEGACY_KEYCHAIN_SERVICE)
            .get_password()
            .ok()
            .as_deref(),
        Some("sk-cu"),
        "khong duoc xoa muc cu"
    );

    let key = stored_key_via_connection_check(&global).expect("lan doc sau phai thu lai");
    assert_eq!(key.as_deref(), Some("sk-cu"));

    clear_both_services();
    drop(global);
    cleanup_dir(&root);
}

// AC13 -- "configured" sees a legacy-only key without reading the secret on macOS; delete
// removes both services and a missing side is not an error.
#[test]
fn configured_and_delete_cover_both_services() {
    let _guard = KEYCHAIN_KEY_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = temp_dir("key-legacy-configured-delete");
    let global = open_global(&root);
    clear_both_services();
    entry_in_service(LEGACY_KEYCHAIN_SERVICE)
        .set_password("sk-cu")
        .expect("dat khoa cu");

    let reads_before = SECRET_READS.load(Ordering::SeqCst);
    let status = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(
        status.key_configured,
        Some(true),
        "khoa chi o service cu van la da cau hinh"
    );
    #[cfg(target_os = "macos")]
    assert_eq!(
        SECRET_READS.load(Ordering::SeqCst),
        reads_before,
        "macOS khong doc bi mat khi hoi da cau hinh"
    );
    #[cfg(not(target_os = "macos"))]
    let _ = reads_before;

    ai_config_delete_key(Some(&global), AiConfigTier::Global).expect("xoa khi chi co service cu");
    assert!(matches!(
        entry_in_service(LEGACY_KEYCHAIN_SERVICE).get_password(),
        Err(keyring_core::Error::NoEntry)
    ));
    let status = ai_config_get(Some(&global), None).expect("doc ai_config that bai");
    assert_eq!(
        status.key_configured,
        Some(false),
        "sau khi xoa phai chua cau hinh"
    );

    entry_in_service(KEYCHAIN_SERVICE)
        .set_password("sk-moi")
        .expect("dat khoa moi");
    entry_in_service(LEGACY_KEYCHAIN_SERVICE)
        .set_password("sk-cu")
        .expect("dat khoa cu");
    ai_config_delete_key(Some(&global), AiConfigTier::Global).expect("xoa ca hai");
    for service in [KEYCHAIN_SERVICE, LEGACY_KEYCHAIN_SERVICE] {
        assert!(matches!(
            entry_in_service(service).get_password(),
            Err(keyring_core::Error::NoEntry)
        ));
    }

    clear_both_services();
    drop(global);
    cleanup_dir(&root);
}
