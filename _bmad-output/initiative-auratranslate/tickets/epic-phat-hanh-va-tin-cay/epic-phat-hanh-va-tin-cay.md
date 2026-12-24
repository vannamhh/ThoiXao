---
type: epic
title: "Phát hành & tin cậy — vượt rào cản không ký số"
parent: initiative-auratranslate
covers: [FR105, FR106, FR107, FR108, FR109, FR110, FR111, FR112]
after: []
assignee: ""
risk: low
status: done
---

# Phát hành & tin cậy — vượt rào cản không ký số

## Description

Một người dịch phổ thông tải bản cài từ GitHub Releases, đối chiếu checksum SHA-256, đi theo **hướng dẫn cài đặt có ảnh chụp màn hình** xử lý tường minh Gatekeeper trên macOS và SmartScreen trên Windows, và cài được — dù bản phát hành **không ký, không notarize**. Trong ứng dụng, màn hình Attribution liệt kê mọi nguồn từ điển kèm giấy phép, **dựng từ các file dữ liệu có mặt**. Cơ chế cập nhật **chỉ kiểm tra và thông báo**. 🔵 2026-12-07: người dùng kiểm, tải và cài bản mới trong app theo cú bấm (FR111 mới, AD-74); người dùng bản AuraTranslate cũ nâng lên bản ThoiXao giữ nguyên dữ liệu (AD-73).

## Outcome

Một người dịch phổ thông tải bản cài từ GitHub Releases, kiểm checksum, làm theo hướng dẫn có ảnh để vượt Gatekeeper và SmartScreen, và cài được dù bản phát hành không ký số.

## Requirements

- FR105: Phát hành bản cài cho **macOS và Windows** qua **GitHub Releases**.
- FR106: Công bố **checksum SHA-256** cho mọi artifact phát hành.
- FR107: **Build công khai qua GitHub Actions**, để bất kỳ ai cũng kiểm chứng được binary khớp với mã nguồn.
- FR108: **Hướng dẫn cài đặt có ảnh chụp màn hình** cho cả hai hệ điều hành, xử lý tường minh Gatekeeper trên macOS và SmartScreen trên Windows.
- FR109: **Màn hình Attribution trong ứng dụng:** liệt kê mọi nguồn từ điển, giấy phép tương ứng và ghi công đầy đủ.
- FR110: Kèm văn bản giấy phép **GPL v3** và toàn bộ giấy phép của các bộ dữ liệu trong bản phát hành.
- FR111: Ở Cài đặt → Cập nhật, người dùng **kiểm tra, tải và cài** phiên bản mới ngay trong ứng dụng, mỗi bước theo một cú bấm; không kiểm lúc khởi động hay định kỳ, không tải trước; chỉ cài gói có chữ ký khớp khoá của dự án; lưu chữ đang gõ trước khi cài; lỗi kèm liên kết trang phát hành. 🔵 2026-12-07: trước ngày này FR111 ghi "chỉ kiểm tra và thông báo… Không tự động tải, không tự động cài" (correct-course `change-cap-nhat-trong-app`, Ice ký).
- FR112: **Chính sách gỡ bỏ dữ liệu:** quy trình gỡ một lớp nguồn khỏi bản phát hành kế tiếp **mà không ảnh hưởng chức năng** — bảo đảm bởi FR36.

## Done when

1. Bản cài macOS và Windows dựng công khai qua GitHub Actions và phát hành trên GitHub Releases kèm checksum SHA-256.
2. Hướng dẫn cài đặt có ảnh chụp màn hình xử lý tường minh Gatekeeper và SmartScreen.
3. Màn hình Attribution dựng từ các file dữ liệu có mặt: gỡ một nguồn bằng xoá một file thì ghi công biến mất, không đổi mã.
4. Cập nhật chỉ kiểm tra và thông báo, không tự tải, không tự cài. 🔵 2026-12-07: thay bằng — người dùng bấm Kiểm tra rồi Cập nhật, ứng dụng cài gói có chữ ký và mở lại ở bản mới, không bấm thì không ra mạng (Story 10.12).
5. Các ngưỡng NFR1, NFR3, NFR4, NFR5, NFR19 được đo lại ở nghiệm thu cuối (Story 10.9) và Q4 đóng.
6. Người dùng đang cài 1.4.0 nâng lên bản mang định danh `com.ztavi.thoixao` thấy nguyên Library, Glossary và khoá AI (Story 10.11, AD-73). *(Thêm 2026-12-07.)*

## Boundaries

Phát hành, giấy phép, Attribution và nghiệm thu cuối. Không thêm năng lực dịch.

## References

- parent — _bmad-output/initiative-auratranslate/prd-auratranslate/prd-auratranslate.md, functional requirements FR105, FR106, FR107, FR108, FR109, FR110, FR111, FR112
- spec — _bmad-output/initiative-auratranslate/spec-auratranslate/spec-auratranslate.md
- constraint — _bmad-output/initiative-auratranslate/architecture-auratranslate/architecture-auratranslate.md, các AD nêu trong tiêu chí của story

## Notes

- Decision: Story 6.18 (đo lại NFR3, NFR4, NFR5 trên thư viện 5.000 Chương) gộp vào Story 10.9 ngày 2026-09-15 qua `correct-course`; Story 10.9 giữ AC đó.
- Source conflict: epics.md nêu một nghĩa vụ ngoài mã nguồn không mang số FR — thông báo cho tác giả Đặng Thế Kiệt khi công cụ hoàn thành (điều kiện của phép sử dụng) — nhưng không story nào của epic trích nó.
- Decision: 2026-12-07, Ice — AD-73 (đổi định danh ThoiXao) và AD-74 (cập nhật trong app) thành Story 10.11 và 10.12 của epic này, không mở epic mới: FR111 đã thuộc epic, và 10.12 thay phần mã của 10.7. Hai story ra trong cùng một bản phát hành để người dùng cũ chỉ tải tay một lần.
- Decision: 2026-12-07, Ice — không mở Sally trước khi cắt 10.12; mockup mục Cập nhật lệch FR111 mới, người dựng giữ khung của 12.18 (Notes của 10.12).
- Decision: 2026-12-07, Ice — ca nâng thật từ bản có nút lên bản kế tiếp là mục nợ `Chủ: Epic 10`, kiểm ở lần phát hành sau; epic chưa đóng trước lượt đó.
- Waits on Epic 12 because: 10.6 chụp và 10.9 đo giao diện cuối (12.22); 10.7 điền nội dung vào khung mục Cập nhật mà 12.18 dựng (correct-course `change-hoan-thien-giao-dien-theo-mockup`, đề xuất 7, 2026-10-13).
- Decision: 2026-12-24, Ice — xác nhận đã dùng thật trong app, ký done các story còn ở built (10.1–10.5, 10.8, 10.10–10.12) và đóng epic theo phán quyết accepted-with-open-items.
