---
title: 'CI Windows chạy test Rust không bị Defender quét tệp tạm'
type: chore
ticket: '10'
created: '2026-12-08'
status: done
baseline_revision: '47e3962ad483729f6d79127ee8631c0774e719be'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/inbox/test-cham-so-do-2026-12-08.md, .github/workflows/ci.yml]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06

**Problem:** Pha chạy `cargo test` trên `windows-2025` mất 18,3 phút trong tiến trình so với 3,7 phút trên macOS; các target tạo fixture SQLite chậm gấp 64–70 lần, dấu hiệu của I/O bị quét thời gian thực.

**Approach:** Trong job `check`, thêm hai bước chỉ chạy khi `runner.os == 'Windows'`, đặt ngay sau `actions/checkout`: một bước in trạng thái Defender và danh sách loại trừ hiện có (REQ-01), một bước `Add-MpPreference -ExclusionPath` cho `$env:TEMP`, `$env:RUNNER_TEMP` và `$env:GITHUB_WORKSPACE` (REQ-02). Đo bằng hai lượt CI trên cùng nhánh: lượt đối chứng chỉ có bước REQ-01, lượt sau có thêm REQ-02; giảm dưới một phần tư thì gỡ bước REQ-02 (REQ-04).

**Decisions (Ice, 2026-12-08):** Defender đã tắt sẵn nên chỉ chạy lượt đối chứng; REQ-06 ghi một lượt kèm lý do không có lượt B, REQ-05 đứng trên việc diff không chạm mã Rust hay tệp test. Ice ký nhận.

</frozen-after-approval>

## Implementation Notes

Oneshot: thay đổi mã khoảng 15 dòng trong một tệp (`ci.yml`); phần nặng là lượt CI để đo.

- Bước REQ-01 bọc `try/catch` và in lỗi thành văn bản: ảnh runner không có dịch vụ Defender thì job không được đỏ, nhưng cũng không được im.
- Các bước Windows-only của nightly, lệnh `cargo test`, job macOS và ba danh sách cổng không đổi.
- REQ-01, lượt đối chứng A (run `48077497159`, commit `3ace3c9bb397df34363e67f10707ba82d00a6fac`): `RealTimeProtectionEnabled`, `OnAccessProtectionEnabled`, `IoavProtectionEnabled` đều `False`, `ExclusionPath: C:\; D:\`. Ảnh `windows-2025` đã tắt quét thời gian thực và loại trừ cả hai ổ, nên `TEMP` (`C:\Users\RUNNER~1\AppData\Local\Temp`), `RUNNER_TEMP` (`D:\a\_temp`) và workspace (`D:\a\ThoiXao\ThoiXao`) vốn không bị quét.
- REQ-04: bước REQ-02 không được thêm vì loại trừ thêm các đường đã nằm trong `C:\`/`D:\` không đổi được gì. Lượt B không chạy (theo ghi chú của story: Defender đã tắt ⇒ đi thẳng REQ-04, "không đổi"). Bước REQ-01 ở lại vì REQ-01 đòi nó: 5,3 s (`14:06:32` → `14:06:37`, chủ yếu là `Get-MpComputerStatus`), chạy cả ở lượt chỉ đổi tài liệu. Nó chỉ in, không cảnh báo: ảnh runner bật lại Defender thì job vẫn xanh, phải mở log bước mới thấy.
- REQ-06, Windows, cộng `finished in` của mọi cặp `Running`/`test result`: lượt A 1.234 s (122 target, 3.336 passed / 34 ignored / 0 failed), `dict_sources` 272,1 s, `quick_lookup` 38,6 s, `tm_contract` 92,8 s; bước `cargo test` 28 ph. Cùng script trên run `47755673532` (commit `5f894676`, trước Story 11-9) ra 1.113 s, tệp evidence ghi 18,3 ph (khoảng 1.098 s); chỉ `dict_sources` 281,8 s khớp đúng. Không có lượt có loại trừ để so (xem Review Triage Log).
- REQ-05: lệnh `cargo test` không đổi; 0 failed. Không có lượt Windows nào cùng commit mà thiếu bước REQ-01 để so số ca: `master` từ `47e3962a` chưa từng lên CI. Diff không chạm mã Rust hay tệp test. REQ-03: log macOS của lượt A không có dòng `Defender` nào.
- ⚠️ `tm_contract` Windows 82,3 s (run `47755673532`) → 92,8 s (lượt A), dù guard `store_contract` xanh trên Windows. Hai số khác commit (17 commit, `tm_contract.rs` đổi 145 dòng) và mỗi số một lượt, nên chưa kết luận được cờ MEMSTATUS có giúp Windows hay không. Nửa Windows chậm vẫn chưa rõ nguyên nhân ⇒ mục nợ `Chủ: Ice` trong `deferred-work.md`.

## Verification

**Commands:**
- `npm run check:gates` -- xanh (ci.yml vẫn khớp hai danh sách kia).
- Nhánh `11-10-defender`, commit chỉ có bước REQ-01, push -- lượt đối chứng A (run `48077497159`); log Windows có dòng trạng thái (REQ-01). Đã chạy, xanh.
- `gh run view --job <windows job id> --log` rồi cộng `finished in` của mọi cặp `Running`/`test result`; ghi tổng, `dict_sources`, `quick_lookup`, passed/ignored/failed (REQ-05, REQ-06). Đã chạy cho lượt A.
- Lượt B (thêm bước REQ-02) không chạy: lượt A cho thấy Defender đã tắt và `C:\`/`D:\` đã loại trừ (REQ-04, "không đổi").
- Log macOS của lượt A không có dòng `Defender` nào (REQ-03). Đã kiểm.

## Review Triage Log

- medium, Ice đã ký nhận: REQ-06 đòi số đo cả lượt có loại trừ; ghi chú story chỉ cho đi thẳng REQ-04, không nói REQ-06 còn một nửa. Lượt B không chạy.
- medium, Ice đã ký nhận: REQ-05 đòi so số ca hai lượt; không có lượt Windows cùng commit để so (`master` từ `47e3962a` chưa lên CI).
- medium, patch: kết luận "cờ MEMSTATUS không giúp Windows" so hai commit khác nhau; plan và mục nợ nay ghi là chưa đo cùng commit.
- low, patch: "khớp tệp evidence" sai về tổng (1.113 s so với 18,3 ph ≈ 1.098 s); nay ghi chỉ `dict_sources` khớp.
- low, patch: bước REQ-01 mất 5,3 s chứ không phải 1 s, và chạy cả lượt chỉ đổi tài liệu; số đã sửa.
- low, patch: "cho thấy ngay nếu Defender bật lại" phóng đại vì bước chỉ in; bỏ câu đó, ghi rõ job vẫn xanh.
- low, patch: mục nợ nêu "macOS khoảng 2 phút" không có nguồn trong plan (script chưa kiểm trên log macOS); bỏ số đó.
- low, patch: Verification và ghi chú vị trí bước còn tả lượt B; nay khớp việc đã làm.
