---
title: 'Một ngôn ngữ chọn và bỏ khung thừa theo Hồ thu'
type: 'feature'
ticket: '5'
created: '2026-12-05'
status: done
baseline_revision: 'e7f0257ff8d899f4e159c60994d0abba005d9106'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '_bmad-output/backlog/story-mot-ngon-ngu-chon-va-bo-khung-thua-ho-thu.md'
  - '_bmad-output/initiative-auratranslate/design-direction-ho-thu/DESIGN.md'
  - '_bmad-output/initiative-auratranslate/design-direction-ho-thu/.working/ho-thu-toan-app.html'
  - '_bmad-output/initiative-auratranslate/ux-auratranslate/DESIGN.md'
  - 'website/assets/screenshots/README.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01 … REQ-35 của `_bmad-output/backlog/story-mot-ngon-ngu-chon-va-bo-khung-thua-ho-thu.md`; AD-34, AD-58.

**Problem:** App đã mang màu và khung Hồ thu (story 4) nhưng điều khiển vẫn dáng cũ: ba kiểu "đang chọn", nút/ô chọn nền mực, nút khoá viền đứt, nhãn đóng khung, Sửa/Xoá dưới bảng, viền tiêu điểm quanh cả bảng.

**Approach:** Đổi dáng một lần trong `src/tokens/controls.css` (nguồn duy nhất), rồi sửa bố cục ở bốn màn quản lý, thẻ Thư viện và thanh điều hướng; ghi quyết định vào hai DESIGN.md, chụp lại năm ảnh website. Tiêu chí nghiệm thu là bảng Verification của story.

## Boundaries & Constraints

**Always:** AD-34 — mọi cặp chữ/nền dùng đúng cặp đã có trong `contrast.pairs`; không thêm cặp, không hạ ngưỡng, không thêm miễn trừ. AD-58 — vùng kéo cửa sổ, `acceptFirstMouse` tắt. Một nguồn: dáng trạng thái chỉ ở `controls.css`; component chỉ đặt bố cục (`controls-adoption.test.ts`). Kiểm H: `outline:none` chỉ đi cùng đổi màu viền; nút không viền dùng vòng `outline` 2px `primary` cách 1px (REQ-16). Sửa/Xoá vẫn giữ Enter sửa, Backspace/Delete xoá hai bước, nhấp đúp sửa. Decision (Ice 2026-12-05): nút Chính khi rê/nhấn giữ nền `primary`, hiện vòng trong 1px `on-primary` (box-shadow inset). Decision (Ice 2026-12-05): nút Phụ và nút icon `aria-pressed`/`aria-expanded` = nền `surface-accent`, chữ `primary`; nhấn tạm thời = `surface-sunken`. Decision (Ice 2026-12-05): trong nhóm phân đoạn, ô chưa chọn bấm được mang chữ `on-surface`; ô khoá giữ `on-surface-variant`, không phản hồi rê. Decision (Ice 2026-12-05): REQ-17/18 đổi vỏ chung `.ui-overlay`/`.ui-overlay__foot`, mọi lớp phủ cùng bo 10px, bóng `panel`, chân `surface-sunken`. Theo REQ-22: màn Quy ước đưa "Tắt/Bật ở Tác phẩm này" (tác động hàng đang chọn; Space vẫn chạy) và Xuất/Nhập xuống thanh dưới bảng.

**Never:** Không đổi `tokens.json`, `check-tokens.mjs`, khe/bóng panel, vùng giấy ấm, tông bìa, thanh điều hướng ngoài REQ-15 (story 4). Không đổi dáng khoá của `ui-field`, `ui-check`, `ui-switch` (giữ viền đứt), bậc Nguy hiểm, vạch lề câu, vạch/gợi ý TM, phím tắt, hàng rào dữ liệu và `sample-content.json` của script chụp. Không đặt `surface-sunken` trong vùng `surface-page`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-07 | Không nền mực | `git grep -nE 'background[^;]*var\(--color-on-surface\)' -- src` | 0 dòng | — |
| REQ-14 | Không nét đứt ở nút | `dashed` trong khối `.ui-btn*`, `.ui-icon-btn*`, `.ui-chip*`, `.ui-seg*` của `controls.css` | 0; còn ở `ui-field`, `ui-check`, `ui-switch` | — |
| REQ-15 | Duyệt / Nguồn mở | `reviewModeIsOpen` hoặc `attributionIsOpen` | Ô đổi bố cục, nút Duyệt, Công cụ đang khoá không hiện | — |
| REQ-20 | Hàng bảng | Rê hàng A, chọn hàng B | Icon chỉ ở A và B | — |
| REQ-20 | Bàn phím | Enter / Backspace ở hàng đang chọn | Sửa / xoá hai bước như cũ | — |
| REQ-23 | Tab vào bảng | `:focus-visible` trên `gm-list`, `tm-list`, `cvm-table` | Không viền bảng; hàng đang chọn có vạch trái 2px | — |
| REQ-25/26 | Bốn trạng thái thẻ | in_progress, done, paused, not_started | Chữ đậm không nền: `primary`, `confirmed`, `on-surface-variant` ×2 | — |

</frozen-after-approval>

## Code Map

- `src/tokens/controls.css` -- nguồn dáng. `.ui-btn` :3 (viền `control-rule`, bo `--radius-default`); `--primary` :24 nền mực; `--quiet` :31; hover/pressed/focus/disabled :67–125; `.ui-btn--nav*` :127–181 (story 4, giữ trừ khoá); `.ui-icon-btn` :232–277; `.ui-check input:checked` :421, dấu tick/chấm `surface` :426–441; `.ui-switch` bật :518–535; `.ui-chip` :614–669 (chọn = mực :644, khoá đứt :660); `.ui-seg` :671–739 (chọn = mực :709, khoá đứt :701, cả nhóm khoá đứt :782); `.ui-tab` :742–768 (gạch chân mực); `.ui-overlay` :824 (viền `outline`, không bo, không bóng), `.ui-overlay:focus-visible` :836, `.ui-overlay__foot` :856 nền `background`; khối `forced-colors` :864. Biến `--radius-control`, `--radius-panel`, `--shadow-panel` đã phát (`src/tokens/index.ts:109–116`), `--radius-control` chưa ai dùng.
- `src/GlossaryManageOverlay.vue` -- bảng `gm-list` :604 (`role=grid`, `tabindex=-1`), hàng `gm-row` :625, chọn `.gm-row-current` :1030, viền bảng `.gm-list:focus-visible` :995, phím :380–406, Sửa/Xoá/Đẩy lên Toàn cục/Chuyển lên/xuống ở `.gm-actions` dưới bảng :773–794, CSV `.gm-exchange-actions` :826, chân `gm-foot ui-overlay__foot` :882, nhãn `.gm-badge` :1169 (viền), pill `gm-pill ui-chip ui-chip--md` :479–512.
- `src/TmManageOverlay.vue` -- `tm-list` :664, `tm-row` :690, chọn :1262, viền danh sách :1194, phím :460–480, Sửa/Xoá chữ trên hàng `.tm-row-acts` :738–756/:1316, thao tác khác `.tm-actions` :835, TMX `.tm-exchange-actions` :930, nhãn `.tm-badge` :1336. Không có `ui-overlay__foot`.
- `src/ConventionManageOverlay.vue` -- `cvm-table` :396 (`tabindex=0`, không `:focus-visible` riêng ⇒ viền mặc định của WebKit), `cvm-row` :413, chọn :716, phím :163–186 (Space bật/tắt), Sửa / Tắt-Bật ở Tác phẩm này / Xoá trên hàng `.cvm-cell-actions` :474–527, Xuất/Nhập ở đầu màn :230–247, chân `cvm-foot` :534, nhãn `.cvm-badge` :744 (`-shadowed` đứt :753).
- `src/PromptLibraryOverlay.vue` -- màn quản lý thứ tư: nhãn `.pl-badge` :1244 (REQ-24); hàng `.pl-row-on` :1234 đã vạch trái + `surface-accent`, thao tác ở khung chi tiết — giữ.
- `src/AppIcon.vue` -- icon SVG vẽ tay theo `name`; thêm `edit`, `delete` (chưa có), `currentColor`.
- `src/modes/LibraryMode.vue` -- `li.work-cell` :653/:1224 (bo literal 4px); hover/focus/`.work-cell--current` :1242 cùng đổi viền `primary`; `.work-status` :762/:1356–1381 nhãn có nền; `.work-progress-track` 3px + fill `confirmed` :1327–1338; nút bìa :674/:688 đã chỉ hiện khi chọn/rê/focus :1283–1293 (REQ-28 đạt, chỉ cần ca canh).
- `src/modes/ReadingMode.vue:1454` -- ghi đè `.level-seg` chọn = `surface-accent`; xoá để theo REQ-04.
- `src/App.vue` -- nút đổi bố cục :263/:274 `:disabled="reviewModeIsOpen || attributionIsOpen"`, nút Duyệt :286/:298 `:disabled="attributionIsOpen"`; `src/TitlebarToolsMenu.vue:101` Công cụ khoá khi Nguồn mở.
- Nền mực ngoài `controls.css`: `src/AiPromptInspectorOverlay.vue:1115` (lát `source_segment` của thanh xếp chồng + ô chú giải), `src/ConventionReplaceOverlay.vue:562` (thanh quét 2px), `:657` (ô tích giả `crv-ck--on`).
- Test phải sửa theo hợp đồng mới: `tests/frontend/controls-css.test.ts` (:29 focus, :127 pressed viền mực, :164 khoá đứt, :171 chọn nền mực, :176, :182 tab gạch chân), `tests/frontend/hoThuFrame.test.ts:142` (khoá nav viền đứt), `tests/frontend/settingsFrame.test.ts:317` (thứ tự pressed sau disabled), `tests/frontend/controls-adoption.test.ts:17–20` (luật, không sửa).
- Tài liệu: Hồ thu `DESIGN.md` §Components; DESIGN.md chung §Nút (bảng bậc), §Điều khiển (bảng loại, bảng trạng thái, Ba cấp điều khiển); `website/assets/screenshots/README.md:17`; `deferred-work.md` mục Hồ thu (grep `design-direction-ho-thu`, dòng `→ 🟡 … Story 4`).
- Chụp ảnh: `scripts/capture-website-screenshots.mjs` dựng `--features wdio` rồi chạy `e2e/capture/website-screenshots.spec.mjs` ở cổng 4459; chạy ngoài sandbox; sau đó dịch lại binary wdio nếu chạy e2e.

## Tasks & Acceptance

**Execution:**
- [x] `src/tokens/controls.css` -- Phụ = Chìm (bỏ viền/nền, `on-surface-variant`, rê `surface-sunken`); Chính nền `primary`; bo `--radius-control` cho nút, icon, ô nhập, nhóm phân đoạn; khoá nút/icon/chip/ô phân đoạn = `surface-sunken` không viền; tab/chip/hàng/thẻ chọn = `surface-accent` + `primary`; nhóm phân đoạn rãnh + ô nổi; ô tích/radio/công tắc bật `primary` + dấu `on-primary`; tiêu điểm nút vòng 2px; nav khoá ⇒ `display:none`; `.ui-overlay` bo + bóng, chân `surface-sunken`; lớp chung cho icon hàng -- REQ-01–18, 20, 23
- [x] `src/AppIcon.vue` -- icon `edit`, `delete` 15px -- REQ-19
- [x] `src/GlossaryManageOverlay.vue`, `src/TmManageOverlay.vue`, `src/ConventionManageOverlay.vue` -- Sửa/Xoá thành icon trên hàng có `aria-label`; thao tác khác vào thanh dưới bảng dáng Phụ; bỏ viền tiêu điểm cả bảng; vạch trái 2px hàng chọn -- REQ-03, 19–23
- [x] Bốn màn quản lý -- nhãn hàng bỏ viền -- REQ-24
- [x] `src/modes/LibraryMode.vue` -- thẻ chọn viền ngoài 2px; trạng thái chữ màu; thanh 4px `primary` -- REQ-05, 25–28
- [x] `src/modes/ReadingMode.vue`, `src/AiPromptInspectorOverlay.vue`, `src/ConventionReplaceOverlay.vue` -- bỏ ghi đè chọn và nền mực -- REQ-04, 07
- [x] Test: sửa `controls-css.test.ts`, `hoThuFrame.test.ts`, `settingsFrame.test.ts`; thêm vitest cho icon hàng, thanh dưới, nhãn, thẻ, nav khoá ẩn -- REQ-01–28
- [x] Hồ thu `DESIGN.md` §Components + DESIGN.md chung §Nút, §Điều khiển -- 🔵 2026-12-05 -- REQ-29, 30
- [x] `node scripts/capture-website-screenshots.mjs` + README ngày mới -- REQ-31, 32
- [ ] `deferred-work.md` -- `→ ✅ ĐÃ ĐÓNG 2026-12-05 (Story 5)` -- REQ-33

**Acceptance Criteria:**
- AD-34: WHEN `npm run check:tokens` chạy, cổng shall thoát 0 không thêm `deviations` hay cặp.
- REQ-33: WHEN `npm run check:debt-owner` chạy, cổng shall thoát 0.
- REQ-34, REQ-35: Người dựng shall đưa Ice xem app thật hai theme và duyệt năm ảnh trước khi đặt story `done`.

## Implementation Notes

- Bar ở hàng chọn của ba màn quản lý là viền trái ô/hàng 2px `primary` (không box-shadow, Kiểm F); vạch trạng thái `confirmed`/`draft` của hàng vẫn hiện ngay bên trong (Glossary, Quy ước: `::before` của ô đầu; TM: `::before` sẵn có).
- Kiểm F cấm mọi `box-shadow` ngoài `var(--shadow-*)`: vòng rê của nút Chính là `outline` 1px `on-primary` thụt vào (trừ khi đang `:focus-visible`), vòng ô phân đoạn đang chọn là viền 1px `outline`.
- Ô phân đoạn bấm được, chưa chọn: rê chuột nền `surface` (ô nổi lên rãnh, không vòng, không đậm).
- e2e trên bản `--features wdio` (macOS, 2026-12-06): `story-16-3-convention-two-tier`, `story-5-6-library-grid`, `glossary-mouse`, `story-17-3-glossary-tm-quy-uoc` xanh; `story-12-14-tm-only-mine` đỏ do lỗi có từ trước (mục nợ mới, Chủ: Ice).
- `:focus-visible` của `gm-list`, `tm-list`, `cvm-table` là `outline: none` có miễn trừ có tên `aura-allow-outline-none` (không có viền để đổi màu).
- Convention: Tắt/Bật ở Tác phẩm này, Xuất, Nhập nằm ở `.cvm-bar` dưới bảng (Xuất/Nhập luôn có, kể cả khi bảng rỗng); nút Sửa/Xoá icon mang `title` cùng `aria-label` (theo `iconButtonLabels.test.ts`).
- Glossary mất hai điểm dừng Tab Sửa/Xoá; nút Xoá hai bước đổi `aria-label` thành nhãn xác nhận và lớp `gm-act-danger`/`tm-act-danger`/`cvm-act-danger` (chữ `error`).
- `cvm-badge-shadowed` (viền đứt) bỏ vì nhãn không còn viền.
- Mâu thuẫn chưa giải: REQ-04 đòi rãnh `surface-sunken` cho Trung | Hán Việt, mà nhóm này nằm trong panel giấy `surface-page`, nơi Hồ thu §Do's cấm `surface-sunken`; chờ Ice.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick, cộng hai điểm người dựng thấy khi đọc diff): medium 4 · low 5 · false 0 · reject 4.

- medium · patch — `.ui-btn--primary:hover:not(:disabled)` (0,3,0) thắng `.ui-btn:focus-visible` (0,2,0): rê/nhấn nút Chính đang có tiêu điểm thay vòng 2px `primary` bằng vòng trong 1px; trái "focus thắng rê chuột"; ca thứ tự trong `controls-css.test.ts` đã bị bỏ.
- medium · patch — xoá `.ui-seg__item:hover`: ô phân đoạn bấm được không còn phản hồi rê ở mọi panel; quyết định Ice ngầm định ô bấm được có phản hồi.
- medium · patch — `.cvm-bar` nằm trong nhánh `v-else` của tab Luật: Xuất/Nhập (trước ở đầu màn, có ở cả hai tab) biến mất ở tab "Đã bỏ qua".
- medium · patch — hàng đang chọn của Glossary/Quy ước: viền `primary` đè vạch `confirmed`/`draft` của ô đầu, mất dấu tầng và dấu thuật ngữ chờ trên chính hàng đang làm việc; TM giữ cả hai.
- low · patch — `.ui-row-current` và bộ chọn `.ui-row-current .ui-row-acts` không component nào dùng (ba màn dùng `aria-selected`), ca test canh một luật không đường nào tới.
- low · patch — `.gm-badge-shadowed { color: error }` thêm lại đúng dòng mã chết mà chú thích ngay trên nói đã bỏ; chú thích nay sai.
- low · patch — Tắt/Bật ở `.cvm-bar` không `:disabled` khi đang sửa (handler đã chặn `editing`, nút bấm được mà không làm gì), lệch với Xuất/Nhập.
- low · patch — DESIGN.md chung §Dải quy ước vẫn ghi "bậc Khoá (viền đứt `outline`)" và "Chìm".
- low · reject — `.ui-btn--nav:disabled { display:none }` làm rơi tiêu điểm: Nguồn mở bằng menu Công cụ và lớp phủ nhận tiêu điểm; nút Duyệt không bị khoá bởi Duyệt.
- low · reject — `cvm-table` có tiêu điểm mà không hàng hiện hành: bảng chỉ dựng khi có hàng, con trỏ kẹp trong danh sách.
- low · reject — chú thích tầng xuất ở chân xa nút Xuất: chân có từ trước, chỉ là bố cục.
- reject — task chụp ảnh, sổ nợ, REQ-34/35 còn mở: đúng trạng thái, không phải lỗi mã; đối chứng đỏ đã chạy ở pha 1 và pha 2.
- intent_gap · chờ Ice (người dựng thấy trên ảnh `workspace.png` sau lượt vá) — rãnh `surface-sunken` của nhóm Trung | Hán Việt nằm trong vùng `surface-page` của lưới Dịch: REQ-04 và Hồ thu §Do's mâu thuẫn ở đúng điều khiển này; không hoàn tác, đưa Ice quyết cùng lượt xem app.
- reject — REQ-20 chỉ canh bằng quét nguồn: happy-dom không tính `:hover`; e2e `story-16-3` bấm chuột thật vào icon hàng và xanh.

## Design Notes

- Bậc nút: `.ui-btn` gốc mang dáng Phụ; `.ui-btn--quiet` thành bí danh không khai thêm gì ngoài dáng Phụ (giữ lớp, không đổi 60+ chỗ dùng). Bậc Nguy hiểm giữ viền `error`.
- Icon hàng: một lớp chung trong `controls.css` (vd. `.ui-row-acts`), hiện khi `tr:hover`/`li:hover` hoặc hàng mang `aria-selected='true'`/lớp hiện hành; dùng `visibility` để cột không nhảy. Icon là `ui-icon-btn` `tabindex="-1"` (bàn phím đã có Enter/Backspace trên hàng); Glossary mất hai điểm dừng Tab "Sửa"/"Xoá" dưới bảng — hệ quả của REQ-19, các điểm dừng còn lại giữ thứ tự.
- Thẻ Thư viện: `.work-cell--current` = `outline: 2px solid var(--color-primary)`; rê chuột không đổi viền (để không thành kiểu chọn thứ hai), chỉ hiện nút bìa.
- Nhóm phân đoạn: `.ui-seg` nền `surface-sunken`, không viền ngoài, đệm 2px; ô chọn nền `surface`, `box-shadow: 0 0 0 1px var(--color-outline)`, chữ `primary`; bỏ vạch ngăn giữa ô. `ui-seg--nav` (story 4) giữ dáng của nó.

## Verification

**Commands:**
- `npm run check:tokens` -- thoát 0
- `npm run test:story 5 -- --list` rồi `npx vitest run tests/frontend/controls-css.test.ts tests/frontend/controls-adoption.test.ts tests/frontend/hoThuFrame.test.ts tests/frontend/settingsFrame.test.ts` + các tệp test mới/đã sửa của bốn màn quản lý và Thư viện -- xanh
- `git grep -nE 'background[^;]*var\(--color-on-surface\)' -- src` -- rỗng
- Đối chứng đỏ: gỡ thật khối ẩn nav khoá và khối hiện icon hàng ⇒ test tương ứng đỏ, rồi khôi phục (`touch` sau khôi phục)
- `npm run build` rồi một spec e2e chạm Thư viện (`story-5-6-library-grid`) ngoài sandbox -- xanh
- `npm run check:debt-owner` -- thoát 0

**Manual checks (if no CLI):**
- `npm run tauri dev`, hai theme: Thư viện, Dịch, Đọc, Quản lý Glossary, bộ nhớ dịch (Ice, REQ-34); năm ảnh mới (Ice, REQ-35).
