---
title: 'Story 10.12 — Bấm Cập nhật ngay trong app'
type: 'feature'
ticket: '12'
created: '2026-12-07'
status: done
baseline_revision: '25c1ca419a4c960f6bf43e2a6b6eb41858bc5184'
route: 'full'
route_source: 'auto'
risk: 'high'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context: ['_bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md', '_bmad-output/initiative-auratranslate/change-cap-nhat-trong-app/change-cap-nhat-trong-app.md', '_bmad-output/initiative-auratranslate/ux-auratranslate/mockups/settings.html', '_bmad-output/initiative-auratranslate/ux-auratranslate/DESIGN.md']
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** FR111; AD-74 Rule 1–8; AC1–AC12 của story.

**Problem:** Mục Cập nhật chỉ đọc danh sách release qua `api.github.com` rồi mở trình duyệt; người dùng phải tải tay, kéo vào Applications hay bấm qua trình cài mỗi lần có bản mới.

**Approach:** Thay lượt kiểm của Story 10.7 bằng `tauri-plugin-updater` `=2.12.0` gọi từ Rust qua ba lệnh của ta (kiểm · tải · cài), tiến độ tải qua `Channel`. Webview flush Editor giữa bước tải và bước cài; flush trượt thì không gọi lệnh cài. `release.yml` ký gói cập nhật, sinh `latest.json` và đưa mọi tệp mới vào `SHA256SUMS.txt`.

## Boundaries & Constraints

**Always:** AD-74 Rule 1–8; AD-15 điểm (2); AD-35; AD-12; AD-22; AD-48; NFR12; NFR15 (`tauri-plugin-updater` và chín gói bắc cầu đã ở §Stack). `latest.json` là nguồn duy nhất cho "có bản mới không". `update_check_enabled` và khung mục của Story 12.18 giữ nguyên: lúc nghỉ, mục vẫn có đúng hai nút.

**Decisions (Ice, 2026-12-07):**
- Lượt cài chỉ bị chặn ở bước flush của webview. Đường đóng chạy như lúc thoát app: Windows qua `on_before_exit`, macOS qua `request_restart()` (đi qua `RunEvent::Exit`). `core::store` không đổi. Vế "đóng Tác phẩm thất bại" của AC7 không có ca nào chạm tới vì `Store::close()` không báo lỗi, và điều này được ghi vào Implementation Notes.
- Ice tạo khoá minisign thật (`npx tauri signer generate`, có mật khẩu) và cất hai secret trước pha Rust. Khoá công khai thật vào `tauri.conf.json` ngay từ commit đầu, không có khoá giữ chỗ.

**Never:** Quyền `updater:*` trong `capabilities/`. Gọi kiểm, tải hay cài lúc khởi động, định kỳ, hay trước cú bấm. Công tắc "kiểm lúc khởi động" của mockup. Khoá riêng minisign hay mật khẩu trong git; test dùng khoá thử riêng, chỉ commit khoá công khai, gói mẫu và `.sig`. Đổi đường tải tay, `release-checksums.mjs` ngoài việc nhận thêm tệp, hai luồng mạng kia. Di trú định danh (10.11).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| AC1 | Không bấm | App mở, plugin đã đăng ký, endpoint giả | 0 yêu cầu tới endpoint | — |
| AC2 | Có bản mới | `latest.json` 9.9.9 | `available { latest: "9.9.9" }`; 0 yêu cầu tới URL gói | — |
| AC3 | Đã mới nhất | `latest.json` cùng phiên bản đang chạy | `up_to_date`; không có nút Cập nhật | — |
| AC4 | Cập nhật | Đã thấy bản mới, ô dịch có chữ chưa flush | Tiến độ qua `Channel` → flush → cài → mở lại | — |
| AC5 | Chữ ký hỏng | Thiếu `.sig`, `.sig` của khoá khác, hoặc `latest.json` 404 | Lỗi mang nguyên văn lỗi plugin + liên kết trang phát hành | Lệnh cài không chạy; 0 lượt gọi bộ cài |
| AC6 | Mất mạng giữa lúc tải | Máy chủ giả cắt kết nối giữa thân gói | Như AC5 | 0 lượt gọi bộ cài |
| AC7 | Lưu trượt | Gói đã tải; `flushEditorNow()` trả `failed` | Không gọi lệnh cài; màn báo lỗi | Gói đã tải vẫn giữ để thử lại |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/update/mod.rs` -- lượt kiểm cũ (`check_within`, `Version`, `highest_app_version`, `RELEASES_PATH` theo id repo). Thay toàn bộ; chỉ giữ dựng URL trang phát hành.
- `src-tauri/src/commands/update.rs` -- `UpdateCheckWire`, `run_update_check` (đọc công tắc trước mọi kết nối, giữ), `open_release_page`, vỏ `wire`. Đăng ký ở `lib.rs:1422-1423`.
- `src-tauri/src/lib.rs` -- `app.run` callback :1563 (đường đóng `close_*` khi `RunEvent::Exit`); `close_open_work` :1987; `wire_exit_flush` :2146 nối `CloseRequested` với flush webview, nhưng KHÔNG chạy khi `request_restart()`, nên webview phải tự flush trước lệnh cài.
- `~/.cargo/registry/src/index.crates.io-*/tauri-plugin-updater-2.12.0/src/` -- `Updater::check` :432, `Update::download` :680 (xác minh chữ ký sau khi tải trọn vào `Vec<u8>`), `install` :757, `on_before_exit` :335 (chỉ Windows), `exit(0)` :882; `config.rs` :160 (`pubkey` bắt buộc, http chỉ được ở bản debug); `lib.rs` :222 plugin đọc `plugins.updater`.
- `src/panels/editorPanelState.ts:928` `flushEditorNow()` → `'saved' | 'clean' | 'failed'`; khuôn chặn có sẵn ở `src/modes/libraryImport.ts:522`.
- `src/updateCheckState.ts`, `src/config/update.ts`, `src/SettingsUpdateSection.vue`, `src/i18n/vi.json:91-97,2420-2432` -- mục Cập nhật; `settings.update.lead` và `checksum_hint` nói "không tự tải" nên phải đổi.
- `src-tauri/src/core/i18n/mod.rs:765-777` -- `MessageKey::Update*`.
- Khoá công khai thật của Ice (key id `3356009C2E6A22D1`), giá trị `pubkey` chính là nội dung tệp `~/.tauri/thoixao.key.pub`: `dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDMzNTYwMDlDMkU2QTIyRDEKUldUUkltb3VuQUJXTXprbVZGTVVlcCtKdWgrNCsrR1ZYUjJxVE1vMjl4WXNJWG90eTQrRENxbmsK`. Không đọc, không chép `~/.tauri/thoixao.key`.
- `src-tauri/tauri.conf.json`, `tauri.release.conf.json` (ci.yml không truyền nó, nên `createUpdaterArtifacts` đặt ở đây không đòi khoá ở CI), `capabilities/main.json` (đúng năm quyền, `config_invariants.rs` đã khoá).
- `.github/workflows/release.yml` -- hai `tauri build` :68/:73, upload :125-137, đổi tên `thoixao_` + `release-checksums.mjs` + `gh release create` :184-201. Khoá bởi `config_invariants.rs:857-905`.
- Test chạm tới: `tests/update_check_contract.rs` (viết lại), `webimport_boundary.rs:200,245` (danh sách cho phép `reqwest` có `core/update/`), `ipc_contract.rs:184`, `scripts/check-commands.mjs`, `scripts/check-panel-refs.mjs:309-349`, `tests/frontend/settingsUpdateSection.test.ts`, `e2e/specs/story-12-18-settings.e2e.mjs:66` (đúng 2 nút lúc nghỉ).

## Tasks & Acceptance

**Execution:**

Pha Rust:
- [x] `src-tauri/Cargo.toml`, `Cargo.lock` -- `tauri-plugin-updater = "=2.12.0"`; đối chiếu lock với 10 gói ở §Stack -- AD-74 Binds.
- [x] `src-tauri/tauri.conf.json` -- `plugins.updater`: `pubkey`, endpoint `https://github.com/vannamhh/ThoiXao/releases/latest/download/latest.json`, `windows.installMode: "passive"`. `tauri.release.conf.json` -- `bundle.createUpdaterArtifacts: true` -- AC9–AC11.
- [x] `src-tauri/src/core/update/mod.rs` -- `check`, `download(on_chunk)` và `install(bytes, installer)` quanh `Updater`/`Update`, với seam bộ cài để test đếm lượt gọi; lỗi plugin giữ nguyên văn -- AC2, AC3, AC5, AC6.
- [x] `src-tauri/src/commands/update.rs` -- `update_check` → `available { latest } | up_to_date { current }`; `update_download(on_progress: Channel)`; `update_install`; `update_open_release_page(version: Option<String>)` (không có số thì mở trang release mới nhất). `Update` và byte đã tải sống trong state của Rust. Windows: `on_before_exit` chạy đường đóng của `RunEvent::Exit`; macOS: `install` xong thì `request_restart()` -- AC4, AC7.
- [x] `src-tauri/src/lib.rs` -- đăng ký plugin, ba lệnh, state; endpoint override chỉ có dưới `debug_assertions` + `wdio`, cùng khuôn `THOIXAO_E2E_*` -- AC1.
- [x] `src-tauri/src/core/i18n/mod.rs` -- `UpdateFailed ["detail"]`; bỏ khoá không còn dùng -- AC5.

Pha Webview:
- [x] `src/config/update.ts`, `src/updateCheckState.ts` -- ba lệnh, tiến độ, lỗi; trước `update_install` gọi `flushEditorNow()` rồi `flushChapterPositionNow()`, `failed` thì dừng -- AC4, AC7.
- [x] `src/SettingsUpdateSection.vue`, `src/i18n/vi.json` -- nút Cập nhật chỉ hiện khi có bản mới, thanh tiến độ, lỗi kèm nút mở trang phát hành; đổi `lead`, bỏ `checksum_hint`; bố cục theo `DESIGN.md` -- AC2–AC7.

Pha Tests:
- [x] `src-tauri/tests/fixtures/update/` -- khoá thử tạo bằng `npx tauri signer generate` ở scratchpad. Chỉ commit khoá công khai, một gói mẫu, `.sig` đúng và `.sig` của khoá khác.
- [x] `src-tauri/tests/update_check_contract.rs` -- viết lại trên app giả của `tauri::test` với máy chủ HTTP giả đếm yêu cầu theo đường: AC1–AC3, AC5, AC6; AC7 phía Rust: lệnh cài không có byte đã tải thì 0 lượt gọi bộ cài.
- [x] `src-tauri/tests/config_invariants.rs` -- AC9: 0 quyền `updater:`; endpoint, `installMode`; `pubkey` giải mã được và khác khoá thử của fixture; AC10: `release.yml` ký, đổi tên rồi băm mọi tệp cập nhật trước `gh release create`.
- [x] `tests/frontend/settingsUpdateSection.test.ts` -- AC2–AC7 phía webview; flush `failed` → 0 lượt gọi `update_install`.
- [x] `e2e/specs/` -- AC1: mở app, dùng, không bấm, máy chủ giả nhận 0 yêu cầu; rồi bấm Kiểm tra, nhận đúng 1.
- [x] Sửa theo: `webimport_boundary.rs` (bỏ `core/update/` khỏi danh sách `reqwest` nếu không còn dùng), `ipc_contract.rs`, `check-commands.mjs`, `check-panel-refs.mjs`.
- [x] Đối chứng đỏ: gỡ thật lời gọi flush trước `update_install` (giữ chữ ký), chạy lại vitest đích, đỏ vì lệnh cài chạy khi flush trượt.
- [x] `_bmad-output/initiative-auratranslate/deferred-work.md` -- ca nâng thật giữa hai release đã đăng, `Chủ: Epic 10`; Windows `passive` + UAC nối vào `B7`.

Pha release:
- [x] `.github/workflows/release.yml` -- secret ký vào hai bước build; upload `.app.tar.gz` + `.sig` và `.msi.sig`; đổi tên `thoixao_…`; `scripts/release-latest-json.mjs` (mới) sinh `latest.json` với `darwin-x86_64`, `darwin-aarch64` (cùng tệp universal) và `windows-x86_64`, URL trỏ `releases/download/<tag>/<tên đã đổi>`; mọi tệp vào `release-checksums.mjs` và `gh release create` -- AC10.

**Acceptance Criteria:**
- AC8 (tay, macOS): WHEN bundle ở thư mục người dùng không ghi được và người dùng từ chối quyền quản trị, the system shall báo lỗi và giữ bản cũ chạy.
- AC11–AC12 (hitl): WHEN Ice đẩy tag sau khi 10.11 và story này vào `master`, the system shall ra một release có `latest.json` mà mọi chữ ký xác minh được bằng khoá công khai trong bản dựng, kiểm ngoài app; `git grep` khoá riêng = 0.
- AC4 (tay, macOS): WHEN Ice cập nhật từ một bản dựng release lên một bản thử ký bằng khoá thật, the system shall mở lại ở bản mới với chữ gõ dở còn nguyên; spec ghi Gatekeeper có hỏi lại không.

## Implementation Notes

- Vế "đóng Tác phẩm thất bại" của AC7 không có ca chạm tới: `Store::close()` không báo lỗi (quyết định của Ice). AC7 chỉ canh bước flush ở webview.
- Khoá thử sinh ở scratchpad, nửa riêng đã xoá sau khi ký; fixtures commit: `test-key.pub`, `package.bin`, `package.bin.sig`, `package.bin.other-key.sig`.
- e2e: `wdio.conf.mjs` dựng máy chủ `latest.json` giả (biến `THOIXAO_E2E_UPDATE_ENDPOINT`, đếm ở `/__hits`); tải và cài thật không có e2e vì thay bundle đang chạy.
- `core/update/` không còn gõ `reqwest`: đã bỏ khỏi danh sách cho phép ở `webimport_boundary.rs`.
- Đối chứng đỏ: thay `flushEditorNow()` bằng hằng `'saved'` trong `installUpdate` làm 2 ca vitest đỏ (thứ tự, flush trượt) vì `update_install` được gọi; bỏ biến mật khẩu ký khỏi một bước build làm test `release.yml` đỏ đúng lý do.
- Windows: `Update::install` lỗi sau `on_before_exit` để lại app với kho đã đóng, chưa đo (`B7` trong `deferred-work.md`).

## Plan Change Log

## Review Triage Log

Lượt 1 (quick, 2026-12-07): medium 1 · low 5 · false 6 · maybe-false 0.

- medium · patch — lượt kiểm lỗi (`latest.json` 404, mất mạng) hiện chữ mà không có nút mở trang phát hành; nút chỉ hiện dưới lỗi cài (AC5, AD-74 Rule 7).
- low · patch — `update_download` không đọc công tắc `update_check_enabled`: tắt công tắc sau lượt kiểm thì nút Cập nhật vẫn ra mạng.
- low · reject — `check` chen giữa `download` làm `Slot` ghép byte của bản cũ với `Update` mới: một cửa sổ, webview chặn kiểm khi `phase` khác `idle`; sửa phải thêm canh cho trạng thái không tới được.
- low · defer — Windows: sau khi `install` lỗi sau `on_before_exit`, màn vẫn mời "Thử cài lại" trên app đã đóng kho; nối `→` vào mục `B7` của story này.
- low · patch — tên test `…signed_by_the_bundled_key…` nói khoá đóng gói nhưng dùng khoá thử của fixture.
- false · reject — không test nào xác minh chữ ký bằng khoá công khai thật: cần khoá riêng của Ice, nên đó là việc tay của AC11 sau khi đẩy tag.
- false · reject — test AC1 phía Rust không chạy `lib.rs::run`: spec e2e `story-10-12-update-click-only` chạy wiring thật và xanh.
- low · patch — comment mới trên `tauri-plugin-updater` ở `Cargo.toml` là lý lẽ tiếng Việt không dấu, trái AGENTS.md; chữ "Fase" sai ở `check-panel-refs.mjs`. Trích id AD trong comment không bị cấm (AGENTS.md cấm id story).
- false · reject — quét `updater:` bỏ sót quyền viết kiểu wildcard: `config_invariants.rs` đã khoá `capabilities/main.json` ở đúng năm quyền.
- false · reject — chú thích tin cậy trong `.sig` mang tên tệp gốc: minisign xác minh chữ ký trên byte và trên chính chú thích, không so tên tệp; AC10 trên release thật là việc tay sau khi đẩy tag.
- false · reject — sàn `REGISTERED_COMMAND_FLOOR` nhảy 183 → 196: `assert_population_floor` đỏ khi sàn trôi dưới 80% số thật và đòi nâng đúng `ceil(0.85 × live)`.
- false · reject — kết quả đối chứng đỏ chưa ghi: đã chạy, 2 ca vitest đỏ; ghi vào Implementation Notes.

## Design Notes

- Hai bước tải và cài tách nhau vì tải có thể kéo dài nhiều phút (`.msi` 487 MB): người dùng còn gõ trong lúc tải, nên flush phải chạy ngay trước lúc cài, không chạy trước lúc tải.
- Test không bao giờ gọi `Update::install` thật, vì nó thay bundle đang chạy. Seam bộ cài là một tham số của hàm trong `core::update`; vỏ `wire` truyền `Update::install`.
- Không lượt kiểm nào ra `api.github.com` nữa (AD-74 Rule 8), nên id repo, xử lý 301 và `RateLimited` bị bỏ cùng lượt kiểm cũ.

## Verification

**Commands:**
- `npm run build` rồi `cargo test --test update_check_contract --test config_invariants --test webimport_boundary --test ipc_contract` -- expected: xanh, mỗi ca AC1–AC7, AC9–AC10 chạy tới.
- `npx vitest run tests/frontend/settingsUpdateSection.test.ts` -- expected: xanh.
- Đổi `Cargo.toml`/`Cargo.lock`, `tauri.conf.json` và đăng ký lệnh ở `lib.rs` là đổi dây chung: chạy đủ bộ test một lần bằng tay ở cuối.
- Dựng lại `--features wdio`, rồi chạy spec e2e mới và `story-12-18-settings.e2e.mjs` ngoài sandbox -- expected: xanh.

**Manual checks (if no CLI):**
- AC4, AC8, AC11, AC12 do Ice làm; sau khi đẩy tag, tải `latest.json` và xác minh từng `.sig` bằng khoá công khai, ngoài app.
