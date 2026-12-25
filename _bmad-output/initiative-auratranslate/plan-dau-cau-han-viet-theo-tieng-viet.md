---
title: 'Dòng âm Hán Việt dùng dấu câu tiếng Việt'
type: feature
ticket: ''
created: '2026-12-01'
status: done
baseline_revision: '11aeaa480fd4ab9057888436b5b046df629795a0'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: []
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Ở kiểu xem chuyển đổi của bề mặt Hán Việt (`SourceHanViet.vue`, `.hv-switch`), các mảnh `.hv-text` hiện nguyên dấu câu toàn rộng của chữ Hán (`，` `。` `、` `：` `；` `！` `？`) giữa các âm Latin, nên dòng âm đọc không giống văn tiếng Việt.

**Approach:** Chỉ ở kiểu chuyển đổi, vẽ bảy dấu đó bằng dấu tiếng Việt một-đổi-một (`，`→`,` `。`→`.` `、`→`,` `：`→`:` `；`→`;` `！`→`!` `？`→`?`); dấu dính vào chữ đứng trước, có một `WORD_SEPARATOR` đứng sau. Dòng chữ Hán của kiểu song song, ngoặc `「」《》` và `……` giữ nguyên.

**Decisions (Ice, 2026-12-01):** phạm vi là bảy dấu trên; làm trên nhánh `feat/dau-cau-han-viet` tách từ `master`. Sau lượt xem app thật: dấu ngăn tên `‧` `·` `・` vẽ thành gạch nối dính cả hai bên (`la bá đặc-đức ty đặc la`); âm Hán Việt dùng kiểu đặt dấu cũ (`khóa`, không `khoá`).

**Success signal:** nguyên văn `京都，春風。` ở kiểu chuyển đổi hiện `<âm> <âm>, <âm> <âm>.` — không dấu cách trước dấu phẩy/chấm, đúng một dấu cách sau dấu phẩy; tra cứu và vị trí cắt trên mảnh dấu câu vẫn tính theo ký tự nguồn.

</frozen-after-approval>

## Implementation Notes

Oneshot: thay đổi nằm trong một tệp `.vue` (~30 dòng) cộng một tệp vitest mới.

- Đổi dấu 1:1 trong cùng BMP nên số đơn vị mã của text node `.hv-text` bằng nguồn: `anchorLength`, `sourceRangesForSpan`, `lookupSpanAtPoint` và vị trí cắt (`editorSegments.ts`) đếm trên DOM vẫn ra đúng offset nguồn — không sửa tệp đó.
- `resolveSwitch` (mảnh `text`) phải trả ký tự NGUỒN (`seg.text` cắt theo cùng offset), không chuỗi đang vẽ, để tra cứu bôi đen qua dấu câu vẫn gửi `，`.
- `switchLeads` xét ký tự NGUỒN đầu mảnh: một trong bảy dấu toàn rộng thì không nhận dấu cách đứng trước; dấu nửa rộng sẵn có trong nguồn giữ luật cũ. Đuôi mảnh xét trên chuỗi đã đổi nên từ kế nhận dấu cách.
- Bảy cặp dấu chỉ khai một lần (`VIETNAMESE_PUNCTUATION`); `switchText` và luật dính trái đều đọc từ nó.
- Dấu ngăn tên đi cùng bảng đó; cờ `pendingJoinsRight` giữ từ kế không nhận dấu cách sau gạch nối.
- Kiểu đặt dấu cũ chuẩn hoá ở Rust, trong `lookup_han_viet` (`core::diacritics::old_style_tone`), không ở webview (AD-1). Hai chỗ gọi là dòng Hán Việt và gợi ý Hán Việt cho Glossary nên cả hai cùng đổi; thẻ mục từ của Panel tra cứu vẫn trích nguyên văn sách. Lý do: các lớp đặt dấu khác nhau (Trần Văn Chánh 339 mới / 63 cũ, Thiều Chửu 1 / 179) nên một dòng trộn hai kiểu tuỳ lớp thắng.

## Verification

**Commands:**
- `npx vitest run tests/frontend/sourceHanVietPunctuation.test.ts tests/frontend/sourceHanVietCopy.test.ts tests/frontend/hanVietCutAnchors.test.ts tests/frontend/lookupByClick.test.ts tests/frontend/editorSourceCut.test.ts` -- expected: mọi ca qua, thoát 0, không dòng Errors
- `npx vue-tsc --noEmit` và `npm run check:lint` -- expected: sạch

## Review Triage Log

- medium · patch: `ATTACHES_LEFT` chạy trên chuỗi đã đổi nên kéo cả `, . : ; ! ?` nửa rộng sẵn có trong nguồn vào luật mới, ngoài phạm vi bảy dấu; nay xét ký tự nguồn, thêm ca `京都,春`.
- low · patch: chú thích ngay trên dòng `leads[index]` bị sửa nói sai lý do và mang ngày/lịch sử; đã xoá.
- low · patch: bộ dấu viết tay ba lần (Map, regex, `ATTACHES_LEFT`); nay chỉ còn Map. Phần "không gì ép bất biến 1:1" bị bỏ: ca bảy dấu khẳng định từng ký tự ra, một cặp 1→2 mới hiếm và chặn thêm thì phải dựng cấu trúc mới.
- low · patch: ca 1 dùng regex lỏng cho phép dấu cách trước `.`; nay khẳng định không có ` ,`/` .`.
- false: tệp kế hoạch nằm ở gốc initiative là chỗ bmad-build đặt kế hoạch không gắn vé (cùng chỗ mọi `plan-*.md` khác); ghi chú thừa về sao chép đã xoá.
