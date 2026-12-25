---
epic: epic-luoi-7px-va-canh-baseline
date: 2026-12-25
verdict: accepted-with-open-items
criteria: declared
headless: true
---

# Retro: Lưới 7px và canh baseline cho toàn app

## Epic summary

- Vé: 9 story (13.1–13.9) đều `status: done`; Ice ký ngày 2026-12-25 (`6ee4616f`).
- Đã đọc: tệp epic, `tickets.toml`, các mục quyết định của 9 plan, sổ nợ hiện tại và bản trước `eea8d3af`, `scripts/check-tokens.mjs`, `tokens.json`, phần liên quan của `DESIGN.md`, `ci.yml`, CSS ở HEAD.
- Không đọc hoặc không chạy: mockup `luoi-7px.html`, thân các spec e2e, log CI/e2e, cổng, vitest, `cargo`, app thật. Kết quả CI, e2e, `check:tokens` là số người điều phối cung cấp.

## Environment improvements

Đề xuất, chưa áp dụng.

1. Cổng: Kiểm K đỏ với `em`/`rem` trần ở thuộc tính kích thước ngoài thân lưới (miễn trừ có tên). Hiện `declOffGrid` chỉ bắt `px` và `ch`, nên còn lọt `GlossaryQuickAdd.vue:295`, `ConventionReplaceOverlay.vue:706` (thêm 2026-11-09, sau lượt rà lớp phủ), `AiTranslationPanel.vue:1070`, `.status` ở ba tệp Library. Plan 13.8 đã ghi "Kiểm K không thấy".
2. Cổng e2e: cho e2e một từ điển fixture để ca `.lookup-collapse` (13.9) và khối nguồn (13.6) không `skip` trên CI. `c5d38600` và dòng nợ `.lookup-collapse` cho thấy hai lỗi này chỉ lộ trên máy có từ điển.
3. Cắt chữ: `DESIGN.md` §Điều khiển còn câu "24px ở dạng nhỏ" (dòng 577), trái R5; bỏ lịch sử chồng 🔵 quanh câu đó.
4. Con trỏ: `DESIGN.md` §Canh baseline chỉ khai hai ngoại lệ (checkbox/radio, đầu lớp phủ) trong khi `49b5275d` và `controls.css:143` canh giữa biểu tượng `ui-seg--nav`. Ghi ngoại lệ thứ ba tại chỗ.

## Optional code follow-ups

- `GlossaryQuickAdd.vue:295` `min-width: 8rem` (128px), lệch lưới.
- `ConventionReplaceOverlay.vue:706` và `panels/AiTranslationPanel.vue:1070` `min-width: 8.5em` (110,5px ở chữ 13px); 13.8 đã đổi đúng giá trị này ở `.ui-btn--pair` sang 112px.
- `modes/LibraryMode.vue:1038,1047,1093,1126`, `LibrarySearchResults.vue:424,433`, `LibraryWorkPage.vue:1101,1110` `min-height: 1em`; 13.8 đã đổi cùng kiểu dòng ở lớp phủ sang 21px.
- Ghi lại mục `B7` cho bốn điều chỉ kiểm được trên WebView2 (Done when 4).
- `.lookup-collapse`: chevron dời ngang 163–333px khi thu gọn nguồn trên máy có từ điển (đo 2026-12-10, sổ nợ `Chủ: Ice`); không đo lại trong retro này.
- Mục nợ 13.9 "hàng chưa khai chiều cao bội 7" (`.lookup-head-row`, `.review-bar`, `.pl-kind`, …) và câu hỏi chevron trong nút biểu tượng rời sổ ở `eea8d3af`, không thấy bản ghi quyết định; Ice xác nhận bỏ hay ghi lại.

## Verdict

**accepted-with-open-items.** Lưới 7 đã vào mã và cổng; Done when 4 không còn đạt vì mục `B7` đã rời sổ nợ, và R1 còn vài khai báo lệch lưới.

| Done when | Kết quả | Bằng chứng |
|---|---|---|
| 1. Kiểm E, K trên lưới 7 xanh, có ca tự kiểm đỏ, CI xanh cả Windows | Đạt | `check:tokens` thoát 0 ở `6ee4616f`; `E_CASES`, `K_CASES`, `K_SIZE_CASES` trong `check-tokens.mjs`; đối chứng gỡ thật ở plan 13.1 (K 4 ca, E 3 ca đỏ) và 13.2 (`ch` 5 ca); `ci.yml` chạy `check:tokens` trên matrix, run 51709905784 ở `1b38fcfd` xanh windows-2025 và macos-26 |
| 2. Test hành vi có từ trước vẫn xanh, chỉ đổi ca ghim px | Đạt phần xanh; vế "chỉ đổi số px" không được kiểm toàn bộ | CI trên; e2e 48473275541 (2026-12-10, chỉ macOS) xanh. `c5d38600` sửa thêm spec cũ theo quyết định khác. Sau lượt e2e đó mã `src` còn đổi; job e2e của CI mới nhất bỏ qua |
| 3. Mục nợ `Chủ: Epic 13` đã đóng bằng lượt dùng thật | Đạt theo lời xác nhận của Ice, không có bản ghi | Mục rời sổ ở `eea8d3af` (lược sổ), không phải bằng lượt dùng được ghi. Ice xác nhận 2026-12-25 đã dùng thật hết; không có danh sách sáu bề mặt hay ba nút cửa sổ |
| 4. Phần chỉ kiểm được trên Windows nằm trong một mục `B7` | **Chưa đạt** | Mục có ở `eea8d3af^` (baseline tự sinh, `round(up, Nch, 7px)`, tỉ số giãn dòng, viền `forced-colors`), bị xoá ở `eea8d3af` không kèm dòng đóng. Sổ hiện tại chỉ còn một mục `B7` khác (bộ gõ cho `Enter`). Không có bằng chứng bốn điều đã được kiểm trên Windows |

| R | Kết quả | Bằng chứng |
|---|---|---|
| R1 bội 7 ngoài thân lưới | **Chưa đạt trọn** | Kiểm K xanh cho `px`/`ch`; còn khai báo `em`/`rem` lệch lưới (mục follow-up, đọc từ CSS, không đo trên WebKit) |
| R2 thân lưới giữ số cũ | Đạt | `tokens.json` `grid-cell-block` 4, `grid-cell-inline` 8, `grid-para-end` 16, `grid-hv-gap` 4; bốn token chữ không đổi so với `29837138`; `GridBlock.vue:471`, `SourceHanViet.vue:1063` |
| R3 giãn dòng bội 7, sàn 1.6 | Đạt, với ngoại lệ có tên Ice duyệt | Kiểm E `leadingProblems`; miễn `lookup-gloss`, `cover-name` |
| R4 canh baseline | Đạt phần đã đo; chưa phủ "mọi hàng" | Spec `story-13-4`, `story-13-9`; ngoại lệ ở `DESIGN.md:483` và `49b5275d`; hàng chưa khai cao xem follow-up; không có cổng cho `align-items` |
| R5 hai bậc 28/35 | Đạt | grep `ui-(btn,icon-btn,field,seg)--sm` và `height: 24px` trong `src` ra rỗng; `controls-css.test.ts:115` |
| R6 `ch` bội 7, khoảng 7/14 | Đạt phần đã đo | Kiểm K `offGridSizeCh`; spec `story-13-2`, `13-6`, `13-7`, `13-8` đo các khối mẫu; `.sent:empty` trong thân lưới giữ `1ch` |
| R7 giãn dòng Chế độ đọc nhảy bậc | Đạt | `readingState.ts::gridLineHeightPx` (phát `px` từ `c5d38600`); `readingTypography.test.ts:59`; giá trị lưu không đổi |
| R8 thanh 42px, ba nút giữa thanh | Đạt | `tauri.conf.json:24` `{x:17,y:19}`; số đo Accessibility và ảnh ở plan 13.3 (`19b6ae7f`); spec `story-13-3`; lời xác nhận dùng thật của Ice. `config_invariants` chỉ đòi khoá có mặt, không ghim toạ độ |

## Assumptions

- Lời "đã dùng thật hết" được tính cho Done when 3 và phần nhìn của Outcome; không coi là số đo, và không phủ Windows.
- "Đã đo" ở R4, R6 dựa trên plan và lượt e2e 2026-12-10, không chạy lại.
- Giá trị px của `em` suy từ chữ `ui` 13px và rem 16px như plan 13.8 dùng.

🔵 2026-12-25, lúc đóng epic: phần chỉ kiểm được trên Windows đã ghi lại vào `deferred-work.md` (`Chủ: B7`, gộp Epic 13, 14, 17), nên Done when 4 đạt về sổ sách; bản thân phép kiểm trên WebView2 vẫn chưa chạy.
