---
epic: epic-cau-noi-reviewer
date: 2026-12-25
verdict: accepted-with-open-items
criteria: declared
headless: true
---

# Retro — Cầu nối Reviewer (Epic 8)

## Epic summary

- Vé: mọi plan trong `tickets/` có `status: done`; Ice ký ngày 2026-12-25 (`6ee4616f`). Frontmatter tệp epic còn `in-progress`.
- Đã đọc: tệp epic; các mục Intent, Implementation Notes, Review Triage Log, Verification của các plan; mã và test ở HEAD (đọc điểm); `deferred-work.md` hiện tại, bản `5ecf0aed` và `ade62a42`; AD-51, `ad-51-draft.md` Phần 7; EXPERIENCE.md §Màn Xuất.
- Không đọc: phần Code Map, Tasks, Design Notes; diff đầy đủ của từng story.
- Không chạy lại test. Bằng chứng chạy: CI 51709905784 ở `1b38fcfd` xanh cả windows-2025 lẫn macos-26 (e2e bỏ qua); e2e đầy đủ 48473275541 (2026-12-10) xanh, chỉ macOS.
- Dùng thật: Ice xác nhận 2026-12-25 đã dùng thật hết các phần của epic. Đây là lời xác nhận, không có bản ghi theo từng phép kiểm.

## Environment improvements

1. Cổng tự động cho comment trên dòng mới của diff (mã FR/story, banner `// ─────`). Lỗi này lặp ở triage của 8.4, 8.9, 8.10, 8.11, 8.12, 8.13, 8.14, 8.19; luật đã có trong AGENTS.md mà vẫn phải vá tay. Đề xuất, chưa áp dụng.
2. Sàn quần thể `*_FLOOR`: tính từ một chỗ, hoặc một script nâng đồng loạt. 8.16 phải nâng ở 21 tệp test, 8.9 tám sàn, `check-i18n` dừng cổng vì sót (8.16 triage), `check:layout` trôi (`4d9d5213`). Đề xuất, chưa áp dụng.
3. Chạy các `check:*` tĩnh, rẻ ngay lúc commit: 8.9 gặp ba cổng đã đỏ từ `111f2ec`, và `check:panel-refs` đỏ trên `master` sau 8.19 (`4d9d5213`). Đề xuất, chưa áp dụng.
4. Lỗi kho không được biến thành "tệp không đọc được": cùng một lỗi ở review 8.9 và 8.10. Một đường chuyển đổi dùng chung từ lỗi kho, kèm test tiêm lỗi, thay vì `map_err` từng chỗ. Đề xuất, chưa áp dụng.

## Optional code follow-ups

- Phạm vi không có câu dịch và không ảnh vẫn ghi tệp rỗng rồi báo thành công: `src-tauri/src/core/export/text_export.rs:380-381`, `src-tauri/src/commands/export.rs:343-397` (8.6 ghi nợ, mục không còn trong sổ).
- Thẻ "Một khối" chỉ ghi *chỉ để đăng*, không ghi *không nhập lại được*: `src/ExportOverlay.vue:160-163`. Đúng EXPERIENCE.md §Màn Xuất, lệch chữ Done when 1 và AC11 của 8.4.
- Nợ còn mở ở `deferred-work.md` (Chủ: Ice): nhập lại `.docx` hai cột có `"` và `&` trong app thật (mã đã sửa ở `8e5e0321`).

## Verdict

**accepted-with-open-items.**

| Done when | Kết quả | Bằng chứng |
|---|---|---|
| 1. Bốn định dạng, khối ghi nguồn, nói rõ bản một khối không nhập lại được | Đạt, riêng vế lời báo đạt bằng chữ khác | `core/export/{docx_table,docx_block,text_export,attribution}.rs`; `export_{docx,block,text,attribution}_contract.rs`; e2e 12-17. Màn hình ghi *chỉ để đăng* (đổi ở 8.18, `e43b418d`), không còn câu "không nhập lại được" cho bản một khối; lời đó chỉ hiện khi cổng từ chối lúc nhập |
| 2. Cổng hình dạng chặn trước lệnh ghi; alignment hiện chỗ không khớp | Đạt | `reimport_gate.rs` (`ReviewerDocx::admit`); `reimport_gate_contract.rs`, `reviewer_import_contract.rs`, `alignment_contract.rs`; `AlignmentOverlay.vue`; e2e 12-16, 17-4 |
| 3. Review Mode hai cửa sổ, ẩn gốc, bôi màu, chấp nhận từng thay đổi | Đạt | `ReviewMinePanel.vue`, `ReviewCopyPanel.vue`, `ReviewSpans.vue`; `review_diff`, `review_accept_change`, `review_skip_change`; `reviewMode.test.ts`; e2e `review-mouse` |
| 4. Thu hoạch N/M, độc lập với Review Mode | Đạt | `core/export/harvest.rs` (`MIN_CHANGED_COUNT` 2, `seen_count`); `review_harvest_contract.rs`, `harvest_boundary.rs`; e2e 12-13 |
| 5. Thăm dò thư viện diff, đọc bảng `.docx`, giấy phép | Đạt theo chấp nhận của Ice; vế "bản review thật" KHÔNG đo được | `similar` =3.1.1 (Apache-2.0) ở `Cargo.toml` và Stack; đọc bảng bằng `core::docx`. Phần 7: 86 câu tiếng Việt thật từ một bản duy nhất, vết sửa tạo bằng mã; không có cặp trước/sau review. Ice chốt 2026-10-08 "có bao nhiêu làm bấy nhiêu"; spine đã đóng hàng Deferred |
| 6. Sao chép ba lối vào, số đếm, báo lỗi; dán thật Google Docs và WordPress | Phần mã đạt; dán thật chỉ có lời xác nhận chung | `copy_text.rs`, `copyTranslationState.ts`; `export_copy_text_contract.rs`, `copyTranslation.test.ts`, e2e 8-19 (nhận cả *Đã chép* lẫn *Không chép được*, không kiểm nội dung clipboard). Không có bản ghi nào về đích dán, số đoạn hay ngoặc cong; mục nợ 8.19 rời sổ ở `eea8d3af` |

| Requirement | Kết quả | Bằng chứng ngắn |
|---|---|---|
| FR54, FR95 | Đạt | hàng 4 |
| FR87, FR88, FR89 | Đạt | `scope.rs`, `export_contract.rs`, hàng 1. `.md` chưa có bộ phân tích CommonMark kiểm; không có bản ghi mở bằng trình xem |
| FR90, FR91 | Đạt | `reviewer_import_preview`/`confirm`, hàng 2 |
| FR92, FR93, FR94 | Đạt | hàng 3 |
| FR121 | Đạt, lời báo như hàng 1 | dán `.docx` một khối sang trình soạn thảo: chỉ có lời xác nhận chung |
| FR130, FR131 | Đạt | `images.rs`, `image_files.rs`, `attribution.rs`; `exportImages.test.ts`, `exportAttribution.test.ts`; công tắc mặc định tắt (`exportState.ts:57`) |
| FR163 | Đạt phần mã | hàng 6; ghi clipboard trên WebView2 Windows không có bằng chứng |

Story 8.16 (tách `commands/segment.rs`) và 8.17 (nợ khớp TM) nằm ngoài các Done when; plan ghi đối chứng gỡ và test xanh.

## Assumptions

- Lời "đã dùng thật hết" của Ice được tính là lượt dùng thật của epic; không suy ra kết quả cho từng mục nợ đã rời sổ (Word/LibreOffice, trình xem `.md`, WKWebView của Review Mode, dán thật).
- Mục WebView2 của 8.19 (`Chủ: B7`) cũng không còn trong sổ; coi là chưa kiểm.
- Mục `Chủ: Winston` về bản reviewer của Chương bị gộp (AD-52 ⑤) rời sổ cùng đợt lược; retro này không kiểm lại trong mã.
- "Đạt" dựa trên mã, test có trong cây và CI xanh, không dựa trên trạng thái vé.
