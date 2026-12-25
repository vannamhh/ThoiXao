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

Chạy thêm: 48 tệp vitest liên quan (755 ca), 7 bộ test `export_*`, eslint, vue-tsc, `cargo fmt --check`, năm cổng `check:tokens` · `check:i18n` · `check:panel-refs` · `check:commands` · `check:doc-refs`, và `check:debt-owner`. Tất cả xanh.

Thời gian một lượt vẽ lại sau khi sửa một ô, trung vị mỗi lượt đo, WebKit của Playwright 2388, lưới giả 667 câu, máy tải cao (load 28–57):

| Ô có dấu | Trước | Sau |
|---|---|---|
| 25 | 15–23 ms | 1 ms |
| 100 | 110–112 ms | 1 ms |
| 667 | 5,2–5,3 s | 5 ms |

NOT VERIFIED: thời gian và bộ gõ tiếng Việt trong app thật (WKWebView, WebView2); e2e chưa chạy.

## Review

Mức medium, một reviewer mới. Không có lỗi do bản sửa. Một lỗi có từ trước, ngoài phạm vi: `editorTextOf` (`src/conventionState.ts:218`, `src/proofreadState.ts:355`) so với bản chụp lúc nạp, nên dải gợi ý không mở ở câu vừa gõ và đã lưu.
