---
title: 'Sửa các phát hiện review của tính năng xoá Tác phẩm'
type: bugfix
ticket: ''
created: '2026-12-04'
status: done
baseline_revision: 'a02b0a8818331bf1355534df7cf45b5afde8fcfd'
route: full
route_source: manual
risk: high
review: full
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context: ['plan-xoa-tac-pham.md']
---

## Intent

**Problem:** Lượt `bmad-review` trên 53033f9f..a02b0a88 cho 29 phát hiện. Phần lớn nhắm vào `library_delete_work` (2ccf05d7). Khi đối chiếu với mã thật lộ ra thêm hai lỗi mà không lens nào thấy, và hai lỗi này nặng hơn mọi phát hiện gốc:

- **N1:** Sau khi xoá một Tác phẩm đang mở, nếu tạo lại một Tác phẩm cùng tên trong cùng phiên, ảnh của nó không hiện cho tới khi khởi động lại app. Nguyên nhân: `delete_work_in_app` gọi `forbid_directory(<dir>/assets)`. Trong Tauri 2.11.5, `Scope::is_allowed` xét danh sách cấm trước danh sách cho phép, và `allow_directory` không gỡ một mẫu đã cấm. Tên thư mục lại lấy từ tên Tác phẩm (`atproj.rs::create_work_folder`), nên đường dẫn bị dùng lại. Chính `replace_open_work` đã ghi bất biến này ("`forbid_directory` has no inverse and outranks every allow").
- **N2:** Hộp thoại xoá khai `aria-modal="true"` nhưng không nằm trong `isBlocked` của `attachKeyboard` (`main.ts`) và không có `trapTab`. Mọi overlay `aria-modal` khác đều có cả hai. Vì vậy, khi hộp thoại đang mở hoặc đang xoá, các hợp âm (đổi mode, Mod+K mở Tác phẩm, quét lại Library) vẫn chạy phía sau nó. Đây là gốc của ba phát hiện: adversarial #20, edge-case 3 và một phần edge-case 2.

**Approach:** Sửa ở gốc trước (N1, N2), sau đó xử lý những phát hiện còn đúng sau khi gốc đã sửa. Phát hiện nào sai, đã có từ trước diff, hoặc không đáng làm thì ghi lý do ở §Không làm.

**Success signal:**
- Xoá Tác phẩm đang mở "X", nhập lại "X" trong cùng phiên, ảnh vẫn hiện.
- Khi hộp thoại xoá đang mở, không hợp âm nào chạy và Tab không thoát ra khỏi hộp thoại.
- Mỗi sửa đổi có một ca test đỏ khi gỡ seam.

## Quyết định (Ice, 2026-12-04)

- **Q1, thông báo `err.work.delete_failed` (adversarial #18).** Bản 2ccf05d7 đổi câu thông báo dùng chung. Từ đó, ở đường xoá Chương cuối, người dùng không còn được báo rằng Chương đã xoá và Tác phẩm mở lại được với 0 Chương. Có hai cách:
  - **(a)** Hai `MessageKey`. Đường Chương giữ nguyên văn câu cũ; đường Library dùng một khoá mới. Mã lỗi `work.delete_failed` giữ cho cả hai đường, vì webview suy ra "đã đóng" từ mã này.
  - **(b)** Một khoá, thêm tham số ngữ cảnh.

  ⇒ Ice chọn **(a)**.
- **Q3, cách canh W1.** Các test hiện có (`settingsState.test.ts:300`, `palette.test.ts:301`) tự dựng lại vị từ `isBlocked`, nên chúng chỉ canh chính mình, không canh danh sách thật trong `main.ts`. Gỡ dòng W1 khỏi `main.ts` thì không test nào đỏ. Có hai cách:
  - **(a)** Tách vị từ `isBlocked` của `main.ts` ra một module riêng, rồi viết test vitest nhập module đó. Nhanh, chạy trong dev loop, nhưng phải dời danh sách khoảng 25 cờ.
  - **(b)** Viết một spec e2e bấm hợp âm khi hộp thoại đang mở. Không phải refactor, nhưng chỉ chạy ở nightly hoặc chạy tay, và phải chạy ngoài sandbox.

  ⇒ Ice chọn **(a)**.
- **Q2, sổ nợ (adversarial #17).** Dòng đóng mục "Chưa ai xoá một Tác phẩm thật…" không ghi Ice đã xoá Tác phẩm đang đóng hay đang mở. ⇒ Ice xác nhận đã xoá Tác phẩm ĐANG MỞ; ca đang đóng đã ghi `🟡` vào mục đó, `Chủ: Ice`. 🔵 2026-12-04: Ice đã thử cả hai ca; mục nợ đóng ✅, không còn `🟡`.

## Tasks & Acceptance

Mỗi phase giao cho một agent mới, bàn giao qua `plan-sua-review-xoa-tac-pham-handoff.md` (tạo ở Phase 1).

### Phase 1: Rust (`src-tauri/`)

- **R1 (N1, thay cho verification-gap #1 và adversarial #14):** bỏ khối `forbid_directory` trong `library.rs::delete_work_in_app`, theo cùng lý lẽ với `replace_open_work`: scope trỏ vào một thư mục không còn tồn tại thì vô hại.
  - Acceptance: thêm ca vào `work_delete_contract.rs`. Mở Tác phẩm "X" qua đường thật, để `allow_directory` chạy. Xoá nó qua `delete_work_in_app`. Tạo và mở lại "X" ở cùng đường dẫn. Kiểm `asset_protocol_scope().is_allowed(<dir>/assets/a.png)` là `true`.
  - Đối chứng: đặt lại khối `forbid_directory` thì ca này đỏ.
- **R2 (edge-case #1):** ở nhánh Tác phẩm đang đóng của `delete_work`, nếu `work.atproj_path` không tồn tại: dựng lại chỉ mục rồi trả `library.work_not_found`. Không xoá gì, không `forget`.
  - Acceptance: chỉ mục trỏ vào một đường dẫn đã bị dời đi ⇒ nhận `library.work_not_found`, thư mục thật còn nguyên, và sau lần dựng lại chỉ mục thì Tác phẩm có mặt ở chỗ mới.
  - 🔵 2026-12-04: bản trên đảo ngược hàng frozen "Thư mục đã mất trước → coi như đã xoá" của `plan-xoa-tac-pham.md`. Ice chọn: dựng lại chỉ mục; `work_id` có ở chỗ mới ⇒ `library.work_not_found`; không còn ở đâu ⇒ coi như đã xoá như cũ.
- **R3 (Q1):** thêm một `MessageKey` mới cho đường Library; đường xoá Chương cuối trả lại nguyên văn câu `err.work.delete_failed` trước 2ccf05d7. Mã lỗi `work.delete_failed` giữ cho cả hai. Acceptance: mỗi đường có một ca kiểm `MessageKey` của nó.
- **R4 (adversarial #13):** thêm hai ca qua `delete_work_in_app`, không gọi hàm thuần:
  - Gốc Library không phân giải được ⇒ trả lỗi, Tác phẩm đang mở vẫn mở, thư mục còn.
  - Tác phẩm đang mở và đang được nối Chương ⇒ trả `work.delete_append_in_progress`, Tác phẩm vẫn ở `OpenWorkState`, thư mục còn.
  - 🔵 2026-12-04: ca (1) không dựng được trong `cargo test` (`MockRuntime` luôn phân giải gốc qua `document_dir`). Ice chọn ghi nợ, không thêm seam.

Chạy: `cargo test --test work_delete_contract` (và `--test chapter_delete_contract` nếu R3 đụng tới đường Chương).

### Phase 2: Webview (`src/`)

- **W1 (N2, thay cho adversarial #9 và #20, một phần edge-case 6):**
  - Thêm `libraryWorkDeleteAsk.value !== null` vào `isBlocked` trong `main.ts`.
  - Thêm `trapTab` (chép khuôn từ `SettingsOverlay.vue`) để Tab chỉ đi vòng giữa nút xác nhận và nút Huỷ.
  - Esc vẫn huỷ hộp thoại khi tiêu điểm nằm trong panel.
- **W2 (edge-case 3, adversarial #2):** trong `confirmLibraryWorkDelete`, quyết định `closed` dựa trên `openWorkId.value === ask.workId` đọc lại SAU `await`, cùng với điều kiện mã lỗi hiện có.
- **W3 (edge-case 2 và 5):**
  - `beginLibraryWorkDelete` dừng nếu câu hỏi đã mở hoặc `rescanBusy` đang bật.
  - `confirmLibraryWorkDelete` dừng nếu `rescanBusy` đang bật.
  - Mục "Xoá Tác phẩm…" bị vô hiệu khi `rescanBusy`.

- **W4 (Q3a):** dời vị từ `isBlocked` của `main.ts` ra một module riêng; `main.ts` nhập nó. Dời nguyên trạng, không đổi cờ nào ngoài cờ W1.

Chạy: `npx vitest run tests/frontend/libraryWorks.test.ts` và tệp test của module W4.

### Phase 3: Tests chạy trên webview (`tests/frontend/`)

- **verification-gap #2:** sau khi xoá, `library_search` được gọi lại và nhóm kết quả của Tác phẩm đã xoá biến mất; `library_list_orphans` cũng được gọi lại.
- **W1:** khi câu hỏi đang mở, một hợp âm đổi mode không chạy, đi qua đường nối thật theo Q3 chứ không qua một vị từ dựng lại. Tab từ nút cuối quay về nút đầu.
- **W2:** `openWorkId` đổi sang Tác phẩm B trong lúc lệnh xoá A còn chờ ⇒ không gọi `leaveVanishedWork`, và B vẫn mở.
- **W3:** khi `rescanBusy` bật, `begin` không mở câu hỏi.
- Đối chứng: gỡ từng seam W1–W3 thì đúng ca tương ứng đỏ.

### Sau khi xong

- Chạy một spec e2e mở Library (bộ nhớ `vitest-khong-bat-tdz-vong-import`: `main.ts` có đổi).
- Ghi một mục nợ `Chủ: Ice`: kiểm trên `tauri dev` thật rằng Tab bị nhốt trong hộp thoại, xoá Tác phẩm đang mở rồi nhập lại cùng tên xem ảnh có hiện không.

## Không làm

| Phát hiện | Lý do |
|---|---|
| adversarial #10 (hỏi nhầm thẻ) | Sai. `aimWork` chạy ở `@mousedown`/`@focusin` của ô thẻ, nên con trỏ đã chuyển tới thẻ đó trước khi menu mở. |
| edge-case 4, adversarial #3 (bước làm mới ném lỗi) | `loadWorks`, `rerunLibrarySearch`, `loadLibraryOrphans` và `leaveVanishedWork` trả lỗi bằng giá trị theo khuôn của module, không reject. |
| adversarial #1 (ngoài Tauri báo thành công) | Đây là khuôn chung của mọi adapter trong `config/library.ts`: ngoài Tauri thì không có gì để xoá. |
| adversarial #4 (thứ tự khoá) | Không có chỗ nào khoá ngược thứ tự. `AppendInProgressGuard::new` và `sweep_orphans_holding_the_append_lock` đều lấy khoá append rồi nhả, trước khi lấy `OpenWorkState`. Giữ khoá append suốt lượt xoá là cố ý, để không có lượt nối Chương nào ghi vào thư mục đang xoá. |
| adversarial #5 (suy ra "đã đóng" từ mã lỗi) | Khi `open` là `Some`, `delete_work` chỉ có thể trả `work.delete_failed`. W2 đã bịt phần còn hở. |
| adversarial #6 (hai Tác phẩm cùng `work_id`) | Ngoài phạm vi. Trùng `work_id` là việc của rescan. |
| adversarial #7 (`root = None` ở đường xoá Chương) | Có từ trước diff này; `complete_chapter_delete` đã như vậy. |
| adversarial #8, #11, #12 | Đường hiếm và không sai dữ liệu: UUID chỉ hiện khi `find_work` lỗi; snapshot cũ thì W1 chặn bớt; reset chỉ xảy ra khi đổi gốc Library. |
| edge-case 7 (panic giữa lúc take và delete) | Không có bước nào có thể thất bại giữa hai lời gọi; sau R1 thì khối `forbid` cũng biến mất. |
| adversarial #15 | Thuộc tính trùng là cố ý: cả hai nút đều mở màn Prompt. `pre-line` không gộp ký tự `U+3000` dùng để thụt lề tiếng Trung. |
| adversarial #16, #19 | #16: số N nằm trong commit đã đẩy, không sửa lịch sử. #19: `v1.3.0` và `dict-v5` đều đã có trên remote. |

## Implementation Notes

- R2 bản đầu đảo ngược hàng frozen "Thư mục đã mất trước" của `plan-xoa-tac-pham.md`; sửa theo lựa chọn của Ice trước khi commit (c7cb49be).
- `remove_closed_work`/`remove_work_folder_and_index` nhận thêm hàm ánh xạ lỗi thư mục, để hai đường xoá trả hai `MessageKey` mà chung mã `work.delete_failed`.
- Vị từ `isBlocked` nay ở `src/keymapBlocked.ts`; overlay `aria-modal` mới phải thêm cờ ở đó, test `libraryWorks.test.ts` quét `main.ts` để chắc nó vẫn được nối (ed611fed).

## Review Triage Log
