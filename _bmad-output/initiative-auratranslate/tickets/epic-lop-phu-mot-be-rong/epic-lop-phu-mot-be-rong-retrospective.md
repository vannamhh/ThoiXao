---
epic: epic-lop-phu-mot-be-rong
date: 2026-12-25
verdict: accepted-with-open-items
criteria: declared
headless: true
---

# Retrospective: Lớp phủ một bề rộng, một vùng cuộn, menu Công cụ theo nhóm (Epic 17)

## Epic summary

- Trạng thái vé: 7/7 plan `done`; Ice ký ngày 2026-12-25 (`6ee4616f`). Sáu story giao trong `82882eaa` đến `1cd69acc`, sweep `6953bf32`.
- Ở HEAD: 26 tệp `src/*Overlay.vue`, 19 trên khung `.ui-overlay`, 2 popup và 5 màn nhiều cột miễn (`check:tokens` Kiểm L, chạy 2026-12-25, xanh).
- Đã đọc: tệp epic, `tickets.toml`, các mục chính của bảy plan, mã và spec e2e nêu dưới, `DESIGN.md` §Lớp phủ, `deferred-work.md` (grep), bản cũ ở `5ecf0aed`.
- Không đọc: mockup, bảng kê `.working/`, transcript phiên, log CI. Không chạy e2e, build, vitest, cargo.
- Open question ở §Notes (hình dạng khung, chỗ đặt cổng): **đã trả lời** (Ice 2026-11-18, plan 17-1): lớp CSS `.ui-overlay*` trong `controls.css`, không phải component; cổng là Kiểm L trong `check:tokens`. Dòng Open question trong tệp epic chưa được cập nhật.

## Environment improvements

1. **Kiểm L soi cả component con của lớp phủ** (đề xuất, chưa áp dụng). Cổng chỉ quét `src/*Overlay.vue`, nên `.model-picker-list` (`src/AiModelPicker.vue:179`, thêm ở `022dd4f2`) tạo cuộn lồng trong Cài đặt mà cổng vẫn xanh. Đi theo các import `.vue` của lớp phủ trên khung, áp cùng luật R4 và miễn trừ `aura-allow-scroll`.
2. **`test:story` kèm các phép quét toàn kho khi diff chạm `src/*.vue`** (đề xuất, chưa áp dụng): `controls-adoption.test.ts`, `check:commands`, `vue-tsc`. 17.1 và 17.2 xong trong khi `controls-adoption` và `npm run build` đỏ (`d6e14556`); `check:commands` đỏ ở `2fa5dcdf`, vá ở `8de6ca95`. `pre-push` vẫn bắt được, chỉ là muộn.

## Optional code follow-ups

- `src/AiModelPicker.vue:178-179`: bỏ `max-height`/`overflow-y` của danh sách mô hình, hoặc Ice đặt nó thành ngoại lệ có tên thứ ba của R4 trong `DESIGN.md`. Chưa có mục nợ nào ghi việc này.
- Đo bằng e2e mười màn Màn 1120px chưa có phép đo bề rộng, và 800px cho các màn ngoài Xem trước lượt nhập bộ prompt.

## Verdict

**accepted-with-open-items.** Khung, cổng và menu đã giao đúng. Còn một chỗ cuộn lồng phát sinh sau khi epic xong, và Done when 1 chưa được đo trên mọi màn.

| Done when | Kết quả | Bằng chứng |
|---|---|---|
| 1. Mọi Màn rộng `min(1120, cửa sổ − 28)` ở 1280 và 800, một vùng cuộn | **Chưa đủ bằng chứng; vùng cuộn chưa đạt ở Cài đặt** | Đo bề rộng ở 1280px: 9/19 màn (spec 17-1 đến 17-4). Đo ở 800px: chỉ 1 màn (`story-17-1-khung-lop-phu.e2e.mjs:73`). Các màn còn lại chỉ dựa vào CSS chung và Kiểm L. `.model-picker-list` (tối đa 420px, `overflow-y: auto`) nằm trong `.set-main.ui-overlay__body` (`SettingsOverlay.vue:412`, `:546`; Dịch nhanh dùng cùng component). Suy từ mã, chưa đo trên WKWebView. |
| 2. Cổng canh R1 và R4, ca tự kiểm đỏ, đối chứng gỡ thật, nợ rỗng | Đạt, có giới hạn | Kiểm L, 18 ca tự kiểm xanh; `OVERLAY_DEBT` đã xoá hẳn (`6953bf32`). Đối chứng gỡ thật ghi ở plan 17-1 đến 17-4. Giới hạn: không soi component con (mục 1 ở trên). |
| 3. Menu đúng thứ tự và nhóm R5; `check:commands` xanh, `POINTER_DEBT` rỗng | Đạt | `src/TitlebarToolsMenu.vue:124-335`, năm `.ui-menu-sep`; `1cd69acc` (e2e `titlebar-tools` 9/9); `check:commands` 2026-12-25: 0 nợ. |
| 4. CI xanh cả Windows; phần chỉ kiểm được trên Windows nằm trong `B7` | CI đạt; phần `B7` không có bằng chứng | Run 51709905784 ở `1b38fcfd` xanh windows-2025 và macos-26. Không thấy mục `B7` nào về lớp phủ trong sổ nợ, cũng không có bản ghi nào nói là không có phần riêng Windows. Khung chưa được đo trên WebView2 (e2e chỉ macOS). |
| 5. Mục nợ `Chủ: Epic 17` đóng: lượt dùng thật của Ice | Đạt theo lời xác nhận của Ice, không có bản ghi lượt dùng | Ice xác nhận 2026-12-25 đã dùng thật hết. Mục nợ rời sổ trong đợt lược 2026-12-08 (`eea8d3af`), không phải bằng một lượt dùng được ghi lại. Không có danh sách ba lớp phủ Ice chọn thêm. |

| Requirement | Kết quả | Bằng chứng |
|---|---|---|
| R1 | Đạt ở mã; đo một phần | `controls.css:805-829` (canh giữa, sát đỉnh, nền `background`, token 1120px), Kiểm L. |
| R2 | Đạt | Năm màn và hai popup ở hai danh sách miễn trừ có tên của Kiểm L. |
| R3 | Đạt ở phần đã đo | Ô chữ giãn, ô Nhiệt độ giữ `ch` (spec 17-2); `.ui-btn--pair` 112px (`controls.css:57`). Chưa soát cặp nút chân từng lớp phủ. |
| R4 | **Chưa đạt ở một chỗ** | `AiModelPicker.vue:179`. Hai ngoại lệ có tên `.ex-chapters`, `.ip-config` đã ghi ở `DESIGN.md` (Ice 2026-11-18), spec 17-5 khoá. |
| R5 | Đạt | Như Done when 3. |
| R6 | Đạt | `registrations/glossary.ts:77` (`via: 'settings.open'`); menu không còn Ngưỡng quét Glossary và Thêm Chương…; Quét chính tả dispatch `ai.proofread.scope.open`; Kiểm M xanh. |

## Assumptions

- "Màn" là 19 tệp trên khung; năm màn nhiều cột và hai popup không tính vào phép đo 1120px.
- Lượt e2e đầy đủ xanh gần nhất (48473275541, 2026-12-10, ở `779e9242`) chạy trước `022dd4f2` (2026-12-12), nên không nói gì về danh sách mô hình. Spec 17-2 cũng không nạp danh sách này.
- Constraint "nội dung, chức năng, phím không đổi" không soát lại từng màn; dựa vào review của từng story và lời xác nhận của Ice.

🔵 2026-12-25, lúc đóng epic: phần chỉ kiểm được trên Windows đã ghi lại vào `deferred-work.md` (`Chủ: B7`, gộp Epic 13, 14, 17), nên Done when 4 đạt về sổ sách; bản thân phép kiểm trên WebView2 vẫn chưa chạy.
