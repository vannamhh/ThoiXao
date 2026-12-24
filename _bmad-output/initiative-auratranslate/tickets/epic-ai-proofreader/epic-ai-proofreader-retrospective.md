---
epic: epic-ai-proofreader
date: 2026-12-24
verdict: accepted
criteria: declared
headless: false
---

# Retrospective — Epic 9: AI Proofreader

Mã đo: `f5315140`, cây làm việc còn thay đổi chưa commit của lượt khác. Retro này không sửa mã, plan, vé hay sổ nợ.

## Epic summary

- Vé: 14 `done`, 1 `dropped` (9.7, ba vế chia về 9.1, 9.3, 9.4). Không vé nào dừng ở `built`; `pending_tickets` rỗng.
- Nguồn đã đọc: `epic-ai-proofreader.md`, `tickets.toml`, Implementation Notes và Review Triage Log của 13 plan có nội dung, `measurements-bao-dong-gia.md`, lịch sử git từ `e5c248e2` (2026-10-10), sổ nợ ở `eea8d3af^` và hôm nay.
- Không có session log. Không chạy app, CI hay bộ test trong lượt này.

| Done when | Kết quả | Bằng chứng |
|---|---|---|
| 1. Quét theo yêu cầu, không chạy nền | Đạt theo test | `dc8b39dd`: ca đếm 0 lời gọi khi không ai gọi lệnh |
| 2. Bốn trường và gạch chân đúng cụm | Đạt theo test và e2e | `ed7b7f13`, `cda435d9`, `3e5a728e` |
| 3. "Không phải lỗi" không báo lại, kể cả sau gộp/tách | Đạt theo test, trong giới hạn AD-53 mục 7 | `44653f19`; tách trong vùng 32 ký tự quanh cụm thì báo lại, đúng luật đã ký |
| 4. Không tự sửa văn bản; tỷ lệ báo động giả dưới ngưỡng | Vế hai Ice nhận bằng dùng thật, không có số đo | Xem dưới |
| 5. Chỉ dẫn Global, thiếu bộ thì báo tên | Đạt theo test và e2e | `42bb6f8e`, `ed638be9`; chưa thấy lượt quét thật nào có chỉ dẫn |

**Vế hai của Done when 4.** Ngưỡng là tỷ lệ ≤ 20% trên ít nhất 30 phát hiện. `measurements-bao-dong-gia.md` vẫn là khuôn trống. Story 9.8 giao công cụ đo rồi được chuyển sang `done` ở `7afbf4a9`, trong khi plan của nó ghi "story dừng ở `built` tới khi Ice ghi khối đo đầu tiên". Mục nợ giữ việc này (`Chủ: Epic 9`) rời sổ ở `eea8d3af`, lượt dọn Ice chốt ngày 2026-12-08 chỉ giữ 22 mục lỗi thật; không chỗ nào ghi riêng rằng Ice bỏ phép đo FR81.

Đọc 46 `project.db` dưới `~/Documents/AuraTranslate` (gồm cả WAL): bốn lượt quét ở hai Tác phẩm, tổng 16 phát hiện, 2 dấu "không phải lỗi", lượt cuối 2026-11-04. Số này chưa đủ 30 phát hiện và không theo quy trình đo, nên không phải một tỷ lệ. Thư viện ở thư mục khác, nếu có, chưa được đọc.

## Environment improvements

Xếp theo thứ tự ưu tiên. Mục 4 và 6 đã áp dụng 2026-12-24; mục 1, 2, 5 là **đề xuất**, chờ Ice xem diff.

1. **Thêm phép kiểm vòng import.** Bản vá review của 9.3 tạo vòng bốn tệp làm app không khởi động; vitest xanh, chỉ e2e thấy (`f1174721`). Tới nay vẫn không cổng nào canh, và còn một vòng cùng dạng: `editorPanelState.ts` ↔ `proofreadState.ts`. Bản thử không dùng gói npm cho kết quả trùng trình phân tích của TypeScript trên ba cây: `dc8b39dd` (thấy đúng vòng bốn tệp), `f1174721` và hôm nay (269 tệp, 1.148 cạnh, 1 vòng). Hành động: thêm vào `check:panel-refs`, miễn trừ có tên cho vòng còn lại.
2. **Sàn trôi không được che lỗi thật.** Khi sàn tụt dưới 80%, đa số cổng gọi `abort()` trước khi kiểm. Ba lần điều đó giấu lỗi hoặc làm phép kiểm không chạy: `2a7ffb0f`, `321feca0`, `eb0cd832`. Từ 2026-10-10 có chín commit chủ yếu để nâng sàn (đầu tiên là `307434bc` của 9.10). Hành động: giữ luật 80%, nhưng sàn trôi thì ghi đỏ rồi kiểm tiếp; chỉ cây quá nhỏ mới dừng.
3. **Không làm (Ice, 2026-12-24):** ghi lại nợ đo FR81 và hai mục ⌘Z, Telex trong ô có gạch chân. App đã được dùng thật.
4. **Tạo `REVIEW.md` ngắn.** 6/13 plan có phát hiện kiểu "ô task chưa đánh dấu" hoặc "log plan trống", lần nào cũng bị loại (9.1, 9.5, 9.8, 9.9, 9.12, 9.15). Ngược lại, hai loại lỗi thật dễ lọt: mất tiêu điểm khi bấm nút trên WebKit (9.3 high, 9.6 medium, `22db64be`) và đổi chữ ký hàm mà không đối chiếu chuỗi ghim trong test đọc nguồn (9.11 high).
5. **Sửa hạ tầng test khoá API.** `proofread_instruction_wire` đỏ một lần trên CI (`fc199399`): `save_key` xoá rồi ghi lại một khoá dùng chung trong khi các ca chạy song song, không có khoá tuần tự như `ai_batch_wire` và `ai_translate_wire`. Chèn độ trễ quanh bước xoá thì đỏ 2/53 lượt, bỏ bước xoá thì 0/53, cùng độ trễ. Hành động: bỏ bước xoá, vì mọi ca ghi cùng một giá trị.
6. **Bỏ số đếm cũ.** `AGENTS.md` ghi 14 cổng; `pre-push` chạy 15. Chú thích đầu `pre-push` còn nhắc "nightly" đã bỏ. Hành động: bỏ con số, sửa chú thích.

## Optional code follow-ups

- Cho `bmad-agent-dev`: gỡ vòng `editorPanelState.ts` ↔ `proofreadState.ts` (dòng 42 và 2136 gọi `resetProofread`), rồi xoá miễn trừ ở mục 1.

## Verdict

`accepted`, do Ice quyết ngày 2026-12-24. Phán quyết máy là `rejected` vì vế hai của Done when 4 không có số đo; Ice nhận vế đó bằng việc đã dùng app thật và không yêu cầu đo thêm. Không có tỷ lệ báo động giả nào được ghi nhận.
