---
title: 'Khoá API ghi nhớ nhà cung cấp đã lưu cho nó, không gửi khoá sang hãng khác; trạng thái khoá Dịch nhanh không còn "không trả lời" khi thiếu mô hình'
type: bugfix
ticket: ''
created: '2026-12-12'
status: built
baseline_revision: '1db7f7fa7e7653fe9882dc9a189eaab066b0a753'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-auratranslate/plan-luu-danh-sach-mo-hinh-va-gia.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Keychain giữ một khoá chính và một khoá Dịch nhanh, không biết khoá là của hãng nào. Đổi sang xAI rồi bấm "Tải danh sách mô hình" thì app gửi khoá OpenAI/Gemini cũ cho xAI, báo "Nhà cung cấp từ chối khoá API đã lưu" trong khi ô khoá trống: người dùng không hiểu, và khoá của hãng này rò sang hãng khác. Cùng màn hình, dòng "Không kiểm tra được — keychain của hệ điều hành không trả lời" hiện ra vì `quick_ai_config_get` gán cứng `key_configured: None` khi cấu hình Dịch nhanh `Incomplete` (có endpoint, chưa có mô hình — đúng trạng thái sau khi bấm nút hãng), keychain không hề được hỏi.

**Approach:** Ice chọn B (2026-12-12): giữ đúng hai entry keychain như hôm nay; lúc lưu khoá, ghi vào `global.db` khoá đó là của nhà cung cấp nào. Trước mọi lượt gửi khoá ra mạng, nhà cung cấp của lượt gọi khác nhà cung cấp của khoá ⇒ không gửi, báo câu nói rõ hai hãng. Trạng thái khoá Dịch nhanh hỏi keychain cả khi cấu hình `Incomplete`.

**Success signal:** Lưu khoá OpenAI ở Dịch nhanh, bấm nút xAI: dòng dưới ô khoá hiện "Khoá đã lưu là của OpenAI — dán khoá xAI rồi bấm Lưu khoá" ngay, không có dòng "keychain không trả lời"; bấm "Tải danh sách mô hình" hiện cùng câu đó và nhật ký "Đã gọi ra mạng" không có hàng mới tới `api.x.ai`.

## Boundaries & Constraints

**Always:**
- Hai entry keychain giữ nguyên (`keychain.rs` §một entry cho toàn ứng dụng, AD-29). Khoá không qua IPC; chỉ tên nhà cung cấp của khoá qua IPC.
- Bản ghi nhà cung cấp của khoá chính và khoá Dịch nhanh tách riêng, chỉ ở tầng Global, ghi trong cùng lệnh lưu khoá (sau khi keychain ghi thành công), xoá trong cùng lệnh xoá khoá. Webview không có lệnh nào ghi được nó.
- So khớp: id nhà cung cấp (trim, chữ thường) của lượt gọi, sau khi giải hai tầng (ghi đè của Tác phẩm được tính), bằng id đã ghi. Với `custom`, host của endpoint cũng phải bằng host đã ghi.
- Nhà cung cấp không cần khoá (`ollama`, `lmstudio`) không bị chặn.
- Câu báo dùng tên hiển thị của hãng như trên nút chọn hãng; là `IpcError` không thử lại được, hiện ở Cài đặt (tải danh sách, thử kết nối) và ở mọi đường dịch.
- Khoá cũ, lưu trước khi có bản ghi (không biết hãng): không gửi, báo "Chưa biết khoá đã lưu là của hãng nào — dán lại khoá <hãng đang chọn> rồi bấm Lưu khoá". Lý do: đoán theo hãng đang chọn sai đúng ở ca của Ice (đã đổi sang xAI mà khoá là OpenAI); cái giá là mỗi người dùng cũ dán lại khoá một lần.

**Never:**
- Không đổi tên account keychain, không thêm entry theo hãng (đó là phương án A, Ice không chọn).
- Không thêm migration; không thêm vào `AiConfigField` (test đếm số trường); không lưu trong bảng `config_value` kind `app_config` (lệnh `put_config` của webview ghi được bảng đó).
- Không đọc giá trị khoá để đoán hãng (tiền tố `sk-`, `AIza`…).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| K1 | Cùng hãng | khoá ghi `xai`, lượt gọi `xai` | gửi khoá như hôm nay | — |
| K2 | Khác hãng | khoá ghi `openai`, lượt gọi `xai` (bất kỳ đường nào) | 0 kết nối ra mạng | lỗi "Khoá đã lưu là của OpenAI — dán khoá xAI rồi bấm Lưu khoá" |
| K3 | Khoá cũ | keychain có khoá, không có bản ghi | 0 kết nối | lỗi "Chưa biết khoá đã lưu là của hãng nào — …" |
| K4 | Lưu khoá | provider hiệu lực Global là `gemini` | keychain ghi khoá, bản ghi = `gemini` (khoá Dịch nhanh: `quick_provider`) | keychain lỗi ⇒ không ghi bản ghi |
| K5 | Xoá khoá | có bản ghi | keychain xoá, bản ghi xoá | — |
| K6 | Ghi đè Tác phẩm | khoá ghi `openai`, Tác phẩm ghi đè `anthropic` | lượt dịch trong Tác phẩm đó bị chặn như K2 | như K2 |
| K7 | custom khác host | khoá ghi `custom` + `a.example`, lượt gọi `custom` + `b.example` | 0 kết nối | như K2, tên hãng kèm host |
| K8 | Không cần khoá | lượt gọi `ollama`, bản ghi bất kỳ | gọi như hôm nay | — |
| K9 | Trạng thái Dịch nhanh dở dang | `quick_endpoint` có, `quick_model` trống, khoá Dịch nhanh có | `key_configured` đọc từ keychain (true), `key_provider` = hãng đã ghi | keychain lỗi thật ⇒ `None` như hôm nay |
| K10 | Trạng thái lệch hiện trước | mở Cài đặt, khoá ghi `openai`, hãng đang chọn `xai` | dòng dưới ô khoá hiện câu K2, không cần bấm gì | — |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/aiconfig/keychain.rs` -- `KeyAccount::{Main,Quick}` (:152), `set_account`/`delete_account`/`configured_account`/`read_account`. Không sửa.
- `src-tauri/src/core/aiconfig/store.rs:98-199` -- các hàm ghi bảng `ai_config` (`write_quick_auto` :149 là khuôn). Thêm ghi/đọc/xoá hai hàng `api_key_provider`, `quick_api_key_provider` (giá trị: id hãng, cộng host khi `custom`), đọc thẳng `global.db`, không qua resolver hai tầng (project.db cũng có bảng `ai_config`).
- `src-tauri/src/commands/aiconfig.rs` -- `ai_config_save_key` :248 / `ai_config_delete_key` :264, `quick_ai_config_save_key` :540 / `quick_ai_config_delete_key` :550: hôm nay không biết hãng và không chạm DB; wire shell (:591-:691) cần `Store`. `ai_config_get` :609 (`AiConfigGetWire` :128) và `quick_ai_config_get` :420 (`QuickAiConfigGetWire` :410): thêm `key_provider: Option<String>`; nhánh `Incomplete` :438-445 phải hỏi `configured_account(Quick)`. `provider_needs_key` :396.
- `src-tauri/src/commands/aitranslate.rs` -- cửa duy nhất của khoá chính: `ApiKeySource::api_key(provider)` :1837 (nguồn `read_stored_api_key` :1799, `read_now` :1827, `prepare_with_api_key` :1856 chạy hai lượt). Khoá Dịch nhanh: `read_quick_api_key` :1172 (dedicated đọc thẳng `KeyAccount::Quick`, không dedicated đi qua cửa chính). Chỗ gọi: dịch một câu :495, gửi lại :571, lô :736, `resolve_call_settings_with_key` :2857, thử kết nối :1926, danh sách :2136, `prepare_quick_*` :1192/:1230/:2153; `proofread.rs:243`. Endpoint của lượt gọi có sẵn ở mọi chỗ này.
- `src-tauri/src/core/i18n/mod.rs` -- `message_keys!` :62, khai tham số (khuôn `AiConfigTestPaymentRequired` :755); `src/i18n/vi.json` câu `err.*`.
- `tests/aiconfig_keychain_boundary.rs:199` -- chỉ `commands/aitranslate.rs` được đọc giá trị khoá ngoài `core/aiconfig`; không thêm chỗ đọc khoá mới.
- Webview: `src/config/aiconfig.ts` (:124 map `key_configured`), `src/aiConfigState.ts` (`applyReadiness` :287, `aiConfigEffectiveProvider` :180), `src/SettingsOverlay.vue` (dòng trạng thái :325/:728); `src/config/quickAiConfig.ts`, `src/quickAiConfigState.ts`, `src/SettingsQuickAiSection.vue` (`keyStatus()` :57). Tên hiển thị hãng: nhãn nút chọn hãng hiện có trong `vi.json`.
- `tests/ipc_contract.rs` -- khoá tên trường wire, cập nhật cho `key_provider`.

## Tasks & Acceptance

**Execution:**
- [x] Phase 1 · `core/aiconfig/store.rs` -- ghi/đọc/xoá bản ghi hãng của khoá chính và khoá Dịch nhanh (giá trị `<id>` hoặc `custom|<host>`).
- [x] Phase 1 · `commands/aiconfig.rs` -- bốn lệnh lưu/xoá khoá ghi/xoá bản ghi (K4, K5); hai lệnh get trả `key_provider`; nhánh `Incomplete` hỏi keychain (K9).
- [x] Phase 1 · `commands/aitranslate.rs`, `core/i18n/mod.rs`, `src/i18n/vi.json` -- chặn ở `ApiKeySource::api_key` (nhận thêm endpoint của lượt gọi) và `read_quick_api_key`, trước khi trả khoá: K2, K3, K6, K7, K8; hai `MessageKey` mới (khác hãng: `key_provider`, `provider`; chưa biết: `provider`).
- [x] Phase 2 · webview -- typing `key_provider`; dòng dưới ô khoá ở phần AI và Dịch nhanh: khớp ⇒ giữ câu hiện có; lệch ⇒ câu K2; chưa biết ⇒ câu K3 (K10). Dùng tên hiển thị hãng.
- [x] Phase 3 · test Rust (tệp mới `tests/key_provider_contract.rs`): K1–K9, mỗi đường gửi (danh sách, thử kết nối, một câu, lô, dịch nhanh, rà soát) chứng minh 0 kết nối bằng listener cục bộ như `model_price_contract.rs`; vitest K10 cho cả hai phần. Đối chứng đỏ: gỡ thật phép so ở `ApiKeySource::api_key`, ca K2 đường một câu phải đỏ vì có kết nối. Chạy đủ bộ một lần (đổi wire IPC, `lib.rs` nếu chạm).

**Acceptance Criteria:**
- WHEN lưu khoá thành công, the system shall ghi hãng hiệu lực tầng Global (khoá chính) hoặc `quick_provider` (khoá Dịch nhanh) trước khi lệnh trả về.
- WHILE hãng của lượt gọi khác hãng đã ghi hoặc chưa có bản ghi, the system shall không mở kết nối nào tới endpoint của lượt gọi.
- WHEN mở Cài đặt, the system shall hiện trạng thái khoá đúng với hãng đang chọn mà không gọi mạng.

## Implementation Notes

- Bản ghi hãng ở hai hàng cố định `api_key_provider`/`quick_api_key_provider` của bảng `ai_config` trong `global.db`; `load_ai_config_rows` loại hai hàng này nên chúng không vào resolver hai tầng hay `fields` của wire.
- Lưu khoá: xoá bản ghi cũ ⇒ ghi keychain ⇒ ghi bản ghi mới (chỉ khi khác rỗng). Mọi lỗi giữa chừng để lại "chưa biết", không bao giờ khớp nhầm hãng cũ.
- Chặn ở `ApiKeySource::api_key` (khoá chính) và `read_quick_api_key` (khoá Dịch nhanh dedicated), chỉ khi keychain thật có khoá; không có khoá vẫn là NotConfigured.
- `IpcError` mang bản ghi thô (`openai`, `custom|host`); tên hiển thị chỉ ở webview (`src/config/keyProviderLabel.ts`, dùng chung cho `tError` và dòng trạng thái), không có danh sách tên hãng trong Rust.
- Host của `custom` lấy qua `core::webimport::assets::host_of` (cổng `webimport_boundary` cấm `reqwest::Url` trong `core/aiconfig`).
- Test cũ gọi lệnh lưu khoá nay cần `Store` và bản ghi hãng khớp (`tests/support/key_provider.rs`); lô dùng `AiTranslateScope::Selection` vì `Chapter` bỏ đoạn đã dịch nên không đọc khoá.
- Đối chứng đỏ: xoá lời gọi `check_key_provider` trong `ApiKeySource::api_key` làm đỏ k2, k3, k6, k7.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick, 2026-12-12): 10 phát hiện — high 0 · medium 1 · low 6 · false 2 · maybe-false 1.
- R1 low · patch — `quick_ai_config_save_key`/`global_key_provider_record`: hãng trống lúc lưu ghi bản ghi `""`; `check_key_provider` coi `Some("")` là lệch hãng với tên trống, webview coi là chưa biết.
- R2 medium · patch — lưu khoá ghi keychain trước, bản ghi sau; ghi bản ghi lỗi thì khoá mới nằm cạnh bản ghi CŨ và vẫn được gửi cho hãng cũ (đúng lỗi rò mà plan chặn).
- R3 maybe-false · reject — lưu khoá không đẩy bản nháp trường trước; cần xác định ô endpoint có ghi khi mất tiêu điểm trước cú bấm Lưu khoá không. Nếu đúng chỉ low (bản ghi lệch ⇒ chặn, không rò).
- R4 low · reject — phần Dịch nhanh ở chế độ dùng cấu hình chính không hiện câu lệch; phần AI cùng màn hình đã hiện, sửa cần nối trạng thái hai phần.
- R5 low · patch — tên hãng trong lỗi Rust là danh sách riêng (`provider_display_name`), lệch nhãn nút ("Ollama · máy này", "Endpoint khác") và bỏ tên hãng ở `custom` trái K7 "tên hãng kèm host".
- R6 low · reject — host bỏ cổng nên hai endpoint `custom` cùng máy khác cổng coi là một; hiếm, sửa phải đổi cả hai bộ phân tích URL.
- R7 false — `tests/ipc_contract.rs` không khoá trường của `AiConfigGetWire`/`QuickAiConfigGetWire` (grep 0 dòng), không có gì để cập nhật.
- R8 false — đối chứng đỏ đã làm ở Phase 3: xoá lời gọi `check_key_provider` trong `ApiKeySource::api_key` làm đỏ k2, k3, k6, k7 (handoff).
- R9 low · patch — doc comment mới trên `key_provider` của hai wire, `KeyProviderSlot`, `key_provider_record`, `aiConfigKeyProvider` nhắc lại chữ ký, trái AGENTS.md §Code comments.
- R10 low · reject — câu `settings.ai_config.key_status_*` trùng nguyên văn `err.ai_config.key_provider_*`; cố ý để K2/K3/K10 cùng một câu.

## Design Notes

- Bản ghi trong bảng `ai_config` của `global.db` (cạnh `quick_*`), hai hàng cố định, không migration. Đọc kèm lúc đọc khoá, không giữ `Store` lock trong lúc chờ keychain (giữ nguyên lý do của `prepare_with_api_key`).
- Dịch nhanh không dedicated dùng khoá chính ⇒ so với bản ghi khoá chính.
- Ca của Ice sau bản này: khoá Dịch nhanh là OpenAI, chưa có bản ghi ⇒ thấy câu K3; dán khoá xAI, Lưu khoá ⇒ bản ghi `xai`, danh sách tự tải.

## Verification

**Commands:**
- `cd src-tauri && cargo test --test key_provider_contract --test ipc_contract --test ipc_argument_contract --test aiconfig_contract --test aiconfig_keychain_boundary --test ai_translate_contract --test connection_check_contract --test model_price_contract --test quick_translation_contract` -- xanh.
- `npx vitest run tests/frontend/aiConfigState.test.ts tests/frontend/quickAiConfig.test.ts` cùng tệp vitest mới -- xanh, không có dòng Errors.
- `npx vue-tsc --noEmit`, `npm run check:i18n` -- thoát 0.
- Đủ bộ một lần cuối Phase 3 -- xanh.
