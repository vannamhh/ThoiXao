---
title: 'Bốn món nợ sau khi đóng epic: mất chữ đang gõ, vẽ lại gạch chân, xuất tệp rỗng'
source: 'Ice, 2026-12-25, sau lượt đóng bảy epic; sổ nợ `deferred-work.md` các mục `Chủ: Amelia`'
references:
  - research-go-cham-luoi-subgrid-webkit/handoff-xac-nhan-song-song.md
---

## Intent & Invariants

Chữ người dùng đang gõ không bị một lượt ghi khác vẽ đè; gạch chân chỉ vẽ lại ở ô thật sự đổi; xuất chữ không còn ghi tệp rỗng rồi báo thành công.

- INV-1: Lưới shall giữ nguyên chữ chưa lưu trong ô bản dịch khi một lượt ghi không qua bàn phím chạm đúng câu đó.
- INV-2: Tập gạch chân hiện ra shall giống hệt tập trước thay đổi, với cùng kết quả quét.

Ngoài phạm vi: `.docx` (bản hai cột và một khối vẫn mang nguyên văn nên không rỗng).

## Requirements

- REQ-01: WHILE một câu có chữ chưa lưu, WHEN một lượt ghi khác trả văn bản mới cho câu đó, lưới shall giữ chữ đang gõ và caret.
- REQ-02: WHEN một lượt ghi trả đúng văn bản lúc nạp cho một câu đã sửa và đã lưu, ô shall hiện văn bản vừa ghi, kể cả khi ô giữ tiêu điểm.
- REQ-03: WHEN kết quả quét của một ô không đổi, lượt vẽ gạch chân shall không đụng DOM của ô đó.
- REQ-04: WHEN lượt quét lại sau khi lưu ra cùng kết quả, trạng thái quy ước shall giữ nguyên Map hiện có.
- REQ-05: IF phạm vi xuất `.md` hoặc `.txt` không có câu dịch và không có ảnh xuất được, THEN lệnh xuất shall trả lỗi `export.nothing_to_write`.
- REQ-06: IF lệnh xuất trả `export.nothing_to_write`, THEN tệp đích shall không bị tạo hay thay đổi.
- REQ-07: WHEN danh sách mô hình AI có hơn 10 mô hình, Cài đặt shall hiện 10 dòng đầu, số mô hình và một ô lọc, không có vùng cuộn riêng (Ice chọn 2026-12-25).
- REQ-08: IF ô lọc không khớp mô hình nào, THEN Cài đặt shall nói rõ điều đó.
- REQ-09: WHEN câu vừa gõ và đã lưu có gạch chân, bấm vào gạch chân hoặc F8 shall mở dải gợi ý của câu đó.
- REQ-10: WHEN một lượt ghi khác thay chữ của câu, dải gợi ý của chữ cũ shall ẩn.

## Verification

- REQ-01, REQ-02: `tests/frontend/gridRestoreEditedText.test.ts` trên GridPanel thật.
- REQ-03, INV-2: `tests/frontend/proofreadHighlight.test.ts`; đo thời gian trước/sau trên WebKit, 667 ô có dấu.
- REQ-04: `tests/frontend/conventionRescanAfterFlush.test.ts` qua đường flush thật.
- REQ-05, REQ-06: `src-tauri/tests/export_text_contract.rs`.
- REQ-07, REQ-08: `tests/frontend/aiModelPicker.test.ts`.
- REQ-09, REQ-10: `tests/frontend/conventionRescanAfterFlush.test.ts`, `tests/frontend/proofreadStripAfterFlush.test.ts`.
