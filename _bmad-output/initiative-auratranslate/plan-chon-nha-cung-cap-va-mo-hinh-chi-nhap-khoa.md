---
title: 'Cài đặt AI: chọn nhà cung cấp, dán khoá, chọn mô hình từ danh sách có giá'
type: feature
ticket: ''
created: '2026-12-12'
status: done
baseline_revision: 'cd74026039196d900b5d1dee1da152afd8bb5e20'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 1
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mục Dịch nhanh ở Cài đặt chỉ có ba ô chữ trơn (nhà cung cấp, endpoint, mô hình). Người không rành kỹ thuật phải tự tìm URL và mã mô hình. Mục AI chính đã có nút preset nhưng ô mô hình vẫn phải tự gõ, và không có chỗ nào cho biết mô hình nào còn dùng được, giá bao nhiêu hay nên chọn mô hình nào.

**Approach:** Cả hai mục dùng chung một luồng: bấm nút nhà cung cấp (endpoint tự điền), dán khoá API, rồi app gọi `GET {endpoint}/models`, lọc còn mô hình hợp để dịch, và hiện danh sách kèm giá cho mỗi 1M token vào/ra (đọc từ trang giá chính thức của hãng) và nhãn "Đề xuất". Bấm một mô hình là ghi nó. Khoá API là thứ duy nhất người dùng phải tự nhập.

**Success signal:** Từ một cấu hình trống, chọn Gemini → dán khoá → bấm Lưu khoá → bấm một mô hình có nhãn Đề xuất: "Thử kết nối" báo đã kết nối, và người dùng không gõ ký tự nào ngoài khoá.

## Boundaries & Constraints

**Always:**
- AD-15: danh sách mô hình đi qua điểm ra mạng (1), giá đi qua điểm (4), và chỉ chạy theo thao tác người dùng: lưu khoá thành công, nút Tải lại, và chọn Ollama/LM Studio (không cần khoá). Mở Cài đặt không gọi mạng.
- Quyết định của Ice (2026-12-12, sau review F4): chọn một nhà cung cấp cần khoá KHÔNG tự tải danh sách, vì khoá đang lưu có thể là của hãng khác và sẽ bị gửi tới hãng mới.
- Quyết định của Ice (2026-12-12, thay quyết định 2026-09-22): giá đọc qua mạng từ trang giá chính thức của chính hãng đó, theo cùng thao tác tải danh sách. Câu "không bao giờ fetch giá" ở `core/ai/pricing.rs` bị bỏ. Luật của lượt đọc giá là AD-75 (Ice ký 2026-12-12), cả tám mục Rule: module `core/ai/pricefetch/`, allowlist bốn trang, OpenRouter lấy giá từ `/models`, Mistral dùng bảng đóng gói, đọc trượt hiện ra, bảng đóng gói làm dự phòng, giá chỉ nhớ trong phiên, nhật ký mạng có loại "Bảng giá".
- Quyết định của Ice (2026-12-12, câu 2a): mỗi hãng có một mô hình "Đề xuất" chọn tay theo chất lượng/giá cho dịch zh→vi và en→vi. Mô hình mặc định của preset đổi theo mô hình đó.
- Quyết định của Ice (2026-12-12, câu 3): danh sách chỉ hiện mô hình văn bản hợp để dịch. Bỏ mô hình code, giọng nói/âm thanh, ảnh, embedding, kiểm duyệt. Không có nút "Hiện tất cả".
- Quyết định của Ice (2026-12-12, câu 4b): ô endpoint vẫn hiện như bây giờ, điền sẵn theo preset.
- Quyết định của Ice (2026-12-12, câu 5a): cả mục AI chính và mục Dịch nhanh, dùng chung một component.
- Khoá không qua IPC (AD-29). Danh sách mô hình lấy theo cấu hình ĐÃ LƯU, như lượt Thử kết nối.
- Chọn mô hình ghi đúng một trường `model` (hoặc `quick_model`) ở tầng đang xem (AD-18). Chọn preset theo luật của `plan-preset-cau-hinh-ai.md`: giá trị đang lưu khác preset thì hỏi xác nhận trong trang.
- Ô mô hình gõ tay vẫn còn cho Ollama, LM Studio, Endpoint khác và khi lượt tải danh sách lỗi.
- Chuỗi giao diện ở `vi.json` (NFR16). Thao tác được bằng bàn phím (NFR17).

**Never:** không thêm client riêng theo giao thức từng hãng; mọi lời gọi vẫn là API tương thích OpenAI với `Authorization: Bearer`. Không lưu danh sách mô hình xuống đĩa. Không đổi `provider_needs_key`, luật sẵn sàng, hay hành vi của nút Thử kết nối. Không tự đổi mô hình đang lưu thay người dùng.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| M1 | Khoá vừa lưu | provider cloud, endpoint có, khoá lưu thành công | tự tải danh sách; mô hình có giá và Đề xuất đứng đầu | — |
| M2 | Chưa có mô hình | `model` trống | danh sách vẫn tải (chỉ cần endpoint, cộng khoá nếu provider cần) | — |
| M3 | Mô hình đang lưu không có trong danh sách | `model` cũ đã bị hãng gỡ | danh sách hiện, kèm một câu báo mô hình đang lưu không còn trong danh sách | không tự đổi |
| M4 | Id kiểu Gemini | `models/gemini-3.8-flash` | hiện và ghi `gemini-3.8-flash` | — |
| M5 | Khoá sai / mạng lỗi / hết 10 s | 401, timeout | câu lỗi qua `tError`, danh sách cũ bị gỡ (không hiện danh sách của khoá trước), ô gõ tay còn dùng được | lỗi không ghi gì vào cấu hình |
| M6 | Không có giá | id không có hàng trong bảng | "chưa có giá" | — |
| M8 | Trang giá đổi giao diện | bộ đọc ra 0 hàng | câu "Không đọc được bảng giá của <hãng>"; mô hình có trong bảng đóng gói hiện giá bảng kèm ngày, còn lại "chưa có giá" | danh sách mô hình vẫn hiện |
| M9 | Trang giá lỗi mạng | timeout, 5xx, chuyển hướng ra ngoài allowlist | như M8 nhưng câu báo lỗi mạng; nhật ký ghi kết quả | danh sách mô hình vẫn hiện |
| M10 | OpenRouter | provider `openrouter` | giá từ response `/models`, 0 lượt gọi `pricefetch` | — |
| M11 | Mô hình không hợp để dịch | `text-embedding-*`, `whisper-*`, `*-tts`, `gpt-image-*`, `*codex*`, `codestral-*` | không hiện | — |
| M7 | Đang khoá Dịch nhanh | `quickAiConfigLocked` | nút nhà cung cấp, danh sách và nút Tải lại đều tắt | — |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/ai/client.rs:609-730` -- `endpoint_base`, `models_url`, `ModelList`/`ModelEntry` (giữ `id`), `check_model_list` (bỏ tiền tố `models/`, khớp `:latest`), `check_connection` (10 s, trần 4 MiB, Bearer). Tách phần gửi + đọc danh sách thành một hàm dùng chung; `check_model_list` dựng trên nó, hành vi giữ nguyên.
- `src-tauri/src/ports/translation_provider.rs:186-205` -- `ConnectionCheckRequest`, `ConnectionCheckOutcome` (`Copy`), `trait ConnectionCheck`. Thêm một phương thức liệt kê mô hình; không bỏ `Copy` của outcome cũ.
- `src-tauri/src/commands/aitranslate.rs:1102-1116, 1812-1990, 3318-3370` -- `read_quick_api_key`, `prepare_quick_connection_check`, `prepare_connection_check[_with_key](global, open, tier)`, `run_connection_check` (seam test), `ConnectionCheckWire`, bốn lệnh test-connection và generation state để huỷ. Lệnh liệt kê mới tái dùng các seam này nhưng không đòi `model`.
- `src-tauri/src/core/ai/pricing.rs` -- `PRICE_TABLE`, `PRICES_AS_OF`, `estimate_cost_usd` (không đổi hành vi). Viết lại doc-comment đầu tệp theo AD-75; thêm hàm tra hàng theo id cho dự phòng; thêm hàng cho các mô hình Đề xuất và Mistral, đọc từ trang hãng, cập nhật `PRICES_AS_OF`.
- `src-tauri/src/core/ai/pricefetch/` (mới) -- `fetch` (allowlist hằng số, chuyển hướng ra ngoài ⇒ từ chối, 10 s, 4 MiB, không header xác thực) và `parse_anthropic`/`parse_openai`/`parse_gemini`/`parse_xai` thuần. Mẫu tách đôi: `core/webimport/fetcher.rs` + `extractor.rs`.
- `src-tauri/src/core/webimport/domain_log.rs` -- nhật ký phiên của Cài đặt › Quyền riêng tư; thêm loại "Bảng giá" (`src/settingsState.ts:160` `domainLogKindLabelKey` thêm nhánh).
- `src-tauri/tests/webimport_boundary.rs:200-240` -- guard "`reqwest` chỉ trong `core/webimport/` + `core/ai/`" đã cho phép `core/ai/pricefetch/`; không nới guard. Sửa chú thích "điểm ra mạng thứ ba" chỉ trong các dòng đang chạm.
- `src-tauri/src/lib.rs:1437-1440, 1893-1894` -- đăng ký lệnh và generation state.
- `src-tauri/src/commands/aiconfig.rs:396, 487, 580` -- `provider_needs_key` (đọc, không sửa), `quick_ai_config_save_fields`.
- `src/aiConfigState.ts:30-110, 709-770, 800-866` -- `AI_PROVIDERS`, `AI_PROVIDER_PRESETS`, `applyAiConfigPreset`, trạng thái Thử kết nối. Đưa bảng preset ra một module dùng chung để mục Dịch nhanh dùng lại.
- `src/quickAiConfigState.ts`, `src/config/quickAiConfig.ts:19, 84-89`, `src/config/aiconfig.ts:234-270` -- `QUICK_AI_FIELDS`, `commitQuickAiConfigDrafts` (lưu nguyên tử), IPC wrapper và guard kiểu.
- `src/SettingsQuickAiSection.vue`, `src/SettingsOverlay.vue:442-535` -- giao diện hai mục.
- Test: `src-tauri/tests/connection_check_contract.rs`, `aiconfig_wire.rs`, `ipc_contract.rs`; `tests/frontend/aiConfigConnectionTest.test.ts`, `quickAiConfig.test.ts`, `aiConfigState.test.ts`, `settingsOverlayAiConfigTierRender.test.ts`.

## Tasks & Acceptance

Chia bốn phase theo AGENTS.md, mỗi phase một agent mới, bàn giao qua `handoff-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa-phases.md` (đã xoá 2026-12-26 sau khi plan được ký, còn trong git ở `6c2f340f`).

**Execution:**
- [x] Phase 1 · `src-tauri/src/core/ai/client.rs`, `ports/translation_provider.rs` -- tách lượt `GET /models` thành hàm trả `Vec<String>` id (bỏ tiền tố `models/`) và giữ giá OpenRouter khi response có `pricing`; `check_model_list` dựng lại trên nó, hành vi cũ không đổi -- một transport cho cả Thử kết nối và danh sách.
- [x] Phase 1 · `src-tauri/src/core/ai/models.rs` (mới) -- hàm thuần `is_translation_model(id)` (bộ mẫu loại trừ: embed, tts, whisper, audio, realtime, transcribe, speech, image, dall-e, imagen, veo, sora, moderation, code, codex, coder, codestral, devstral, search, computer-use, rerank, guard, ocr) và hàm ghép danh sách: lọc, gắn giá (trang hãng → OpenRouter → bảng đóng gói kèm ngày → `None`), gắn Đề xuất, sắp xếp (Đề xuất, rồi có giá theo giá ra tăng dần, rồi chưa có giá theo tên) -- một chỗ duy nhất quyết định hiện gì.
- [x] Phase 1 · `src-tauri/src/core/ai/pricefetch/`, `pricing.rs`, `domain_log.rs` -- theo AD-75 Rule 1–8 và Code Map.
- [x] Phase 1 · `src-tauri/src/commands/aitranslate.rs`, `src-tauri/src/lib.rs` -- lệnh `ai_config_list_models(tier)` và `quick_ai_config_list_models()` (+ `_cancel`, generation state riêng), chỉ đòi endpoint và khoá khi provider cần, không đòi `model`; wire trả `{ models: [{ id, input_usd_per_million, output_usd_per_million, price_source: 'page'|'openrouter'|'bundled'|null, price_as_of, recommended }], saved_model_listed, price_status: 'read'|'unreadable'|'network_error'|'not_applicable', price_host, price_read_at }`.
- [x] Phase 2 · `src/config/aiProviderPresets.ts` (mới, chuyển từ `src/aiConfigState.ts:30-110`) -- bảng preset dùng chung; `model` của preset là mô hình Đề xuất -- hai mục cùng một nguồn.
- [x] Phase 2 · `src/config/aiconfig.ts`, `src/config/quickAiConfig.ts`, `src/aiModelListState.ts` (mới) -- wrapper IPC + guard kiểu, trạng thái danh sách theo phạm vi (`global`/`work`/`quick`), kích hoạt sau lưu khoá thành công, sau áp preset khi đã có khoá, và nút Tải lại; đổi phạm vi hoặc provider thì gỡ danh sách cũ.
- [x] Phase 2 · `src/AiModelPicker.vue` (mới), `src/SettingsOverlay.vue`, `src/SettingsQuickAiSection.vue`, `src/i18n/vi.json` -- component danh sách (id, giá vào/ra định dạng dấu phẩy, nhãn Đề xuất, "chưa có giá", dòng nguồn giá và giờ đọc, câu M3/M8/M9) đặt cạnh ô mô hình gõ tay; mục Dịch nhanh thay ô provider bằng hàng nút preset, ghi qua `quickAiConfigSaveFields` với hộp xác nhận như mục chính.
- [x] Phase 3 · test Rust: `connection_check_contract.rs` (Thử kết nối không đổi), test mới cho `is_translation_model`, ghép giá và sắp xếp, `pricefetch` allowlist + chuyển hướng + 0 lượt `fetch` khi mở Cài đặt/`ai_config_get`, bốn `parse_*` trên fixture rút gọn lưu 2026-12-12 dưới `src-tauri/tests/fixtures/pricefetch/`, fixture trang đổi giao diện ⇒ 0 hàng, giá ≤ 0 ⇒ `None`, `ipc_contract.rs` cho lệnh mới.
- [x] Phase 3 · vitest: `aiConfigConnectionTest.test.ts`, `quickAiConfig.test.ts`, test mới cho `aiModelListState` và `AiModelPicker` (M1–M11, kích hoạt chỉ theo thao tác, khoá Dịch nhanh tắt hết).

**Acceptance Criteria:**
- WHEN người dùng mở Cài đặt, the system shall gọi 0 lượt `GET /models` và 0 lượt `pricefetch`.
- WHEN người dùng bấm một mô hình trong danh sách, the system shall ghi đúng trường `model` (hoặc `quick_model`) ở tầng đang xem và không chạm trường nào khác.
- WHILE một mô hình không có giá đọc được, the system shall hiện "chưa có giá" hoặc giá bảng đóng gói kèm ngày, và không bao giờ hiện 0.
- WHEN gỡ thật phép kiểm host trong `pricefetch::fetch`, the test allowlist shall đỏ vì host lạ được gọi.

## Implementation Notes

- Trang giá Gemini và xAI chuyển hướng (`ai.google.dev` → `aistudio.google.com/docs/pricing`, `docs.x.ai` → `docs.grok.com/developers/models`); số đo gốc của AD-75 dùng `curl -L` nên không thấy. Ice chọn gọi thẳng URL đích; AD-75 Rule 2 có dòng 🔵.
- Lệnh liệt kê tách khỏi Thử kết nối nhưng chung transport `GET /models`; trait `ModelListing` riêng để fake của `ConnectionCheck` không đổi.
- Giá OpenAI nằm trong JSON `props` của `astro-island` `TextTokenPricingTables`; Gemini nhúng nguồn Markdoc; xAI tính theo đơn vị $0,0001/1M token; Anthropic suy id từ tên hiển thị nên id đời cũ không có hàng.
- `saved_model_listed` là `null` khi chưa lưu mô hình và tính trên danh sách ĐÃ lọc; `price_read_at` là epoch ms.
- Sau review F4, chọn nhà cung cấp cần khoá không tự tải danh sách (Ice); chỉ Ollama/LM Studio tự tải khi chọn.
- Hàng `gemini-3.8-flash` của bảng đóng gói dùng giá từ 2027-01-01 (1,50/7,50) theo chính trang Google, để dòng chi phí không báo thấp hơn hoá đơn.
- Viền đánh dấu mô hình đang chọn trong danh sách bị bỏ vì `controls-adoption.test.ts`; chỉ còn `aria-pressed`.
- Ba sàn của cổng ranh giới nâng theo số tệp mới (`convention_boundary`, `segment_boundary`, `dict_boundary`), cùng `HANDLER_ATTR_FLOOR` của `check-commands.mjs`.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick, 2026-12-12): 12 phát hiện — high 0 · medium 5 · low 5 · false 0 · maybe-false 1 (+1 reject low).
- F1 medium · patch — `pricefetch::fetch` gắn allowlist bằng closure `matches_page(vendor, …)` nhưng không test nào gọi `fetch` hay quét nó; đổi closure thành `|_| true` vẫn xanh (AC4). Sửa: test quét dòng mã của `fetch`.
- F2 medium · patch — `run_model_list` trả `Cancelled` bỏ `price_log`, `run_model_list_wire` trả `Vec::new()`; hop đã kết nối mất khỏi nhật ký (AD-75 Rule 8).
- F3 medium · patch — `clearAiConfigOverride`/`clearAllAiConfigOverrides` (`src/aiConfigState.ts:428,717`) không gỡ danh sách khi xoá ghi đè `provider`/`endpoint`; danh sách của endpoint cũ còn hiện.
- F4 medium · intent_gap → Ice quyết 2026-12-12: bỏ tự tải khi chọn nhà cung cấp cần khoá, giữ phần mã còn lại (không revert) — áp preset khi đã có khoá tự tải danh sách, gửi khoá đang lưu (có thể của hãng khác) tới endpoint mới ngay lập tức; trigger này nằm trong khối frozen ("chọn nhà cung cấp khi đã có khoá").
- F5 low · reject — Ollama/LM Studio tự tải khi chọn: vẫn là cú bấm (AD-15), đọc "khi đã có khoá" là "khi đủ điều kiện"; bản sao `LOCAL_PROVIDERS` lệch được nhưng sửa cần thêm trường wire.
- F6 low · patch — hộp xác nhận preset Dịch nhanh còn mở và bấm Áp dụng không có tác dụng sau khi chuyển sang tầng Work; `watch(quickAiConfigLocked)` có sẵn chỉ cần huỷ hộp.
- F7 low · reject — `applyQuickAiPreset`/`pickQuickAiModel` không đi qua `inFlightSave`; cần blur-commit chen giữa một lượt await, hiếm, sửa thêm cơ chế xếp hàng.
- F8 low · patch — mô hình Đề xuất khai hai nơi (`models.rs` `recommended_model`, `aiProviderPresets.ts` `model`), không test nào buộc hai bên khớp.
- F9 medium · patch — hàng `gemini-3.8-flash` 0.75/3.75 là giá khuyến mại; fixture trang Gemini ghi "$1.50 / $7.50 starting January 1, 2027"; từ 2027-01-01 dòng chi phí tính thấp hơn hoá đơn. Sửa: dùng giá 2027 (thừa hơn thiếu).
- F10 low · patch — chú thích mới trong `pricing.rs` và `models.rs` mang ngày, tên người, nguồn đo, viết tiếng Việt; trái luật chú thích của AGENTS.md.
- F11 low · patch — `saved_model_listed` tính trên danh sách chưa lọc; mô hình đang lưu bị bộ lọc loại (vd `*-codex`) báo `true`, không có câu M3 lẫn hàng.
- F12 maybe-false · reject — khác chữ hoa/`:latest` ở id Đề xuất: reviewer không thấy ca thật; nếu có chỉ là low.

## Design Notes

- **Mô hình Đề xuất = `model` của preset hiện nay** (`claude-sonnet-5-5`, `gpt-6.1-sol`, `gemini-3.8-flash`, `mistral-large-latest`, `grok-4.7`; OpenRouter không có). Không có nguồn công khai nào xếp hạng mô hình đời hiện tại cho zh→vi (`research-llm-translation-cost-and-quality` §D4), nên plan giữ lựa chọn tay đã ký ở `plan-preset-cau-hinh-ai.md`. Ice đổi được ngay tại Checkpoint. Nếu một mô hình Đề xuất không còn trong `/models` của hãng, danh sách không gắn nhãn cho mô hình khác.
- **Lệnh liệt kê tách khỏi Thử kết nối** vì Thử kết nối đòi `model` và báo `ModelMissing` thành lỗi; danh sách phải chạy khi `model` trống (M2). Hai lệnh chung transport (Phase 1 task 1), không chung wire.
- **Preset: gộp, không lặp.** Bảng preset chuyển ra một module; mục Dịch nhanh chỉ dùng `endpoint`/`model`, bỏ qua `temperature`/`maxTokens` vì tầng quick không có hai trường đó.
- **Hai lệnh mới đụng `lib.rs`** ⇒ theo AGENTS.md chạy đủ bộ test một lần ở cuối Phase 3.

## Verification

**Commands:**
- `npm run build && cd src-tauri && cargo test --test connection_check_contract --test ipc_contract --test webimport_boundary` -- xanh; Thử kết nối không đổi.
- `cd src-tauri && cargo test --test model_list_contract --test pricefetch_contract --test ai_boundary` -- xanh (lọc, ghép giá, `pricefetch`, `parse_*`; test nằm ở hai binary tích hợp, không ở `--lib`).
- `npx vitest run tests/frontend/aiConfigConnectionTest.test.ts tests/frontend/quickAiConfig.test.ts` và các tệp vitest mới -- xanh.
- Đủ bộ một lần cuối Phase 3 (lý do: `lib.rs`) -- xanh.

**Manual checks:**
- Nợ `Chủ: Ice`: với khoá thật của Gemini và Anthropic, đi đúng Success signal và xem giá khớp trang hãng.
