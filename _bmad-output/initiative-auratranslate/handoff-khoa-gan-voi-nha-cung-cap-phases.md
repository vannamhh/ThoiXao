# Handoff — plan-khoa-gan-voi-nha-cung-cap

## Phase 1 (Rust) — xong, `cargo check` lib xanh, chưa commit

- `core/aiconfig/store.rs`: `KeyProviderSlot::{Main,Quick}`, `key_provider_record(provider, endpoint)` (`<id>` hoặc `custom|<host>`), `write_/clear_/read_key_provider`. Hai hàng `api_key_provider`, `quick_api_key_provider` trong `ai_config` của global.db; `load_ai_config_rows` LOẠI chúng khỏi kết quả phân giải (không lọt vào `resolve_two_tiers`).
- `commands/aiconfig.rs`: CHỮ KÝ ĐỔI, thêm `global: Option<&Store>` đứng đầu: `ai_config_save_key/delete_key`, `quick_ai_config_save_key/delete_key` (wire shell nhận `app`). Lưu: tính bản ghi từ `provider`/`endpoint` (khoá chính) hoặc `quick_provider`/`quick_endpoint` Global, keychain ghi xong mới ghi bản ghi; xoá: keychain rồi xoá bản ghi. `store_is_missing` nếu không có global.
- Wire get: `AiConfigGetWire.key_provider` và `QuickAiConfigGetWire.key_provider: Option<String>` = BẢN GHI THÔ (`xai`, `custom|host`), chỉ có khi `key_configured == Some(true)` và có bản ghi; `None` ⇒ khoá cũ chưa biết hãng (webview: câu K3). Quick get nhánh `Incomplete` nay hỏi keychain Quick (K9). `key_provider` của Quick luôn đọc slot Quick (khớp `key_configured` của nó).
- `commands/aitranslate.rs`: `ApiKeySource::api_key(global, provider, endpoint)` và `read_api_key(global, provider, endpoint)`, `read_quick_api_key(global, &config)`; chặn qua `check_key_provider` CHỈ khi keychain trả `Some(key)` (không khoá ⇒ vẫn `None`/NotConfigured). Dịch nhanh dedicated so slot Quick, không dedicated so slot Main. `proofread.rs` cập nhật theo. Lỗi `ai_config.key_provider_mismatch` (params `key_provider`,`provider`) / `ai_config.key_provider_unknown` (`provider`), không retry. Tên hiển thị dựng trong Rust (`provider_display_name`; custom ⇒ `Endpoint khác (host)`), trùng nhãn nút trong vi.json.
- `core/i18n/mod.rs` + `src/i18n/vi.json`: hai MessageKey/câu mới.

## Phase 2 (webview)
Typing `key_provider` ở `src/config/aiconfig.ts`, `quickAiConfig.ts`; so với `key_provider_record` phía TS (id trim lowercase; `custom|host`) ở hãng đang chọn; câu K2/K3 dùng chữ y hệt hai câu `err.ai_config.key_provider_*` (hoặc thêm khoá `settings.*` riêng; check:i18n).

## Phase 3 (test) — việc đã biết
- Mọi tệp test gọi `ai_config_save_key/delete_key`, `quick_ai_config_*_key` (aiconfig_contract, ai_translate_contract, ai_translate_wire, ai_batch_wire, ai_proofread_contract, proofread_memory_contract, proofread_instruction_wire, ...) PHẢI đổi chữ ký (thêm `Some(&global)`), và test dịch thật phải có bản ghi khớp hãng, nếu không gặp K3. Gọi `api_key(...)` trực tiếp trong test cũng đổi chữ ký.
- `tests/config_invariants.rs` (~:1633-1643, :2050-2056) khoá nguyên văn chữ ký wire shell của bốn lệnh khoá: cập nhật.
- `tests/ipc_contract.rs`: thêm `key_provider` vào tên trường wire.
- Chưa chạy `cargo check --tests`; chưa có test nào cho K1-K10.

## Coordinator note after Phase 1

- `provider_display_name` no longer carries Vietnamese UI text: a `custom` record renders as its host alone (the host is data). Webview labels for `key_provider` come from `settings.ai_config.provider_<id>` in `vi.json`; a `custom|<host>` record shows the host.

## Phase 2 (webview) — xong; vue-tsc, check:i18n, aiConfigState + quickAiConfig vitest xanh, chưa commit

- Mới `src/config/keyProvider.ts`: `keyProviderRecord` (phản chiếu Rust), `keyStatusLine(keyConfigured, keyProvider, provider, endpoint, resolveLabel)` trả `{key, params}`: khớp/không cần khoá/không có khoá ⇒ ba câu cũ; lệch ⇒ `settings.ai_config.key_status_mismatch`; `key_provider` rỗng khi `key_configured===true` ⇒ `key_status_provider_unknown` (hai khoá mới trong vi.json, chữ y hệt `err.ai_config.key_provider_*`). Nhãn hãng từ `settings.ai_config.provider_<id>`; `custom|host` hiện host.
- `aiConfigState.ts`: `aiConfigKeyProvider`; `config/aiconfig.ts` trả `keyProvider`; `quickAiConfig.ts` `key_provider?` (isWire nhận thiếu/null/string). SettingsOverlay so với provider/endpoint ở tầng đang xem; SettingsQuickAiSection so với bản nháp quick_provider/quick_endpoint, bỏ qua so khi source `main_global`.
- Phase 3: vitest K10 cho cả hai phần chưa viết (nên test `keyStatusLine` trực tiếp + mount hai phần); test cũ không đổi.

## Phase 3 (test) — xong, chưa commit

- Mới `tests/key_provider_contract.rs` (12 ca: K1-K9 + trạng thái get chính), listener cục bộ đếm kết nối; K2/K3 chạy bảy đường (một câu có GỬI THẬT khi prepare Ready, gửi lại, lô, rà soát, danh sách, thử kết nối, Dịch nhanh) + ba đường Dịch nhanh dedicated. Lô dùng `Selection` vì `Chapter` bỏ qua câu đã dịch (kế hoạch rỗng ⇒ không gửi khoá).
- Đối chứng đỏ: gỡ `check_key_provider` trong `ApiKeySource::api_key` ⇒ k2/k3/k6/k7 đỏ; đã khôi phục.
- `tests/support/key_provider.rs` (`bind_main_key`, `scratch_global`): bảy tệp test cũ gọi lệnh khoá bằng store tạm và ghi bản ghi hãng vào global thật của ca sau khi cấu hình.
- `aiconfig_contract`: ca `partial_quick_configuration...` đổi theo K9 (trạng thái dở dang nay hỏi tài khoản Quick, không hỏi Chính). `config_invariants`: chữ ký wire bốn lệnh khoá. `ipc_contract` không cần đổi.
- Vitest: `tests/frontend/keyProviderStatus.test.ts` (K10 cả hai phần + `keyStatusLine`).

## Review fixes (Phase 3)

- Save key: record cleared before `keychain::set`, written after; empty record is never written and an empty stored value reads as `None`.
- `IpcError` params `provider`/`key_provider` now carry raw records; labels resolve in the webview via `src/config/keyProviderLabel.ts` (no i18n import, so `i18n/index.ts` and `keyProvider.ts` both import it one way). `provider_display_name` deleted.
- `bind_main_key` sets provider `custom` when the test left it empty (an empty provider can no longer match a key).
