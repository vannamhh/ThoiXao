//! Bề mặt IPC cho cấu hình nhà cung cấp AI — Story 4.2 (FR68, AD-18) + Story 4.3 (FR65/FR67,
//! NFR11, khoá API trong keychain).
//!
//! Cùng khuôn `commands::cleanup`: hàm thuần nhận `Option<&Store>` (tầng Global) **cộng**
//! `Option<&OpenWork>` (tầng Tác phẩm) trước, `#[tauri::command]` chỉ là vỏ mỏng trong
//! [`wire`]. Năm lệnh: đọc năm trường đã phân giải hai tầng cộng trạng thái khoá API · ghi
//! một trường ở một tầng · trả một trường tầng Tác phẩm về kế thừa · ghi khoá API (Global-only)
//! · xoá khoá API (Global-only).
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 KHOÁ API — LUÔN GLOBAL, TẦNG BỊ TỪ CHỐI Ở ĐÂY, KHÔNG Ở `core/aiconfig/keychain.rs`
//! ─────────────────────────────────────────────────────────────────────────────
//! `core/aiconfig/keychain.rs` không nhận tham số tầng (một entry cho toàn ứng dụng — xem
//! doc-comment đầu tệp đó). [`ai_config_save_key`]/[`ai_config_delete_key`] vẫn nhận
//! `tier: AiConfigTier` — cùng chữ ký [`ai_config_save_field`] — để một yêu cầu tầng Tác
//! phẩm bị TỪ CHỐI TẠI ĐÂY (§Always spec 4.3: "refused at the command layer, not merely
//! hidden in the UI") thay vì chỉ không có nút bấm cho nó trên webview. `tier != Global`
//! trả `AiConfigKeyError::TierNotGlobal` TRƯỚC khi [`validate_key`] hay `keychain::set`/
//! `keychain::delete` chạy — "nothing written and nothing read" (I/O Matrix spec 4.3).
//!
//! ⚠️ Mọi chuỗi trong tệp này viết KHÔNG DẤU — `scripts/check-i18n.mjs` Kiểm A quét
//! `src-tauri/**/*.rs`.

use crate::commands::project::OpenWork;
use crate::core::aiconfig::store::{
    KeyProviderSlot, clear_key_provider, key_provider_record, read_key_provider, write_key_provider,
};
use crate::core::aiconfig::{
    AiConfigField, AiConfigKeyError, AiConfigStoreError, AiConfigTier, DEFAULT_SYSTEM_PROMPT,
    ResolvedField, clear_field, keychain, resolve_two_tiers, validate_field, validate_key,
    write_field, write_fields,
};
use crate::core::i18n::IpcError;
use crate::core::scope::ScopeResolver;
use crate::core::store::{Store, StoreError, StoreKind};

/// Kho `global.db` vắng mặt ⇒ lỗi *mở kho* — cùng khuôn `commands::cleanup::store_is_missing`.
fn store_is_missing() -> IpcError {
    StoreError::OpenFailed {
        store: StoreKind::Global,
        detail: "the global store was never managed; see lib.rs::open_global_store".to_owned(),
    }
    .into()
}

/// Định tuyến `&Store` theo tầng người dùng chọn — `Global` cần `global.db` đã quản lý;
/// `Work` cần một Tác phẩm đang mở.
fn store_for_tier<'a>(
    tier: AiConfigTier,
    global: Option<&'a Store>,
    open: Option<&'a OpenWork>,
) -> Result<&'a Store, IpcError> {
    match tier {
        AiConfigTier::Global => global.ok_or_else(store_is_missing),
        AiConfigTier::Work => open
            .map(|w| &w.store)
            .ok_or_else(|| AiConfigStoreError::WorkTierUnavailable.into()),
    }
}

/// Nhãn tầng trên dây — hình dạng OUTPUT, cùng khuôn `commands::project::CleanupRuleTierWire`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AiConfigTierWire {
    Global,
    Work,
}

impl From<AiConfigTier> for AiConfigTierWire {
    fn from(t: AiConfigTier) -> Self {
        match t {
            AiConfigTier::Global => AiConfigTierWire::Global,
            AiConfigTier::Work => AiConfigTierWire::Work,
        }
    }
}

/// Một trường đã phân giải — hình dạng trả về của [`ai_config_get`]. `shadowed` có mặt
/// (`Some`) đúng lúc `tier == Work` và Global cũng có giá trị cho trường đó
/// (`mockups/settings.html:172`/`:188`/`:200`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AiConfigFieldWire {
    pub field: String,
    pub value: String,
    pub tier: AiConfigTierWire,
    pub shadowed: Option<String>,
}

impl AiConfigFieldWire {
    /// `resolved = None` ⇒ trường chưa được cấu hình ở tầng nào — I/O Matrix "No
    /// configuration anywhere": chuỗi rỗng, `tier: Global` (trạng thái nghỉ, không phải một
    /// ghi đè), `shadowed: None`.
    fn from_resolved(field: AiConfigField, resolved: Option<&ResolvedField>) -> Self {
        match resolved {
            Some(r) => Self {
                field: field.as_str().to_owned(),
                value: r.value.clone(),
                tier: r.tier.into(),
                shadowed: r.shadowed.clone(),
            },
            None => Self {
                field: field.as_str().to_owned(),
                value: if field == AiConfigField::SystemPrompt {
                    DEFAULT_SYSTEM_PROMPT.to_owned()
                } else {
                    String::new()
                },
                tier: AiConfigTierWire::Global,
                shadowed: None,
            },
        }
    }
}

/// Phong bì trả lời của [`ai_config_get`] — **không chỉ một `Vec<AiConfigFieldWire>` trần**,
/// và đó là chủ ý.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 VÌ SAO `work_tier_available` ĐI CÙNG, KHÔNG PHẢI MỘT TRUY VẤN RIÊNG
/// ─────────────────────────────────────────────────────────────────────────────
/// Cùng lý do `commands::glossary::QuickAddLookup` (xem doc-comment của struct đó): webview
/// phải học "có Tác phẩm nào đang mở không" **ngay trong đúng lượt gọi đã đọc
/// `OpenWorkState`**, không phải suy từ một tín hiệu UI khác (`currentMode`). Trước bản vá
/// này, `settingsState.ts::loadAiConfig` tính tầng ghi bằng `currentMode.value !== 'library'`
/// — một proxy chế độ giao diện KHÔNG tương đương `OpenWorkState`: `close_open_work` (duy
/// nhất xoá `OpenWorkState`) chỉ chạy ở nhánh `RunEvent::Exit`, không IPC nào đóng một Tác
/// phẩm, nên `OpenWorkState` có thể còn `Some` trong khi `currentMode` đã quay lại
/// `'library'`. Trường `work_tier_available` ở đây đóng đúng lỗ đó: nó tính TRỰC TIẾP từ
/// `Option<&OpenWork>` của lượt gọi này, không đi qua chế độ UI.
#[derive(Debug, Clone, serde::Serialize)]
pub struct AiConfigGetWire {
    /// `true` ⇔ có một Tác phẩm đang mở, tức tầng [`AiConfigTier::Work`] dùng được cho lượt
    /// `ai_config_save_field` tiếp theo.
    pub work_tier_available: bool,
    /// Sáu trường, hai tầng đã phân giải — luôn đủ [`AiConfigField::ALL`], kể cả trường chưa
    /// ai cấu hình.
    pub fields: Vec<AiConfigFieldWire>,
    /// App-shipped `system_prompt` text. A `system_prompt` field with no row at any tier reads
    /// as this text; an empty `value` there means the user saved it blank (none is sent).
    pub default_system_prompt: &'static str,
    /// `Some(true)`/`Some(false)` ⇔ keychain hệ điều hành trả lời được thăm dò — KHÔNG BAO
    /// GIỜ giá trị thật (§Always spec 4.3: "the frontend may learn only configured / not
    /// configured"). `None` ⇔ keychain TỪ CHỐI trả lời (khoá, quyền bị chặn, không có kho
    /// nền tảng) — 🔴 **KHÔNG được đọc là `false`**: "chưa cấu hình" là một trạng thái bình
    /// thường của epic này, còn "không hỏi được" là một trạng thái KHÁC, và gộp hai trạng
    /// thái đó vào cùng một `false` là đúng lớp lỗi *SILENT EMPTINESS* mà `AGENTS.md` gọi
    /// tên là lớp lỗi trung tâm của kho này ("A value that can be UNKNOWN gets an
    /// `Option`/`NULL`, never a `0` or a `.unwrap_or(0)`") — webview phải vẽ `None` thành
    /// một trạng thái riêng (vd. "không kiểm tra được"), không phải render như "chưa cấu
    /// hình". Khoá là Global-only nên trường này không đi qua [`AiConfigFieldWire`]/
    /// `shadowed` — nó không có khái niệm tầng để mà che.
    pub key_configured: Option<bool>,
    pub key_provider: Option<String>,
    /// Same verdict a translate call reaches (`call_readiness`): `Some(false)` when
    /// endpoint or model is empty or the key is absent, `None` when the key cannot be asked.
    pub ready: Option<bool>,
    /// Unmet conditions behind `ready`, in the order endpoint, model, key. Empty exactly when
    /// `ready` is `Some(true)` or `None`.
    pub not_ready: Vec<AiNotReadyReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AiNotReadyReason {
    EndpointMissing,
    ModelMissing,
    KeyMissing,
}

/// Đọc năm trường, hai tầng đã phân giải, cộng `work_tier_available` và `key_configured` —
/// **hàm thuần**. Luôn trả đủ sáu trường (`AiConfigField::ALL`), kể cả trường chưa ai cấu
/// hình — **kể cả khi keychain từ chối trả lời thăm dò `configured`.**
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔵 SỬA 2026-09-17 (rà lại sau Phase 2) — bản trước làm CẢ LƯỢT GỌI này thất bại khi
/// keychain từ chối trả lời (`keychain::configured().map_err(..)?`). Đó là đọc SAI I/O
/// Matrix spec 4.3, dòng "Keychain refuses": "the section stays usable **and other settings
/// still save**" — `ai_config_get` sập cả lượt thì năm trường plaintext (không đụng gì tới
/// keychain) cũng biến mất theo trên webview (`SettingsOverlay.vue` chỉ vẽ MỘT nhánh:
/// lỗi HOẶC nội dung, không cả hai). Sửa: gói lỗi vào `None` bằng `.ok()` — năm trường vẫn
/// trả đủ, `key_configured: None` là tín hiệu "không hỏi được", KHÁC `Some(false)` ("đã hỏi,
/// chưa cấu hình"). `IpcError` `ai_config.keychain_unavailable` vẫn đúng chỗ Matrix đặt nó —
/// trên hành động GHI/XOÁ ([`ai_config_save_key`]/[`ai_config_delete_key`]), không trên GET.
/// ─────────────────────────────────────────────────────────────────────────────
///
/// # Lỗi
/// - `global.db` vắng mặt ⇒ `store.open_failed`;
/// - `ScopeResolver::apply_override` từ chối (lỗi lập trình) ⇒ `ai_config.scope_error`.
///
/// Keychain từ chối trả lời KHÔNG nằm trong danh sách lỗi ở trên nữa — xem khối 🔵 ngay
/// trên: nó trở thành `key_configured: None`, không một `IpcError`.
pub fn ai_config_get(
    global: Option<&Store>,
    open: Option<&OpenWork>,
) -> Result<AiConfigGetWire, IpcError> {
    // `.ok()`, not `?`: a keychain that refuses must not hide the plaintext fields.
    ai_config_get_with_key(global, open, keychain::configured().ok())
}

/// [`ai_config_get`] with the keychain answer supplied by the caller, so the probe can run
/// before the caller takes the open-Work lock.
pub fn ai_config_get_with_key(
    global: Option<&Store>,
    open: Option<&OpenWork>,
    key_configured: Option<bool>,
) -> Result<AiConfigGetWire, IpcError> {
    let global_store = global.ok_or_else(store_is_missing)?;
    let resolver = open
        .map(|w| w.scope.clone())
        .unwrap_or_else(ScopeResolver::global_only);
    let work_store = open.map(|w| &w.store);
    let resolved = resolve_two_tiers(&resolver, global_store, work_store)?;

    let fields = AiConfigField::ALL
        .iter()
        .map(|&field| AiConfigFieldWire::from_resolved(field, resolved.get(field.as_str())))
        .collect();

    let resolved_value = |field: AiConfigField| {
        resolved
            .get(field.as_str())
            .map(|f| f.value.as_str())
            .unwrap_or_default()
    };
    let (ready, not_ready) = call_readiness(
        resolved_value(AiConfigField::Provider),
        resolved_value(AiConfigField::Endpoint),
        resolved_value(AiConfigField::Model),
        key_configured,
    );

    Ok(AiConfigGetWire {
        work_tier_available: open.is_some(),
        fields,
        default_system_prompt: DEFAULT_SYSTEM_PROMPT,
        key_configured,
        key_provider: saved_key_provider(global_store, KeyProviderSlot::Main, key_configured),
        ready,
        not_ready,
    })
}

fn saved_key_provider(
    global: &Store,
    slot: KeyProviderSlot,
    key_configured: Option<bool>,
) -> Option<String> {
    if key_configured != Some(true) {
        return None;
    }
    read_key_provider(global, slot).ok().flatten()
}

/// Ghi (hoặc thay) khoá API — **hàm thuần**. Chỉ tầng [`AiConfigTier::Global`] được chấp
/// nhận (§Always spec 4.3: "whatever tier the screen is operating in"); một yêu cầu tầng
/// Tác phẩm bị từ chối TRƯỚC khi [`validate_key`] hay `keychain::set` chạy. Giá trị được
/// kiểm bằng [`validate_key`] TRƯỚC khi chạm keychain (§Always spec 4.3: "rejected before
/// any keychain call").
///
/// # Lỗi
/// - `tier != Global` ⇒ `ai_config.key_is_global` — **không đọc, không ghi gì**;
/// - giá trị rỗng/toàn khoảng trắng ⇒ `ai_config.key_invalid_value` — **0 lượt ghi keychain**;
/// - keychain từ chối trả lời ⇒ `ai_config.keychain_unavailable` (retryable).
pub fn ai_config_save_key(
    global: Option<&Store>,
    tier: AiConfigTier,
    value: &str,
) -> Result<(), IpcError> {
    if tier != AiConfigTier::Global {
        return Err(AiConfigKeyError::TierNotGlobal.into());
    }
    let validated = validate_key(value).map_err(AiConfigKeyError::from)?;
    let global = global.ok_or_else(store_is_missing)?;
    let record = global_key_provider_record(global, "provider", "endpoint")?;
    clear_key_provider(global, KeyProviderSlot::Main)?;
    keychain::set(&validated).map_err(AiConfigKeyError::from)?;
    write_record_if_known(global, KeyProviderSlot::Main, &record)?;
    Ok(())
}

fn write_record_if_known(
    global: &Store,
    slot: KeyProviderSlot,
    record: &str,
) -> Result<(), IpcError> {
    if record.is_empty() {
        return Ok(());
    }
    write_key_provider(global, slot, record)?;
    Ok(())
}

fn global_key_provider_record(
    global: &Store,
    provider_key: &str,
    endpoint_key: &str,
) -> Result<String, IpcError> {
    let resolved = resolve_two_tiers(&ScopeResolver::global_only(), global, None)?;
    let value = |key: &str| {
        resolved
            .get(key)
            .map(|f| f.value.as_str())
            .unwrap_or_default()
    };
    Ok(key_provider_record(
        value(provider_key),
        value(endpoint_key),
    ))
}

/// Xoá khoá API — **hàm thuần**. Chỉ tầng [`AiConfigTier::Global`] được chấp nhận, cùng lý
/// lẽ [`ai_config_save_key`]. Xoá khi không có entry nào là THÀNH CÔNG (I/O Matrix spec 4.3:
/// "Delete when none exists" — hậu trạng thái là trạng thái được yêu cầu).
///
/// # Lỗi
/// - `tier != Global` ⇒ `ai_config.key_is_global` — **không đọc, không ghi gì**;
/// - keychain từ chối trả lời ⇒ `ai_config.keychain_unavailable` (retryable).
pub fn ai_config_delete_key(global: Option<&Store>, tier: AiConfigTier) -> Result<(), IpcError> {
    if tier != AiConfigTier::Global {
        return Err(AiConfigKeyError::TierNotGlobal.into());
    }
    let global = global.ok_or_else(store_is_missing)?;
    keychain::delete().map_err(AiConfigKeyError::from)?;
    clear_key_provider(global, KeyProviderSlot::Main)?;
    Ok(())
}

/// Ghi một trường ở tầng `tier` — **hàm thuần**. Giá trị được kiểm bằng
/// [`crate::core::aiconfig::validate_field`] TRƯỚC khi tầng đích được định tuyến hay bất kỳ
/// giao dịch nào mở (§Always spec 4.2).
///
/// # Lỗi
/// - giá trị không hợp lệ ⇒ `ai_config.invalid_value` — **0 lượt ghi**;
/// - tầng đích không sẵn sàng ⇒ `store.open_failed`/`ai_config.work_tier_unavailable`.
pub fn ai_config_save_field(
    global: Option<&Store>,
    open: Option<&OpenWork>,
    tier: AiConfigTier,
    field: AiConfigField,
    value: &str,
) -> Result<(), IpcError> {
    let validated = validate_field(field, value)?;
    let store = store_for_tier(tier, global, open)?;
    write_field(store, field, &validated)?;
    Ok(())
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct AiConfigFieldValue {
    pub field: AiConfigField,
    pub value: String,
}

/// Writes every field at `tier` in one transaction; an empty list, a repeated field or one
/// invalid value is `ai_config.invalid_value` with nothing written.
pub fn ai_config_save_fields(
    global: Option<&Store>,
    open: Option<&OpenWork>,
    tier: AiConfigTier,
    fields: &[AiConfigFieldValue],
) -> Result<(), IpcError> {
    if fields.is_empty() {
        return Err(invalid_value_error("fields"));
    }
    let mut validated: Vec<(AiConfigField, String)> = Vec::with_capacity(fields.len());
    for entry in fields {
        if validated.iter().any(|(seen, _)| *seen == entry.field) {
            return Err(invalid_value_error(entry.field.as_str()));
        }
        validated.push((entry.field, validate_field(entry.field, &entry.value)?));
    }
    let store = store_for_tier(tier, global, open)?;
    write_fields(store, &validated)?;
    Ok(())
}

fn invalid_value_error(field: &str) -> IpcError {
    let mut params = std::collections::BTreeMap::new();
    params.insert("field".to_owned(), field.to_owned());
    IpcError::new(
        "ai_config.invalid_value",
        crate::core::i18n::MessageKey::AiConfigInvalidValue,
        params,
        false,
    )
}

/// Trả một trường TẦNG TÁC PHẨM về kế thừa — **hàm thuần**. Xoá hàng Tác phẩm của `field`;
/// trường sau đó phân giải lại từ Global (I/O Matrix "Clear a Work override"). Luôn nhắm
/// tầng Tác phẩm — trả tầng Global về kế thừa không có nghĩa (không có tầng nào dưới nó).
///
/// # Lỗi
/// chưa có Tác phẩm nào đang mở ⇒ `ai_config.work_tier_unavailable`.
pub fn ai_config_clear_override(
    open: Option<&OpenWork>,
    field: AiConfigField,
) -> Result<(), IpcError> {
    // `global: None` — tầng đích ở đây LUÔN là Work (xem doc-comment), nên nhánh Global của
    // `store_for_tier` không bao giờ chạy; gọi qua nó thay vì chép lại nhánh Work tại chỗ để
    // một lượt sửa luật định tuyến sau này chỉ phải sửa MỘT nơi.
    ai_config_clear_field(None, open, AiConfigTier::Work, field)
}

/// Removes `field`'s row at `tier`; the field then resolves from the tier below, or from the
/// app default at Global. Clearing a row that does not exist succeeds.
pub fn ai_config_clear_field(
    global: Option<&Store>,
    open: Option<&OpenWork>,
    tier: AiConfigTier,
    field: AiConfigField,
) -> Result<(), IpcError> {
    let store = store_for_tier(tier, global, open)?;
    clear_field(store, field)?;
    Ok(())
}

pub(crate) fn endpoint_and_model_set(endpoint: &str, model: &str) -> bool {
    !endpoint.trim().is_empty() && !model.trim().is_empty()
}

/// One verdict and its reasons from the same predicates a translate call uses. A missing key
/// is reported only once endpoint and model are set, and only when the keychain answered
/// `Some(false)`; an unanswered keychain yields `ready = None` with no reasons.
pub(crate) fn call_readiness(
    provider: &str,
    endpoint: &str,
    model: &str,
    key_configured: Option<bool>,
) -> (Option<bool>, Vec<AiNotReadyReason>) {
    let mut reasons = Vec::new();
    if !endpoint_and_model_set(endpoint, model) {
        if endpoint.trim().is_empty() {
            reasons.push(AiNotReadyReason::EndpointMissing);
        }
        if model.trim().is_empty() {
            reasons.push(AiNotReadyReason::ModelMissing);
        }
        return (Some(false), reasons);
    }
    if !provider_needs_key(provider) {
        return (Some(true), reasons);
    }
    match key_configured {
        Some(true) => (Some(true), reasons),
        Some(false) => (Some(false), vec![AiNotReadyReason::KeyMissing]),
        None => (None, reasons),
    }
}

/// Local runtimes (Ollama, LM Studio) run without an API key; every other provider, including
/// an unset or unknown one, needs the stored key.
pub(crate) fn provider_needs_key(provider: &str) -> bool {
    !matches!(
        provider.trim().to_ascii_lowercase().as_str(),
        "ollama" | "lmstudio"
    )
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct QuickAiConfigFieldWire {
    pub field: &'static str,
    pub value: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct QuickAiConfigGetWire {
    pub auto_enabled: bool,
    pub auto_eligible: bool,
    pub fields: Vec<QuickAiConfigFieldWire>,
    pub key_configured: Option<bool>,
    pub key_provider: Option<String>,
    pub source: crate::core::aiconfig::QuickConfigSource,
    pub ready: Option<bool>,
    pub not_ready: Vec<AiNotReadyReason>,
}

pub fn quick_ai_config_get(global: Option<&Store>) -> Result<QuickAiConfigGetWire, IpcError> {
    use crate::core::aiconfig::{QuickAiConfigField, QuickConfigSource, quick_config_source};
    let global = global.ok_or_else(store_is_missing)?;
    let resolved = resolve_two_tiers(&ScopeResolver::global_only(), global, None)?;
    let source = quick_config_source(&resolved);
    let value = |key: &str| {
        resolved
            .get(key)
            .map(|f| f.value.as_str())
            .unwrap_or_default()
    };
    let fields = QuickAiConfigField::ALL
        .iter()
        .map(|field| QuickAiConfigFieldWire {
            field: field.as_str(),
            value: value(field.as_str()).to_owned(),
        })
        .collect();
    let (key_configured, ready, not_ready) = if source == QuickConfigSource::Incomplete {
        let key_configured = keychain::configured_account(keychain::KeyAccount::Quick).ok();
        let (ready, reasons) = call_readiness(
            value("quick_provider"),
            value("quick_endpoint"),
            value("quick_model"),
            key_configured,
        );
        (key_configured, ready, reasons)
    } else {
        let key_configured = keychain::configured_account(keychain::KeyAccount::Quick).ok();
        let (provider, endpoint, model, selected_key) = if source == QuickConfigSource::MainGlobal {
            (
                value("provider"),
                value("endpoint"),
                value("model"),
                keychain::configured().ok(),
            )
        } else {
            (
                value("quick_provider"),
                value("quick_endpoint"),
                value("quick_model"),
                key_configured,
            )
        };
        let (ready, reasons) = call_readiness(provider, endpoint, model, selected_key);
        (key_configured, ready, reasons)
    };
    let auto_eligible = endpoint_and_model_set(value("quick_endpoint"), value("quick_model"));
    let auto_enabled = crate::core::scope::store::load_global_config(global)?
        .quick_translate_auto()
        && auto_eligible;
    let key_provider = saved_key_provider(global, KeyProviderSlot::Quick, key_configured);
    Ok(QuickAiConfigGetWire {
        auto_enabled,
        auto_eligible,
        fields,
        key_configured,
        key_provider,
        source,
        ready,
        not_ready,
    })
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct QuickAiConfigFieldValue {
    pub field: crate::core::aiconfig::QuickAiConfigField,
    pub value: String,
}

pub fn quick_ai_config_save_fields(
    global: Option<&Store>,
    tier: AiConfigTier,
    fields: &[QuickAiConfigFieldValue],
) -> Result<(), IpcError> {
    if tier != AiConfigTier::Global {
        return Err(AiConfigKeyError::TierNotGlobal.into());
    }
    if fields.is_empty() {
        return Err(invalid_value_error("fields"));
    }
    let mut validated = Vec::with_capacity(fields.len());
    for entry in fields {
        if validated.iter().any(|(field, _)| *field == entry.field) {
            return Err(invalid_value_error(entry.field.as_str()));
        }
        let value = crate::core::aiconfig::validate_quick_field(entry.field, &entry.value)
            .map_err(|_| invalid_value_error(entry.field.as_str()))?;
        validated.push((entry.field, value));
    }
    let store = global.ok_or_else(store_is_missing)?;
    crate::core::aiconfig::store::write_quick_fields(store, &validated)?;
    Ok(())
}

pub fn quick_ai_config_set_auto(
    global: Option<&Store>,
    tier: AiConfigTier,
    enabled: bool,
) -> Result<(), IpcError> {
    if tier != AiConfigTier::Global {
        return Err(AiConfigKeyError::TierNotGlobal.into());
    }
    let store = global.ok_or_else(store_is_missing)?;
    if enabled {
        let resolved = resolve_two_tiers(&ScopeResolver::global_only(), store, None)?;
        if !endpoint_and_model_set(
            resolved
                .get("quick_endpoint")
                .map(|v| v.value.as_str())
                .unwrap_or_default(),
            resolved
                .get("quick_model")
                .map(|v| v.value.as_str())
                .unwrap_or_default(),
        ) {
            return Err(invalid_value_error("quick_translate_auto"));
        }
    }
    crate::core::aiconfig::store::write_quick_auto(store, enabled)?;
    Ok(())
}

pub fn quick_ai_config_save_key(
    global: Option<&Store>,
    tier: AiConfigTier,
    value: &str,
) -> Result<(), IpcError> {
    if tier != AiConfigTier::Global {
        return Err(AiConfigKeyError::TierNotGlobal.into());
    }
    let validated = validate_key(value).map_err(AiConfigKeyError::from)?;
    let global = global.ok_or_else(store_is_missing)?;
    let record = global_key_provider_record(global, "quick_provider", "quick_endpoint")?;
    clear_key_provider(global, KeyProviderSlot::Quick)?;
    keychain::set_account(keychain::KeyAccount::Quick, &validated)
        .map_err(AiConfigKeyError::from)?;
    write_record_if_known(global, KeyProviderSlot::Quick, &record)?;
    Ok(())
}

pub fn quick_ai_config_delete_key(
    global: Option<&Store>,
    tier: AiConfigTier,
) -> Result<(), IpcError> {
    if tier != AiConfigTier::Global {
        return Err(AiConfigKeyError::TierNotGlobal.into());
    }
    let global = global.ok_or_else(store_is_missing)?;
    keychain::delete_account(keychain::KeyAccount::Quick).map_err(AiConfigKeyError::from)?;
    clear_key_provider(global, KeyProviderSlot::Quick)?;
    Ok(())
}

pub mod wire {
    #[tauri::command]
    pub fn quick_ai_config_set_auto(
        app: tauri::AppHandle,
        tier: AiConfigTier,
        enabled: bool,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;
        let global = app.try_state::<Store>();
        super::quick_ai_config_set_auto(global.as_deref(), tier, enabled)
    }

    #[tauri::command(async)]
    pub fn quick_ai_config_get(
        app: tauri::AppHandle,
    ) -> Result<super::QuickAiConfigGetWire, IpcError> {
        use tauri::Manager as _;
        let global = app.try_state::<Store>();
        super::quick_ai_config_get(global.as_deref())
    }

    #[tauri::command]
    pub fn quick_ai_config_save_fields(
        app: tauri::AppHandle,
        tier: AiConfigTier,
        fields: Vec<super::QuickAiConfigFieldValue>,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;
        let global = app.try_state::<Store>();
        super::quick_ai_config_save_fields(global.as_deref(), tier, &fields)
    }

    #[tauri::command(async)]
    pub fn quick_ai_config_save_key(
        app: tauri::AppHandle,
        tier: AiConfigTier,
        value: String,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;
        let global = app.try_state::<Store>();
        super::quick_ai_config_save_key(global.as_deref(), tier, &value)
    }

    #[tauri::command(async)]
    pub fn quick_ai_config_delete_key(
        app: tauri::AppHandle,
        tier: AiConfigTier,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;
        let global = app.try_state::<Store>();
        super::quick_ai_config_delete_key(global.as_deref(), tier)
    }

    use super::{AiConfigField, AiConfigGetWire, AiConfigTier};
    use crate::commands::project::OpenWorkState;
    use crate::core::i18n::IpcError;
    use crate::core::store::Store;

    /// `try_state`, không `state()` — cùng lý do mọi vỏ khác của kho: `app.manage(store)`
    /// (`global.db`) và `app.manage(OpenWorkState)` có thể chưa từng chạy.
    /// Async: the OS keychain probe can wait on an unlock prompt.
    #[tauri::command(async)]
    pub fn ai_config_get<R: tauri::Runtime>(
        app: tauri::AppHandle<R>,
    ) -> Result<AiConfigGetWire, IpcError> {
        use tauri::Manager as _;

        // The probe can block on a keychain access prompt; under the open-Work lock that
        // stalls every main-thread command needing the Work, and the whole app freezes.
        let key_configured = super::keychain::configured().ok();
        let global = app.try_state::<Store>();
        let Some(work_state) = app.try_state::<OpenWorkState>() else {
            return super::ai_config_get_with_key(global.as_deref(), None, key_configured);
        };
        let guard = work_state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::ai_config_get_with_key(global.as_deref(), guard.as_ref(), key_configured)
    }

    #[tauri::command]
    pub fn ai_config_save_field(
        app: tauri::AppHandle,
        tier: AiConfigTier,
        field: AiConfigField,
        value: String,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;

        let global = app.try_state::<Store>();
        let Some(work_state) = app.try_state::<OpenWorkState>() else {
            return super::ai_config_save_field(global.as_deref(), None, tier, field, &value);
        };
        let guard = work_state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::ai_config_save_field(global.as_deref(), guard.as_ref(), tier, field, &value)
    }

    #[tauri::command]
    pub fn ai_config_save_fields(
        app: tauri::AppHandle,
        tier: AiConfigTier,
        fields: Vec<super::AiConfigFieldValue>,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;

        let global = app.try_state::<Store>();
        let Some(work_state) = app.try_state::<OpenWorkState>() else {
            return super::ai_config_save_fields(global.as_deref(), None, tier, &fields);
        };
        let guard = work_state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::ai_config_save_fields(global.as_deref(), guard.as_ref(), tier, &fields)
    }

    #[tauri::command]
    pub fn ai_config_clear_override(
        app: tauri::AppHandle,
        field: AiConfigField,
        tier: Option<AiConfigTier>,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;

        let tier = tier.unwrap_or(AiConfigTier::Work);
        let global = app.try_state::<Store>();
        let Some(work_state) = app.try_state::<OpenWorkState>() else {
            return super::ai_config_clear_field(global.as_deref(), None, tier, field);
        };
        let guard = work_state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        super::ai_config_clear_field(global.as_deref(), guard.as_ref(), tier, field)
    }

    /// Async: the OS keychain write can wait on an unlock prompt.
    #[tauri::command(async)]
    pub fn ai_config_save_key(
        app: tauri::AppHandle,
        tier: AiConfigTier,
        value: String,
    ) -> Result<(), IpcError> {
        use tauri::Manager as _;
        let global = app.try_state::<Store>();
        super::ai_config_save_key(global.as_deref(), tier, &value)
    }

    /// Async: the OS keychain delete can wait on an unlock prompt.
    #[tauri::command(async)]
    pub fn ai_config_delete_key(app: tauri::AppHandle, tier: AiConfigTier) -> Result<(), IpcError> {
        use tauri::Manager as _;
        let global = app.try_state::<Store>();
        super::ai_config_delete_key(global.as_deref(), tier)
    }
}
