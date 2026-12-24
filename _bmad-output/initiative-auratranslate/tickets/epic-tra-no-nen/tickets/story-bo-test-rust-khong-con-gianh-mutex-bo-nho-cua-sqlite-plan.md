---
title: 'Bộ test Rust không còn giành mutex bộ nhớ của SQLite'
type: chore
ticket: '9'
created: '2026-12-08'
status: done
baseline_revision: '16556a4e21f004bd009651a03ab44bfb235f2e0d'
route: oneshot
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/inbox/test-cham-so-do-2026-12-08.md, src-tauri/AGENTS.md, tests/AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07

**Problem:** SQLite `bundled` dựng với `SQLITE_DEFAULT_MEMSTATUS=1` mặc định, nên mọi `sqlite3Malloc`/`sqlite3_free` giành một mutex toàn cục; `tm_contract` 16 luồng mất 99 s, phần lớn là sys.

**Approach:** Đặt `LIBSQLITE3_FLAGS = "-DSQLITE_DEFAULT_MEMSTATUS=0"` trong `[env]` của `.cargo/config.toml` ở gốc repo (Cargo tìm config từ thư mục đang đứng đi lên, nên phủ cả gốc repo của CI/`release.yml` lẫn `src-tauri` của `pre-push`), và thêm một ca vào `tests/store_contract.rs` đọc `PRAGMA compile_options` qua `Store::open` + `store.read`.

**Decisions (Ice, 2026-12-08):** không AD mới; ghi một dòng vào đoạn SQLite `bundled` của §Stack trong spine. Đo đủ `cargo test --locked` cả trước lẫn sau trên cùng máy. REQ-07 đọc là số ca trước + 1 ca guard của REQ-01 (3.343 → 3.344), Ice ký nhận.

</frozen-after-approval>

## Implementation Notes

Oneshot: thay đổi mã dưới 30 dòng (một tệp config, một ca test, một dòng spine); phần nặng là đo.

- Guard nằm trong `store_contract.rs`, không thành test binary mới (mỗi binary thêm ~1 phút dựng và đổi số target). REQ-07 vì thế là "trước + 1 ca guard".
- `[env]` ở gốc repo cũng tới `tools/dict-build` (libsqlite3-sys 0.35, cùng cách đọc `LIBSQLITE3_FLAGS`); cờ không đổi định dạng tệp `.db`.
- Đã đo: Cargo coi một thay đổi `[env]` là lý do dựng lại. Thêm hay gỡ `.cargo/config.toml` đều in `Compiling libsqlite3-sys` ở lượt kế tiếp, nên `rust-cache` không giữ được SQLite cũ.
- REQ-06, macOS i9-9980HK, `cd src-tauri`, `tm_contract --test-threads=16`, đo liền nhau: không cờ 94,4 s thực / sys 632 s (tải 15 → 51); có cờ 19,2 s / sys 21,5 s (tải 29 → 27) = 20%.
- REQ-07 + Verify, `cd src-tauri && cargo test --locked`: trước 1.376 s thực, sys 7.389 s, pha dựng 4 ph 45 s, tổng `finished in` 1.037 s, 3.343 passed / 34 ignored / 0 failed (tải 8 → 16); sau 608 s, sys 610 s, dựng 5 ph 10 s, tổng 237 s, 3.344 passed (thêm đúng guard) / 34 ignored / 0 failed (tải 12 → 11, đỉnh 55).
- REQ-01/02/05: guard xanh khi chạy từ gốc repo (`--manifest-path`) và từ `src-tauri`; chuyển hẳn `.cargo/config.toml` ra ngoài thì guard đỏ ở `store_contract.rs:506` với "thiếu tùy chọn biên dịch DEFAULT_MEMSTATUS=0", trả tệp về thì xanh.
- REQ-03, đo thay cho `release.yml` chứ không phải chính nó: `npx tauri build --no-bundle --config src-tauri/tauri.release.conf.json` (máy Ice, chỉ host x86_64; nửa aarch64 của bản universal và `.msi` Windows chưa kiểm; 19 ph 56 s), rồi `strings src-tauri/target/release/thoixao | grep DEFAULT_MEMSTATUS` ⇒ `DEFAULT_MEMSTATUS=0`.
- Review: `[env]` không có `force` thì một `LIBSQLITE3_FLAGS` sẵn trong shell thắng giá trị của repo, và bản release dựng trên máy đó mất cờ mà không gì đỏ. Nay là `{ value = …, force = true }`; đặt biến khác trong shell rồi chạy guard thì không dựng lại SQLite và guard vẫn xanh.
- Lượt dùng thật app release (nhập Chương, tra từ) ghi vào `deferred-work.md`, `Chủ: Epic 11`.

## Verification

**Commands:**
- Trước khi sửa (cây gốc): `cd src-tauri && cargo test --locked` -- ghi tổng passed/ignored/failed và thời gian thực.
- Trước khi sửa: `cd src-tauri && /usr/bin/time cargo test --locked --test tm_contract -- --test-threads=16` (sau một lượt `--no-run`) -- ghi thời gian thực + tải máy (A).
- Sau khi sửa: cùng lệnh `tm_contract` ngay sau khi dựng lại (B) -- B < 50% A; đồng thời đọc output lượt dựng có `Compiling libsqlite3-sys` (đo `[env]` có kích hoạt dựng lại).
- `cargo test --locked --manifest-path src-tauri/Cargo.toml --test store_contract` từ gốc repo -- guard xanh (REQ-01, REQ-04).
- `cd src-tauri && cargo test --locked --test store_contract` -- guard xanh (REQ-02).
- Đối chứng đỏ: chuyển `.cargo/config.toml` ra scratchpad (gỡ thật), chạy lại guard -- đỏ, thông báo nêu `DEFAULT_MEMSTATUS`; trả tệp về, chạy lại xanh (REQ-05).
- `cd src-tauri && cargo test --locked` -- 0 failed, passed = trước + 1 (REQ-07); thời gian thực so với lượt trước.
- `npx tauri build --no-bundle --config src-tauri/tauri.release.conf.json` rồi `strings src-tauri/target/release/thoixao | grep DEFAULT_MEMSTATUS` -- in `DEFAULT_MEMSTATUS=0` (REQ-03).

**Manual checks (if no CLI):**
- Mở app release dựng với cờ, nhập một Chương, tra một từ, không lỗi: việc chỉ người làm được ⇒ mục nợ `Chủ: Epic 11`.

## Review Triage Log

- medium, patch: `LIBSQLITE3_FLAGS` trong shell đè giá trị `[env]` không `force`; thêm `force = true`, đo lại bằng biến shell khác thì guard vẫn xanh.
- low, patch: spine ghi "cờ biên dịch duy nhất" sai, vì `build.rs` của bản `bundled` luôn đặt khoảng 20 cờ `-D`; sửa thành cờ duy nhất repo thêm vào.
- low, patch: spine nói cờ tới `tools/dict-build` mà không có guard ở đó; nay ghi rõ là không guard nào kiểm.
- low, patch: số đo REQ-03 chỉ dựng cho host, không theo đúng đường `release.yml`; ghi chú nay nói rõ là phép đo thay thế và nêu phần chưa kiểm.
- low, Ice đã ký nhận: REQ-07 ghi "đúng số ca như trước" mà guard của REQ-01 là một ca mới (3.343 → 3.344); Ice ký nhận cách hiểu "trước + 1".
