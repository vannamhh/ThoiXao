---
title: 'Sửa lỗi ranh giới giữa các story của Epic 10'
type: bugfix
ticket: '10'
created: '2026-12-04'
status: done
baseline_revision: '73c2274393c872a78d12802a437aa859e9758156'
route: full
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

**Problem:** Văn bản đi kèm bản phát hành có thể lệch khỏi dữ liệu thật trong khi mọi cổng vẫn xanh. Có bốn chỗ, là các phát hiện R1, R2, R3, A2 của `epic-phat-hanh-va-tin-cay-retrospective.md`. R1: `NOTICE.txt` kê tay các tệp `.db` "shipped in dict/". R2: `--sizes` của `release-checksums.mjs` là tuỳ chọn, nên bỏ nó ở `release.yml` thì ghi chú phát hành mất mục NFR6 mà không lỗi. R3: chưa gì canh việc mọi asset của `gh release create` đều có checksum. A2: `scripts/test-story.mjs` còn dùng `new URL(…).pathname`.

**Approach:** Thêm một cổng so khớp cho mỗi phát hiện, đặt ở chỗ đã chạy trong pre-push: `check:dict-manifest` cho R1, `config_invariants.rs` cùng `release-checksums.mjs` cho R2 và R3. A2 đổi sang `fileURLToPath`. Mỗi guard có đối chứng gỡ thật.

## Boundaries & Constraints

**Always:** Lỗi của cổng nêu đích danh tệp hoặc asset bị lệch. Việc không đọc được `NOTICE.txt` là lỗi hạ tầng, không phải một phép kiểm đỏ. Mỗi guard có một lượt đối chứng gỡ thật, đúng theo AGENTS.md.

**Decisions (Ice, 2026-12-04):** R1 dùng cổng so khớp, không sinh `NOTICE.txt` từ manifest. Cổng chỉ so danh sách tệp "shipped in dict/", không đòi `NOTICE.txt` nêu tên lớp `[[removed]]`.

**Never:** không thêm cổng mới, nên không đụng ba danh sách cổng. Không đụng R4–R10 hay A1/A3 (đã hoãn hoặc chờ Ice quyết). Không tải hay đọc tệp `.db`, vì cổng phải xanh trên CI không có từ điển. Không thêm phụ thuộc npm.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| R1 khớp | danh sách trong `NOTICE.txt` = `dict-core.db` ∪ `dict-<name>.db` của mọi `[[detachable]]` | `check:dict-manifest` xanh | — |
| R1 thừa | lớp đã chuyển sang `[[removed]]` mà `NOTICE.txt` vẫn kê | đỏ, nêu tên tệp thừa | exit 1 |
| R1 thiếu | thêm `[[detachable]]` mới mà `NOTICE.txt` chưa kê | đỏ, nêu tên tệp thiếu | exit 1 |
| R1 mất neo | câu "shipped in dict/ (…)" không còn trong `NOTICE.txt` | đỏ: không tìm thấy danh sách | exit 1 |
| R2 thiếu cờ | `release-checksums.mjs` chạy không có `--sizes` | exit 1 kèm usage, không ghi tệp | thông báo lỗi |
| R2 workflow | `release.yml` bỏ `--sizes` của macOS hoặc Windows | `config_invariants` đỏ, nêu OS bị thiếu | — |
| R3 | `gh release create` đính một asset không có trong lệnh checksum | `config_invariants` đỏ, nêu asset | — |

</frozen-after-approval>

## Code Map

- `NOTICE.txt:12-13` -- câu "The dictionary files shipped in dict/ (…)", danh sách cần so khớp; hiện có năm tệp, khớp manifest.
- `dict-manifest.toml` -- `[base]`, bốn `[[detachable]]`, chưa có `[[removed]]`. Tên tệp là `dict-<name>.db` (`build::output_file_name`).
- `scripts/check-dict-manifest.mjs` -- cổng đã chạy trong pre-push và CI; đã có `tables` (`base`/`detachable`/`removed`) từ `parseStrictToml`. Gắn kiểm R1 sau khối url/sha (~dòng 195). Mẫu `fail()`/`pass()`.
- `scripts/lib/detachable-all.mjs` -- chỗ đặt hàm thuần mới (đọc danh sách trong NOTICE, so tập); mẫu `{ codes, problems }`.
- `tests/frontend/detachableAll.test.ts` -- thêm ca cho hàm mới, kể cả một ca đọc `NOTICE.txt` thật.
- `DATA-REMOVAL.md:11,22` -- bước 3 sửa tay NOTICE; ghi thêm rằng `check:dict-manifest` đỏ khi bỏ sót bước này. Ca `data_removal_guide_keeps_…` (`config_invariants.rs:3376`) chỉ kiểm chuỗi có mặt, không sửa nó.
- `scripts/release-checksums.mjs:13-31,112-125` -- `parseArgs` và `writeReleaseChecksums`; `sizes.length > 0 ? checkSizes : []` là seam của R2. `releaseBody(…, sizes = [])` giữ nguyên.
- `tests/frontend/releaseChecksums.test.ts:30-90` -- các ca cũ gọi không có `--sizes`, phải truyền đủ hai báo cáo (helper `sizes()` ở dòng 96).
- `.github/workflows/release.yml:194-195` -- lệnh checksum và `gh release create`. Không sửa, chỉ đọc trong test.
- `src-tauri/tests/config_invariants.rs:3017-3193` -- `release_workflow_text`, `release_job_lines`, `code_lines` (dòng 617); mẫu ca `publish_computes_checksums_…`. Thêm hai ca mới cạnh đó.
- `scripts/test-story.mjs:71` -- `ROOT` lấy từ `.pathname`; ngoài nó, không còn chỗ nào khác trong `scripts/` (git grep chỉ ra dòng này).

## Tasks & Acceptance

**Execution:**
- [x] `scripts/lib/detachable-all.mjs` -- thêm `readNoticeShippedFiles(text)` trả về `{ files, problems }` (neo vào câu "shipped in dict/ (", tách các `dict-*.db`) và `checkNoticeFiles({ noticeFiles, detachable })` trả về problems (thiếu/thừa so với `dict-core.db` ∪ `dict-<name>.db`) -- hàm thuần để test và đối chứng được.
- [x] `scripts/check-dict-manifest.mjs` -- đọc `NOTICE.txt` ở repo root (đọc lỗi thì in thông báo lỗi hạ tầng rồi exit 1), gọi hai hàm trên, mỗi problem là một `fail` -- R1.
- [x] `tests/frontend/detachableAll.test.ts` -- ca khớp, thừa (lớp đã `[[removed]]`), thiếu, mất neo, và ca đọc `NOTICE.txt` + `dict-manifest.toml` thật ra khớp -- R1.
- [x] `DATA-REMOVAL.md` -- bước 3 ghi rằng `npm run check:dict-manifest` đỏ khi `NOTICE.txt` lệch.
- [x] `scripts/release-checksums.mjs` -- `parseArgs` đòi ít nhất một `--sizes` (USAGE bỏ ngoặc vuông); `writeReleaseChecksums` luôn gọi `checkSizes` -- R2, phía script.
- [x] `tests/frontend/releaseChecksums.test.ts` -- các ca cũ truyền đủ hai báo cáo; thêm ca thiếu `--sizes` ⇒ exit 1, có usage, không ghi tệp.
- [x] `src-tauri/tests/config_invariants.rs` -- ca R2: lệnh `release-checksums.mjs` trong job `publish` mang `--sizes size-reports/nfr6-sizes-macOS/sizes.json` và `--sizes size-reports/nfr6-sizes-Windows/sizes.json`. Ca R3: tập asset vị trí của `gh release create` = tập tệp vị trí của lệnh checksum ∪ {`"$RUNNER_TEMP/release/SHA256SUMS.txt"`}. Gặp cờ chưa biết thì panic, không đoán.
- [x] `scripts/test-story.mjs` -- `ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')` -- A2.

**Acceptance Criteria:**
- Given cây hiện tại, when chạy `npm run check:dict-manifest`, then nó xanh và có một dòng OK cho phép so khớp NOTICE.
- Given đối chứng R1 (xoá thật `dict-dao-duy-anh.db` khỏi câu trong `NOTICE.txt`), when chạy `npm run check:dict-manifest`, then nó đỏ và nêu `dict-dao-duy-anh.db`; khôi phục thì xanh.
- Given đối chứng R2 (xoá thật cặp `--sizes … Windows …` khỏi `release.yml`), when chạy `cargo test --test config_invariants`, then ca R2 đỏ và nêu Windows; xoá nhánh bắt buộc trong `parseArgs` thì ca vitest thiếu `--sizes` đỏ.
- Given đối chứng R3 (thêm `"$RUNNER_TEMP/release/release-body.md"` vào `gh release create`), when chạy `cargo test --test config_invariants`, then ca R3 đỏ và nêu asset đó, còn `publish_computes_checksums_…` vẫn xanh. Vì vậy ca R3 mới là guard duy nhất bắt được lỗi này.
- Given `scripts/test-story.mjs`, when grep `pathname`, then không còn dòng nào lấy `.pathname` từ `import.meta.url`, và `npm run test:story 10.10 -- --list` vẫn chạy.

## Implementation Notes

- Cổng R1 so khớp danh sách "shipped in dict/" của `NOTICE.txt` với manifest trong `check:dict-manifest`, không sinh tệp (Ice chọn). Không đòi ghi tên lớp `[[removed]]`.
- Ca R3 kiểm cả hai chiều: asset đính kèm mà không có checksum, và tệp có checksum mà không đính kèm. Plan chỉ đòi chiều thứ nhất.
- Cả bốn đối chứng gỡ thật đều đỏ đúng ca rồi khôi phục. R1: bỏ `dict-dao-duy-anh.db` khỏi NOTICE thì cổng FAIL, nêu tệp đó. R2 workflow: bỏ cặp `--sizes` Windows thì ca R2 đỏ, nêu Windows. R2 script: bỏ nhánh `sizes.length === 0` thì chỉ ca vitest thiếu `--sizes` đỏ. R3: thêm `release-body.md` vào `gh release create` thì chỉ ca R3 đỏ, còn `publish_computes_checksums_…` vẫn xanh. R1 và R3 được chạy lại ở phiên chính, cho cùng kết quả.
- `rustfmt` dàn lại ba dòng của test mới (bản agent đầu vượt độ rộng dòng, nên `check:fmt` sẽ đỏ).
- Toàn bộ target `config_invariants` (54 ca) chạy và qua, cùng vitest hai tệp (31 ca), `vue-tsc` hai project và `check:dict-manifest`. Chưa chạy full suite, vì thay đổi không chạm dây dùng chung.

## Plan Change Log

## Review Triage Log

- Lượt 1 (quick): high 0 · medium 0 · low 1 · false 0 · bị loại 2.
- low, loại — `publish_checksum_command_passes_a_size_report_for_every_os` dùng so khớp chuỗi con, nên một đường dẫn như `sizes.json.bak` vẫn qua. Có thật nhưng khó gặp: lỗi thường gặp là xoá cặp cờ hoặc đổi thư mục, và test bắt được cả hai.
- low, patch — nhánh "có câu neo nhưng không kê `dict-*.db` nào" của `readNoticeShippedFiles` chưa có ca test. Đã thêm ca, vitest 31/31.
- loại — "plan chưa tick, Implementation Notes trống": nói về tệp plan, không chỉ ra lỗi nào trong mã. Đã ghi bù ở trên.

## Design Notes

- Hàm R1 đặt trong `detachable-all.mjs` chứ không viết thẳng vào cổng, vì cổng không có self-check (`scripts/AGENTS.md`); vitest trên hàm thuần là nơi chứng minh nó đỏ được. Ca đọc tệp thật chứng minh lời gọi thật đi qua cùng hàm đó.
- R2 canh ở hai lớp. Script bắt buộc `--sizes`, nên lượt phát hành thật hỏng to thay vì im lặng. Test `release.yml` bắt lỗi ngay ở pre-push, trước khi có tag.
- Tách token của R3: các đối số trong `release.yml` không chứa khoảng trắng bên trong dấu nháy, nên tách theo khoảng trắng là đủ. Cờ mang giá trị kê cố định (`--title`, `--notes-file`, `--notes`, `--sizes`, `--out-dir`); đối số vị trí đầu tiên sau `create` là tag.

## Verification

**Commands:**
- `npm run check:dict-manifest` -- expected: exit 0, có dòng OK cho phép so khớp NOTICE.
- `npx vitest run tests/frontend/detachableAll.test.ts tests/frontend/releaseChecksums.test.ts` -- expected: mọi ca qua, exit 0, không có dòng Errors.
- `npm run build && (cd src-tauri && cargo test --test config_invariants)` -- expected: hai ca R2/R3 mới chạy và qua (đếm tên ca trong output).
- `npm run test:story 10.10 -- --list` -- expected: script chạy, không lỗi đường dẫn.
- Bốn lượt đối chứng ở Acceptance Criteria: mỗi lượt gỡ thật, chạy đúng target, ghi lý do đỏ, khôi phục rồi `touch` tệp đã khôi phục trước lượt dựng kế.
