---
title: 'Ô gõ tra từ ở tab Từ điển của Panel Tra cứu, như chế độ `/` của bảng Mod+K'
source: 'Ice, 2026-12-27, ảnh chụp dải tab của Panel Tra cứu'
references:
  - change-tra-tu-nhanh-trong-bang-mod-k/change-tra-tu-nhanh-trong-bang-mod-k.md
  - architecture-auratranslate/architecture-auratranslate.md (AD-69, AD-62, AD-34)
  - prd-auratranslate/prd-auratranslate.md (FR161, FR41)
---

## Intent & Invariants

Tab **Từ điển** của Panel Tra cứu có thêm một ô gõ. Người dùng gõ chữ Hán, pinyin, tiếng Việt hoặc tiếng Anh, thấy kết quả ngay trong tab, và Enter mở bản ghi tại chỗ. Ice chọn 2026-12-27: tra tại chỗ, không cần tab riêng.

- INV-1: Ô gõ shall dùng đúng lệnh `quick_lookup` của AD-69; webview shall không phân loại câu tra.
- INV-2: Gõ và xem trước shall không thêm mục nào vào lịch sử tra cứu (FR41).
- INV-3: Ô gõ và bảng Mod+K shall giữ câu tra, kết quả và dòng đang chọn riêng.

Ngoài phạm vi: thay đổi phía Rust, bộ từ điển, phím tắt mặc định, popup tra cứu của Chế độ đọc.

Không đổi: chế độ `/` trong Mod+K; ba tab hiện có và thứ tự của chúng; dải đầu mục khi đang hiện bản ghi.

## Requirements

- REQ-01: WHILE tab Từ điển đang mở, panel shall hiện ô gõ phía trên bản ghi; hai tab kia shall không có ô gõ. 🔵 2026-12-28 (Ice): ô gõ nằm cùng hàng với nút Nguồn.
- REQ-02: WHEN người dùng gõ một câu tra, tab shall hiện danh sách kết quả thay chỗ dải đầu mục và bản ghi, với cùng nhóm, thứ tự, thông báo và cờ "còn nữa" như Mod+K.
- REQ-03: WHEN có kết quả, tab shall chọn dòng đầu và hiện bản ghi của dòng đang chọn ở khung xem trước dưới danh sách.
- REQ-04: WHEN người dùng nhấn mũi tên lên hoặc xuống trong ô gõ, tab shall đổi dòng đang chọn và khung xem trước.
- REQ-05: WHEN người dùng nhấn Enter hoặc bấm một dòng, tab shall thay danh sách bằng bản ghi của đầu mục đó tại chỗ và thêm đúng một mục lịch sử.
- REQ-06: IF câu tra mới hơn chưa trả lời, THEN Enter shall không làm gì.
- REQ-07: IF phản hồi của câu tra cũ về sau câu mới, THEN tab shall bỏ phản hồi cũ.
- REQ-08: WHILE bộ gõ đang ghép chữ, ô gõ shall không gửi câu tra.
- REQ-09: WHEN một lượt tra khác chạy (bôi đen trong Nguyên văn, Enter ở Mod+K), tab shall hiện bản ghi của lượt đó và giữ nguyên chữ trong ô gõ.
- REQ-10: WHILE danh sách đang ẩn và ô gõ còn chữ, WHEN người dùng nhấn mũi tên xuống, tab shall hiện lại danh sách.
- REQ-11: WHEN người dùng nhấn Esc trong ô gõ hoặc xoá hết chữ, tab shall hiện lại bản ghi trước đó.
- REQ-12: WHEN người dùng đổi tab rồi quay lại, chữ và kết quả shall còn nguyên.
- REQ-13: WHEN người dùng đổi Tác phẩm, tab shall xoá chữ và kết quả.

| Tình huống | Tab hiện |
|---|---|
| Ô trống | Bản ghi đang có, hoặc câu gợi ý hiện hành |
| Đang tra | "Đang tra…" |
| Mọi nhóm rỗng | "Không có kết quả cho câu tra này." |
| Lệnh lỗi, hoặc không có phản hồi | Thông báo lỗi riêng, không phải "không có kết quả" |
| Bộ từ điển cũ | Nhóm cần dữ liệu mới báo cần cập nhật; nhóm còn lại vẫn có kết quả |

## Verification

- Vitest, mount `LookupPanel` thật, chỉ giả IPC: REQ-01 đến REQ-13, từng dòng của bảng, INV-2 và INV-3.
- `tests/frontend/paletteLookup.test.ts` và `tmConcordance.test.ts` xanh mà không sửa ca nào.
- INV-1: IPC mang nguyên câu tra đã cắt khoảng trắng; diff không có tệp nào trong `src-tauri/`.
- `npm run check:commands`, `check:i18n`, `check:tokens`, `check:lint` xanh.
- Nhìn thật ở bề rộng panel hẹp nhất: danh sách và khung xem trước đọc được, ô gõ không bị cắt.
- PRD FR161 và AD-69 mục 8 mỗi nơi thêm một dòng 🔵 ghi lối vào thứ hai (Ice duyệt 2026-12-27).
