> **Lược 2026-12-08 (Ice chốt).** Đã dọn gọn sổ nợ từ 1.057 mục xuống chỉ giữ lại **22 mục** bug thật, tối ưu đường nóng và 2 tính năng nhỏ cần làm.
> Toàn bộ bản gốc trước khi dọn nằm trong git: `git show 5ecf0aed:_bmad-output/initiative-auratranslate/deferred-work-backup-2026-11-29.md`.

## Deferred from: 4-2-cau-hinh-nha-cung-cap-ai (2026-09-16)

- source_spec: `_bmad-output/implementation-artifacts/spec-4-2-cau-hinh-nha-cung-cap-ai.md`
  summary: **AC "kiểm tra kết nối" không dựng — cần một lượt gọi mạng thật ra khỏi
    `core/ai/`, và AD-13 cấm mọi file ngoài `core/ai/**` gõ tên module đó (không miễn trừ cho
    `lib.rs`/`commands/`).**
  evidence: Story 4.2 chỉ dựng `core/aiconfig/` (đọc/ghi hai tầng, validate hình dạng giá
    trị) — không `TranslationProvider` nào được khai (AD-2 khoá số cổng ở ba, `ai/` là
    "chưa khai, Epic 4" cho tới lúc có chỗ gọi thật đầu tiên), không `reqwest`/`keyring` nào
    trong `core/ai/` (đo 2026-09-16: `core/ai/mod.rs` vẫn 10 dòng, 0 dòng mã). Một AC "bấm
    nút, gọi thật tới endpoint, báo kết nối được hay không" đòi CHÍNH lượt gọi đó sống ở
    `core/ai/` — nới gate một story sau khi Story 4.1 vừa dựng nó là đúng thứ AD-13 tồn tại
    để chặn.
    **(Chủ: Story 4.8 — "Dịch một segment với kết quả chảy dần", chỗ gọi provider THẬT ĐẦU
    TIÊN của toàn Epic 4 theo `epic-4-context.md` §Cross-Story Dependencies. Story đó khai
    `TranslationProvider` (AD-2) và đường gọi mạng thật vào `core/ai/`; "kiểm tra kết nối" là
    một biến thể rẻ của đúng lượt gọi đó, không phải một cơ chế thứ hai.)**
  → 🔵 **CHUYỂN CHỦ 2026-09-21 (Story 4.8, Decision 4 — Ice chốt).** Rào cản KỸ THUẬT mục nợ
    này nêu đã GỠ: `TranslationProvider` (AD-2) đã khai, `core/ai/client.rs` đã gọi mạng thật.
    Nhưng Story 4.8 KHÔNG dựng nút "kiểm tra kết nối" — Decision 4 (đóng băng) ghi rõ lý do:
    nút đó sống ở màn hình CÀI ĐẶT, không ở Workspace, và tự nó review/test/merge được ĐỘC LẬP
    — nhận vào Story 4.8 sẽ phá luật một-story-một-mục-tiêu của chính dự án. `epics.md` KHÔNG
    bị sửa (một năng lực chưa dựng không phải một lệch spec). **Chủ mới:** một story CHƯA CÓ
    SỐ cho nút "Kiểm tra kết nối" trên màn Cài đặt — không một story đã đánh số nào trong sprint
    hiện tại (4.9 lô, 4.10 lỗi, 4.11 token, 4.12 bố cục hẹp) tự nhiên ôm nó. Cần Ice xếp lịch.
  → 2026-10-06 (Story 4.8 đã done) — Chủ: Ice — mục tự ghi chủ mới là một story chưa có số và cần Ice xếp lịch.

## Deferred from: Story 11-7 lô B (2026-09-30)

- source_spec: `_bmad-output/implementation-artifacts/spec-11-7-lo-b-ai-module.md`
  summary: `src/settingsState.ts` dòng ~93 ghép khoá bằng ba byte NUL THẬT trong template literal (không phải `\u0000`), nên git coi tệp là nhị phân: `git grep`/`git diff` im lặng bỏ qua nó (diff lô A chỉ ghi "Bin 19084 -> 14097").
  evidence: lượt review lô B tưởng `loadAiConfigSection` không có chỗ gọi vì `git grep` không thấy lời gọi ở `settingsState.ts:211`; `python3` đếm được 3 byte `\x00`. Sửa: thay bằng `\u0000`. Chủ: Amelia.
  → ✅ ĐÃ ĐÓNG 2026-12-09 (Story 6)

## Deferred from: retro Epic 11 → correct-course Story 11.8 (2026-09-30)

- source_spec: `_bmad-output/implementation-artifacts/spec-11-8-lo-a-rust-boundary-and-guards.md`
  summary: `save_chapter_position` kiểm cặp `segment.id`/`chapter_id` không lọc `retired_at IS NULL`, nên một id câu đã về hưu vẫn được ghi vào `chapter_position` — cùng lớp lỗi F-R-6 mà 11.8 lô A vừa vá ở `unconfirm_edited_segments` và `save_segment_targets`.
  evidence: `src-tauri/src/commands/segment.rs:1642` (`SELECT COUNT(*) FROM segment WHERE id = ?1 AND chapter_id = ?2`); review lô A (V1). Nhẹ: `read_open_chapter_segments` có đường lùi khi vị trí trỏ vào câu về hưu. Có trước lô A. Chủ: Amelia.
  → ✅ ĐÃ ĐÓNG 2026-12-09 (Story 6)
- source_spec: `_bmad-output/implementation-artifacts/spec-epic-7-retro-r-4-measure-openworkstate-hold.md`
  summary: The OS keychain read (`keychain::read()`) happens inside `prepare_translate_call` and `prepare_batch_call` while `OpenWorkState` is held, so a slow or prompting keychain stalls a flush or confirm; it is not timed and has no number.
  evidence: Ice chose not to time it (Q2=A, 2026-10-05): under `nfr-bench` `keychain::read()` returns a dummy key, so the R-4 numbers exclude it. Fix shape if wanted: read the key before taking the guard. Chủ: Epic 7.
  → ✅ ĐÃ ĐÓNG 2026-12-23 (Story 6-28, `7736c5e0`): khoá API được đọc khi không giữ khoá Tác phẩm.

## Deferred from: rà các plan in-progress (2026-10-07)

- source_plan: `_bmad-output/initiative-auratranslate/tickets/epic-hoan-thien-giao-dien-theo-mockup/tickets/story-workspace-luoi-hai-cot-va-thanh-trang-thai-plan.md`
  summary: Câu bỏ qua (`is_omitted`) được trình đọc màn hình đọc là "chưa dịch" (hoặc "chưa xác nhận" nếu có chữ): `resolveSegmentRule` không có nhánh bỏ qua, và từ 12-7 tên truy cập ô bản dịch là kênh duy nhất nói trạng thái.
  evidence: `src/panels/editorSegments.ts::resolveSegmentRule` và `GridPanel.vue::cellLabelOf`; cột ⑤ cũ in cùng chữ sai, nên lỗi có từ trước 12-7. Sửa cần khoá `state_omitted` và một nhánh trước `none`.
  Chủ: Epic 12.
  → ✅ ĐÃ ĐÓNG 2026-12-09 (Story 6)
- **Mở Attribution từ ngăn kéo Tra cứu rồi bấm tab chế độ thì ngăn kéo hiện lại trên chế độ mới và kéo tiêu điểm vào nó** (Story 12-21, triage hàng 24).
  summary: `mode.*` chỉ đóng Attribution; `lookupDrawerIsOpen` sống qua lượt đổi chế độ, `.ld-scrim` ở gốc hiện lại khi `v-show` lật và `nextTick` trả tiêu điểm về nút mở trong ngăn kéo. Esc đóng được ngăn kéo; gọi `closeLookupDrawer` từ `mode.*` thì focus-return của ngăn kéo tranh với chế độ mới.
  Chủ: Epic 12.
  → 🟡 2026-12-09 (Story 6) mã và test đã sửa; còn lượt dùng thật: mở ngăn kéo Tra cứu → Attribution → bấm tab chế độ khác trong app thật, tiêu điểm nằm trong chế độ mới. Chủ: Ice.
- **Bấm vùng không nhận tiêu điểm của thanh tiêu đề khi Attribution mở làm tiêu điểm rơi về `body`, Esc và Tab không còn tới `.attr-screen`** (Story 12-21, triage hàng 29).
  summary: Đã có từ trước với lề scrim cũ ngoài `.attr-panel`; thanh tiêu đề còn sống nên vùng rộng hơn. Sửa cần một đường Esc cấp ứng dụng đi qua `isBlocked` (`src/main.ts`).
  Chủ: Epic 12.
  → KHÔNG LÀM 2026-12-24 (retro Epic 12, Ice quyết).

## Deferred from: code review of story-luoi-doi-chieu-chia-khoi-200-hang-plan (2026-10-24)

- source_plan: `_bmad-output/initiative-auratranslate/plan-the-loai-chon-tu-danh-sach.md`
  summary: Đổi Thể loại cho Tác phẩm có sẵn — lệnh Rust ghi `work.genre` rồi dựng lại `meta.json` rồi reindex (khuôn `set_work_status_override`), ô chọn ở trang Tác phẩm, gọi lại hàm tự chọn bộ prompt sau khi đổi.
  evidence: Tách khỏi plan danh sách thể loại vì plan ba phần dài 2.886 token (tiktoken). Không có nó, 47/47 Tác phẩm của Ice giữ thể loại rỗng mãi và không bao giờ được tự chọn bộ prompt; Ice chọn làm ngay sau plan này. **Chủ: Ice.**

## Deferred from: panel Đề xuất AI gọn (2026-10-26, tách khỏi plan-panel-de-xuat-ai-gon)

- source_plan: `plan-panel-de-xuat-ai-gon.md`
  summary: Dòng đầu panel Đề xuất AI và màn Prompt báo "Chưa có bộ prompt nào" cả khi `loadPromptSets()` chưa về hoặc nạp lỗi (`promptSets.length === 0`, không đọc `promptSetLoading`/`promptSetLoadError`).
  evidence: Có từ trước plan này (panel cũ cùng điều kiện); một lượt nạp lỗi bảo Ice đi tạo bộ mới thay vì báo lỗi — đúng lớp "im lặng rỗng" của AGENTS.md. **Chủ: Ice.**
  → ✅ ĐÃ ĐÓNG 2026-12-09 (Story 6)

## Deferred from: Story 14.1, hạ cổng Kiểm M cùng sổ nợ chỉ co lại (2026-10-30)

- Hàng chọn cột ở xem trước song ngữ tràn sang cột bảng mã khi ô mẫu dài: `.bip-columns` là flex không `flex-wrap`, nhãn và ô `Cột đích` đè lên danh sách bảng mã.
  Thấy trên ảnh bàn đo 14-7, cửa sổ rộng 1280, dòng đích 48 từ; CSS này story không đổi. Chưa quyết sửa.
  Chủ: Ice. Trỏ: `src/BilingualImportPreviewOverlay.vue` `.bip-columns`.
- Đường phím có thể làm rơi tiêu điểm về `body` ở màn song ngữ: `Enter` làm hàng cuối hết lệch thì `v-if` huỷ `.bip-mismatch-focus`, keydown không còn tới `.bip-screen`, kể cả `Esc`. Suy từ mã, chưa đo; đường chuột không bị vì tiêu điểm ở `panel`.
  Epic 14 cấm đổi đường phím nên story 14.7 không sửa.
  Chủ: Ice. Trỏ: `src/BilingualImportPreviewOverlay.vue` `.bip-mismatch-focus`.

## Deferred from: Story 14.3, chọn nhiều đoạn và chuyển Chương bằng chuột (2026-10-30)

- `Mod+Enter` trên 9.850 câu đo 109–119 ms ở cả bản `baseline_revision` của 14.13, vượt trần 100 ms; nghiệm thu `8260a92` ngày 2026-10-24 đo 68–97 ms, phím cuối 56–77 ms nay 80–92 ms. Tải máy tương đương, nguyên nhân chưa quy được.
  Cần: chặn đôi bằng bàn `2-15-ban-do` giữa `8260a92` và `27574847`.
  Chủ: Ice. Trỏ: `_bmad-output/implementation-artifacts/14-13-ban-do/ket-qua.md` §Bàn gõ trước và sau.
  → 🔵 2026-11-02: đo xen kẽ cùng bàn, 9.850 câu, dừng theo yêu cầu của Ice sau 3 phiên: HEAD `d8c6304e` `Mod+Enter` 139 · 113 ms, phím cuối 77 · 97 ms; `8260a92` 78 ms, phím cuối 59 ms. Nghiêng về hồi quy thật nhưng mốc cũ chỉ một phiên, chưa kết luận. Số thô: `2-15-ban-do/ket-qua-t15-*.json`.

## Deferred from: `plan-bo-cu-chi-backspace-gop-cau.md` (2026-11-01)

- `check:panel-refs` đỏ từ `48ea2d4b`: `heldCaret` ở `src/commands/focus.ts:434` là ô nhớ cấp module trong tệp không có hàm `reset*`, nên `pre-push` chặn ở cổng thứ sáu dù cả ba commit chưa đẩy lên `origin`.
  Cần: đổi `dropHeldCaret` thành `resetHeldCaret` tự gán `heldCaret = null`, hoặc thêm miễn trừ có lý do; quyết cùng lúc nó có phải dọn khi đổi Tác phẩm không.
  Chủ: Story 14.11. Trỏ: `scripts/check-panel-refs.mjs`.
  → ✅ ĐÃ ĐÓNG 2026-12-25 (Story 14.11, `341a97c9`): đổi thành `resetHeldCaret`; `check:panel-refs` xanh.

## Deferred from: `plan-nightly-e2e-xanh` (2026-11-02)

- Đường URL: lệnh lazy `preview_chapter_detail` trả `None` khi 4 096 byte HTML thô đầu tiên không có dấu xuống dòng nào. Lỗi có từ Story 6.10a. Khi đó webview xoá cả danh sách khối lẫn tầng luật, im lặng. Đường này chạy mỗi lần đổi luật và mỗi lần dời con trỏ sang Chương k > 0, nên trên trang HTML nén một dòng, tiêu chí 7 của 6.24 (đổi luật thì chỗ gạch đổi ngay) mất khối thay vì đổi gạch.
  Cần: chi tiết lazy không phụ thuộc cửa sổ hiển thị của HTML thô; ca e2e với HTML một dòng dài hơn 4 096 byte.
  Chủ: Ice. Trỏ: `commands/project/mod.rs` `chapter_detail_for_index` → `display_window_for_chapter`; `story-man-xem-truoc-nhap-van-ban-hien-mot-lan-cho-luat-xoa-gach-ng-plan.md` §Review Triage Log.
  → 🔵 2026-11-29: gộp thêm trỏ từ mục trùng Story 14.6 — `src-tauri/src/core/segment/encoding.rs::pipeline_window_for` (`window_safe_prefix` cắt theo dòng ra `None`, trả `import.web_internal_error` cho Chương k > 0). **Chủ: Ice.**
- source_plan: `tickets/epic-quy-uoc-chu-viet/tickets/story-mot-luat-global-anh-dau-va-thay-mot-cho-trong-chuong-ang-mo-plan.md`
  summary: `ai_config_get` giữ khoá `OpenWorkState` qua `keychain::configured()` (`commands/aiconfig.rs:421-424` → :206); một hộp thoại Keychain chờ người bấm làm treo mọi lệnh đồng bộ cần Tác phẩm đang mở.
  evidence: có từ trước 16.1; `sample` lúc spec e2e 16-1 treo trên máy khoá cho thấy main thread chờ mutex trong `read_open_chapter_segments`, một task tokio nằm trong lượt dò Keychain, `SecurityAgent` đang chạy.
  Chủ: Ice

## Deferred from: research gõ chậm Song song, pha 0–2 (2026-11-12)

- Lượt vẽ lại gạch chân (`repaintProofreadHost`) gỡ rồi bọc lại mọi ô có dấu trong cả Chương, và tra mỗi câu bằng một lượt quét cả lưới. Chromium 156, 667 câu: 15 ms ở 25 ô có dấu, 72–112 ms ở 100, 0,7–1,4 s ở 667. Nó chạy mỗi lần danh sách câu hay kết quả soát lỗi/quy ước đổi, và sau mỗi `keydown`.
  Quan trọng vì Chương có nhiều dấu sẽ khựng ở mỗi lượt xác nhận và mỗi phím. Chủ: Epic 16. Trỏ: `research-go-cham-luoi-subgrid-webkit/handoff-xac-nhan-song-song.md` §Đã loại.
  → 2026-12-25 (đóng Epic 16, Ice quyết): còn thật ở `src/panels/proofreadHighlight.ts::repaintProofreadHost`. Chủ: Amelia.
  → ✅ ĐÃ ĐÓNG 2026-12-25 (no-amelia): lượt vẽ chỉ chạm ô có dấu thật sự đổi và tra ô bằng một lượt quét. Trỏ: `spec-no-amelia-2026-12-25-result.md`.
- Trên `master` sau v1.0.2, lượt quét lại quy ước chữ sau mỗi lần lưu (`conventionState.ts`, `onEditorFlushed`) luôn thay Map kết quả mới, nên cả Chương bị vẽ lại gạch chân mỗi 2–5 giây khi đang gõ liên tục, kể cả khi không có gì đổi.
  Quan trọng vì sẽ phát hành cùng bản kế tiếp, cộng dồn với mục ngay trên. Chủ: Epic 16. Trỏ: commit `c622f334` và mục ngay trên.
  → 2026-12-25 (đóng Epic 16, Ice quyết): còn thật ở `src/conventionState.ts:174`. Chủ: Amelia.
  → ✅ ĐÃ ĐÓNG 2026-12-25 (no-amelia): kết quả quét không đổi thì giữ nguyên Map, không vẽ lại. Trỏ: `spec-no-amelia-2026-12-25-result.md`.

## Deferred from: bug 2.19 gõ có dấu ở Song song chậm (2026-11-12)

- Khi một lượt ghi `target_text` không qua gõ phím (`replaceEditorSegment`) chạm câu có chữ chưa flush, mà ô đó đang giữ tiêu điểm, Vue ghi đè chữ đang gõ, và lượt chép lại không đặt lại vì bỏ qua ô có tiêu điểm. Hành vi này có từ trước bug 2.18, ca `gridRestoreEditedText` "ô đang giữ tiêu điểm" ghi nhận nó.
  Quan trọng vì nếu có chỗ gọi chạm được ca này thì người dịch mất chữ đang gõ mà không có báo lỗi. Cần lần từng chỗ gọi (`conventionState.ts`, `proofreadState.ts`, `reviewModeState.ts`, `segmentHistoryState.ts`, `editorPanelState.ts`) xem có giữ tiêu điểm ô hay flush trước không. Chủ: Epic 2. Trỏ: plan bug 2.18, Review Triage Log.
  → 2026-12-25 (đóng Epic 2, Ice quyết): chưa ai lần hết các chỗ gọi. Chủ: Amelia.
  → ✅ ĐÃ ĐÓNG 2026-12-25 (no-amelia): chữ chưa lưu và caret được giữ; mọi chỗ gọi đều đi qua `replaceEditorSegment` nên sửa ở đó. Trỏ: `spec-no-amelia-2026-12-25-result.md`.

## Deferred from: thiết kế tra bằng một cú bấm, FR21 (2026-11-12)

- Ở `dict-vietphrase.db`, điều kiện tra chính xác `(headword = ?1 OR headword_simp = ?1) AND lang = 'zh'` (`core/dict/query.rs:217`) ra kế hoạch `SCAN`, mất 77 ms một lượt, vì `headword_simp` toàn NULL nên `sqlite_stat1` khiến planner bỏ qua chỉ mục (`dict-core.db` vẫn đi `MULTI-INDEX OR`, 0,0 ms). Mới đo bằng SQLite 3.43 của hệ thống với tham số gắn, chưa đo bằng SQLite bundled của rusqlite 0.40.1.
  Quan trọng vì nếu app cũng quét bảng thì mỗi lượt Auto-Lookup trả thêm khoảng 77 ms ở đường nóng mà AD-26 bắt phải đi B-tree, và tra bằng một cú bấm sẽ gọi đường này nhiều hơn. Chủ: Amelia. Trỏ: commit `2358e434`.

## Deferred from: xuất bản dịch đổi ngoặc kép cong (2026-11-13)

- `core::docx::read_element_text` (`src-tauri/src/core/docx/mod.rs`) bỏ qua `Event::GeneralRef` của quick-xml 0.41, nên `&quot; &amp; &lt; &gt;` trong `w:t` rơi im lặng khi đọc `.docx`; `tmx.rs` có xử lý nhánh này.
  Quan trọng vì nhập lại bản rà soát `.docx` hai cột sẽ báo câu có `"`/`&` là "đã sửa" với chữ mất dấu, và chấp nhận thì ghi chữ thiếu dấu vào `target_text`; nhập Tác phẩm `.docx` cũng mất các ký tự đó. Chủ: Ice. Trỏ: `plan-xuat-ngoac-kep-cong.md` Implementation Notes.
  → 🟡 2026-12-09 (Story 6) mã và test đã sửa; còn lượt dùng thật: nhập lại bản rà soát `.docx` hai cột có `"Đi đi" & về` chưa sửa → 0 câu sửa, Chương giữ dấu. Chủ: Ice.

## Deferred from: Dịch một câu ra ba bản (2026-11-30)

- source_plan: `_bmad-output/initiative-auratranslate/plan-nhap-luon-giu-ranh-gioi-doan.md`
  summary: Ca e2e "Nhập luôn, nối sau" ở `e2e/specs/story-12-6-import-preview.e2e.mjs:195` dùng CSV chỉ lệch ở Tách câu (`甲。乙。,Mot hai`), mà màn xem trước mặc định Giữ khối đoạn từ 37e3f5dd, nên có lẽ hàng không lệch, `primaryDisabled` sai, và ca chưa từng chạm nhánh khối của ImportUnlinked.
  evidence: chưa xác minh (maybe-false, nếu đúng là medium); đọc lượt nightly e2e gần nhất cho spec này hoặc chạy riêng nó sẽ phân xử. Chủ: Amelia. Trỏ: `src/config/project.ts:917`.
  → 🔵 2026-12-05: đúng — lượt CI bấm tay 47380313186 (commit 88893167, nhánh tạm Thôi Xao) đỏ ở ca này: `expect(received).toBe(expected)`.
  → 🟡 2026-12-09 (Story 7) CSV nay lệch ở cả Giữ khối đoạn (`"甲。\n乙。",Mot hai`), ca xanh trên máy và đối chứng CSV cũ đỏ ở `unlinkedPresent`; còn lượt CI bấm tay trên `master`.
  → ✅ ĐÃ ĐÓNG 2026-12-10 (Story 7) — lượt CI bấm tay 48340781237 (`27ce85da`): `story-12-6-import-preview` xanh trên runner macOS.
- source_plan: `_bmad-output/backlog/story-ung-dung-mang-ten-va-mau-thoi-xao-plan.md`
  summary: Hai spec e2e đỏ vì mã nhập song ngữ đổi mà spec chưa theo: `story-12-14-tm-only-mine` gọi `preview_bilingual_import_from_file` thiếu khoá bắt buộc `paragraphBlocks` (37e3f5dd); ca đầu của `story-12-6-import-preview` và `story-6-25-import-entry` chờ câu "Chỉ tải đúng 3 link" mà d85703b9 đã bỏ (nhận chuỗi rỗng).
  evidence: lượt CI bấm tay 47380313186, macOS e2e đỏ đúng ba spec này; nightly gần nhất (45528821317, 2026-11-25, trước hai commit) không đỏ chúng; nhánh Thôi Xao chỉ đổi năm chuỗi `vi.json` không spec nào đọc. Chủ: Amelia. Trỏ: `e2e/specs/story-12-14-tm-only-mine.e2e.mjs:43`, `story-12-6-import-preview.e2e.mjs:185`.
  → 🟡 2026-12-09 (Story 7) spec 12-14 đã sửa ở `c758517d`; hai ca URL nay khẳng định không còn "Chỉ tải đúng", xanh trên máy, đối chứng trả câu hứa đỏ; còn lượt CI bấm tay trên `master`.
  → ✅ ĐÃ ĐÓNG 2026-12-10 (Story 7) — lượt CI bấm tay 48340781237 (`27ce85da`): `story-12-14-tm-only-mine`, `story-12-6-import-preview`, `story-6-25-import-entry` cùng xanh trên runner macOS.
- source_plan: `_bmad-output/backlog/story-ba-ca-e2e-nhap-xanh-lai-plan.md`
  summary: Lượt CI bấm tay 48340781237 (`27ce85da`) đỏ ở hai spec ngoài Story 7: `story-13-9-chieu-cao-hang-va-icon` ca layout switch (lệch 3,5 px, trần 0,5) vì `49b5275d` chủ ý canh giữa icon `ui-seg--nav` mà spec còn đòi đáy trên baseline; `segment-backspace-merge` AC7 `Mod`+click không đặt chỗ cắt sau 10 s, chưa rõ nguyên nhân.
  evidence: cả hai xanh ở run 47380313186 (`88893167`); AC7 có thể là hồi quy thật nên chưa được sửa spec; trên máy Ice mọi spec qua `openWorkspaceWithWork` không mount (URL `tauri://localhost`) nên chưa tái hiện. Chủ: Ice. Trỏ: `e2e/specs/story-13-9-chieu-cao-hang-va-icon.e2e.mjs:333`, `e2e/specs/segment-backspace-merge.e2e.mjs:246`.
  → 🟡 2026-12-10 (Story 7) vế 13-9 KHÔNG LÀM theo quyết định Ice: header cố ý canh logo theo baseline với các nút, ca layout switch bị gỡ khỏi spec; còn vế AC7 của `segment-backspace-merge`. Chủ: Ice.
  → 🔵 2026-12-10: thêm một vế chỉ lộ trên máy có từ điển (CI bỏ qua ca này): `story-13-9` ca `.lookup-collapse` đỏ, chevron dời ngang 163–333 px khi thu gọn nguồn; đỏ cả trước khi bỏ bóng panel (b860edc2) nên không do lượt đó. Chủ: Ice.
  → 🟡 2026-12-10 (Story 7) vế AC7: chẩn đoán run 48464781889 cho thấy điểm bấm rơi vào nửa trái chữ đầu (offset 0) vì text node đầu của ô trên runner dài một chữ; spec nay nhắm chữ thứ ba qua mọi text node, xanh trên máy; còn lượt CI xác nhận. Chủ: Ice.
  → ✅ ĐÃ ĐÓNG 2026-12-10 (Story 7) — lượt CI bấm tay 48473275541 (`779e9242`): job e2e macOS xanh 97/97, gồm `segment-backspace-merge` và `story-13-9`; vế `.lookup-collapse` chỉ lộ trên máy có từ điển còn ở dòng 🔵 phía trên và chuyển sang mục riêng.
- source_plan: `_bmad-output/backlog/story-ba-ca-e2e-nhap-xanh-lai-plan.md`
  summary: `story-13-9` ca `.lookup-collapse` đỏ trên máy có từ điển: chevron dời ngang 163–333 px khi thu gọn nguồn; CI bỏ qua ca này vì runner không có từ điển nên chưa cổng nào thấy.
  evidence: đo trên máy Ice 2026-12-10, đỏ cả với CSS trước `b860edc2`. Chủ: Ice. Trỏ: `e2e/specs/story-13-9-chieu-cao-hang-va-icon.e2e.mjs:360`.
- source_plan: `_bmad-output/backlog/story-ba-ca-e2e-nhap-xanh-lai-plan.md`
  summary: `Mod`+click ở đầu câu nguyên văn (offset 0) ghi một chỗ cắt chờ (`data-cut-count` = 1) mà lưới không vẽ dấu nào, nên người dùng không thấy gì mà trạng thái đã đổi.
  evidence: đo trên máy 2026-12-10 trong spec `segment-backspace-merge` (bấm tại 81,134 ⇒ `dauCat` 0, `oCoDauCat` 1). Chưa xét `⌘/` làm gì với chỗ cắt ở 0. Chủ: Ice. Trỏ: `src/panels/GridPanel.vue::onSourceCellMouseUp`.

## Deferred from: Story 11-10 CI Windows và Defender (2026-12-08)

- Pha chạy `cargo test` trên `windows-2025` vẫn 1.234 s trong tiến trình, mà nguyên nhân không phải Defender (ảnh tắt sẵn quét thời gian thực, đã loại trừ `C:\` và `D:\`). Cờ MEMSTATUS có tới Windows (guard `store_contract` xanh) nhưng chưa đo cùng commit có và không có cờ (`tm_contract` 82,3 s và 92,8 s là hai commit khác nhau).
  Quan trọng vì nửa Windows vẫn là phần dài nhất của mỗi lượt CI (bước `cargo test` 28 phút), và ứng viên I/O còn lại (`TEMP` ở ổ `C:` của runner, đồng bộ đĩa của SQLite) chưa đo. Chủ: Ice. Trỏ: run 48077497159, plan Story 11-10.

## Deferred from: build phím tắt trong ô bản dịch (2026-12-11)

- source_plan: none
  summary: Xác nhận nhanh nhiều câu: hiện mỗi lần xác nhận chỉ ký một câu rồi đưa con trỏ sang câu liền sau, kể cả câu đã ký (`src/panels/editorPanelState.ts::confirmCurrentSegmentUnguarded`); chưa chọn giữa "xác nhận rồi nhảy tới câu chưa xác nhận" và "xác nhận cả loạt".
  evidence: Ice nêu 2026-12-11 cùng lượt với phím tắt trong ô bản dịch; tách ra theo lời Ice, làm phím tắt trước. Chủ: Ice.
  → ✅ ĐÃ ĐÓNG 2026-12-11 — Ice chọn "xác nhận rồi tới câu chưa xác nhận" thay vì xác nhận cả loạt; con trỏ nay tới câu chưa xác nhận kế tiếp sau mỗi lượt ký. Trỏ: `plan-xac-nhan-roi-toi-cau-chua-xac-nhan.md`.

## Deferred from: build xuống dòng thừa cuối câu dịch (2026-12-11)

- source_plan: `_bmad-output/initiative-auratranslate/plan-xuong-dong-thua-cuoi-cau-dich.md`
  summary: Chỉ trên Windows: câu có Enter thừa ở cuối (`A\n\n`, hai dòng), xoá dòng thừa rồi xác nhận thì hàng co giãn lên xuống, Ice nghi do cuộn; macOS không bị.
  evidence: chưa tái hiện được: Playwright Chromium 1255 và WebKit 2388 cho cùng chuỗi `textContent`, chiều cao ô và `scrollTop` qua Enter, Backspace và chuyển tiêu điểm xuống câu dưới; lưới có `scrollbar-gutter: stable`. Cần vệt Performance lấy qua cổng 9222 trên máy ảo Windows. Chủ: Ice.
  → 🔵 2026-12-11: Ice không tái hiện được trên Windows 11, chỉ gặp trên MBP 2015 Boot Camp Windows 10, và ở mọi lượt sửa rồi xác nhận chứ không riêng Enter thừa: bố cục làm mới chậm, chữ dồn xuống. Vệt cần lấy trên chính máy Boot Camp. Chủ: Ice.
  → 🔵 2026-12-11: `e2e/measure/confirm-trace.e2e.mjs` (WKWebView, Mac, Song song, 320 câu, tải máy 7,25, 8 lượt): mỗi Mod+Enter đổi cấu trúc hàng của khối lưới HAI lần cách ~130 ms, vì `syncTmFuzzyStrip` xoá dải bộ nhớ dịch (gỡ `strip-pad` ở cả bốn cột) rồi hiện lại sau `TM_FUZZY_SCAN_DEBOUNCE_MS` 150 ms; luồng chính bận ~40 ms + 12–16 ms ở lượt đầu, 25–56 ms ở lượt sau, đôi khi thêm ~30 ms quanh 290 ms ngoài lưới chưa rõ nguồn. Chưa biết đây có phải chỗ Ice thấy giật trên Boot Camp không. Chủ: Ice.
  → 🟡 2026-12-11: dải TM nay giữ chỗ hàng tới khi lượt tra câu mới trả về, nên mỗi lần xác nhận chỉ còn một lần đổi cấu trúc khối. Còn lại: Ice thử trên máy Boot Camp xem còn giật không; nếu còn thì lấy vệt. Chủ: Ice.
  → 🟡 2026-12-11: dải nổi nay đứng ngoài luồng (`absolute` theo hàng con trỏ), dời con trỏ không còn đổi cấu trúc khối lần nào. Còn lại như trên: Ice thử trên máy Boot Camp. Chủ: Ice.

## Deferred from: AD-75 đọc giá mô hình từ trang hãng (2026-12-12)

- source_plan: `_bmad-output/initiative-auratranslate/plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md`
  summary: Dòng chi phí sau lượt dịch (`estimate_cost_usd`) vẫn đọc bảng đóng gói, nên có thể khác giá vừa đọc ở danh sách mô hình; cần ghi giá đọc được xuống `global.db` kèm `fetched_at` (một migration) rồi cho `estimate_cost_usd` đọc giá đó trước.
  evidence: AD-75 Rule 6, câu hỏi mở 2 của `ad-brief-gia-mo-hinh-tu-trang-hang/`, Ice chọn để sau ngày 2026-12-12. Chủ: Sofia.
  → 🔵 2026-12-12: Ice chọn làm cùng lượt lưu danh sách mô hình xuống `global.db` (AD-75 🔵 mục 6–7), plan `plan-luu-danh-sach-mo-hinh-va-gia.md`. Chủ: Ice.
  → ✅ ĐÃ ĐÓNG 2026-12-12 (plan-luu-danh-sach-mo-hinh-va-gia) — dòng chi phí tra giá đã lưu trong `global.db` trước bảng đóng gói, ở cả bốn đường dịch.

## Deferred from: build chọn nhà cung cấp và mô hình chỉ nhập khoá (2026-12-12)

- source_plan: `_bmad-output/initiative-auratranslate/plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md`
  summary: Chưa chạy trong app thật với khoá thật: chọn Gemini → dán khoá → Lưu khoá → bấm Tải lại → chọn mô hình Đề xuất → Thử kết nối báo đã kết nối; đối chiếu giá hiện ra với trang hãng, và xem nhật ký "Đã gọi ra mạng" có hàng "Bảng giá".
  evidence: mọi test dùng fake HTTP hoặc fixture; không agent nào có khoá thật. Chủ: Ice.
  → 🔵 2026-12-12: thêm bước của `plan-luu-danh-sach-mo-hinh-va-gia.md`: đóng rồi mở lại app, danh sách hiện ngay với "Cập nhật lúc …" và nhật ký không có hàng mới; dịch một câu, dòng chi phí khớp giá đọc từ trang; khoá sai cho Gemini báo "Nhà cung cấp từ chối khoá API". Chủ: Ice.
  → 🔵 2026-12-13: thêm bước của `plan-khoa-gan-voi-nha-cung-cap.md`: lần đầu mở Cài đặt sau bản này, khoá cũ báo "Chưa biết khoá đã lưu là của hãng nào"; dán khoá xAI ở Dịch nhanh, Lưu khoá ⇒ danh sách tự tải; chọn lại OpenAI ⇒ dòng dưới ô khoá báo "Khoá đã lưu là của xAI" và Tải danh sách không ghi hàng mới vào nhật ký mạng. Keychain thật chỉ kiểm được bằng tay. Chủ: Ice.

## Deferred from: build xem trước song ngữ hiện đủ hàng (2026-12-14)

- source_plan: `_bmad-output/initiative-auratranslate/plan-xem-truoc-song-ngu-hien-du-hang.md`
  summary: Bảng xem trước song ngữ nay vẽ mọi hàng của bảng mà không cuộn ảo; chưa đo thời gian vẽ và thời gian dựng lại sau mỗi lượt đổi cột/quy nhóm với ~2000 hàng trong WKWebView thật.
  evidence: chỉ đo được trên tệp 39 hàng của Ice; một `.docx` cả cuốn có thể có hàng nghìn hàng, mỗi lượt `rebuild` vẽ lại cả bảng. Chưa rõ mức nặng (chưa đo, có thể là trung bình). Thứ chốt được: mở một bảng ~2000 hàng trong app thật và đo thời gian tới lúc vẽ xong. Chủ: Ice.

## Deferred from: phát hành 1.5.4 (2026-12-14)

- source_plan: none
  summary: `proofread_instruction_wire::a_reply_in_prose_leaves_the_batch_unscanned_and_never_clean` đỏ một lần trên runner macOS (CI 49245148268, `1ba9f53a`): 0 lượt gọi AI thay vì 3; chạy lại job thì xanh, máy Ice 20/20 xanh kể cả 15 lượt `--test-threads=12`.
  evidence: giả thuyết chưa chứng minh: mọi ca của tệp dùng chung một kho khoá giả cho cả tiến trình và `save_key` xoá rồi lưu lại khoá trước mỗi ca, nên một ca có thể quét đúng lúc ca khác vừa xoá khoá. Thứ chốt được: tái hiện bằng cách chèn độ trễ giữa xoá và lưu, rồi bỏ lượt xoá. `ai_batch_wire.rs` cùng khuôn. Chủ: Ice.

## Deferred from: đổi phím xác nhận câu sang Enter (2026-12-20)

- source_plan: `_bmad-output/initiative-auratranslate/plan-enter-xac-nhan-cau.md`
  summary: Chưa thử tay trên macOS WKWebView với bộ gõ tiếng Việt thật (Telex/VNI/EVKey): `Enter` lúc đang dựng/chốt dấu không xác nhận nhầm, `Enter` lúc đã chốt chữ thì xác nhận và sang câu chưa xác nhận kế tiếp, `Shift+Enter` chèn `\n` phẳng, `Enter` trên nút/Thư viện/Chế độ đọc/ô tìm kiếm giữ hành vi gốc (bấm "Về mặc định" ở Cài đặt → Phím tắt nếu máy từng gán `Shift+Enter`).
  evidence: Không bộ chạy test nào mô phỏng được bộ gõ tiếng Việt thật; chỉ xác minh được trong app thật. Chủ: Ice. Trỏ: `src/commands/keys.ts::createKeymap`.
- source_plan: `_bmad-output/initiative-auratranslate/plan-enter-xac-nhan-cau.md`
  summary: Chưa thử tay trên Windows WebView2 với bộ gõ tiếng Việt thật (UniKey/EVKey/Windows Telex): lặp cùng phép thử `Enter` xác nhận, chốt IME (`isComposing`/`keyCode === 229`), `Shift+Enter` xuống dòng phẳng, và `Enter` ngoài ô bản dịch.
  evidence: Không có môi trường WebView2 + bộ gõ Windows khi dựng bản vá. Chủ: B7. Trỏ: `src/commands/keys.ts::createKeymap`.

## Deferred from: bảy việc còn mở của retro Glossary (2026-12-23)

- summary: Bảng chờ Glossary quên một lượt quét dở sau khi thoát app: thoát giữa lúc quét rồi mở lại
    thì bảng trống lại ghi "đã sạch". Dấu "quét dở" chỉ sống trong bộ nhớ (`UnfinishedImportScans`,
    `commands/project/glossary_scan.rs`); nhớ qua lần mở sau cần một bước di trú `project.db`.
    Lối ra hiện có: nút Quét lại. Chủ: Amelia.
    → ✅ ĐÃ ĐÓNG 2026-12-23: bảng `glossary_scan_pending` (bước di trú 47 của `project.db`) ghi Chương chờ quét ngay trong giao dịch nhập.

## Deferred from: dọn hàm reset* không ai gọi (2026-12-24)

- summary: 25 hàm `reset*` trong `src/` không có chỗ gọi nào trong sản phẩm, nên `check:panel-refs` xanh mà không chứng minh
    state được dọn: 4 hàm không ai gọi (`resetGlossaryHarvest`, `resetTmImport`, `resetLookupTiming`, `resetThemeState`), 21 hàm chỉ
    test hoặc e2e gọi. Xét trước hai hàm đầu vì chúng giữ dữ liệu của Tác phẩm: gọi cạnh `resetGlossaryQueue()`, hay gỡ và miễn trừ
    có tên. Chưa kiểm từng hàm còn lại có đường dọn khác hay không. Chủ: Amelia. Trỏ: `scripts/check-panel-refs.mjs`.

## Deferred from: đóng Epic 13, 14, 17 (2026-12-25)

- summary: Phần chỉ kiểm được trên WebView2 của ba epic, gộp một mục vì các mục cũ rời sổ ở `eea8d3af` mà chưa được kiểm:
    lưới 7px (baseline, `round()` với `ch`, giãn dòng, viền `forced-colors`); nút và menu câu mở bằng chuột (`click` vẫn bắn, caret
    và phím chạy tiếp, phím Menu, `Q` không lọt sau lớp phủ); khung lớp phủ (bề rộng, một vùng cuộn).
    Chủ: B7. Trỏ: retro của ba epic; bản cũ `git show 5ecf0aed:_bmad-output/initiative-auratranslate/deferred-work.md`.
- summary: Danh sách mô hình AI tự cuộn (`max-height` 420px, `overflow-y: auto`) bên trong thân cuộn của Cài đặt, trái R4 của Epic 17.
    Vào từ `022dd4f2`, sau khi epic xây xong; Kiểm L không thấy vì chỉ quét `src/*Overlay.vue`. Đọc từ mã, chưa đo trên WKWebView.
    Chủ: Amelia. Trỏ: `src/AiModelPicker.vue:178`.
    → ✅ ĐÃ ĐÓNG 2026-12-25 (Ice chọn): bỏ vùng cuộn, danh sách hiện 10 dòng đầu và có ô lọc. Trỏ: `spec-no-amelia-2026-12-25-result.md`.
