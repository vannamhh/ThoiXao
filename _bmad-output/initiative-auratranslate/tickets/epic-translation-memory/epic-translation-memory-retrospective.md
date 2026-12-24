---
epic: epic-translation-memory
date: 2026-12-23
verdict: accepted-with-open-items
criteria: declared
headless: false
---

# Retro Epic 7 — Translation Memory

🔵 **Đối chiếu lại 2026-12-23 ở cuối tệp.** Phần trên là bản ghi ngày 2026-10-05; chỗ nào hai bên khác nhau thì phần đối chiếu đúng.

## Tóm tắt epic

- Epic: 7 (`epics.md` §Epic 7, dòng 5538–5970), 11 story 7-1…7-11.
- Dải diff: `266c155^..b61e87e` — 14 commit, 0 merge, 164 tệp, +19.650/−1.012 (mã nguồn `src` `src-tauri` `tests` `scripts` `e2e`: 136 tệp, +16.991/−986).
- `detect-epic --epic 7`: `story_count` 11, `pending_stories` rỗng. Trạng thái `done` của 11 story do Ice ký, commit riêng trước retro ở `4927701` (trước đó cả 11 ở `review`).
- Trọng tâm Ice yêu cầu: khoá `OpenWorkState`; ranh giới 7-8/7-9/7-10; nợ dùng thật `Chủ: Epic 7`.

### Kiểm kê bằng chứng

| Bằng chứng | Có | Nguồn |
|---|---|---|
| Tiêu chí nghiệm thu khai báo | có | `epics.md` §Epic 7, Story 7.1–7.11 (dòng 5538–5970) |
| Spec story | 11/11 | `spec-7-{1..11}-*.md` |
| Tệp bàn giao pha | 6/11 (7-5, 7-7, 7-8, 7-9, 7-10, 7-11) | `7-*-phases-*.md`; 7-1…7-4 và 7-6 không có |
| Commit theo story | 11/11 có commit mang id; 7-2 ba commit (`1464b2d`, `de9da51` AD-50, `8722e32`); `7c928f2` (AD-51) không mang id story | `git_evidence.py --range 266c155^..b61e87e` |
| Tài liệu kiến trúc mới | AD-50, AD-51 cùng hai bản review AD-50 | `de9da51`, `7c928f2`, `ad-51-draft-2026-10-02.md` |
| Sprint status | đọc được, 11/11 `done` | `sprint-status.yaml` @ `4927701` |
| Retro trước | retro Epic 11 (`epic-11-retro-2026-09-30.md`, chạy ngay trước Epic 7) và retro Epic 6 (`epic-6-retro-2026-09-15.md`, epic số liền trước) | `action_items` trong `sprint-status.yaml` |
| Nhật ký phiên | có, 2026-10-01…10-05 | `~/.claude/projects/-Users-hoangnam-LocalSites-addon-AuraTranslate/*.jsonl` |

## Phát hiện

Báo cáo đầy đủ của từng góc nhìn nằm ngoài repo (scratchpad phiên retro); dưới đây là các phát hiện đã đối chứng lại với nguồn chính. Hướng xử lý: **sửa** (thành hạng mục) · **hoãn** (nợ có chủ) · **nhận** (lệch được chấp nhận, ghi để retro sau khỏi báo lại) · **Ice quyết**.

### F1 — Khoá `OpenWorkState` (trọng tâm 1)

Kết luận chung: Epic 7 làm số chỗ giữ khoá qua việc dài **tăng**. Retro Epic 11 (V-10) đã ghi lớp lỗi này, và Epic 11 chỉ để lại một chỗ (append tải ảnh, `deferred-work.md:12709-12711`, Chủ: Ice); Epic 7 thêm khoảng mười chỗ.

| # | Chỗ giữ khoá | Việc làm dưới khoá | Nguồn | Nợ có chủ? | Hướng |
|---|---|---|---|---|---|
| F1.1 | `tm_confirm_import` (7-10) | ghi cả lô nhập, **kể cả khi nhập vào tầng Global** vốn không cần khoá Work; số đo: xác nhận 20,6 s ở 883.388 tu (`1eaebee`), phần dưới khoá suy từ mã | `commands/tm.rs:738-745` (đã đọc lại) | **không** | sửa |
| F1.2 | `tm_open_import_preview`, `tm_export_tier` (7-10) | lập kế hoạch nhập (xem trước 4,9 s), đọc + sắp + dựng TMX cả tầng | `commands/tm.rs:688-696`, `:703-726` | không | sửa cùng F1.1 |
| F1.3 | ba đường AI của 7-11 (một câu, Xem prompt, lô) | chấm khớp mờ dưới khoá; lô ước tính ≈ 0,5 s/câu (mượn số 7-5, chưa đo đường RAG); một câu và Xem prompt nạp lại toàn TM mỗi lần bấm, chỉ lô dùng `TmRowsCache` | `aiprompt.rs:454-459, :585`, `aitranslate.rs:917-935`, `spec-7-11:27` | có, `deferred-work.md:12827-12830` Chủ: Epic 7 | hoãn → cần đo |
| F1.4 | `tm_fuzzy_matches`, `tm_concordance`, `tm_list_pairs` (7-5/7-7/7-9) | đọc toàn bộ cặp dưới khoá rồi nhả trước khi chấm; đọc ≈ 160 ms/200.000 hàng | `segment.rs` wire ~4395/4415, `tm.rs:555-575`, `spec-7-5:109` | có (Concordance ngầm `:12785`, `tm_list_pairs`) | nhận khuôn, hoãn số đo |
| F1.5 | nạp Chương (7-4) | tra TM từng câu nguồn + một giao dịch ghi, vỏ plain đồng bộ | `segment.rs:1180-1206`, `:4072-4085` | không thấy | hoãn → đo |
| F1.6 | chặn chéo | lô dịch 7-11 và `tm_confirm_import` chặn `save_segment_targets`/`confirm_segment` (vỏ đồng bộ); `replace_open_work`/`close_open_work` chờ hết lượt nhập | `segment.rs:4113-4195`, `project/mod.rs` ~3388, `lib.rs` ~1376 | một phần | sửa cùng F1.1 |

- Không thấy vòng khoá (thứ tự nhất quán `OpenWorkState → PendingTmxImportState`), không giữ guard qua `await` — đã kiểm, sạch.
- Không có khuôn chung: `prepare_*`/`score_*` với khối `match try_state` chép tay ba lần; xuất, nhập, assemble, lô không theo khuôn nào.
- **Khoảng trống kiểm chứng:** không ca test Epic 7 nào quan sát thời gian giữ khoá; cả repo chỉ có `glossary_wire.rs:84` (Epic 11) làm vậy.

### F2 — Ranh giới 7-8 / 7-9 / 7-10 (trọng tâm 2)

| # | Phát hiện | Nguồn | Mức | Hướng |
|---|---|---|---|---|
| F2.1 | "Gộp cặp trùng" có **bốn quy tắc** khác nhau: 7-8 khoá `target_text` trong một nguồn; 7-9 khoá (nguồn, đích) qua mọi tầng và xuất xứ; 7-10 khoá (nguồn, đích) chỉ trong tầng đích; 7-11 khử trùng trước trần 3. **Dải khớp mờ 7-5 và Concordance 7-7 không gộp**, nên một cặp lưu trùng (7-1 D2 cố ý để trùng trên đĩa) chiếm 2–3 hàng của dải 3 hàng hay chỗ trong trần 50. Không ca, không nợ | `core/tm/mod.rs:298-312, :386-406`; sáu chỗ khử trùng: `mod.rs:253, ~590`, `tmx.rs:425, :459-501, :526`, `rag.rs:352` | trung | sửa (gộp ở 7-5/7-7) |
| F2.2 | Sửa tại chỗ (7-9) đổi `target_text` + xuất xứ `self` nhưng **giữ `created_at`**, nên bản vừa sửa không thành "mới nhất" theo khoá ngày 7-8: điền sẵn 7-4 và dải vẫn ưu tiên bản cũ hơn chưa sửa | `core/tm/mod.rs:684-686` (đã đọc lại), `:223` | trung | Ice quyết |
| F2.3 | Hàng Quản lý TM dưới bộ lọc chỉ chứa các bản lọt lọc, nhưng sửa/xoá được trình bày là "mọi bản trong hàng": lọc tầng = Work rồi xoá ⇒ bản Global còn, 7-4 vẫn điền nó ở Chương sau; lọc "của tôi" rồi sửa ⇒ bản `other` trùng chữ giữ chữ cũ | `core/tm/mod.rs:556-603, :715-730` | trung (PLAUSIBLE) | Ice quyết |
| F2.4 | `accept_tm_fuzzy`/`accept_tm_exact` ghi `target_text` **hiện tại** của id, không đối chiếu chữ đã hiển thị; khi 7-9 sửa tại chỗ (giữ id) mà dải chưa nạp lại, Enter ghi chữ mới trong khi mắt thấy chữ cũ. Lý do bác review ở 7-5 (E8) và 7-8 (E4) là "tm_unit chỉ ghi thêm (AD-6)" — **hết đúng** từ 7-9 | `segment.rs:2620-2690`, `tmFuzzyStripState.ts:107, :203` | thấp (lớp phủ Quản lý TM là modal) | hoãn |
| F2.5 | Nhập TMX không chặn `created_at` tương lai: cặp `x-aura-origin=self` ngày 2999 thắng khoá "mới nhất" vĩnh viễn, và `self` từ tệp người khác vào thẳng vế "của tôi" | `tmx.rs:102-111, :395-401, :444` | trung (PLAUSIBLE) | Ice quyết |
| F2.6 | Lô nhập tầng Work không mang `work_id`; dọn lô chạy trước khi hoán Tác phẩm ⇒ một xem trước lọt vào cửa sổ hẹp đó có thể xác nhận vào store Tác phẩm mới | `project/mod.rs:3386-3392`, `lib.rs:1375-1377`, `tm.rs:334-339, :516-530` | thấp (PLAUSIBLE) | hoãn |
| F2.7 | Xuất bỏ ký tự điều khiển XML và U+FFFE/FFFF ⇒ nhập lại tạo cặp "mới"; review 7-10 B7 "rejected" mà không có nợ. Trần nhập 256 MiB không có trần đối xứng khi xuất (số đo 262 MB cách trần ≈ 2,5%) ⇒ TM đủ lớn xuất ra tệp app từ chối nhập lại | `tmx.rs:12, :59-72`, `tm.rs:688-696` | thấp | hoãn |
| F2.8 | Ba thứ tự AD-18 cài riêng: `merge_tiers` là bản chính, `tmx.rs:520-525` viết lại đủ ba khoá; định dạng `created_at` thống nhất 7-1 ↔ 7-8 ↔ 7-10 (đã kiểm, sạch) | `core/tm/mod.rs:218-232`, `tmx.rs:520-525` | thấp | sửa (dùng `merge_tiers`) |
| F2.9 | Ba cấu trúc kho hàng giống hệt (`FuzzyCandidates`, `ConcordanceCandidates`, `ManageSnapshot`) với ba hàm nạp cùng thân, cộng `tmx.rs:519` và `rag::TmRows`: năm chỗ bọc `load_all_pair_rows` | `core/tm/mod.rs:163` | thấp | hoãn |

### F3 — Lỗi chéo story khác (review)

| # | Phát hiện | Nguồn | Mức | Hướng |
|---|---|---|---|---|
| F3.1 | **Nạp Chương phụ thuộc cứng vào TM và `global.db`** (7-4): `global.db` không mở được, hay **một** hàng `tm_unit` mang xuất xứ lạ (bảng chỉ có `CHECK (target_text <> '')`, không ràng buộc tập xuất xứ) ⇒ `UnknownOrigin` làm hỏng cả lượt nạp; Editor không dựng được Chương dù segment đọc bình thường, lỗi gắn `retryable` nhưng thử lại không bao giờ qua. Lặng rỗng ngược chiều: một tính năng phụ làm sập đường chính | `segment.rs:1165-1171` (đã đọc lại), `core/tm/mod.rs:188-191`, `schema.rs:892-899` | **cao** | sửa |
| F3.2 | Lượt làm mới sau gộp/tách gọi cùng lệnh nạp ⇒ chạy lại điền sẵn TM rồi `replaceEditorSegment` ô vừa điền; nếu người dùng gõ vào một ô rỗng trong lúc lượt này đang bay, chữ gõ chưa flush có thể bị đè. Câu cố ý xoá trắng cũng bị điền lại mỗi lần mở Chương (7-4 Q1 đã chốt điền lúc nạp) | `editorPanelState.ts:2677-2699` (đã đọc lại), wire `segment.rs:4072-4084` | trung (PLAUSIBLE, cửa sổ hẹp) | sửa |
| F3.3 | Khôi phục phiên bản (FR101) đặt mốc xuất xứ `other` cố định ⇒ ký "X" (self), sửa "Y", khôi phục "X", xác nhận ⇒ cặp TM mang `other`; 7-8 xếp nó vào vế người khác, 7-11 gắn nhãn "văn phong tham khảo". Có thể đúng AD-50 — nếu đúng cần ghi rõ | `segment.rs:862`, `core/segment/origin.rs`, `rag.rs::select_tm_pairs` | trung (PLAUSIBLE) | Ice quyết |
| F3.4 | Khớp mờ chấm toàn tầng Global (lẫn zh và en, tầng Global không lưu ngôn ngữ) bằng bộ tách của ngôn ngữ Work đang mở ⇒ dải 7-5 và RAG 7-11 có thể chèn cặp khác ngôn ngữ. Chưa đo | `core/tm/mod.rs:314-348` | trung (PLAUSIBLE) | hoãn → đo |
| F3.5 | Điểm chấm trên văn bản thô, còn `diff_spans` trim + NFC ⇒ nguồn chỉ khác khoảng trắng hiện "75%" mà diff toàn Equal; ba cách chuẩn hoá cùng tồn tại (`concordance_key`, `SimilarityScorer`, `matching/mod.rs:492` + `origin.rs:40`) | `core/tm/mod.rs:379`, `core/matching` | thấp | hoãn |
| F3.6 | `.unwrap_or(0)` biến phần trăm chưa biết thành 0% (hiện không tới được) — trái luật "giá trị có thể chưa biết là Option" | `core/tm/mod.rs:344` | thấp | sửa |

### F4 — Đối chiếu spec ↔ hiện thực

| # | Phát hiện | Nguồn | Hướng |
|---|---|---|---|
| F4.1 | **AD-18 trong spine vẫn "hai khoá"**; mã có bốn khoá (phía, tầng, `created_at` giảm, id giảm) từ 7-8 | spine `ARCHITECTURE-SPINE.md:282` (đã đọc lại) ↔ `core/tm/mod.rs:223` | hoà giải spine (Winston) |
| F4.2 | **AD-6 "không sửa cặp cũ"**; 7-9 thêm UPDATE, DELETE, đẩy lên = di chuyển. Spec 7-9 ghi "AD-6 text stays", AD-47 ⑦ (`:747`) khẳng định AD-6 không đổi, spine không nêu ngoại lệ | spine `:117` (đã đọc lại) | AD mới hoặc ngoại lệ (Winston) |
| F4.3 | 7-10 bỏ AC "xuất xứ phân biệt được với cặp xác nhận" (TMX ngoại lai = `other`) và **bỏ qua** cặp trùng khi nhập, trái AC "giữ cả hai, không ghi đè" — cả hai Ice đã chốt trong spec, `epics.md` chưa hoà giải | `spec-7-10` Q1, Q2; `epics.md:5916, :5925` | nhận; correct-course bù `epics.md` |
| F4.4 | Các lệch khác Ice đã chốt nhưng `epics.md` chưa ghi: 7-4 `tm-rule` chỉ trong phiên và điền ngay lúc nạp; 7-6 `SimilarityScorer` giữ cửa sổ n-gram riêng (AC "một cài đặt"); 7-7 chuỗi con thô ngoài Matcher (AD-17 ⚠️ chưa nêu ngoại lệ); 7-8 điền bản mới nhất; 7-9 đẩy lên là di chuyển | các spec tương ứng | nhận; gộp vào correct-course |
| F4.5 | AD-49 mục 3 thiếu `tm_unit`; AD-48 Binds không liệt kê TMX; cây thư mục spine (`:1111`) đặt TMX ở `core/export/`, mã ở `core/tm/tmx.rs` | spine | hoà giải spine |
| F4.6 | Cặp TMX ngoại lai là `other`, và 7-9 sửa chữ không đổi thì không ghi ⇒ không có đường đánh dấu "của tôi" cho kho cũ của chính người dùng mà không gõ lại; 7-11 sẽ gắn nhãn "tham khảo" cho chúng | `update_copies_target`; spec-7-9 Notes B1 | Ice quyết |
| F4.7 | Mục nợ 7-9 còn ghi "mở từ command palette" trong khi Q6 🔵 đã đổi thành nút thanh tiêu đề | `deferred-work.md` (mục 7-9) | sửa tại chỗ bằng 🔵 |
| F4.8 | Không thấy mục nợ cho lượt dùng thật của 7-4 (câu điền sẵn khi nạp Chương) và cho vế "nhường Proofreader" của 7-5 | grep `deferred-work.md` | thêm nợ |

### F5 — Kích thước, trùng lặp, khuôn mẫu

- `commands/segment.rs` 4.519 dòng (+558 trong epic), `pub mod wire` từ `:4035`, không tệp con; TM tách đôi giữa bốn lệnh ở `segment.rs:2420-2660` và chín lệnh ở `commands/tm.rs` (760), `commands/tm.rs` gọi năm hàm trợ giúp của `segment.rs`. `commands/index.ts` 4.235, `editorPanelState.ts` 2.867. Repo không có cổng giới hạn dòng mỗi tệp. Hướng: hoãn, đưa vào lượt tách `commands/segment.rs` (cùng khuôn AI-6 tách `commands/project.rs` của Epic 6).
- **Định danh `origin` trơn bị cấm** (AGENTS.md §Conventions) xuất hiện khoảng 20 chỗ mới: tham số wire `tm_list_pairs(origin, …)`, `OriginFilter`, `parse_filters(tier, origin)` (`commands/tm.rs:126-191` — đã đọc lại), `config/tm.ts:217`, `core/tm/mod.rs:189, :480, :549`. `naming_boundary.rs` không canh chữ `origin` nên không cổng nào bắt. Hướng: sửa (đổi tên theo `translation_origin`/`pair_origin`) + thêm guard.
- Comment mang id story mới: `core/matching/mod.rs:4, :40, :345, :348, :355`, `rag.rs:140` và vài dòng khác (đã đọc lại); comment tiếng Việt mới trong `matching/mod.rs`, `segment.rs`, `rag.rs`, `editorPanelState.ts` trái luật comment tiếng Anh. Hướng: sửa khi chạm lại dòng đó, không dọn hàng loạt.
- `aura-allow-*` mới: 45 dòng, đều có lý do; lý do "result of t() computed in the script" lặp ≥ 20 lần ở ba overlay TM — dấu hiệu `check:i18n` chưa hiểu khuôn này. Hướng: hoãn.
- Kiến trúc: `core/tm` chỉ phụ thuộc store, scope, matching, dict; `core::ai::rag → core::tm` đúng chiều AD-13; không vòng — đã kiểm, sạch. Không có `tm_boundary.rs`.

### F6 — Quy trình

| # | Bài học | Số liệu · nguồn |
|---|---|---|
| F6.1 | **Không push suốt epic.** `master` đi trước `origin/master` 17 commit; origin đứng ở `bd73e98` (2026-10-01). CI (nửa Windows, múi UTC) và nightly e2e chưa chạy trên một dòng mã Epic 7 nào, nên điều kiện "đọc lượt CI trước `done`" của AGENTS.md không thể thoả. Lặp lại đúng V-3 của retro Epic 11 | `git status -sb` |
| F6.2 | **`check:debt-owner` đỏ suốt epic, và câu lặp che mục đỏ mới.** Bảy commit (7-4…7-11) ghi "vẫn đỏ ở mục có trước của 11-8"; hiện đỏ **hai** mục: `deferred-work.md:12658` (11-8) và `:9474` (6-7b, đỏ từ khi 6-7b sang `done` ở `4927701`). Pre-push chưa từng được thử vì chưa push | `npm run check:debt-owner` |
| F6.3 | Vượt 250k context là **phiên điều phối**, không phải agent pha: 7-9 369k, 7-5 280k, 7-10 256k, tăng đơn điệu, không nén; agent pha cao nhất 241k. Khuôn "agent mới mỗi pha" chỉ phủ agent xây; không story nào có đủ bốn agent xây | phiên `9014e7d1`, `5f1d25eb`, `6bf4f9ac` |
| F6.4 | 7-9 tốn nhất: 3 vòng review, 84 mục, vá ≈ 42; nguyên nhân là kích thước (spec 26,7 KB, diff +5.370 dòng) và hai lỗ spec chỉ lộ ở review — Q6 "không gán phím" để màn hình không có đường vào, Q8 bảng I/O "hai hàng" còn mã hiện ba. Duyệt spec thiếu câu hỏi "đường vào / trạng thái với tới được" | spec-7-9 Review Triage Log, Spec Change Log |
| F6.5 | Bộ test đầy đủ ≈ 30 lần: 10/11 story có lý do hợp lệ (chạm `schema.rs`, `lib.rs`, `scripts/check-*`), nhưng 7-9 chạy lại sau vòng vá 3 chỉ đổi chữ giao diện, test, a11y; 7-5 ≈ 8 lần | phiên 7-5, 7-9 |
| F6.6 | Pha Rust để `ipc_argument_contract` đỏ chờ adapter webview ở 4/6 tệp pha (7-5, 7-8, 7-9, 7-10); sàn đếm (`REGISTERED_COMMAND_FLOOR` 105→110→114, `VUE_FLOOR`…) phải nâng mỗi story và chỉ đỏ ở bộ đầy đủ | tệp pha; spec-7-10:87, :105 |
| F6.7 | Commit: cả 14 đúng `type(scope)` và id `7-N`, nhưng toàn bộ nội dung nằm trong **một dòng tiêu đề**, thân rỗng, 769 B (7-1) tăng lên 2.762 B (7-10) — `git log --oneline` gần như không đọc được | `git log 266c155^..b61e87e` |
| F6.8 | Câu hỏi "spec dài N token (mốc 1.600), giữ hay tách?" ở ≥ 4 story; Ice luôn "giữ", 0 lần tách — câu hỏi không còn đổi quyết định | phiên `7219436a`, `985e6c38`, `9014e7d1`, `5f1d25eb` |
| F6.9 | Điểm tốt: 0 lần agent tự chọn một trong hai phương án hợp lệ mà không hỏi; ba lần Ice lật lại (7-9 Q6, Q8; 7-10 trần 64 → 256 MiB) đều có số đo hay phát hiện mới đi kèm; mỗi guard mới có phép gỡ thật ghi trong commit; Implementation Notes ≤ 10 bullet ở mọi story | commit, spec |

## Kiểm hành vi

- **Không chạy ứng dụng thật trong retro này.** Lý do: Epic 7 không có spec e2e nào cho TM — `grep -rnwE 'tm_[a-z_]+|Concordance|tmManage|tmx|TMX|TmFuzzy' e2e` = 0; trong dải epic, `e2e/` chỉ có `8722e32` (7-2) sửa ba spec cũ (+10/−37). Không có đường tự động nào để lái các luồng TM trong webview thật.
- **CI và nightly e2e chưa chạy trên mã Epic 7** (F6.1): chưa có bằng chứng hành vi nào ngoài `cargo test`/vitest cục bộ mà các commit tự khai (cargo test 2149, vitest 1878 ở `b61e87e`).
- Lượt dùng thật là việc của Ice theo AGENTS.md (nợ `Chủ: Epic 7`); xem F7 bên dưới.
- Nightly gần nhất (đều trên `bd73e98`, trước Epic 7): `37233541470` (10-04), `37151881512` (10-03), `37068706299` (10-02) xanh cả ba job; `36934046809` (10-01) đỏ Windows ở `store_contract::the_wal_stops_growing_once_it_crosses_the_threshold` (`store_contract.rs:919`) — ca WAL Windows đã biết, không dính Epic 7.

### F7 — Nợ `Chủ: Epic 7` (trọng tâm 3)

Đếm bằng cùng `parseItems` của `check-debt-owner.mjs` (chủ cuối thắng) trên `deferred-work.md` (779 mục): **20 mục** có chủ cuối Epic 7 — **19 mở**, 0 🟡, 1 đóng (`:3891`, Story 7.1).

| Loại | Số | Dòng |
|---|---|---|
| Lượt dùng thật của Ice | 7 | `:12762` (7.5) · `:12769` (7.7, F3 trên macOS) · `:12775` (7.7) · `:12787` (7.8) · `:12794` (7.9) · `:12806` (7.10, kèm mở tệp bằng OmegaT) · `:12812` (7.11) |
| Đo hiệu năng / khoá `OpenWorkState` | 4 | `:12778` · `:12784` · `:12803` · `:12815` |
| Mã hay guard còn thiếu | 4 | `:12772` (tô nguồn trong `SourceHanViet.vue`) · `:12797` (dây `main.ts::boot()`) · `:12800` (lệnh con của lớp phủ gán phím không bao giờ chạy) · `:12809` (`tmImportOverlayIsOpen` trong `isBlocked`) |
| Từ epic cũ giao cho Epic 7 | 4 | `:3920` (`⌘M` va Quản lý TM — nên đóng: 7.9 chọn nút, không phím, `src/commands/index.ts:3278-3281`) · `:5079` · `:5375` · `:5964` (đề xuất TM cho thuật ngữ — chưa dựng) |

- **Khi `epic-7` chuyển `done`, Kiểm C sẽ đỏ 19 mục này** (cộng 2 mục đang đỏ = 21; script chỉ in 20 đầu), và `pre-push` chặn — đúng thiết kế: lượt dùng thật phải chạy trước khi epic đóng.
- `check:debt-owner` hiện đỏ 2 mục (F6.2): `:9474` (6-7b, 🟡 thật, cần chủ sống) và `:12658` (11-8) — mục này **đã đóng bằng chữ** nhưng dòng ✅ chứa cụm "`open_work` vẫn mở Tác phẩm", khớp `HALF_ON_CLOSED_LINE_RE` (`scripts/check-debt-owner.mjs:246`, nhánh `vẫn mở`) nên bị chấm "half": đỏ oan do câu chữ, không phải mục hở.

## Đối soát retro trước

Retro liền trước về thời gian là Epic 11 (`epic-11-retro-2026-09-30.md`); `action_items` trong `sprint-status.yaml` có **44** mục của epic cũ chưa `done` (epic 1: 5, 2: 6, 3: 10, 5: 7, 6: 5, 10: 1, 11: 10); 32 mục có `id`, 12 mục không. Bảng đầy đủ từng mục (selector nguyên văn, bằng chứng hay "không thấy bằng chứng") nằm ở báo cáo `p2-debt-ci-followup.md` của phiên retro; dưới đây là những mục có bằng chứng đề xuất đổi trạng thái, và những mục Epic 11 đáng chú ý.

| Selector | Hiện | Bằng chứng | Đề xuất |
|---|---|---|---|
| `epic-11-retro-item-70-v-1-đưa-nightly-e2e-về-xanh-sửa-attribut` (V-1) | in-progress | job e2e xanh trên `bd73e98` ở 1 dispatch (`36820520664`) + 4 schedule (`36934046809`, `37068706299`, `37151881512`, `37233541470`); sửa ở `a50c1cb`, `bd73e98`. Quyết định 3 của retro 11 viết "5 lượt `workflow_dispatch`" — thực tế 1 dispatch + 4 schedule | `done` nếu Ice nhận cách đọc rộng |
| `epic-11-retro-item-71-v-2-story-11-8-thêm-qua-correct-course-s` (V-2) | in-progress | 11-8 `done` ở `cdde5cc`; mã `03d9692`, `a50c1cb`, `bd73e98`; F-R-1, F-R-2, F-W-2, F-W-3 đã đóng trong sổ | `done` |
| `epic-11-retro-item-74-v-5-guard-canh-dây-thay-guard-canh-hàm-é` (V-5) | in-progress | `boundary_scan_contract.rs` (`03d9692`, 19 tệp `*_boundary.rs`); `promote_ai_translation` qua MockRuntime; builder EXPLAIN ở `core/dict/query.rs`; ca ③ chốt KHÔNG LÀM có điều kiện mở lại (`deferred-work.md:12700`) | `done` |
| `epic-11-retro-item-78-v-9-ci-previous-verdict-mjs-đọc-cả-lượt` (V-9) | in-progress | `scripts/ci-previous-verdict.mjs:116, :179` đọc `schedule`; `.githooks/pre-push:65` gọi `|| true`; F-CI-4 đóng `deferred-work.md:12704` | `done` |
| `epic-11-retro-item-79-v-10-ghi-các-phát-hiện-hoãn-của-retro-ep` (V-10) | in-progress | tám phát hiện hoãn ghi ở `01a9f78`, `deferred-work.md:12708…12733` | `done` (việc *ghi* đã xong; bản thân khoá `OpenWorkState` vẫn 🟡 Chủ: Epic 11 — và Epic 7 làm lớp này nặng thêm, F1) |
| `epic-6-retro-item-68-ai-8-hoa-giai-quy-uoc-tieu-de-commit-sua` (Epic 6 AI-8) | open | `AGENTS.md` §Conventions nay ghi dạng `5-9`; cả 14 commit Epic 7 mở bằng `7-N` | `done` |
| `epic-11-retro-item-72-v-3-push-sau-mỗi-story-…` (V-3) | open | **phản chứng**: 17 commit chưa push, 11 story Epic 7 chưa được CI đo (F6.1) | không đổi — lặp lại |
| `epic-11-retro-item-77-v-8-lượt-dùng-thật-của-ice-…` (V-8) | open | `epic-11` vẫn `in-progress`; 17 mục mở + 13 🟡 có chủ cuối Epic 11 | không đổi |
| V-4, V-6, V-7 | open | không thấy bằng chứng | không đổi |

38 mục còn lại: không thấy bằng chứng hoặc không đổi (ví dụ Epic 3 AI-11: vẫn năm bản `focusableWithin` chép riêng, nay thêm overlay TM). Epic 5 AI-9 và Epic 6 AI-1 mới có cảnh báo, chưa có cổng chặn — giữ, vì Q-1 retro 11 đã chọn cảnh báo.

## Hạng mục hành động

Tất cả là **đề xuất**: retro không tự chạy vòng dev, không sửa spine, `epics.md` hay sổ nợ.

| ID | Hạng mục | Chủ | Loại | Nguồn |
|---|---|---|---|---|
| R-1 | Push `master` (17 commit), đọc lượt CI cả macOS và Windows cùng một lượt e2e (`workflow_dispatch`) trên `b61e87e` trước khi `epic-7` sang `done`; đỏ ⇒ ghi lý do | Ice | cửa đóng epic | F6.1, V-3 |
| R-2 | Nạp Chương không được hỏng vì TM: lỗi tra TM hay `global.db` vắng ⇒ bỏ điền sẵn và báo, vẫn dựng Chương; một hàng `tm_unit` mang xuất xứ lạ không làm sập lượt nạp; lượt làm mới sau gộp/tách không chạy điền sẵn (hoặc không đè ô có bộ đệm chưa flush). Có ca đỏ được bằng phép gỡ thật | Amelia | sửa (story-shaped) | F3.1, F3.2 |
| R-3 | Thu hẹp khoá `OpenWorkState` của `tm_confirm_import`/`tm_open_import_preview`/`tm_export_tier`: tầng Global không giữ khoá Work; tầng Work chỉ giữ khi đọc/ghi store. Thêm ca quan sát thời gian giữ khoá theo khuôn `glossary_wire.rs:84` | Amelia · Murat | sửa | F1.1, F1.2, F1.6 |
| R-4 | Đo thời gian giữ khoá trên bản release của lô dịch 7-11, nạp Chương có điền sẵn 7-4, Dịch AI một câu/Xem prompt (nạp lại toàn TM mỗi lần); ghi số vào các mục nợ đo đã có (`:12778, :12784, :12803, :12815`) và thêm mục cho nạp Chương | Murat | đo | F1.3–F1.5 |
| R-5 | Ice quyết năm câu ngữ nghĩa TM (xem §Câu hỏi mở Q-1…Q-5), rồi giao mã cho Amelia | Ice | quyết định | F2.2, F2.3, F2.5, F3.3, F4.6 |
| R-6 | Gộp cặp trùng (nguồn, đích) ở dải khớp mờ 7-5 và Concordance 7-7 theo đúng quy tắc của 7-8; `tmx.rs:520-525` dùng `merge_tiers`; `core/tm/mod.rs:344` bỏ `.unwrap_or(0)` | Amelia | sửa | F2.1, F2.8, F3.6 |
| R-7 | Hoà giải spine: AD-18 bốn khoá; AD-6 ngoại lệ cho sửa/xoá/đẩy lên của 7-9 (AD mới nếu cần); AD-49 mục 3 thêm `tm_unit`; AD-48 Binds và cây thư mục cho TMX; AD-17 ⚠️ ngoại lệ Concordance | Winston | hoà giải spec | F4.1, F4.2, F4.5 |
| R-8 | Correct-course bù `epics.md` cho các lệch Ice đã chốt ở 7-4, 7-6, 7-7, 7-8, 7-9, 7-10 (đừng sửa `epics.md` cho khớp mã — ghi quyết định đã ký) | Ice | hoà giải spec | F4.3, F4.4 |
| R-9 | Đổi định danh `origin` trơn trong mã TM (`tm_list_pairs(origin…)`, `OriginFilter`, `parse_filters`, `config/tm.ts:217`, `core/tm/mod.rs:189, :480, :549`) sang tên có chủ ngữ, và cho `naming_boundary.rs` canh `origin` trơn ở dòng mã | Amelia | sửa + guard | F5 |
| R-10 | Sổ nợ: sửa câu chữ dòng ✅ của mục `:12658` (hoặc regex) để hết đỏ oan; cho `:9474` một chủ sống; đóng `:3920`; sửa mục 7-9 "command palette" bằng 🔵; thêm nợ cho lượt dùng thật 7-4 và vế "nhường Proofreader" 7-5; ghi các phát hiện hoãn F2.4, F2.6, F2.7, F2.9, F3.4, F3.5 và tách `commands/segment.rs` (F5) thành mục có chủ | Amelia | sổ nợ | F7, F6.2, F4.7, F4.8 |
| R-11 | Lượt dùng thật của Ice cho 7 mục `Chủ: Epic 7` (`:12762…:12812`) trên bản đóng gói macOS trước khi `epic-7` `done` | Ice | cửa đóng epic | F7 |
| R-12 | Quy trình: phiên điều phối cũng chịu trần ~250k — vòng review/vá thứ hai trở đi giao cho agent mới qua tệp bàn giao, không chạy trong phiên đang 250k+ | Ice | bài học | F6.3, F6.4 |
| R-13 | Quy trình: duyệt spec thêm câu "người dùng vào màn hình này bằng đường nào, và trạng thái nào với tới được"; lệnh Rust mới và wrapper `invoke` của nó cùng một pha | Ice · Amelia | bài học | F6.4, F6.6 |
| R-14 | Quy trình: trình Ice hai phương án cho commit — (a) giữ nguyên tiêu đề dài 0,8–2,8 KB; (b) tiêu đề một câu ≤ 120 ký tự + thân chứa phần phát hiện — kèm số đo, sau khi kiểm `git_evidence.py` chỉ đọc id ở tiêu đề | Ice | bài học | F6.7 |

## Phán quyết nghiệm thu

- Tiêu chí: **khai báo** (`epics.md` §Story 7.1–7.11).
- `pending_stories`: rỗng — 11/11 `done` (Ice ký ở `4927701`).
- AC: được đáp ứng trong mã và test cục bộ, trừ các lệch Ice đã chốt trong spec (F4.3, F4.4 — chấp nhận, chờ hoà giải `epics.md`).
- Chặn đóng epic, theo chính luật của repo (AGENTS.md §Tests):
  1. CI (nửa Windows, múi UTC) và e2e chưa chạy trên mã Epic 7 (F6.1);
     → 🔵 2026-10-05: đã gỡ — push `bd73e98..461f6e7` (pre-push xanh trong 3368 s); lượt `workflow_dispatch` `37262980036` trên `461f6e7` xanh cả `check (macos-26)`, `check (windows-2025)`, `e2e (macos-26)`; lượt push `37262653704` bị huỷ bởi `cancel-in-progress` (`ci.yml:74-77`), không đỏ. Ice xác nhận R-1 `done`. E2e chưa có spec nào cho luồng TM.
  2. 7 lượt dùng thật `Chủ: Epic 7` chưa chạy, Kiểm C sẽ chặn (F7);
  3. F3.1 — một tính năng phụ (điền sẵn TM) có thể làm sập đường nạp Chương.
- **Phán quyết máy: `rejected`** — chưa nghiệm thu, vì ba điều kiện chặn trên còn mở; không phải vì AC sai. Điều kiện lật: R-1 xanh, R-2 xong, R-11 chạy. 🔵 2026-10-05: R-1 đã xanh; còn R-2 và R-11.

**Quyết định của Ice (2026-10-05): giữ `rejected`.** `epic-7` vẫn `in-progress` cho tới khi R-1 xanh, R-2 xong và R-11 chạy. Ice xác nhận chuyển sang `done` sáu hạng mục retro trước: V-1 (đọc rộng: 1 dispatch + 4 schedule), V-2, V-5, V-9, V-10, Epic 6 AI-8.

## Câu hỏi mở

- **Q-1** (F2.2) Sửa tại chỗ trong Quản lý TM có làm bản đó thành "mới nhất" (đặt lại `created_at`) không?
- **Q-2** (F2.3) Sửa/xoá một hàng dưới bộ lọc tác động chỉ các bản đang hiện, hay mọi bản trùng chữ kể cả bản bị lọc ẩn — và màn hình nói gì với người dùng?
- **Q-3** (F2.5) Nhập TMX: chặn `created_at` tương lai? Nhận `x-aura-origin=self` từ tệp của người khác, hay chỉ khi tệp do chính app này xuất?
- **Q-4** (F3.3) Khôi phục phiên bản (FR101) rồi xác nhận: cặp TM mang xuất xứ của phiên bản được khôi phục, hay `other` như hiện nay (AD-50)?
- **Q-5** (F4.6) Có cần một đường "đánh dấu là của tôi" cho cặp nhập từ kho cũ của chính người dùng không?
- F3.4 (cặp khác ngôn ngữ ở tầng Global chen vào dải và RAG) chưa đo; số đo sẽ quyết nó là lỗi hay không.

---

## Đối chiếu lại 2026-12-23

Cây đo: `f5315140` cộng các thay đổi chưa commit của lượt Glossary. Lượt này kiểm từng hạng mục R-1…R-14 trên mã hôm nay và đo lại phán quyết theo `Done when` của `epic-translation-memory.md`.

### Trạng thái epic

- 18/18 ticket `done` (11 story gốc, 7 ticket sinh từ retro này); `pending_tickets` rỗng, không ticket nào dừng ở `built`.
- `tickets.py trace`: sạch, nhưng `declared_ids` rỗng nên không chứng minh độ phủ FR.
- Nguồn đã đọc: 18 plan (frontmatter và mục hoãn), sổ nợ hôm nay và bản ngay trước lượt dọn `eea8d3af`, spine, lịch sử git, nhật ký phiên có nhắc lượt dọn.

### Hạng mục R-1…R-14

| ID | Hôm nay | Bằng chứng |
|---|---|---|
| R-1 | ✅ Xong | Đóng 2026-10-05; lượt CI gần nhất trên `master` xanh: 50649351010 (`603c002f`) |
| R-2 | ✅ Xong | Ticket 7.12 |
| R-3 | ✅ Xong | Ticket 7.13; `tm_wire.rs` quan sát khoá bằng `try_lock` |
| R-4 | ✅ Đã đo | Ticket 7.14. Số đo ở phần dưới; mục nợ mang số đã bị xoá khỏi sổ |
| R-5 | ✅ Xong | Ticket 7.18, Ice chốt Q-1…Q-5 (`6e7b737a`) |
| R-6 | ✅ Xong | Ticket 7.15; `first_per_text_pair` và `merge_tiers` dùng ở Concordance và TMX |
| R-7 | Còn mở | Xem N2 |
| R-8 | Hết đối tượng | `epics.md` đã đóng băng trong `archive-v6/`; các quyết định đã ký nằm trong plan |
| R-9 | ✅ Xong | Ticket 7.16; `naming_boundary.rs::the_real_source_tree_has_no_bare_origin_identifier` |
| R-10 | ✅ Xong, rồi mất | Ticket 7.17 ghi đủ; `eea8d3af` xoá lại, xem N1 |
| R-11 | ✅ Xong | Ice xác nhận 2026-12-23 đã dùng thật các màn TM. Trước đó không có dòng nào ghi lại, xem N1 |
| R-12 | Không thành luật | `AGENTS.md` chỉ nói trần 250k cho agent mỗi pha, và ghi là hướng dẫn |
| R-13 | 🟡 Một nửa | Luật "lệnh Rust và wrapper cùng một pha" vào `AGENTS.md` 2026-12-23; vế duyệt spec hỏi đường vào màn hình chưa thành luật. Trước đó pha Rust vẫn bàn giao `ipc_argument_contract` đỏ ở ba handoff sau Epic 7: lưu danh sách mô hình, tra từ trong bảng Mod+K, trạng thái Chương |
| R-14 | ✅ Ice chốt 2026-12-23 | Tiêu đề một câu ngắn, phát hiện nằm trong thân commit; đã vào `AGENTS.md` §Conventions. Lý do: 771 commit từ 2026-10-06 có tiêu đề p50 297, p90 890, dài nhất 1.820 ký tự |

Các phát hiện hoãn F2.4, F2.7, F2.9 và phần lớn F3.5 đã sửa ở Story 8-17 (`57ff162b`, `bc8d7046`). F5: `commands/segment.rs` đã tách thành 13 tệp, tệp lớn nhất 809 dòng.

### Phát hiện mới

**N1. Lượt dọn sổ nợ ngày 2026-12-08 xoá việc của Epic 7 mà không ghi lý do.** `eea8d3af` hạ sổ từ 1.057 xuống 22 mục, trái luật "never delete one" của `AGENTS.md`, và thân commit không nói tiêu chí. Không tìm thấy nhật ký của phiên đã dọn. Trong phần bị xoá có chín lượt dùng thật `Chủ: Epic 7`: dải khớp mờ, F3 trên macOS, tab Concordance, danh sách câu trùng nguồn, Quản lý TM, xuất/nhập TMX kèm mở bằng OmegaT, Xem prompt có cặp TM, điền sẵn khi mở Chương, và hộp chọn "Tệp này là bản dịch của tôi". Kiểm C vì thế xanh dù chưa ai chạy các lượt đó: cổng canh chủ của mục còn lại, không thấy mục đã biến mất.

**N2. Spine vẫn trái với mã ở bốn chỗ (R-7).** AD-6 ghi "không sửa cặp cũ" trong khi Quản lý TM sửa, xoá và chuyển tầng; chính spine dòng 1112 đã viết "hàng TM sửa và xoá được". AD-18 ghi hai khoá, mã có bốn. AD-49 mục 3 chưa có `tm_unit`. AD-48 Binds và cây thư mục chưa nêu TMX ở `core/tm/tmx.rs`.

**N3. Việc giữ khoá Tác phẩm khi đọc TM: nửa nặng đã hết.** Số R-4 là 200.000 cặp trên bản release, đo 2026-10-06, chưa đo lại.

| Đường | Số R-4 (p50) | Hôm nay, theo đọc mã |
|---|---|---|
| Dịch lô 100 câu | 81,9 s | Story 4-15 lắp prompt ngoài khoá, chỉ giữ khoá lúc đọc |
| Dịch một câu, Xem prompt | 0,6 s | Vẫn đọc và chấm trọn TM dưới khoá mỗi lần bấm |
| Concordance, Quản lý TM | 0,16 s | Không đổi, chỉ giữ khoá lúc đọc |
| Đọc Keychain dưới khoá | không đo | ✅ Đã sửa ở `7736c5e0` (Story 6-28); mục nợ đã đóng 2026-12-23 |

**N4. Một hàng TM mang xuất xứ lạ vẫn làm hỏng khớp mờ, Concordance, Quản lý TM và xuất TMX** (`core/tm/mod.rs:207`, `:745`). Chỉ đường nạp Chương biết lùi. Mục nợ của nó cũng mất trong `eea8d3af`. Mã hiện tại chỉ ghi giá trị hợp lệ, nên ca này cần dữ liệu hỏng hoặc kho từ bản mới hơn.

### Nghiệm thu hành vi

| Đã chạy | Kết quả |
|---|---|
| `tm_boundary`, `tm_contract`, `tm_policy_contract`, `tm_wire`, `tmx_contract` | 242/242 xanh, 2 ca bỏ qua |
| 13 tệp vitest `tm*` | 246/246 xanh |
| `check:debt-owner` | Xanh |

Khác lần trước, `e2e/` nay có ca chạm TM: `story-12-14-tm-only-mine` (công tắc chỉ dùng cặp của tôi, danh sách Quản lý TM, Concordance qua IPC), `story-12-9-strip-row-track` và `story-13-6-ra-be-mat-workspace` (vị trí dải). Chưa ca nào đi qua điền sẵn khi mở Chương hay xuất/nhập TMX. Lượt này không mở app, không chạy e2e và không chạy trọn bộ test.

### Cải thiện môi trường

Ice đồng ý và đã áp dụng mục 2 đến 5 ngày 2026-12-23; mục 6 còn mở.

| # | Việc | Nơi sửa | Nguồn |
|---|---|---|---|
| 1 | ✅ Không cần khôi phục mục nợ: Ice xác nhận đã dùng thật 2026-12-23 | không | N1, R-11 |
| 2 | ✅ Đóng mục Keychain bằng dòng `→ ✅` trỏ `7736c5e0` | `deferred-work.md` | N3 |
| 3 | ✅ Thêm luật: lệnh Rust mới và wrapper `invoke` của nó nằm cùng một pha | `AGENTS.md` §Policy, dòng chia pha | R-13 |
| 4 | ✅ Bỏ "(machine-read by `git_evidence.py`)": script không còn trong skill retro đang cài | `AGENTS.md` §Conventions | R-14 |
| 5 | ✅ Ca test đòi mọi lớp phủ `aria-modal` có mặt trong `keymapIsBlocked`, trừ miễn trừ có tên; gỡ `tmImportOverlayIsOpen` thì ca đỏ đúng chỗ. Ca này lộ ba lớp phủ không chặn phím mà không có quyết định nào ghi lại: danh sách dấu và mục lục ở Chế độ đọc, ngăn kéo Tra cứu. Ice chốt 2026-12-24 chặn cả ba; ngăn kéo vẫn cho chạy `lookup.*` và `tm.concordance` vì hai nhóm đó tác động lên chính panel nó chứa | `tests/frontend/keymapBlockedModals.test.ts`, `src/keymapBlocked.ts` | Nợ 7-9 và 7-10 đã bị xoá |
| 6 | Winston hoà giải bốn chỗ ở N2 | spine | R-7 |

### Việc mã tuỳ chọn, giao `bmad-agent-dev`

- Dịch một câu và Xem prompt: chấm TM sau khi nhả khoá, theo khuôn của khớp mờ (N3).
- Hàng TM mang xuất xứ lạ: bỏ qua hàng đó và báo, thay vì hỏng cả lượt đọc (N4).

### Phán quyết

**`accepted-with-open-items`**, Ice xác nhận lượt dùng thật ngày 2026-12-23. Tiêu chí: đã khai (`Done when`).

| `Done when` | Kết quả |
|---|---|
| 1. Xác nhận tự ghi cặp vào TM | Đạt ở tầng test |
| 2. Điền sẵn chưa xác nhận, khớp mờ kèm diff, Concordance | Đạt ở tầng test |
| 3. Xuất xứ và ưu tiên cặp của chính người dùng | Đạt ở tầng test |
| 4. Quản lý TM và TMX hoạt động trên dữ liệu thật | Đạt theo xác nhận của Ice 2026-12-23; agent không tự kiểm trong app |
| 5. Nửa TM của FR44, FR70, FR129 | Đạt theo ticket 7.1 và 7.11 |

Cả ba điều kiện lật của 2026-10-05 (R-1, R-2, R-11) đã xong. Việc còn mở: R-7, nửa sau của R-13, và hai việc mã tuỳ chọn ở trên.
