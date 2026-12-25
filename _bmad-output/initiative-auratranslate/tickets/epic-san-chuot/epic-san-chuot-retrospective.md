---
epic: epic-san-chuot
date: 2026-12-25
verdict: accepted-with-open-items
criteria: declared
headless: true
---

# Retro Epic 14 — Sàn chuột

## Epic summary

13 vé (14.1–14.13), tất cả `done` (Ice ký 2026-12-25, `6ee4616f`). `check:commands` trên cây ở `6ee4616f`: 375 điểm chuột · 41 khai `pointer` · 0 nợ, thoát 0. `check:debt-owner` thoát 0.

Đã đọc: tệp epic, `tickets.toml`, 13 plan (frontmatter, Implementation Notes, Triage Log, bảng 44 id của 14.10), `deferred-work.md` ở HEAD và một phần bản `5ecf0aed`, `scripts/check-commands.mjs`, `git log`, `14-13-ban-do/ket-qua.md`.

Không đọc / không chạy: diff từng story, `EXPERIENCE.md`, `DESIGN.md`, AD-62, các `ket-qua.md` khác. Không chạy vitest, e2e, cargo; không chạy lại đối chứng đỏ nào.

## Environment improvements

Đề xuất, chưa áp dụng.

1. `npm run test:story -- --diff` chạy thêm `vitest related` cho các tệp `src/` đã sửa. 14.9 sót `proofreaderStripSlots.test.ts` (mock thiếu `commandTitle`, 9 ca đỏ, 51 lỗi), chỉ lượt đủ bộ mới lộ (`story-cac-lenh-le-co-uong-chuot-plan.md` §Implementation Notes).
2. Đưa phép "đọc URL module từ `main.ts`" thành helper trong `e2e/support/`. Tem HMR làm `import()` của spec ra instance khác ở 14.3 và 14.12; bản vá hiện nằm riêng trong `e2e/specs/review-mouse.e2e.mjs:225`.
3. Gom điều kiện bàn đo chuột thật (chốt frontmost, rê trước khi bấm, giữ nút 90 ms) vào một helper trong `e2e/measure/`. Ba điều kiện đã phải tìm lại ở 14.5 và 14.6 (`14-5-ban-do`, `14-6-ban-do`).

## Optional code follow-ups

- Màn song ngữ: `Enter` làm hàng lệch cuối biến mất có thể rơi tiêu điểm về `body`; suy từ mã, chưa đo (sổ nợ §Story 14.1, Chủ Ice).
- `.bip-columns` tràn khi ô mẫu dài (sổ nợ §Story 14.1, Chủ Ice).
- `Mod+Enter` trên 9.850 câu 109–139 ms, vượt trần 100 ms, nghiêng về hồi quy, nguyên nhân chưa quy được (sổ nợ §Story 14.3, Chủ Ice).
- Ghi lại mục `B7` cho focus nút và menu chuột phải trên WebView2 (xem Done when 4).
- 14.11 ghi chưa đo ba đường `strip.memory`, `review.notice_import`, `review.align_link`; dòng này đã rời sổ nợ (`git show 5ecf0aed:…/deferred-work.md`).

## Verdict

**accepted-with-open-items.** Kết quả sản phẩm đạt; Done when 4 không đạt ở HEAD.

| Done when | Kết quả | Bằng chứng |
|---|---|---|
| 1. `check:commands` xanh, `POINTER_DEBT` rỗng, đối chứng (a)–(h) đỏ đúng id | Đạt; (a)–(g) theo bản ghi | `scripts/check-commands.mjs:3063` rỗng, cổng thoát 0 hôm nay. (a)–(g) chạy ở 14.1 và chạy lại trên bản đã vá: (a) `mode.reading`, (b) `library.open_work`/`list_chapters`, (c) `history.open`, (d) `settings.open`/`shortcuts.open`, (e) `lookup.lookup_selection`, (f) `glossary.harvest.next/prev`, (g) `ai.proofread.hide` (plan 14.1). (h) là `selfCheckPointerFloor`, chạy mỗi lượt cổng (dòng 3121, 3227). Không chạy lại (a)–(g) trên cây hôm nay. |
| 2. Mỗi id rời sổ có ca R7 xanh, CI xanh cả Windows | Đạt | `POINTER_DEBT_BASELINE` 44 id; bảng ở plan 14.10 khớp đủ 44, 14 tệp test đều tồn tại. CI 51709905784 ở `1b38fcfd` xanh windows-2025 và macos-26; `72525beb` (một tệp test) và `6ee4616f` chưa push. |
| 3. Mục nợ `Chủ: Epic 14` đóng bằng lượt Ice bấm thật | Đạt theo lời xác nhận của Ice | Ice xác nhận 2026-12-25 đã dùng thật hết. Không có bản ghi danh sách nút đã bấm, trừ tầng khối nhập URL (`e9742cc0`, 2026-10-31). Mục nợ đã rời sổ trong đợt lược 2026-12-08 (`eea8d3af`), không phải bằng một lượt dùng được ghi. |
| 4. Phần chỉ kiểm được trên Windows nằm trong một mục `B7` | **Chưa đạt** | Mục `B7` "Hành vi focus của nút mới trên WebView2" (tạo ở `1b14430a`, bổ sung tới 14.11, cùng mục `Phím Menu`) không còn ở HEAD: `eea8d3af` gỡ nó. `B7` còn lại trong sổ (dòng 219) chỉ về bộ gõ tiếng Việt. Không có bằng chứng phần này đã kiểm trên WebView2. |
| 5. PRD có NFR sàn chuột, `covers` trỏ vào | Đạt | NFR20 ở `prd-auratranslate.md:1189` (`37641584`); epic `covers: [NFR20]`. |

| Requirement | Kết quả | Bằng chứng |
|---|---|---|
| R1–R4 | Đạt | Kiểm M và Kiểm C trong `check:commands` xanh; sàn `POINTER_FLOOR = 313` qua `judgeFloor`; không thêm cổng. R2, R3 theo cổng và self-check, không đọc lại toàn bộ mã. |
| R5, R8 | Đạt | Sổ nợ rỗng, baseline 44 id, cổng xanh. Mục nợ theo bề mặt không còn vì không còn id nợ. |
| R6 | Đạt theo bản ghi | Như Done when 1. |
| R7 | Ca có đủ; vế "gỡ thì đỏ" chỉ ghi một phần | Có bản ghi đỏ: 14.3, 14.6, 14.8, 14.9 (đủ 8 id), mẫu ở 14.10. Plan 14.4, 14.5, 14.7 nêu trong AC nhưng Implementation Notes không ghi đã chạy phép gỡ `@click`; 14.2 chỉ ghi đối chứng của đường nhắm câu. |
| R9 | Đạt, không quét toàn bộ | 14.2: nút tắt khi không có đích, lý do từ chối ra thanh trạng thái; 14.11 chặn phím lọt; 14.12 đóng phiên Rà soát; spec `grid-sentence-menu.e2e.mjs`. |
| R10 | Đạt | `src/commands/README.md:73`, `src/AGENTS.md:15`. |

## Assumptions

- "CI xanh" dùng số run do bên điều phối cung cấp, không tự đọc lại bằng `gh`.
- e2e đầy đủ gần nhất (48473275541, 2026-12-10) xanh, chỉ macOS; không nói gì về WebView2.
- Coi việc `eea8d3af` gỡ mục `B7` là lược sổ, không phải quyết định bỏ phép kiểm; không thấy dòng "KHÔNG LÀM" nào cho nó.

🔵 2026-12-25, lúc đóng epic: phần chỉ kiểm được trên Windows đã ghi lại vào `deferred-work.md` (`Chủ: B7`, gộp Epic 13, 14, 17), nên Done when 4 đạt về sổ sách; bản thân phép kiểm trên WebView2 vẫn chưa chạy.
