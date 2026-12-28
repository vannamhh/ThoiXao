---
title: "Ô gõ tra từ ở tab Từ điển của Panel Tra cứu"
ticket: ""
source: "spec-o-go-tra-tu-trong-panel-lookup.md"
status: built
interactive: true
review: "medium"
baseline_revision: "0a6ede9fa3e5e0537db2a35283bb588edede9c1c"
---

## Verification & AC Proof

Test nằm ở `tests/frontend/lookupSearch.test.ts`, trừ chỗ ghi khác. "Gỡ → đỏ" nghĩa là đã gỡ đoạn mã đó trong một bản chép và ca test đỏ đúng lý do.

| ID | Mã | Test hoặc lệnh | Kết quả |
|---|---|---|---|
| INV-1 | `src/quickLookupState.ts` `run` | "sends the trimmed text once…"; `git diff --stat` | Xanh; không có tệp nào trong `src-tauri/` |
| INV-2 | `src/quickLookupState.ts` `loadPreview` | "arrows move the row and the preview without writing history" | Xanh |
| INV-3 | `createQuickLookup()` | "the Mod+K box and this box do not share…" | Xanh |
| REQ-01 | `src/panels/LookupPanel.vue` | "stands on the Dictionary tab only…" | Xanh |
| REQ-02 | `src/QuickLookupResults.vue` | "sends the trimmed text once…"; "names loading, an empty answer…" | Xanh |
| REQ-03 | `src/QuickLookupResults.vue` | "sends the trimmed text once…"; WebKit | Xanh |
| REQ-04 | `LookupPanel.vue` `onSearchKeydown` | "arrows move the row…"; WebKit | Xanh |
| REQ-05 | `lookupSearchState.ts` `openLookupSearchResult` | "Enter opens the record in place…"; "a click on a row…"; WebKit bấm thật | Xanh; gỡ → đỏ |
| REQ-06 | `quickLookupState.ts` `selectedHeadword` | "Enter does nothing while a newer query is in flight…" | Xanh |
| REQ-07 | `quickLookupState.ts` `run` | cùng ca trên | Xanh; gỡ → đỏ |
| REQ-08 | `lookupSearchState.ts` `setLookupSearchQuery` | "sends nothing while an IME composition is open" | Xanh; gỡ → đỏ |
| REQ-09 | `runLookupInRecord`; `selectionContract.ts` `shouldDispatch` | "a word selected in the source…"; "selecting the hidden word again…" | Xanh; gỡ → đỏ |
| REQ-10 | `onSearchKeydown` | "a word selected in the source…" | Xanh |
| REQ-11 | `onSearchKeydown` | "Esc and an emptied box…" | Xanh; gỡ → đỏ |
| REQ-12 | `lookupSearchState.ts` | "stands on the Dictionary tab only…" | Xanh |
| REQ-13 | `src/workScopedState.ts` | "a Work switch clears…" | Xanh; gỡ → đỏ |

- WebKit của Playwright, `main.ts` thật, IPC giả: app khởi động, 0 lỗi trang; ở bề rộng 238 px danh sách và khung xem trước đọc được.
- 🔵 2026-12-28: ô gõ cùng hàng với nút Nguồn, đo ở chín bề rộng 238–700 px. Từ 620 px cả ba tab, ô gõ và nút Nguồn chung một hàng 28 px; tới 560 px ô gõ và nút Nguồn xuống hàng dưới. Ở 238 px ô gõ còn 67 px.
- NOT VERIFIED: app Tauri thật với bộ từ điển thật; bộ gõ tiếng Trung hoặc tiếng Việt thật; Windows.

## Quyết định khi làm

- Mod+D khi danh sách đang che bản ghi: không ghim, hiện câu báo có sẵn ngay trên danh sách. Ghim ở đó là ghim một mục người dùng không thấy.
- Tắt, bật hoặc đổi thứ tự nguồn thì tra lại chữ đang gõ, danh sách vẫn mở.
- Bấm chuột vào ô gõ còn chữ cũng hiện lại danh sách, vì REQ-10 chỉ có đường bàn phím.

## Review

Mức medium, một người đọc độc lập. Một lỗi vừa (Mod+D ghim mục bị che) và hai điểm nhỏ (bôi đen lại cùng từ khi ở tab khác làm lịch sử đếm thêm; dòng dài có thể cuộn ngang) đã sửa.

- Không sửa: `check:panel-refs` chỉ thấy biến ở cấp module nên không thấy ô nhớ bên trong `createQuickLookup()`. Cả hai nơi dùng hiện tại đều được dọn, và ô gõ của panel có test canh.
