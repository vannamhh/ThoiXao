---
title: 'Story 10.11 — Người dùng cũ mở ThoiXao thấy nguyên dữ liệu'
type: 'feature'
ticket: '11'
created: '2026-12-07'
status: done
baseline_revision: 'c57238c8cd96e0eda9f94885462e562fa8d3d1d9'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context: ['_bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md', '_bmad-output/initiative-auratranslate/ad-brief-doi-dinh-danh-thoixao/ad-brief-doi-dinh-danh-thoixao.md']
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** AD-73 Rule 1–7 (story không mang FR); AC1–AC15 của story.

**Problem:** Đổi thẳng `identifier`, thư mục Library mặc định và service keychain làm người dùng 1.4.0 mở bản mới thấy app trống, mọi Tác phẩm thành mồ côi và khoá AI "chưa cấu hình" (AD-73 Prevents 1–4), không lỗi nào.

**Approach:** Đổi năm định danh (AC1) cùng các đổi tên cơ học ở brief §2. Trong `setup()`, một hàm chỉ nhận đường dẫn chạy (a) chép `$APPDATA` cũ một lần → (b) mở kho chung → (c) đổi tên thư mục Library mặc định → (d) dựng chỉ mục → (e) mở kho dịch nhanh, và `setup()` chỉ gọi hàm đó. Keychain xét service cũ ở lượt đọc, lượt hỏi "đã cấu hình" và lượt xoá.

## Boundaries & Constraints

**Always:** AD-73 Rule 1–7; AD-23 với đúng hai ngoại lệ ở Rule 7; AD-29; AD-72 Rule 1, 2, 5; AD-30; AD-8. Thư mục dữ liệu được tính một lần rồi truyền cho cả ba kho. Kho cũ chỉ được mở chỉ đọc, không bao giờ qua `Store::open`, trừ nhánh dự phòng của Rule 2 dùng thư mục cũ làm thư mục dữ liệu. Không lượt keychain nào chạy lúc khởi động. Móc e2e (`data_dir_override`, `library_root_override`) đặt thì bỏ qua bước (a) hay (c) tương ứng.

**Decisions (Ice, 2026-12-07):**
- Tệp SQLite chép bằng `VACUUM INTO` qua kết nối chỉ đọc, không bật feature `backup` của `rusqlite`.
- `tauri.conf.json` ghim `"publisher": "ztavi"`. Trên Windows, khoá registry `HKCU\Software\ztavi\ThoiXao` thay `…\auratranslate\ThoiXao`, nên người đã cài vào thư mục khác mặc định được cài về `C:\Program Files\ThoiXao\` ở lần nâng này; đo ở `B7`.
- "Thư mục cũ không bị sửa" (Rule 2) nghĩa là `.db`, `-wal` và `bak-v*` có sẵn giữ nguyên byte. SQLite được ghi lại `-shm`, và được tạo `-wal` 0 B cùng `-shm` khi chưa có. Lý do: máy Ice có `global.db-wal` 37 KB dữ liệu, nên phải đọc qua WAL; `immutable=1` sẽ bỏ sót phần đó.

**Never:** Dời hay xoá thư mục `$APPDATA` cũ. Chép `library-index.db`, tệp `-wal`/`-shm` rời, dữ liệu WebKit/WebView2, cache, plist. Ghi `library_root` vào cấu hình. Nhận chuỗi `auratranslate-shortcuts`. Đổi văn bản giấy phép trong `tools/dict-build/assets/licenses/`, chuỗi `AuraTranslate.exe.app.x64` và `upgradeCode`, ảnh `install-guide/*auratranslate*`, nội dung `_bmad-output/`, comment kể sự thật lịch sử. Thêm crate. Đụng nút cập nhật hay `tauri-plugin-updater` (10.12).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| AC2 | Chép lần đầu | Cũ có `global.db` (WAL còn dữ liệu), `quick-translation.db`, `bak-v*`, `library-index.db`; mới chưa có | Mới có `global.db`, `quick-translation.db`, mọi `bak-v*`, không có `library-index.db`; cũ nguyên byte | — |
| AC3 | Đã chép | Mới có `global.db` | Không chép, không đọc thư mục cũ | — |
| AC4 | Chép hỏng / tạm sót | Một tệp nguồn không phải SQLite; hoặc thư mục tạm còn sót | Lượt này dùng thư mục cũ; mới không có `global.db`; lần sau chép lại | Một dòng log, không lỗi ra người dùng |
| AC5 | Lược đồ cũ | `global.db` cũ ở `user_version` N | Sau lượt chép, `user_version` của tệp cũ vẫn là N | — |
| AC6 | Đổi tên Library | Chưa cấu hình gốc; cũ có, mới chưa | Đổi tên; 0 Tác phẩm mồ côi; cấu hình vẫn chưa có gốc | — |
| AC7 | Gốc đã chọn | Cấu hình có gốc, kể cả `~/Documents/AuraTranslate` | Không đổi tên gì | — |
| AC8 | Cả hai tồn tại | Mới rỗng / mới có nội dung | Rỗng: thay bằng cũ đổi tên. Có nội dung: gốc là mới, cũ nguyên | Có nội dung: một dòng log |
| AC9 | Đổi tên lỗi | `rename` thất bại | Gốc là thư mục cũ, đủ Tác phẩm; lần sau thử lại | Không lỗi ra người dùng |
| AC10 | Cả hai di trú | Dữ liệu cũ và Library cũ | (a) trước (b), (c) trước (d); 0 mồ côi sau lượt `rebuild` đầu | — |
| AC11 | Khoá chỉ ở service cũ | Đọc khoá | Trả khoá cũ; ghi mới, đọc lại, rồi xoá cũ | Ghi mới hoặc xoá cũ lỗi: chỉ `log_keyring_error`, vẫn trả khoá |
| AC12 | Từ chối quyền | Đọc service cũ lỗi | Lỗi keychain như hiện nay; không ghi, không xoá | Lần đọc sau thử lại |
| AC13 | Đã cấu hình / xoá | Khoá chỉ ở service cũ | "Đã cấu hình" đúng, macOS không đọc bí mật; xoá thì xoá cả hai, sau đó chưa cấu hình | Thiếu một bên khi xoá không phải lỗi |
| AC14 | Tệp phím tắt cũ | `format: 'auratranslate-shortcuts'` | `shortcuts.import_wrong_format`, không nhận phím nào | — |

</frozen-after-approval>

## Code Map

- `src-tauri/src/lib.rs` -- `setup()` :1534: `open_global_store` :1603 → `open_library_index` :1872 (`Indexer::open`, `resolve_library_root`, `rebuild` :1903-1906) → `open_quick_translation` :1966; mỗi hàm tự tính `data_dir_override()` hoặc `app_data_dir()`. Hằng `GLOBAL_DB_FILE`, `LIBRARY_INDEX_DB_FILE`, `QUICK_TRANSLATION_DB_FILE` :30-34. Móc e2e `E2E_*_ENV` :76/:100/:158 (`AURATRANSLATE_E2E_*`), chỉ có trong `debug_assertions` + `wdio`. Marker `.auratranslate-nfr-bench-phase` và tiền tố `auratranslate-nfr-bench-` :307-308.
- `src-tauri/src/commands/project/mod.rs` -- `DOCUMENTS_SUBFOLDER` :42, `default_library_root` :162 (gọi duy nhất từ `resolve_library_root` :204), `resolve_library_root_from` :233, `resolve_configured_library_root` :252. Giữ nguyên thứ tự ưu tiên override → cấu hình → mặc định (`config_invariants.rs` ~2725 quét nguồn).
- `src-tauri/src/core/library/indexer.rs` -- `rebuild` :222; gốc vắng (`!root.exists()` :263) ⇒ `mark_all_orphaned_for_missing_root` :612. Đây là thứ AC6/AC9/AC10 phải tránh.
- `src-tauri/src/core/aiconfig/keychain.rs` -- `KEYCHAIN_SERVICE` :38, `entry` :154, `read_account` :249, `configured_account` :200 (macOS `Entry::search`, nơi khác `get_password`), `delete_account` :183, `log_keyring_error` :132. Test giả keychain: `keyring_core::mock` qua `set_default_store`, `SearchableMockStore` ở `tests/aiconfig_contract.rs:97`; chuỗi service viết cứng ở `aiconfig_contract.rs:51`, `ai_translate_contract.rs:173`.
- `src-tauri/src/core/store/pragmas.rs:104` -- `open_readonly_connection`, tái dùng cho kết nối chỉ đọc. `schema.rs:3037` `backup_before_migration` là khuôn chép-tạm-rồi-đổi-tên.
- `src-tauri/tauri.conf.json` -- `identifier` :5; `upgradeCode` :61 giữ. `wix/main.wxs` :81/:84/:133 khoá registry `Software\{{manufacturer}}\{{product_name}}`, `{{manufacturer}}` mặc định là đoạn thứ hai của `identifier` vì chưa đặt `publisher`.
- `src-tauri/Cargo.toml` :2/:4-5/:15, `Cargo.lock` :245, `main.rs:5` -- tên gói và `auratranslate_lib` (100 tệp trong `src-tauri/`, 94 trong `tests/`).
- `src/config/shortcutsState.ts:503` `FILE_FORMAT`; `commands/shortcuts.rs:112` tên tệp xuất; `core/update/mod.rs:110` user-agent.
- `src-tauri/tests/config_invariants.rs:526` khẳng định `identifier`; :968, :1282 khẳng định tên biến môi trường e2e khớp `wdio.conf.mjs`.

## Tasks & Acceptance

**Execution:**

Pha Rust:
- [x] `src-tauri/src/core/identity_migration.rs` (mới, khai trong `core/mod.rs`) -- `migrate_app_data(legacy_dir, new_dir) -> PathBuf` trả thư mục dữ liệu dùng cho lượt này theo Rule 2 -- AC2–AC5.
- [x] `src-tauri/src/commands/project/mod.rs` -- đổi `DOCUMENTS_SUBFOLDER` thành `ThoiXao`, thêm hằng tên cũ; `default_library_root_in(documents)` trả mới / cũ / mới; `migrate_default_library_root(documents)` theo Rule 3 -- AC6–AC9.
- [x] `src-tauri/src/lib.rs` -- tách thứ tự (a)–(e) thành một hàm chỉ nhận đường dẫn (`data_dir()`, `document_dir()`, hai override) trả các kho đã mở; `setup()` gọi nó rồi `manage`. Ba hàm `open_*` nhận `dir` thay vì tự tính -- AC10.
- [x] `src-tauri/src/core/aiconfig/keychain.rs` -- service mới, `LEGACY_KEYCHAIN_SERVICE`; đọc chuyển lười, "đã cấu hình" xét cả hai, xoá cả hai -- AC11–AC13.
- [x] `src-tauri/tauri.conf.json` (`identifier`, `"publisher": "ztavi"`), `Cargo.toml`, `Cargo.lock`, `main.rs`, `build.rs`, mọi `auratranslate_lib`, `commands/shortcuts.rs`, `core/update/mod.rs`, biến `THOIXAO_E2E_*` / `THOIXAO_CAPTURE_*`, tiền tố tạm, marker bench -- đổi cơ học -- AC1.

Pha Webview:
- [x] `src/config/shortcutsState.ts` -- `FILE_FORMAT = 'thoixao-shortcuts'` -- AC14.
- [x] `e2e/wdio.conf.mjs` (`APP_BIN`, `DOCUMENTS_SUBFOLDER`, biến môi trường, tiền tố tạm), `e2e/specs/*`, `scripts/capture-website-screenshots.mjs`, `.githooks/pre-push`, `package.json`/`package-lock.json`, `website/app.js`, `auratranslate-guide.html` + hai script sinh, tiêu đề `AGENTS.md` -- đổi cơ học theo brief §2.

Pha Tests:
- [x] `src-tauri/tests/identity_migration_contract.rs` (mới) -- AC2–AC10 trên thư mục tạm, gọi đúng hàm mà `setup()` gọi; AC4 tiêm lỗi bằng một tệp nguồn không phải SQLite.
- [x] `src-tauri/tests/aiconfig_contract.rs` -- AC11–AC13 với keychain giả; AC12 tiêm lỗi bằng `keyring_core::mock` `set_error` trên mục service cũ.
- [x] `config_invariants.rs`, `tests/frontend/shortcutsSearchExchange.test.ts`, `wdioPairDataBarriers.test.ts`, `statusBarLibrary.test.ts` -- giá trị mới; AC14.
- [x] `_bmad-output/initiative-auratranslate/deferred-work.md` -- nối một dòng `→` vào mục Windows `B7` của story này: khoá registry đổi theo `publisher` `ztavi`, thư mục cài tuỳ chọn bị bỏ.
- [x] Đối chứng đỏ: gỡ thật lời gọi di trú khỏi hàm khởi động (giữ chữ ký), chạy lại test AC10, đỏ vì Tác phẩm mồ côi.

**Acceptance Criteria:**
- AC1: WHEN đọc bản dựng, the system shall mang `identifier` và service keychain `com.ztavi.thoixao`, thư mục Library mặc định `ThoiXao`, định dạng phím tắt `thoixao-shortcuts`, tên gói `thoixao`, và giữ `upgradeCode`.
- AC15 (hitl): WHEN Ice cài bản dựng release đè lên 1.4.0 trên macOS, dùng một lượt AI rồi mở lại, the system shall giữ nguyên Library, Glossary, cấu hình và khoá AI; spec ghi lại hộp thoại quyền keychain ở lượt đọc đầu và lúc xoá mục cũ.

## Implementation Notes

- Kết nối chỉ đọc trên kho WAL tạo `-wal`/`-shm` cạnh tệp cũ khi chưa có, và ghi lại `-shm` có sẵn. Test AC2/AC5 chỉ cho phép thêm `-wal` rỗng và bỏ qua `-shm`, theo Decision của Ice ở khối frozen.
- Đối chứng đỏ: gỡ (a) làm 1 ca đỏ (AC10, `global.db` mới không mang dữ liệu cũ); gỡ (c) làm 4 ca đỏ vì thư mục chưa đổi tên. Gỡ (c) không sinh Tác phẩm mồ côi vì `default_library_root_in` rơi về thư mục cũ (Rule 3); đỏ vì bước đổi tên.
- AC9 dùng quyền ghi của thư mục `Documents` giả (`#[cfg(unix)]`), nên Windows chưa có ca này.
- `VACUUM INTO` sống ở `core::store::readonly::snapshot_into`, vì `store_boundary.rs` cấm `rusqlite` ngoài `core::store` (AD-11); bộ đầy đủ bắt được, test đích thì không.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick, 2026-12-07): medium 2 · low 2 · false 5 · maybe-false 0.

- false · reject — AC15 chưa có kết quả: việc tay của Ice trước `done`, không phải lỗi trong mã.
- low · reject — gộp vào `new_dir` có sẵn đè `quick-translation.db`: `new_dir` chỉ được tạo khi lượt chạy dùng nó làm thư mục dữ liệu, tức đã có hoặc không cần `global.db`; không đường nào để lại `quick-translation.db` mà thiếu `global.db`.
- false · reject — AC9 chỉ có ca unix: mục `B7` của story này đã gồm thư mục Library trên Windows.
- false · reject — nhánh dự phòng ghi `library-index.db`/`Store::open` vào thư mục cũ: đúng AD-73 Rule 2 và khối Always.
- medium · patch — AC4 chỉ được canh ở `migrate_app_data`; chưa ca nào qua `open_startup_stores` chứng minh lượt dự phòng mở kho chung cũ có dữ liệu cũ.
- low · patch — `the_renamed_identities_are_pinned_and_the_upgrade_code_is_kept` quét cả dòng comment (`contains` trên toàn tệp).
- low · patch — doc comment của `LEGACY_DOCUMENTS_SUBFOLDER` và `LEGACY_KEYCHAIN_SERVICE` viết tiếng Việt, kể lịch sử.
- false · reject — khoá theme `website/app.js` không đọc khoá cũ: brief §2 chấp nhận mất lựa chọn theme.
- false · reject — `open_work_slot` chạy sau lượt `rebuild`: không phụ thuộc nào, kho vẫn `manage` trước `wire_exit_flush`.
- medium · patch (người điều phối) — `library_root_is_default` coi `global` không mở được hay đọc cấu hình lỗi là "chưa cấu hình", nên đổi tên `~/Documents/AuraTranslate` dù người dùng đã chọn nó làm gốc (AC7); lần mở sau mọi Tác phẩm mồ côi.

## Design Notes

- Một hàm khởi động chỉ nhận đường dẫn là chỗ duy nhất giữ thứ tự (a)–(e). Test AC10 gọi đúng hàm đó, nên gỡ bước (a) hay (c) làm test đỏ; một test gọi thẳng `migrate_*` thì chỉ canh chính nó.
- Thư mục cũ là `data_dir().join("com.auratranslate.desktop")`, cùng `data_dir()` mà Tauri dùng cho `app_data_dir()`.
- `global.db` được chép sau cùng: có nó là dấu "đã xong". Tệp tạm nằm trong thư mục tạm cạnh thư mục mới.
- Lược đồ không đổi từ `v1.4.0` (`git diff v1.4.0 -- src-tauri/src` chỉ khác `core/update/mod.rs`), nên nhánh dự phòng mở thư mục cũ bằng `Store::open` không nâng lược đồ kho cũ ở bản này.

## Verification

**Commands:**
- `npm run build` rồi `cargo test --test identity_migration_contract --test aiconfig_contract --test config_invariants` -- expected: xanh, AC2–AC13 có ca chạy tới.
- `npx vitest run tests/frontend/shortcutsSearchExchange.test.ts tests/frontend/wdioPairDataBarriers.test.ts tests/frontend/statusBarLibrary.test.ts` -- expected: xanh.
- Đổi `Cargo.toml`/`Cargo.lock` và `tauri.conf.json` là đổi dây chung, nên chạy đủ bộ test một lần bằng tay ở cuối (AGENTS.md).
- `npm run test:e2e` cho `library-root-redirect.e2e.mjs`, chạy ngoài sandbox, sau khi dựng lại `--features wdio` -- expected: app khởi động dưới tên binary `thoixao`, gốc Library e2e được tôn trọng.

**Manual checks (if no CLI):**
- AC15: Ice dựng bản release, cài đè 1.4.0 trên macOS, ghi kết quả hộp thoại keychain vào spec. Phần Windows đã là mục nợ `B7`.

