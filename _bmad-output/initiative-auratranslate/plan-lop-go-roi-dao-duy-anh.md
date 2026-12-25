---
title: 'Lớp từ điển gỡ rời thứ tư: Đào Duy Anh, Hán Việt từ điển giản yếu'
type: feature
ticket: ''
created: '2026-12-01'
status: done
baseline_revision: '11aeaa480fd4ab9057888436b5b046df629795a0'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 1
context:
  - '{project-root}/_bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md#AD-71'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Dự án đã OCR và soát xong *Hán Việt từ điển giản yếu* của Đào Duy Anh (`tools/dict-build/raw/dao_duy_anh/final.jsonl`, 37.903 mục; âm + chữ đúng 60/60 mẫu ngẫu nhiên), nhưng app chưa tra được nguồn này.

**Approach:** Dựng nó thành lớp gỡ rời thứ tư `dao-duy-anh` theo đúng khuôn `tran-van-chanh`: một parser, một phần tử trong `DETACHABLE_LAYERS`, `SourceMeta` + tuyên bố xuất xứ ghi rõ còn bản quyền, mục `[[detachable]]` trong manifest, cập nhật test đếm lớp. Cùng lúc cài AD-71: mỗi tệp gỡ rời mang hạng `dict_meta('priority')`, thứ tự mặc định theo hạng, thứ tự người dùng kéo thả (`dict_sources_order`) ghi đè, và một thứ tự đó quyết cả cuộc đua âm Hán Việt.

**Success signal:** `dict-build --layer dao-duy-anh` ra `dict-dao-duy-anh.db`; tra `革職` trong app (dev) hiện bản ghi nguồn "Đào Duy Anh" với nghĩa "Cách chức…"; xoá tệp đó thì tra cứu vẫn chạy. Tab Hán Việt của `駕` vẫn ra âm Thiều Chửu (giá) khi chưa kéo thả; kéo Đào Duy Anh lên đầu menu Nguồn thì ra `dá`.

## Boundaries & Constraints

**Always:** Gỡ lớp = xoá đúng một tệp (FR36/FR112). Tuyên bố bản quyền nói thẳng: tác giả mất 1988, bảo hộ tới hết 2038, bản số hoá là OCR của chính dự án từ bản quét archive.org, chưa xin phép người giữ quyền. `ghi_chu` của mục đi vào `dict_sense.note` để người tra thấy. `SOURCE_VERSION` = `manifest.source_version` (Kiểm F).

**Never:** Không commit `raw/` hay `.db` (AD-25). Không tải lên Release, không push, không tag. Không thêm mã riêng theo nguồn ở `src-tauri/src/**` hay `src/**` (`dict_boundary.rs`). Không đổi lược đồ bảng (`schema.rs`; `dict_meta` chỉ thêm khoá `priority`). Không viết cứng tên lớp hay hạng ở runtime — hạng chỉ sống ở `DETACHABLE_LAYERS`. Không thêm dòng giải thích trên menu Nguồn. Không sửa PRD trong story này.

**Decisions (Ice, 2026-12-01):**
- Ưu tiên âm Hán Việt: theo **AD-71** (Ice duyệt 2026-12-01): hạng mặc định `thieu-chuu` 10 · `dao-duy-anh` 20 · `tran-van-chanh` 30 · `vietphrase` 40; tệp thiếu hạng đứng sau; lớp nền cuối theo mặc định; thứ tự kéo thả ghi đè cho mọi nguồn kể cả nguồn lớp nền; không thêm dòng giải thích trên menu.
- Phát hành: **như Trần Văn Chánh** — `[[detachable]]` trỏ `dict-v5`, cùng tư thế rủi ro bản quyền; tải Release là việc riêng của Ice.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Từ ghép | `{"read":"cách chức","han":"革職","kind":"từ","gloss":"…"}` | entry `zh`/`革職`, `han_viet="cách chức"`, 1 sense = gloss | — |
| Có lĩnh vực | `"field":"Phật"` | gloss bắt đầu `(Phật) ` như sách in | — |
| Có ghi chú soát | `"ghi_chu":"Sách in 冠軍; sửa theo nghĩa…"` | `sense.note` = ghi_chu | — |
| Thiếu chữ Hán | `"han":""` (vài mục) | bỏ qua, đếm vào báo cáo | `ParseIssue`, không dừng dựng |
| Thiếu gloss | 4 dòng chỉ có `raw` | dùng `raw` làm gloss | rỗng cả hai ⇒ `ParseIssue` |
| Dòng hỏng | JSON lỗi | `ParseIssue{line, reason}` | dựng tiếp |
| Thứ tự mặc định | chưa kéo thả; `駕` có âm ở `thieu-chuu` và `dao-duy-anh` | tab Hán Việt ra âm của `thieu-chuu` (hạng 10 < 20) | — |
| Người dùng ghi đè | `dict_sources_order = "dao-duy-anh"` | âm của `dao-duy-anh` thắng; nhóm bản ghi Đào Duy Anh đứng đầu | — |
| Tệp thiếu hạng | một tệp gỡ rời không có `dict_meta('priority')` | đứng sau mọi tệp có hạng, giữa chúng theo mã | không lỗi |

</frozen-after-approval>

## Code Map

- `tools/dict-build/src/sources/tran_van_chanh.rs` -- khuôn: `SOURCE_CODE`, `SOURCE_VERSION`, `parse<R: BufRead>` → `Iterator<Result<RawEntry,ParseIssue>>`; test `source_code_matches_its_source_meta` (:335)
- `tools/dict-build/src/sources/mod.rs:10,22` -- khai báo module + danh sách trong doc
- `tools/dict-build/src/build.rs:541-560` -- `DETACHABLE_LAYERS`: thêm một phần tử; test `distribution_table_matches_detachable_all_exactly` (:677) đòi cùng thứ tự với `DETACHABLE_ALL`
- `tools/dict-build/src/sources_meta.rs` -- `enum LicenseRef` (:20) + `license_text()` (:48); `TRAN_VAN_CHANH` (:193) làm khuôn; `DETACHABLE_ALL: [_; 3]` (:227) → 4; test `exactly_three_detachable_sources_in_scope_today` (:306)
- `tools/dict-build/src/licenses.rs:23,62` -- `include_str!` tuyên bố; mẫu TVC ghép thêm CC0 — lớp này KHÔNG có CC0
- `tools/dict-build/src/model.rs:15,39` -- `RawEntry`, `RawSense{pos,pos_lang,gloss,note,…}`
- `tools/dict-build/tests/layers.rs` -- :59 len 3→4, :86 danh sách mã, :115 `IN (…)`, :129-188 cô lập từng cặp, :385 4→5, ~:484 4→5; `run_all` đòi fixture thô cho MỌI lớp
- `tools/dict-build/tests/parse.rs:699,758` -- `build_detachable_fixture_db`, ca fixture TVC làm khuôn
- `tools/dict-build/tests/reading_key_real_data.rs:19-24` -- danh sách bốn tên tệp (ignore, dữ liệu thật)
- `src-tauri/tests/dict_boundary.rs:390-401` -- `REAL_SOURCE_CODES: [&str; 10]` → 11
- `tests/frontend/detachableAll.test.ts:10` -- `CODES` phải bằng `DETACHABLE_ALL`
- `dict-manifest.toml:105-108` -- khuôn `[[detachable]]`; `scripts/check-dict-manifest.mjs` (url `…/releases/download/dict-v…/dict-<name>.db`, sha256 64 hex, duy nhất), `scripts/check-dict-build.mjs` Kiểm D/E/F (module phải tên `dao_duy_anh.rs`)
- `NOTICE.txt:12-13,18-29,33-41`; `tools/dict-build/AGENTS.md` ("all four .db"), `tools/dict-build/README.md`, `DATA-REMOVAL.md` -- chỗ ghi số lớp
- `src-tauri/src/core/dict/layer.rs:765` `order_key` + chỗ mở tệp đọc `dict_meta` (`meta` helper ~:755) -- thêm hạng vào khoá sắp: (không-phải-base, thiếu hạng, hạng, mã, đường dẫn)
- `src-tauri/src/core/dict/mod.rs:1167-1186` `priority_order`, tầng gom âm Hán Việt ~:1220-1258 (`or_insert` = hàng đầu thắng) -- nhận `order: &[String]`, sắp hàng theo AD-71 mục 4; sửa doc-comment cũ :1145 ("TVC ưu tiên cao nhất")
- `src-tauri/src/commands/dict.rs:61,76,493-519` -- `source_order`, `order_by_user` (tái dùng luật sắp ổn định); truyền `order` vào đường gom âm
- `src-tauri/tests/dict_sources.rs` -- test bằng `.db` tổng hợp: thêm ca thứ tự theo hạng / ghi đè / thiếu hạng / hai mã cùng xếp / mã không xếp giữ mặc định / nguồn nền không xếp không đi ké nguồn nền đã xếp
- `src-tauri/src/core/glossary/han_viet_suggestion.rs:151,170` `suggest_han_viet_batch` -- nhận `order: &[String]` và truyền xuống `lookup_han_viet`; hai chỗ gọi sản phẩm `core/glossary/store.rs:1763`, `commands/glossary.rs:448` lấy `order` cùng chỗ đang lấy `disabled` (từ `Store`, như `commands/dict.rs::source_order`); test `src-tauri/tests/glossary_han_viet_suggestion_contract.rs` + unit test trong tệp
- `src/panels/dictSourcesState.ts:387-421` `placeDictSource` -- sau khi ghi thứ tự phải gọi `void refreshHanViet()` như `toggleDictSource` (:242), nếu không tab Hán Việt giữ âm cũ
- Không đổi: `src-tauri/tauri.conf.json` (glob `assets/licenses/*.txt`), `src/AttributionOverlay.vue`, `src/config/dict.ts` (đọc từ dữ liệu)

## Tasks & Acceptance

**Execution:**
- [x] `tools/dict-build/src/sources/dao_duy_anh.rs` -- parser JSONL (serde_json đã có) theo Design Notes + unit test cho từng hàng của ma trận
- [x] `tools/dict-build/src/sources/mod.rs`, `src/build.rs` -- đăng ký module, thêm phần tử `DETACHABLE_LAYERS` (raw `["dao_duy_anh","final.jsonl"]`); thêm trường `priority` cho mọi phần tử (10/20/30/40) và ghi `dict_meta('priority')` khi dựng lớp gỡ rời; test đọc lại khoá
- [x] `tools/dict-build/assets/licenses/dao-duy-anh.txt`, `src/licenses.rs`, `src/sources_meta.rs` -- tuyên bố xuất xứ, `LicenseRef::DaoDuyAnh`, `DAO_DUY_ANH` (`license_kind "copyrighted"`, `license_id None`, `gloss_lang Some("vi")`, `source_url` archive.org), `DETACHABLE_ALL` 4 phần tử + sửa test đếm
- [x] `tools/dict-build/tests/fixtures/raw/dao_duy_anh/final.jsonl` + `tests/layers.rs`, `tests/parse.rs`, `tests/reading_key_real_data.rs` -- fixture nhỏ phủ ma trận; nâng mọi số đếm lớp/tệp
- [x] `src-tauri/tests/dict_boundary.rs`, `tests/frontend/detachableAll.test.ts` -- thêm mã `dao-duy-anh`
- [x] `src-tauri/src/core/dict/layer.rs`, `mod.rs`, `commands/dict.rs` -- cài AD-71: hạng trong `order_key`; cuộc đua âm xếp theo TỪNG HÀNG (mã nguồn của hàng), không theo lớp — xem Design Notes; `src-tauri/tests/dict_sources.rs` thêm sáu ca thứ tự (Code Map)
- [x] `src-tauri/src/core/glossary/han_viet_suggestion.rs` + hai chỗ gọi + test -- đề xuất âm Glossary nhận thứ tự người dùng (AD-71 mục 5)
- [x] `src/panels/dictSourcesState.ts` -- `placeDictSource` gọi `refreshHanViet()`; một ca vitest canh lời gọi này nếu có test sẵn cho `toggleDictSource`
- [x] Dựng lại cả bốn lớp gỡ rời (`--layer` từng lớp) → sha256 thật; `dict-manifest.toml`: thêm `[[detachable]]` `dao-duy-anh`, bốn lớp gỡ rời trỏ `dict-v5/…` với sha256 mới; `dict-core.db` giữ nguyên
- [x] `NOTICE.txt`, `tools/dict-build/AGENTS.md`, `tools/dict-build/README.md`, `DATA-REMOVAL.md` -- thêm lớp/ghi số lớp đúng
- [x] Chép `out/dict-dao-duy-anh.db` vào `src-tauri/target/debug/dict/` để thử trong `tauri dev` (không commit)

**Acceptance Criteria:**
- Given `raw/dao_duy_anh/final.jsonl`, when chạy `--layer dao-duy-anh`, then ra `dict-dao-duy-anh.db` và báo cáo số mục ≥ 37.800, số `ParseIssue` khớp số dòng thiếu chữ Hán.
- Given `--layer all`, when dựng xong, then năm tệp `.db` có mặt, mỗi tệp gỡ rời mang `dict_meta('priority')` đúng hạng, `dict-core.db` không mang khoá này.
- Given hai lượt dựng liên tiếp cùng dữ liệu thô, when so sha256, then trùng byte (dựng tái lập được).
- Given app dev có tệp mới, when tra `革職`, then panel Source có bản ghi "Đào Duy Anh" kèm giải nghĩa; when xoá tệp, then tra cứu vẫn chạy và không bản ghi nào của nguồn đó.
- Given một mục có `ghi_chu`, when tra mục đó, then dòng ghi chú hiện dưới giải nghĩa.

## Design Notes

Mỗi dòng JSONL ⇒ đúng một `RawEntry{lang:"zh", headword:han, han_viet:Some(read), …}` với **một** sense: tách nghĩa theo ` - ` dễ cắt nhầm câu có gạch nối nên không tách. `field` ghép thành tiền tố gloss `(Phật) …` (đúng cách sách in; lược đồ không có cột lĩnh vực, nhét vào `pos` sẽ hiện như từ loại). Cùng `han` có thể xuất hiện nhiều lần (chữ cùng âm khác nghĩa hoặc trùng sau soát): giữ cả, mỗi dòng một entry — giống cách các nguồn khác có đầu mục lặp.

**Thứ tự cuộc đua âm Hán Việt (AD-71 mục 4–5).** Với mỗi ký tự, xếp các hàng có âm theo khoá: (mã nguồn của hàng có trong `order` ? vị trí của nó : vô cực, chỉ số lớp của hàng trong thứ tự mặc định). Hàng nhỏ nhất thắng. Như vậy một nguồn nền KHÔNG có trong `order` không đi ké một nguồn nền khác đã được xếp, và lớp gỡ rời chưa xếp giữ thứ tự hạng. `order` rỗng ⇒ đúng thứ tự mặc định (hạng, lớp nền cuối).

**Comment.** Theo `AGENTS.md` §Code comments: mặc định không comment; khi bắt buộc thì tiếng Anh, một-hai dòng, không mã AD/story, không ngày, không banner. Không viết lại comment cũ ngoài dòng mình sửa. README của dict-build nói số lớp đúng với `DETACHABLE_ALL` (bốn lớp: `thieu-chuu`, `vietphrase`, `tran-van-chanh`, `dao-duy-anh`).

`SOURCE_VERSION`: `"OCR dự án từ archive.org han-viet-tu-dien-gian-yeu-dao-duy-anh (bản 2009), soát 2026-12-01, sha256 final.jsonl <12 ký tự đầu>"` — ghim theo nội dung tệp thô vì không có commit nguồn.

## Verification

**Commands:**
- `cd tools/dict-build && cargo test --test layers --test parse` -- expected: xanh
- `cd tools/dict-build && cargo test --lib sources` -- expected: xanh (parser + sources_meta)
- `npm run check:dict && npm run check:dict-manifest` -- expected: xanh
- `cd src-tauri && cargo test --test dict_boundary` -- expected: xanh (cần `npm run build` trước)
- `npx vitest run tests/frontend/detachableAll.test.ts` -- expected: xanh
- `cd src-tauri && cargo test --test dict_sources` -- expected: xanh (sáu ca thứ tự AD-71)
- `cd src-tauri && cargo test --test glossary_han_viet_suggestion_contract && cargo test --lib glossary::han_viet_suggestion` -- expected: xanh
- `cd src-tauri && cargo check --tests` -- expected: mọi test target biên dịch (đổi chữ ký hàm chung)
- `npx vitest run tests/frontend` lọc theo tệp test của `dictSourcesState` -- expected: xanh

**Manual checks:**
- `tauri dev`, tra `革職` và một mục có `ghi_chu` (ví dụ `88-47` 顧恤): bản ghi Đào Duy Anh hiện đúng; tab Hán Việt của `駕` ra "giá", kéo Đào Duy Anh lên đầu menu Nguồn thì ra "dá"; xoá `target/debug/dict/dict-dao-duy-anh.db` ⇒ tra cứu vẫn chạy.

## Implementation Notes

- Vòng 0: dựng thật 37.896 mục từ 37.903 dòng; 7 `ParseIssue` (1 thiếu chữ Hán, 6 rỗng cả gloss lẫn `raw`). Hai lượt dựng cùng sha256.
- Phải chép cả bốn tệp gỡ rời mới vào `target/debug/dict/`: tệp cũ thiếu hạng sẽ xếp sau Đào Duy Anh.
- `革職` trong sách giải nghĩa "Tước chức quan di (révoquer…)", không phải "Cách chức…" như Success signal tạm ghi.
- OCR đọc đầu mục `KHÓA` thành `KHÓÁ` (dấu thanh lặp trên cả `o` lẫn `a`) và `parse2.py` cho qua vì `key()` chỉ lấy dấu đầu: 80 âm tiết, 6 dạng (`hóá` `hòà` `khóá` `họạ` `đóá` `tòà`). Sửa trong `final.jsonl` bằng `scripts/fix_double_tone.py` (giữ dấu trên `o`, bản trước ở `audit/round7/`); sha256 tệp thô `65df5f6c86d8`, `.db` `9a1442b3…`, vẫn 37.896 mục.

## Plan Change Log

- **Vòng 1 (review quick, 2026-12-01).** Phát hiện: (a) cuộc đua âm xếp theo LỚP (min vị trí các mã trong lớp) nên một nguồn nền chưa xếp đi ké nguồn nền đã xếp — trái AD-71 mục 4; (b) đề xuất âm Glossary truyền thứ tự rỗng — trái mục 5; (c) `placeDictSource` không làm mới tab Hán Việt. Sửa plan: Design Notes thêm luật xếp theo hàng; Code Map + Tasks thêm `han_viet_suggestion.rs` và hai chỗ gọi, `dictSourcesState.ts`; Verification thêm ba lệnh; test thứ tự từ ba lên sáu ca; luật comment. Tránh: hai thứ tự khác nhau cho cùng câu hỏi "âm nào" giữa tab Hán Việt, Glossary và menu. **KEEP** (tham chiếu diff vòng 0 ở `/private/tmp/claude-501/-Users-hoangnam-LocalSites-addon-AuraTranslate/98dfc0c0-7fa9-443c-8cb1-f0dfc9b84935/scratchpad/dda-loop0.diff`): parser `dao_duy_anh.rs` và tám unit test; fixture `final.jsonl`; nội dung `assets/licenses/dao-duy-anh.txt`, `DAO_DUY_ANH`, `LicenseRef::DaoDuyAnh`, `dao_duy_anh_license_text`; `DETACHABLE_LAYERS.priority` 10/20/30/40 + `insert_priority` + test khoảng cách hạng; các sửa đếm trong `layers.rs`, `parse.rs`, `reading_key_real_data.rs`; `dict_boundary.rs` 11 mã; `detachableAll.test.ts` chỉ đổi dữ liệu, giữ kiểu nháy đơn không chấm phẩy; `layer.rs` đọc `dict_meta('priority')` và `order_key` (base, thiếu hạng, hạng, mã, đường dẫn); manifest + NOTICE + AGENTS.md; sha256 dựng ra phải trùng vòng 0 nếu mã dựng không đổi.

## Review Triage Log

- Vòng 1 — high 0 · medium 3 · low 4 · false 1 · maybe-false 0
  - medium · bad_plan · thứ tự xếp theo lớp (`priority_order` lấy min vị trí mã trong lớp): lớp nền 7 nguồn, xếp `cvdict` thì âm `unihan` đè `dao-duy-anh` — kiểm ở `mod.rs` `sort_by_key(... .min())`.
  - medium · bad_plan · `suggest_han_viet_batch` gọi `lookup_han_viet(.., &[])` (`han_viet_suggestion.rs:170`); hai chỗ gọi sản phẩm `store.rs:1763`, `commands/glossary.rs:448` không có `order`.
  - medium · patch (gộp loopback) · `placeDictSource` (`dictSourcesState.ts:387-421`) không gọi `refreshHanViet()`, chỉ `toggleDictSource:242` có.
  - low · bad_plan (gộp a) · test ghi đè thiếu ca hai mã cùng xếp và mã không xếp.
  - low · patch (gộp loopback) · comment mới tiếng Việt, có mã AD, banner — trái `AGENTS.md` §Code comments.
  - low · patch (gộp loopback) · doc `priority_order` mô tả lệch chỗ lớp nền.
  - low · patch (gộp loopback) · README dict-build nói "bốn lớp" mà liệt kê sáu tên.
  - low · reject · không test ghim sha256 tệp thô vào `SOURCE_VERSION`: tệp thô gitignored, vắng trên CI; sửa cần thêm cơ chế.
  - false · `order_key` `unwrap_or(0)`: cờ `is_none()` đứng trước nên 0 không lẫn với hạng thật.
- Vòng 2 — high 0 · medium 1 · low 7 · false 3 · maybe-false 0
  - medium · patch · `placeDictSource` → `refreshHanViet()` không có ca vitest canh, dù `glossaryMarksRefresh.test.ts` đã test `toggleDictSource` (~:435, :459).
  - low · patch · comment `order_key` sai ("`unwrap_or(0)` chỉ chạy khi có hạng").
  - low · patch · `sources_meta.rs`: doc test đếm còn "BA lớp" + mã story; doc `DETACHABLE_ALL` ghép lệch hai ngôn ngữ.
  - low · patch · doc `priority_order` không nói khoá chính là hạng người dùng, chỉ số lớp chỉ phá hoà.
  - low · patch · assert thứ ba của `an_unranked_base_source_does_not_ride_a_ranked_base_source` qua được cả logic theo lớp lẫn theo hàng.
  - low · patch · doc `run_all` dòng > 100 ký tự.
  - low · reject · `#[expect(clippy::too_many_arguments)]` ở `marks_for_source_text`: có lý do, cùng mẫu với mười chỗ khác trong `src/`; gộp tham số phải sửa 34 chỗ gọi.
  - low · reject · `layers.rs` ghim cứng 10/20/30/40: chốt chặn hồi quy cho thứ tự Ice chọn, không phải nguồn sự thật thứ hai cho runtime.
  - false · Success signal "Cách chức…" lệch dữ liệu: phát hiện về plan, không có lỗi mã (đã ghi ở Implementation Notes).
  - false · NOTICE viết không dấu: mọi hàng của NOTICE đều ASCII (Thieu Chuu, Tran Van Chanh).
  - false · AC không kiểm được từ diff: đã dựng thật, sha256 bốn tệp trùng byte với manifest, `dao-duy-anh` 37.896 mục, `priority=20`.
