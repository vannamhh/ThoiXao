---
title: 'Lưu danh sách mô hình và giá vào global.db, dòng chi phí đọc giá đã lưu, báo đúng khoá sai khi Google trả 400'
type: feature
ticket: ''
created: '2026-12-12'
status: done
baseline_revision: '1ab943abcbcb4057c853aa5719802501eef9b307'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/initiative-auratranslate/plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Danh sách mô hình (plan `plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md`) chỉ sống trong phiên, nên mỗi lần mở Cài đặt phải tải lại mới thấy. Dòng chi phí sau lượt dịch chỉ đọc bảng đóng gói, nên có thể khác giá vừa đọc ở danh sách. Khi khoá đang lưu không phải khoá Gemini, Google trả 400 "Please pass a valid API key" (đo 2026-12-12 bằng curl với khoá giả, cả dạng `AIza…` lẫn `sk-ant-…`), và app báo câu chung "Máy chủ từ chối yêu cầu kiểm tra (mã trạng thái 400)" thay vì nói khoá bị từ chối.

**Approach:** Lưu kết quả mỗi lượt tải vào `global.db` theo `(provider, endpoint)`. Mở Cài đặt đọc bản lưu, không gọi mạng. Chỉ tải mới khi bấm Cập nhật, hoặc khi vừa lưu khoá mà `(provider, endpoint)` đó chưa có bản lưu. Dòng chi phí tra giá đã lưu trước bảng đóng gói. Mã 400 kèm thông điệp về API key được hiểu là khoá bị từ chối.

**Success signal:** Tải danh sách Gemini một lần, đóng rồi mở lại app: danh sách hiện ngay với "Cập nhật lúc …" và nhật ký "Đã gọi ra mạng" không có hàng mới. Dịch một câu bằng mô hình có giá đọc từ trang: dòng chi phí khớp giá đó.

## Boundaries & Constraints

**Always:**
- AD-75 kể cả dòng 🔵 2026-12-12 thay mục 6 và 7 (Ice): lưu, hiện, tải mới, dòng chi phí.
- Quyết định của Ice (2026-12-12): chưa có bản lưu cho `(provider, endpoint)` thì lưu khoá thành công tự tải một lần; đã có bản lưu thì chỉ nút Cập nhật tải mới. Chọn nhà cung cấp cần khoá vẫn không tự gọi mạng (quyết định sau review F4 của plan trước); chọn nhà cung cấp chỉ đọc bản lưu.
- Quyết định của Ice (2026-12-12): dòng chi phí dùng giá đã lưu ngay trong story này.
- Lỗi khi tải mới giữ nguyên bản lưu cũ trên màn hình, kèm câu lỗi.
- Bảng mới là dữ liệu dẫn xuất; không vào danh sách nội dung người dùng của AD-50 mục 3. Ghi qua `Store::write` (AD-11).
- Không tra được giá ⇒ chi phí `None`, không bao giờ 0. Khoá không qua IPC (AD-29).
- Chuỗi ở `vi.json` (NFR16).

**Never:** không gọi mạng khi mở Cài đặt, khi đổi tầng xem, hay khi chọn nhà cung cấp cần khoá. Không đổi port `TranslationProvider` hay `TranslateRequest`. Không đổi luật lọc, giá hay thứ tự của danh sách. Không coi mọi mã 400 là khoá sai.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| S1 | Mở lại Cài đặt | có bản lưu cho `(provider, endpoint)` hiệu lực | danh sách hiện ngay, "Cập nhật lúc <ngày giờ>", 0 lượt mạng | — |
| S2 | Lần đầu | không có bản lưu, lưu khoá thành công | tải một lần, ghi bản lưu | lỗi ⇒ câu lỗi, không ghi |
| S3 | Đã có bản lưu, lưu khoá mới | bản lưu tồn tại | không tự tải; bấm Cập nhật mới tải | — |
| S4 | Cập nhật lỗi | bản lưu cũ, mạng lỗi hoặc 401/400 | bản lưu cũ vẫn hiện, kèm câu lỗi | bản lưu không bị ghi đè |
| S5 | Đổi nhà cung cấp/endpoint | sang cặp khác | hiện bản lưu của cặp mới, hoặc nút "Tải danh sách" nếu chưa có | 0 lượt mạng |
| S6 | Dòng chi phí có giá lưu | mô hình có giá `page`/`openrouter` trong bản lưu | chi phí = token × giá lưu | — |
| S7 | Dòng chi phí không có giá lưu | không có bản lưu, hoặc mô hình không có giá | giá bảng đóng gói nếu có, không thì `None` | — |
| S8 | Google khoá sai | 400, thân có "API key" | "Nhà cung cấp từ chối khoá API…" (`test_key_rejected`; đường dịch `provider_key_rejected`) | — |
| S9 | 400 khác | 400, thân không nhắc API key | giữ câu `test_refused` như cũ | — |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/store/schema.rs:123, 784, 814, 860` -- `Migration`, câu đầu tài liệu "Mười tám bước…", `GLOBAL_MIGRATIONS` (bước cuối 18 `GENRE_DDL`). Thêm bước 19.
- `src-tauri/src/core/store/mod.rs:97, 790, 827` -- re-export DDL, `Store::write` (một transaction mỗi job), `Store::read` (query_only). Mẫu ghi/đọc: `core/aiconfig/store.rs:38, 98-115`.
- `src-tauri/src/core/ai/models.rs:213` -- `ModelListResult`; thêm hàm thuần (de)serialize bản lưu và tra giá `(model)` trong bản lưu.
- `src-tauri/src/core/ai/pricing.rs` -- `estimate_cost_usd`, `bundled_price`; thêm hàm thuần nhân token với một giá đã tra.
- `src-tauri/src/core/ai/client.rs:451, 576, 719-758` -- `into_translate_usage` gọi `estimate_cost_usd` (bỏ, `cost_usd` để `None` ở client); `get_model_list_body` đã điền `provider_message`.
- `src-tauri/src/commands/aitranslate.rs` -- `connection_check_error` :1875 (thêm nhánh 400 + "API key"); mapper lỗi đường dịch ra `ai_translate.provider_key_rejected` (cùng nhánh); `PreparedTranslateCall` :278, `CallSettings` :553 (thêm giá đã tra); nơi tra: `prepare_translate_call_with_key` :406, `prepare_quick_call` :1145, `prepare_translate_operation` :620 / `resolve_call_settings_with_key` :2610; nơi gắn chi phí: `AiTranslateUsageWire::from` :2282 dùng ở :1461, :1676, :2465; `run_model_list_wire` :2217 nhánh `Listed` :2242 (ghi bản lưu); `ai_config_list_models` :3663, `quick_ai_config_list_models` :3699.
- `src-tauri/src/commands/proofread.rs:196, 357, 400, 430` -- tra giá ở `prepare_proofread_call_with_key`, gắn chi phí ở hai chỗ dựng usage wire.
- `src-tauri/src/lib.rs` -- đăng ký lệnh đọc bản lưu.
- `src/aiModelListState.ts`, `src/AiModelPicker.vue`, `src/aiConfigState.ts`, `src/quickAiConfigState.ts`, `src/config/aiconfig.ts`, `src/config/quickAiConfig.ts`, `src/i18n/vi.json` -- trạng thái danh sách và các trigger (plan trước).
- Test ghim số bước 18 phải thành 19: `tests/store_contract.rs:1221, 1345`, `tests/genre_contract.rs:242`, `tests/pinned_contract.rs:161, 696`, `tests/glossary_contract.rs:3445`, `tests/prompt_set_kind_migration_contract.rs:99, 114`; `tests/segment_contract.rs:799` đọc câu đầu tài liệu migration.

## Tasks & Acceptance

Ba phase, mỗi phase một agent mới, bàn giao qua `handoff-luu-danh-sach-mo-hinh-va-gia-phases.md` (đã xoá 2026-12-26 sau khi plan được ký, còn trong git ở `6c2f340f`).

**Execution:**
- [x] Phase 1 · `src-tauri/src/core/store/schema.rs` + test ghim số bước -- bước 19 `AI_MODEL_LIST_DDL`: `ai_model_list(provider TEXT NOT NULL, endpoint TEXT NOT NULL, listed_at_ms INTEGER NOT NULL, price_status TEXT NOT NULL, price_host TEXT NULL, price_read_at_ms INTEGER NULL, models_json TEXT NOT NULL, PRIMARY KEY (provider, endpoint))`; sửa câu đầu tài liệu và các test ghim 18.
- [x] Phase 1 · `core/ai/models.rs`, `core/ai/pricing.rs`, `core/ai/client.rs` -- hàm thuần chuyển `ModelListResult` ⇄ hàng bản lưu; tra giá `(provider, endpoint, model)` (bản lưu, rồi `bundled_price`); `cost_usd(price, prompt, completion)`; client thôi tính chi phí.
- [x] Phase 1 · `commands/aitranslate.rs`, `commands/proofread.rs`, `lib.rs` -- ghi bản lưu trong nhánh `Listed` (lượt lỗi hoặc huỷ không ghi); lệnh `ai_config_stored_models(tier)` và `quick_ai_config_stored_models()` chỉ đọc `global.db` theo `(provider, endpoint)` hiệu lực, trả cùng hình dạng `listed` cộng `listed_at`, hoặc `none`; tra giá lúc chuẩn bị lượt gọi và gắn `cost_usd` ở mọi chỗ dựng usage wire; nhánh 400 + "API key" ở hai mapper lỗi.
- [x] Phase 2 · webview -- mở Cài đặt, đổi tầng, đổi provider/endpoint, xoá ghi đè: gọi lệnh đọc bản lưu (0 mạng); lưu khoá thành công: tải nếu bản lưu trống; nút ghi "Cập nhật" khi có bản lưu, "Tải danh sách" khi chưa; dòng "Cập nhật lúc <dd/MM/yyyy HH:mm>"; tải mới lỗi giữ danh sách đang hiện kèm câu lỗi (thay hành vi M5 cũ).
- [x] Phase 3 · test Rust: migration 19, ghi/đọc bản lưu, lượt lỗi không ghi đè, lệnh đọc không gọi mạng (đếm seam), S6/S7 ở cả bốn đường dịch (một câu, lô, dịch nhanh, proofread), S8/S9 ở cả hai mapper. Vitest: S1–S5. Chạy đủ bộ một lần (migration, `lib.rs`).

**Acceptance Criteria:**
- WHEN mở Cài đặt có bản lưu, the system shall hiện danh sách mà không ghi hàng nào vào nhật ký "Đã gọi ra mạng".
- WHEN một lượt tải mới thất bại, the system shall giữ nguyên hàng `ai_model_list` cũ.
- WHEN gỡ thật lượt tra bản lưu khỏi bước chuẩn bị lượt dịch một câu, the test S6 shall đỏ vì chi phí rơi về giá bảng đóng gói.

## Implementation Notes

- `TranslateUsage` thêm `split_reported` (client đặt khi nhà cung cấp báo đủ cả token vào lẫn ra); `priced_usage` chỉ tính chi phí khi cờ bật. Suy từ `prompt + completion == total` từng bịa chi phí với 0 cho phần thiếu.
- Giá tra một lần lúc chuẩn bị lượt gọi (`price_per_million` trên `PreparedTranslateCall`/`CallSettings`) ở năm chỗ chuẩn bị, gắn ở năm chỗ kết thúc lượt dịch.
- Bản lưu có nguồn `bundled` không che bảng đóng gói; chỉ giá `page`/`openrouter` đã lưu được ưu tiên.
- Ollama/LM Studio cũng chỉ đọc bản lưu khi được chọn (AD-75 🔵 chỉ có hai trigger tải mới).
- `showStoredAiModelList` trả `'stored' | 'empty' | 'stale' | 'error'`; chỉ `'empty'` mới cho lưu khoá tải mới.
- `listed_at` chỉ có khi hàng đã ghi được vào `global.db`.
- Cổng AD-13 (`ai_boundary.rs`): danh sách tên `core::ai::models` lớp lệnh được dùng nới từ 9 lên 17 cho bề mặt AD-75; `model_store.rs` bỏ `OptionalExtension` để qua `store_boundary`.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick, 2026-12-12): 8 phát hiện — high 0 · medium 1 · low 4 · false 1 · maybe-false 0 (+2 reject low).
- R1 low · patch — `message_names_api_key` chèn ngay dưới khối doc của `openai_client_error_family` (`commands/aitranslate.rs:131-137`), rustdoc gắn cả khối doc cũ vào hàm mới.
- R2 medium · patch — `showStoredAiModelList` trả `false` cả khi lượt đọc bị thay thế lẫn khi không có bản lưu; `loadAiModelListIfUnsaved` coi đó là "chưa lưu" và gọi mạng dù bản lưu tồn tại (trái S3 và AD-75 🔵 "tải mới").
- R3 false — `TranslateUsage.split_reported`: Never chỉ cấm đổi `TranslationProvider` và `TranslateRequest`; trường thêm theo yêu cầu của coordinator để chặn chi phí bịa (Implementation Notes).
- R4 low · reject — lượt tra bảng đóng gói nay khớp cả id có hậu tố ngày hay tiền tố `models/`: cùng một mô hình nên cùng giá, không có hại cụ thể.
- R5 low · patch — `save_listed_models` nuốt lỗi ghi mà wire vẫn trả `listed_at`; màn hình ghi "Cập nhật lúc …" cho một bản lưu không tồn tại.
- R6 low · reject — `showStoredAiModelList` huỷ lượt Cập nhật đang chạy khi đổi tầng và chớp danh sách về rỗng trước lượt đọc; hiếm, sửa cần thêm nhánh so cặp.
- R7 low · reject — hàng có giá trị enum lạ coi như chưa lưu: dữ liệu dẫn xuất, tải lại là hết.
- R8 low · reject — `quickAiConfigStoredModels` không log hình dạng lạ như bản chính; không gây lỗi.

## Design Notes

- **Chi phí tính ở `commands`, không ở port.** `TranslateRequest` không có `provider`, và tra bản lưu cần `global.db`; giá được tra một lần lúc chuẩn bị lượt gọi (nơi đã có `provider`, `endpoint`, `model`) rồi nhân với token khi dựng usage wire. Client chỉ còn trả token.
- **Một hàng mỗi `(provider, endpoint)`, danh sách là JSON.** Bản lưu luôn được đọc và ghi trọn; không truy vấn theo từng mô hình ngoài lượt tra giá, nên không cần bảng con.
- **Nhánh 400 hẹp:** chỉ khi thân lỗi (`provider_message`) chứa "API key" (không phân biệt hoa thường). Google dùng 400 cho khoá sai; 400 của hãng khác vẫn là `test_refused`.

## Verification

**Commands:**
- `npm run build && cd src-tauri && cargo test --test store_contract --test model_list_contract --test pricefetch_contract --test ai_translate_contract --test connection_check_contract --test ipc_contract --test ipc_argument_contract` -- xanh.
- vitest các tệp `aiModelListState`, `aiModelPicker`, `quickAiConfig`, `aiConfigState` -- xanh.
- Đủ bộ một lần cuối Phase 3 (migration, `lib.rs`) -- xanh.

**Manual checks:**
- Nợ `Chủ: Ice` (gộp vào mục của plan trước): khoá Gemini thật, đóng/mở lại app, đi Success signal.
