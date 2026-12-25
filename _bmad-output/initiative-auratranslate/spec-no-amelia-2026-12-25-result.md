---
title: 'Bốn món nợ sau khi đóng epic: mất chữ đang gõ, vẽ lại gạch chân, xuất tệp rỗng'
ticket: ''
source: 'spec-no-amelia-2026-12-25.md'
status: built
interactive: true
review: 'medium'
baseline_revision: 'bfe35ec5a2ec9d07d6d3d8532e25441d3213a67e'
---

## Verification & AC Proof

Mỗi bản vá đã được gỡ thật và ca canh nó đều đỏ, rồi được đặt lại.

| ID | Implementation | Executed Test / Command | Observed Result |
|---|---|---|---|
| INV-1, REQ-01 | `src/panels/editorPanelState.ts:359` | `gridRestoreEditedText.test.ts` | 8 ca xanh; DOM và caret không bị chạm |
| REQ-02 | `src/panels/GridPanel.vue:1351`, `:1369` | `gridRestoreEditedText.test.ts` | xanh, có và không có tiêu điểm |
| REQ-03, INV-2 | `src/panels/proofreadHighlight.ts:206` | `proofreadHighlight.test.ts` | 23 ca xanh |
| REQ-04 | `src/conventionState.ts:194` | `conventionRescanAfterFlush.test.ts` | 9 ca xanh |
| REQ-05, REQ-06 | `src-tauri/src/commands/export.rs:377` | `cargo test --test export_text_contract` | 13 ca xanh |
| REQ-07, REQ-08 | `src/AiModelPicker.vue:44`, `:157` | `aiModelPicker.test.ts` | 25 ca xanh |
| REQ-09, REQ-10 | `src/panels/editorPanelState.ts:740` | `conventionRescanAfterFlush.test.ts`, `proofreadStripAfterFlush.test.ts` | 12 ca xanh |

Chạy thêm: 48 tệp vitest liên quan (755 ca), 7 bộ test `export_*`, eslint, vue-tsc, `cargo fmt --check`, năm cổng `check:tokens` · `check:i18n` · `check:panel-refs` · `check:commands` · `check:doc-refs`, và `check:debt-owner`. Tất cả xanh.

Thời gian một lượt vẽ lại sau khi sửa một ô, trung vị mỗi lượt đo, WebKit của Playwright 2388, lưới giả 667 câu, máy tải cao (load 28–57):

| Ô có dấu | Trước | Sau |
|---|---|---|
| 25 | 15–23 ms | 1 ms |
| 100 | 110–112 ms | 1 ms |
| 667 | 5,2–5,3 s | 5 ms |

Lượt chốt cho REQ-07 đến REQ-10: 130 tệp vitest liên quan, 2237 ca xanh, 1 ca đỏ do hết hạn 30 s (`gridBlockRenderCost.test.ts`, "moving the caret inside one block"). Chạy riêng, luân phiên: mã gốc 33,2 s (đỏ) và 28,0 s; mã mới 25,8 s và 20,4 s. Ca đó sát trần khi máy tải cao, không chậm đi vì bản sửa.

NOT VERIFIED: giao diện danh sách mô hình trong app thật; thời gian và bộ gõ tiếng Việt trong app thật (WKWebView, WebView2); e2e chưa chạy.

## Review

Mức medium, hai lượt, mỗi lượt một reviewer mới.

- Lượt 1 (REQ-01 đến REQ-06): không có lỗi do bản sửa; tìm ra lỗi có từ trước mà REQ-09 sửa.
- Lượt 2 (REQ-07 đến REQ-09): một lỗi do bản sửa, dải gợi ý không ẩn khi lượt ghi khác thay chữ. Đã sửa, thành REQ-10.
