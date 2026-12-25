---
title: 'ai_config_get kiểm khoá API bằng sự tồn tại, không đọc bí mật'
type: bugfix
ticket: ''
created: '2026-12-06'
status: done
blocked_reason: ''
baseline_revision: '6382d5fd79bebdc1c62d3c0a6736b2bd1e8e4e65'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Lượt `ai_config_get` đầu tiên sau khi mở Tác phẩm mất 2,12–2,23 s và trả lỗi. Đo bằng bàn đo wdio, bản debug, có ghi tạm vào `ai_config_get`: `keychain::configured()` gọi `get_password` (đọc bí mật), macOS trả `PlatformFailure` mã -128 "User canceled the operation", vì mục `com.auratranslate.desktop`/`ai_provider_api_key` do một binary khác tạo. Mỗi lần dựng lại binary debug thì danh tính mã đổi. Đo đối chứng: binary đọc mục do chính nó tạo mất 11–15 ms lần đầu, ~2 ms các lần sau (crate tạm, `keyring` 4.1.6). Chỉ đọc thuộc tính trên mục thật từ một binary khác mất 20–50 ms, tính cả thời gian sinh tiến trình, và không bật hộp thoại.

**Decision (Ice, 2026-12-06):** "đã cấu hình" chỉ hỏi keychain có mục hay không (đọc thuộc tính, không đọc dữ liệu). Có mục nhưng không đọc được vẫn tính là đã cấu hình; lỗi lộ ra ở lượt gọi AI. Ice đã chọn hướng này thay vì "không sửa mã" và "dò trước lúc khởi động rồi nhớ kết quả".

**Approach:** Thay thân `configured_account` bằng một lượt tìm theo thuộc tính. `keyring` 4.1.6 không có API này (v1 `Entry` chỉ có get/set/delete), nên trên macOS gọi thẳng `security_framework::item::ItemSearchOptions` (`service` + `account` + `load_attributes(true)`, không `load_data`). Các nền tảng khác giữ đường `keyring`.

🔵 2026-12-06: Ice đổi cơ chế sang `keyring_core::Entry::search` (spec `service` + `user`), không gọi thẳng `security-framework`. Luật và các phương án bị loại ở AD-72.

**Success signal:** cùng bàn đo `e2e/measure/continue-translation-cold.e2e.mjs`, `ai_config_get` lượt đầu dưới ~100 ms trên bản debug và trả đúng `key_configured: Some(true)` khi có mục.

</frozen-after-approval>

## Boundaries & Constraints

**Always:** AD-72 (cả sáu mục Rule) và AD-29. `key_configured: Option<bool>` giữ hình dạng: `None` là chưa rõ, không bao giờ `Some(false)` thay cho lỗi. Vỏ `ai_config_get` giữ thứ tự dò keychain trước khi lấy khoá `OpenWorkState`.

**Never:** đọc dữ liệu của mục trên đường "đã cấu hình" khi kho hỗ trợ search; gọi thẳng `security-framework`; đổi `read`, `set`, `delete`; đổi webview hay hình dạng IPC; dùng `keyring-core` ngoài `keychain.rs` ở production.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| AD-72.1 | Có khoá | Mục tồn tại | `Some(true)`, không lượt đọc bí mật nào | — |
| AD-72.1 | Có mục, không đọc được | Mục tồn tại, macOS chặn đọc | `Some(true)` | Lỗi lộ ra ở lượt gọi AI |
| AD-72.4 | Chưa có khoá | Không mục, hoặc đã xoá | `Some(false)` | — |
| AD-72.4 | Search lỗi | Kho trả lỗi khác | `None`, các trường plaintext vẫn tải | Log tên biến thể |
| AD-72.5 | Kho không có search | `NotSupportedByStore` | Đi đường `get_password` như cũ | Như cũ |
| AD-72.1 | Khoá Dịch nhanh | `KeyAccount::Quick` | Cùng luật, account riêng | — |

## Code Map

- `src-tauri/src/core/aiconfig/keychain.rs:198-212` -- `configured` / `configured_account`. Giữ `entry(account)?` đầu hàm (lắp kho thật, AD-72 mục 3), rồi `keyring_core::Entry::search` với `service` = `KEYCHAIN_SERVICE`, `user` = `account.as_str()`. `NotSupportedByStore` thì quay về khối `get_password` hiện có. Lỗi đi qua `log_keyring_error` (nhận `&keyring::Error`; `keyring::Error` là re-export của `keyring_core::Error`, kiểm khi biên dịch). Sửa doc-comment của `configured` theo nghĩa mới.
- `src-tauri/src/commands/aiconfig.rs:193,447,453,616` -- chỗ gọi; không đổi.
- `src-tauri/Cargo.toml:170-197` -- chuyển `keyring-core = "=1.0.0"` sang `[dependencies]` cạnh `keyring`; thay khối chú thích "KHÔNG BAO GIỜ được khai ở nhánh production" bằng một dòng trỏ AD-72. Giữ phần giải thích thứ tự lắp mock (vẫn đúng cho test).
- `src-tauri/tests/aiconfig_contract.rs:83-148` -- `install_mock_keychain_store_once` cài `keyring_core::mock::Store` trần. `mock.rs:274` `search` trả mọi Cred đã dựng cho cặp (service, user), kể cả đã xoá, và bỏ qua `set_error`. `count_mock_key_entries` (dùng ở 916, 1014) đang gọi search.
- `src-tauri/tests/aiconfig_wire.rs:58-133` -- `PromptedStore` không có `search`, nên đi đường quay về; không đổi, vẫn đo được khoá `OpenWorkState` không bị giữ.
- `src-tauri/tests/aiconfig_keychain_boundary.rs` -- cổng chặn truy cập giá trị thô ngoài `core/aiconfig`; thay đổi nằm trong `keychain.rs` nên không chạm.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/Cargo.toml` -- chuyển `keyring-core` sang `[dependencies]`, sửa chú thích -- AD-72 Hệ quả.
- [x] `src-tauri/src/core/aiconfig/keychain.rs` -- `configured_account` hỏi bằng search, quay về `get_password` khi `NotSupportedByStore` -- AD-72 mục 1–5.
- [x] `src-tauri/tests/aiconfig_contract.rs` -- thay mock trần bằng một kho bọc trong tệp test: `build` giao cho mock và bọc Cred trong một credential đếm lượt `get_secret`; `search` lấy kết quả của mock, gọi `get_password` trên Entry mock bên trong, giữ cái `Ok`, bỏ `NoEntry`, trả lỗi khác (lỗi tiêm qua `set_error` thành lỗi của search) và đếm lượt search. `as_any` của credential bọc trả `as_any` của Cred mock để `inject_one_shot_keychain_error` vẫn downcast được. `count_mock_key_entries` đếm trên kho mock bên trong để giữ nghĩa "0 hoặc 1 Cred".
- [x] `src-tauri/tests/aiconfig_contract.rs` -- ca mới: khi có khoá, `ai_config_get` và `quick_ai_config_get` trả `Some(true)`, số lượt search tăng và số lượt đọc bí mật không đổi. Đối chứng đỏ: trả `configured_account` về `get_password`, chạy lại `cargo test --test aiconfig_contract`.
- [x] `_bmad-output/initiative-auratranslate/deferred-work.md` -- một mục: kho Windows có `search` hay không, và đo `ai_config_get` trên Windows. Chủ: B7.

**Acceptance Criteria:**
- AD-72.2: WHEN `ai_config_get` hỏi trạng thái và kho hỗ trợ search, the system shall không gọi `get_secret` trên credential nào.
- Success signal: WHEN chạy `e2e/measure/continue-translation-cold.e2e.mjs` trên bản debug vừa dựng lại, the system shall trả `ai_config_get` lượt đầu dưới ~100 ms với `key_configured: Some(true)`.

## Implementation Notes

- `mock::Store::search` trả cả Cred đã xoá và bỏ qua `set_error`, nên `aiconfig_contract` lắp `SearchableMockStore` + `CountingCred`; `count_mock_key_entries` đếm trên mock bên trong. `aiconfig_wire` (kho không có search) đi đường quay về, không sửa.
- Đối chứng đỏ: `configured_account` trả về `get_password` thì ca mới đỏ "left: 3, right: 0" (ba lượt đọc bí mật); khôi phục và `touch` tệp.
- `e2e/measure/continue-translation-cold.e2e.mjs` in thêm `key_configured` của `ai_config_get` để đọc được success signal.
- Bàn đo (macOS, bản debug `--features wdio` dựng lại, mục khoá thật do binary khác tạo, 4 lần mở app): `ai_config_get` lượt đầu 215 · 257 · 43 · 183 ms, trước là 2,12–2,23 s; `key_configured=true`. Mỗi lượt `prompt_set_list` và `ai_prompt_read_record` gửi cùng lúc, không chạm keychain, mất đúng bằng nhau (216/216 · 259/258 · 44/43 · 184/184 ms), nên phần còn trên ~100 ms là chờ chung của lô IPC chứ không phải keychain.
- Lượt bàn đo đầu có `read_han_viet` 1377 ms; ba lượt sau 421 · 150 ms, chưa tìm nguyên nhân (ngoài phạm vi).

## Plan Change Log

## Review Triage Log

Lượt 1 (quick): high 0 · medium 0 · low 5 · false 3.
- low · patch: `keychain.rs` đầu module còn câu "chỗ duy nhất gọi tên `keyring`" và "không cơ chế nào liệt được entry", nay sai.
- low · patch: chú thích mới/sửa trong `keychain.rs`, `aiconfig_contract.rs`, `Cargo.toml` viết tiếng Việt nhiều dòng, trái luật chú thích của AGENTS.md.
- low · patch: khối chú thích `[dev-dependencies]` của `Cargo.toml` còn mô tả `keyring-core` là phụ thuộc dev.
- false: "đường lỗi của search không có ca" — `keychain_probe_failure_on_get_surfaces_as_none_not_a_false_configured_state` tiêm `set_error`, `SearchableMockStore::search` đọc Cred mock nên lỗi thành lỗi của search, ca ra `None` và xanh.
- false: "`SECRET_READS` không thấy lượt đọc bên trong kho" — đúng thiết kế; kho Apple thật chỉ `load_attributes` (`apple-native-keyring-store-1.0.1/src/keychain.rs:251-286`).
- false: "không có bằng chứng đối chứng đỏ" — chỉ nói về plan, không phải lỗi mã; đã ghi ở Implementation Notes.
- low · bỏ: e2e measure ngoài Tasks — công cụ đo cho success signal, đã ghi ở Implementation Notes.
- low · bỏ: kho Apple bỏ qua mục thiếu `svce`/`acct` thì ra `Ok(false)` — search đã lọc đúng service và account, khó gặp, sửa phải thêm nhánh.

## Verification

**Commands:**
- `cd src-tauri && cargo test --test aiconfig_contract` -- xanh; ca mới đỏ khi gỡ seam.
- `cd src-tauri && cargo test --test aiconfig_wire` -- xanh (đường quay về).
- `cd src-tauri && cargo test` -- xanh toàn bộ (đổi `Cargo.toml`).
- `npm run tauri build -- --debug --no-bundle --features wdio` rồi `AURA_BENCH_WORK=<.atproj> npx wdio run e2e/wdio.conf.mjs --spec e2e/measure/continue-translation-cold.e2e.mjs` (Vite chạy sẵn) -- `ai_config_get` lượt đầu dưới ~100 ms.
