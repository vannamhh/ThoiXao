---
title: 'Tiếp tục dịch lần đầu sau khi mở app chờ dựng Jieba'
type: bugfix
ticket: ''
created: '2026-12-06'
status: done
baseline_revision: '08dc8d4cea9a2f59e7639b0ddad5610586616dcd'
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

**Problem:** Lần đầu bấm "Tiếp tục dịch" trong một tiến trình mới phải chờ 2,4–2,6 s (bàn đo wdio, bản debug, Tác phẩm tiếng Trung 88 hàng), từ lượt thứ hai chỉ còn 182–198 ms. 2,1 s trong số đó là `read_open_chapter` dựng `Jieba` lần đầu (`warm_jieba_for_source_lang`) trong lúc giữ khoá `OpenWorkState`. Riêng `Jieba::new()` mất 1,4–2,1 s ở debug và 0,21–0,33 s ở release.

**Approach:** Ice chọn làm cả hai: ① hâm `Jieba` trên một luồng nền ngay khi app khởi động, vẫn giữ lời hâm trên đường mở Chương; ② bản dev biên dịch `jieba-rs` và các crate nó dùng lúc dựng ở `opt-level = 3`. Đã đo: cách ② đưa `Jieba::new()` ở debug xuống 0,34–0,36 s. Cách ① tốn mỗi lần khởi động 0,2–0,3 s CPU nền và ~60 MB bộ nhớ đỉnh, kể cả khi không có Tác phẩm tiếng Trung.

**Success signal:** cùng bàn đo `e2e/measure/continue-translation-cold.e2e.mjs`, lượt đầu nằm cùng cỡ với lượt hai (dưới ~400 ms) và `read_open_chapter` không còn chờ hàng giây.

</frozen-after-approval>

## Implementation Notes

Oneshot: hai chỗ sửa nhỏ (một lời gọi luồng nền trong `setup`, một khối `[profile.dev.package.*]`), đều đã đo trước bằng bàn đo và crate tạm.
- `src-tauri/src/lib.rs` `setup` gọi `std::thread::spawn(crate::core::matching::warm)`; lời hâm trên đường mở Chương giữ nguyên.
- `src-tauri/Cargo.toml` thêm `[profile.dev.package.*] opt-level = 3` cho `jieba-rs` và 8 crate nó dùng lúc dựng (không gồm `hashbrown`: mã generic được biên dịch ở crate gọi).
- Bàn đo mới `e2e/measure/continue-translation-cold.e2e.mjs` (chép Tác phẩm vào gốc Library tạm, ghi IPC qua `fetch`). Bọc `invoke` không bám, đúng như ở `confirm-trace`. Lượt quét lại của bàn đo phải chờ hết `libraryRescanBusy`, vì lượt quét lúc khởi động nuốt lời gọi.
- Số đo (bản debug): trước khi sửa, lượt đầu 2 420–2 610 ms, `read_open_chapter` 2 109 ms. Sau khi sửa, 289–405 ms, `read_open_chapter` 2–9 ms. Một lượt 1 230 ms chạy ngay sau khi Vite vừa bật lạnh và không lặp lại.
- Ngoài phạm vi: `ai_config_get` mất 1,9–2,6 s (dò keychain, async, chạy sau khi lưới đã hiện).
- `tauri dev` của Ice tự dừng trong lúc làm (nó theo dõi `src-tauri/`).

## Review Triage Log

- medium · patch: seam khởi động mới chưa có cổng canh. Đã thêm `app_setup_warms_jieba_on_a_background_thread` và ca tự kiểm. Đối chứng: gỡ dòng spawn thì đỏ đúng ca.
- medium · defer: chi phí NFR4/NFR5 (từ điển thường trú, CPU nền) chưa đo, và danh sách crate trong profile không có cổng canh. Đã ghi mục `deferred-work.md`, Chủ: Ice.
- medium · patch: dòng ✅ đóng mục nợ 3.4 khi mới đo bản debug, một đường. Đã đổi thành 🟡, nêu phần còn hở (release, `open_adjacent_chapter`).
- medium · patch: "~0,35 s" ở dòng 🔵 là suy luận. Đã bỏ, ghi là chưa đo.
- low · patch: chú thích `Cargo.toml` sai ngay khi vào. Đã viết lại.
- low · patch: bàn đo gộp hai thay đổi. Đã nói rõ trong dòng 🟡 là đo chung, không tách.
- false: doc-comment của `matching::warm` và `warm_jieba_for_source_lang` mâu thuẫn. Cả hai vẫn đúng, vì lời gọi trên đường mở Chương vẫn còn, và hàm `_for_source_lang` vẫn chỉ hâm khi nguồn là Zh.
- false: chưa chạy cả bộ test. Đã chạy `cargo test` đầy đủ: 121 target, 3 312 ca qua, 0 đỏ.
