---
epic: epic-quy-uoc-chu-viet
date: 2026-12-25
verdict: accepted-with-open-items
criteria: declared
headless: true
---

# Retro — Quy ước chữ Việt (FR159)

## Epic summary

- 7/7 story `done` (Ice ký 2026-12-25, `6ee4616f`). R1–R12 đều có mã và test canh; 0 lời gọi AI, biên `core/convention` ↔ `core::ai` có `convention_boundary.rs`.
- Đã đọc: tệp epic, `tickets.toml`, sáu plan (Implementation Notes, Review Triage, Verification), trích handoff, AD-67, FR159, sổ nợ ở HEAD và ở `5ecf0aed`, spec e2e 16-1…16-5, mã vẽ lại gạch chân.
- Không đọc: EXPERIENCE, DESIGN, mockup; diff đầy đủ của từng commit. Không chạy `cargo`, vitest, e2e hay build.

## Environment improvements

Tất cả là đề xuất, chưa áp dụng.

1. Bàn đo trong `e2e/measure/` cho vế "không frame nào vượt 50 ms" của AD-67 mục 11: một Chương có N câu mang dấu, đo khung hình khi kết quả quét hạ cánh và sau mỗi lượt flush. Hiện không test hay phép đo nào chạm vế này, và `story_16_1`/`story_16_5_measure_*` chỉ đo Rust, trong khi số Chromium ở sổ nợ đã vượt trần.
2. Con trỏ trong `e2e/AGENTS.md`: bọc `__TAURI_INTERNALS__.invoke` trên WKWebView im lặng vô tác dụng nên ca "0 lời gọi IPC" xanh rỗng; đếm ở `window.fetch` và tự kiểm bộ đếm (khuôn `startInvokeLog` ở `story-16-4-convention-rescan-after-flush.e2e.mjs`). Nguồn: Implementation Notes của story 4; `e2e/AGENTS.md` chưa nhắc.
3. Sửa chữ AD-67 mục 7 (Winston): mã đọc nửa tầng Global ở `global.db` trước giao dịch `project.db`, còn spine vẫn viết "trong một giao dịch". Mục nợ `Chủ: Winston` cho chỗ này không còn trong sổ nợ ở HEAD.

## Optional code follow-ups

- `src/panels/proofreadHighlight.ts::repaintProofreadHost` gỡ rồi bọc lại mọi ô có dấu cả Chương, mỗi id một `host.querySelector` (đã có mục nợ; Ice quyết chuyển chủ sang Amelia).
- `src/conventionState.ts::scanConventionSegments` luôn gán `results.value = next` dù không đổi gì, nên mỗi lượt flush kéo một lượt vẽ lại (đã có mục nợ, cùng quyết định).
- R9, TSV: hộp thoại lưu chỉ lọc CSV (`src-tauri/src/commands/convention.rs:1298`); chưa có bản ghi nào cho thấy gõ `x.tsv` ra được tệp TSV trên macOS hay Windows.

## Verdict

**accepted-with-open-items.** Chức năng đạt; còn mở là ngân sách khung hình và lượt dùng thật không có bản ghi.

| Done when | Kết quả | Bằng chứng |
|---|---|---|
| 1. Mỗi R có test canh xanh, mỗi guard mới đã đối chứng bằng phép gỡ | Đạt ở test canh; phép gỡ có bản ghi theo story, không có sổ kê đủ mọi guard | `convention_contract.rs`, `convention_exchange_contract.rs`, `convention_boundary.rs`, vitest `convention*.test.ts`; bảng counter-check trong handoff story 1, 4, 5, 6 và thân commit `9d61b71a`, `57810b33`; CI `51709905784` xanh ở `1b38fcfd` |
| 2. Spec e2e WKWebView: gõ *đảm bảo* thì dấu hiện; thay cả Chương bỏ chọn một chỗ, giữ nguyên ký tự và xuất xứ | Đạt | `story-16-4-…e2e.mjs` (gõ bằng `execCommand insertText`, không qua bộ gõ: dấu chết, 0 IPC, hiện lại sau flush); `story-16-2-…e2e.mjs` (bỏ chọn bằng bàn phím, chỗ đó y nguyên, `translation_origin` không đổi); e2e đầy đủ `48473275541` 2026-12-10 xanh, chỉ macOS |
| 3. `check:commands` xanh, `POINTER_DEBT` không tăng | Đạt | chạy 2026-12-25 ở `6ee4616f` thoát 0; `POINTER_DEBT` rỗng |
| 4. Mục nợ `Chủ: Epic 16` đóng bằng lượt dùng thật, gồm thay cả Chương trên Chương đã xác nhận | Đạt theo lời xác nhận của Ice; không có bản ghi | Ice xác nhận 2026-12-25 đã dùng thật hết; không có danh sách luật, Tác phẩm hay kết quả được ghi. Mục nợ lượt dùng thật rời sổ ở `eea8d3af` (lược sổ), không phải nhờ một lượt được ghi lại. Hai mục `Chủ: Epic 16` còn mở ở `deferred-work.md:114-117` phải đổi chủ sang Amelia trước khi epic `done` |
| 5. CI xanh cả nửa Windows | Đạt | `51709905784` ở `1b38fcfd`, windows-2025 và macos-26; `72525beb` (test) và `6ee4616f` (tài liệu) chưa push |

| Requirement | Kết quả | Ghi chú |
|---|---|---|
| R1–R3, R6–R8, R10, R12 | Đạt | ca tương ứng trong `convention_contract.rs`; R6 thêm `story-16-2` |
| R4 | Đạt theo AD-67 | dấu của câu đang gõ chỉ hiện lại sau flush, không trong lúc gõ (Ice duyệt 2026-11-03) |
| R5 | Đạt | `case_transfer_follows_the_matched_text`, ca `ĐẢM BẢO` ở `convention_contract.rs:80` |
| R9 | Đạt ở Rust; TSV từ giao diện không có bằng chứng | `a_tier_round_trips_through_csv_and_tsv_into_an_empty_tier` đi đường dẫn, không qua hộp thoại |
| R11 | Đạt một phần có bằng chứng | chuột và phím có e2e ở 16-2, 16-3; bàn phím trên nút dải *Không phải lỗi* và thẻ, cùng lớp phủ nhập, chỉ có vitest |

### Ngân sách AD-67 mục 11 (thuộc Constraints của epic)

| Vế | Kết quả | Số đo và dân số |
|---|---|---|
| quét một câu ≤ 1 ms p95 | Đạt | 0,005 ms, `bench-release`, 2.000 luật, 9.850 câu (story 1) |
| dựng bộ khớp ≤ 20 ms | Đạt | 4,6 ms p95 (story 1) |
| quét cả Chương ≤ 250 ms p95 | Đạt khi máy rảnh | 78–87 ms với 2.000 chỗ ghi nhớ; máy bận 281 và 613 ms (story 5) |
| 0 IPC mới trên đường gõ | Đạt | `story-16-4` |
| không frame nào vượt 50 ms trong lúc quét | Không có bằng chứng đạt; có dấu hiệu ngược | chưa đo trong app thật. Vẽ dấu khi kết quả hạ cánh: Chromium 156, 667 câu, 15 ms ở 25 ô, 72–112 ms ở 100, 0,7–1,4 s ở 667. Không phải bản release WKWebView |

## Assumptions

- "Test canh xanh" suy từ CI ở `1b38fcfd`; không chạy lại ở HEAD.
- Run e2e `48473275541` được coi là có chạy năm spec 16-x vì `wdio.conf.mjs` lấy mọi tệp `e2e/specs/**`; không mở log của run.
- Số hiệu năng lấy từ plan, không đo lại.
