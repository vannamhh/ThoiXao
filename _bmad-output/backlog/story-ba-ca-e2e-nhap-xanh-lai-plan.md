---
title: 'Ba ca e2e màn nhập xanh lại theo giao diện hiện tại'
type: chore
ticket: '7'
created: '2026-12-09'
status: done
baseline_revision: '8e5e03215a0d3857dba696e41a8989276365cc38'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/backlog/story-ba-ca-e2e-nhap-xanh-lai.md
  - e2e/AGENTS.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06

**Problem:** Ba ca e2e màn nhập đỏ vì spec chưa theo giao diện: ca URL của 12-6 và 6-25 còn đọc câu hứa "Chỉ tải đúng N link" mà `d85703b9` đã bỏ (bộ chọn `.li-note:last-child` nay ra chuỗi rỗng), còn ca "Nhập luôn, nối sau" dùng CSV `甲。乙。,Mot hai` không lệch ở chế độ mặc định Giữ khối đoạn (đơn vị là một dòng của ô).

**Approach:** Hai ca URL đọc toàn văn tab URL, khẳng định nó không chứa "Chỉ tải đúng" và có chứa dòng đếm (để phép "không chứa" không rỗng), giữ nguyên các khẳng định đếm, nhãn nút, tiêu điểm. Ca nối sau dùng ô nguồn hai dòng trong ngoặc kép (`"甲。\n乙。",Mot hai`) để lệch ở cả hai chế độ. Không đổi mã ứng dụng, không bật lại lịch nightly.

</frozen-after-approval>

## Implementation Notes

Oneshot vì chỉ sửa hai tệp spec e2e, ước ~30 dòng. Trỏ: `e2e/specs/story-12-6-import-preview.e2e.mjs` (ca URL và ca nối sau), `e2e/specs/story-6-25-import-entry.e2e.mjs` (ca đầu). Chế độ Giữ khối đoạn cắt ô theo dòng (`cut_cell`, `src-tauri/src/core/segment/bilingual.rs`); trình đọc CSV hỗ trợ trường ngoặc kép chứa xuống dòng (`src-tauri/src/core/delimited_text.rs`).

- Hai ca URL đọc `textContent` của cả tab URL; khẳng định "có chứa dòng đếm" đi kèm để phép "không chứa" không qua được trên chuỗi rỗng (đúng lỗi bộ chọn `.li-note:last-child` cũ).
- Hàng lệch `"甲。\n乙。",Mot hai` có hai đoạn nguồn nên "Nhập luôn, nối sau" đánh dấu chưa nối hai câu, không phải một như ca cũ đòi. Khẳng định nay ghim đúng danh sách `[甲。 chưa nối, 乙。 chưa nối, 丙。 đã nối]` và tổng `unlinked_count` = 2.
- REQ-03: ca 6-25 trước đây chưa kiểm tiêu điểm khi Huỷ; nay Huỷ, chờ tiêu điểm về `[data-library-import-open]`, rồi mở lại khung cho các ca sau. Đối chứng gỡ hai lệnh `focus()` trong `LibraryImportOverlay.vue` đỏ đúng ở thông điệp "Cancel did not return focus".
- Đo trên máy Ice, binary debug `--features wdio`: 12-6 xanh 6/6, 6-25 xanh 5/5. Đối chứng REQ-01 (trả câu hứa vào `vi.json` và `LibraryImportOverlay.vue`) đỏ ở `not.toContain('Chỉ tải đúng')`; đối chứng REQ-04 (CSV cũ) đỏ ở `unlinkedPresent` = false. Mã ứng dụng đã khôi phục.
- REQ-06 chưa đạt: lượt CI bấm tay 48340781237 trên `27ce85da` có `story-12-6`, `story-6-25` và `story-12-14-tm-only-mine` xanh, nhưng job e2e macOS đỏ ở hai spec ngoài story (95/97). `story-13-9` (ca layout switch, lệch 3,5 px > 0,5) đỏ vì `49b5275d` chủ ý canh giữa icon `ui-seg--nav` mà spec vẫn đòi đáy trên baseline. `segment-backspace-merge` AC7 (`Mod`+click không đặt chỗ cắt) chưa rõ nguyên nhân: không commit nào từ lượt xanh trước chạm mã bấm-cắt. Trên máy mọi spec qua `openWorkspaceWithWork` (cả `grid-blocks` xanh trên CI) không mount được, nên AC7 chưa tái hiện được tại chỗ.
- 2026-12-10 (Ice): bỏ kiểm bố cục header vì logo cố ý canh baseline với các nút. Ca layout switch của `story-13-9` bị gỡ hẳn; các ca header khác (13-3, 13-4) xanh trên CI nên giữ. Chưa chạy lại 13-9 tại chỗ vì bàn đo trên máy không mount được Workspace.
- AC7: lượt CI 48464781889 (`7f0c633f`) xanh 96/97, 13-9 xanh; chẩn đoán cho thấy điểm bấm và caret ở trong ô (tầng `short`, 1280×860) nhưng x=81 thay vì 98 trên máy — text node đầu của ô trên runner chỉ dài một chữ, nên 30% chiều rộng rơi vào offset 0 và chỗ cắt ở đầu câu không vẽ dấu. Spec nay nhắm nửa trái chữ thứ ba, đếm qua mọi text node. Vì sao mảnh đầu trên runner ngắn hơn thì chưa rõ (dời `target/debug/dict` không tái hiện).
- REQ-06 đạt: lượt CI bấm tay 48473275541 trên `779e9242` (master), job e2e macOS xanh 97/97 spec.

## Review Triage Log

Quick, lượt 1: 1 medium · 2 low · 3 false ⇒ 2 patch, 4 bác.

- medium, patch — REQ-03 đòi ca 6-25 kiểm tiêu điểm khi Huỷ: đã thêm, xanh 5/5, đối chứng đỏ.
- low, patch — hai mục `deferred-work.md` chưa ghi: thêm dòng 🟡 (còn lượt CI); đóng hẳn khi REQ-06 xanh.
- low, bác — `not.toContain('Chỉ tải đúng')` không bắt câu hứa viết lại khác chữ: REQ-01/02 nói đúng chuỗi này; câu hứa đã bị xoá khỏi `vi.json`.
- false — `toContain(text.count)` dư: nó chặn phép "không chứa" qua trên chuỗi rỗng khi bộ chọn tab trượt, đúng lỗi cũ.
- false — tên ca "the row marked unlinked" số ít: vẫn là một hàng, hàng đó có hai câu; khẳng định ghim từng câu.
- false — REQ-06 chưa đạt là lỗi: plan ghi rõ chờ push; đây là bước còn lại, không phải lỗi mã.

## Verification

**Commands:**
- `cargo build --locked --features wdio --manifest-path src-tauri/Cargo.toml && npx wdio run e2e/wdio.conf.mjs --spec e2e/specs/story-12-6-import-preview.e2e.mjs` -- expected: mọi ca xanh (chạy ngoài sandbox)
- `npx wdio run e2e/wdio.conf.mjs --spec e2e/specs/story-6-25-import-entry.e2e.mjs` -- expected: mọi ca xanh
- `npx eslint e2e/specs/story-12-6-import-preview.e2e.mjs e2e/specs/story-6-25-import-entry.e2e.mjs` -- expected: sạch
- Đối chứng đỏ REQ-01: tạm trả câu hứa vào `vi.json` và dòng `<p class="li-note">` vào `LibraryImportOverlay.vue` (bản `d85703b9^`), dựng lại, chạy 12-6 ⇒ ca URL đỏ đúng ở khẳng định "không chứa"; rồi khôi phục.
- Đối chứng đỏ REQ-04: tạm đổi CSV về `甲。乙。,Mot hai` ⇒ ca nối sau đỏ vì không có hàng lệch; rồi khôi phục.
- REQ-06: `gh workflow run` trên `master` sau khi Ice cho push; số run ghi vào plan.
