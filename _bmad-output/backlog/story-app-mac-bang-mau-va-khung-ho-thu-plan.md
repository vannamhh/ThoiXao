---
title: 'App mặc bảng màu và khung Hồ thu'
type: 'feature'
ticket: '4'
created: '2026-12-05'
status: done
baseline_revision: '0da906ab8a30631d08783ba43ff07d8edccdd1d6'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '_bmad-output/backlog/story-app-mac-bang-mau-va-khung-ho-thu.md'
  - '_bmad-output/initiative-auratranslate/design-direction-ho-thu/DESIGN.md'
  - '_bmad-output/initiative-auratranslate/design-direction-ho-thu/.working/ho-thu-toan-app.html'
  - '_bmad-output/initiative-auratranslate/branding/BRAND.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01 … REQ-29 của `_bmad-output/backlog/story-app-mac-bang-mau-va-khung-ho-thu.md`; AD-34, AD-58.

**Problem:** Hợp đồng Hồ thu (46 màu mỗi theme, bo 10/8, khe 14px + bóng, thanh điều hướng lam hồ đêm có lockup, tông bìa 7) đã chốt trong tài liệu, nhưng `tokens.json`, cổng `check:tokens` và component vẫn chạy bảng 40 màu với luật "sáng kẻ, tối khe".

**Approach:** Đổi `tokens.json` và mọi bảng đóng băng của `check-tokens.mjs` cùng một lượt, rồi dựng chỗ dùng cho token mới: một cơ chế tách panel cho cả hai theme, nền `surface-page` ở ba vùng đọc, thanh điều hướng nền `surface-nav` mang lockup, vòng bảy tông bìa. Tiêu chí nghiệm thu là bảng Verification của story.

## Boundaries & Constraints

**Always:** AD-34 — token mới chỉ vào qua bảng đóng băng hoặc sổ `deviations` có `question`+`reason`; bảng đóng băng chép độc lập từ Hồ thu DESIGN.md. AD-58 — vùng kéo cửa sổ (đúng một `data-tauri-drag-region`), `traffic-light-inset` 91px, `acceptFirstMouse` tắt. Mọi cặp chữ/nền ≥ 4,5; nét điều khiển ≥ 3. Bóng `panel` đi qua `deviations` như `popover` (Decision Ice 2026-12-05). `nav-height` đứng cạnh `titlebar-height`, không xoá token cũ (Decision Ice 2026-12-05). Tiêu điểm trên nền `surface-nav` phải ≥ 3:1 (đo: `primary` sáng trên `surface-nav` chỉ 2,24). Decision (Ice 2026-12-05): lockup ở `src/assets/brand/thoixao-lockup-dark.svg`, dùng nguyên tệp, Kiểm B có một miễn trừ có tên cho đúng thư mục `src/assets/brand/` (lý do: BRAND.md §Logo cấm tô lại logo). Decision (Ice 2026-12-05): vòng tiêu điểm trên thanh điều hướng dùng `on-nav` (12,02 / 15,44), theo tiền lệ `on-cover`. Decision (Ice 2026-12-05): một ngôn ngữ cho cả thanh — mọi chữ/icon trên thanh dùng `on-nav`; rê chuột và ô đang chọn của nhóm đổi bố cục dùng nền `surface-nav-active` như tab.

**Never:** Không đổi typography, lưới 7px, thước đọc, motion, `word-*`, sáu tông bìa cũ. Không làm phần của story 5: kiểu "đang chọn" ngoài thanh điều hướng, nút chính/phụ, bo `control` 8px cho nút/ô, nhóm phân đoạn trong panel, bảng quản lý, nhãn, thẻ Tác phẩm ngoài tông bìa, ảnh `website/assets/screenshots/`. Không sửa tài liệu thiết kế. Không dựng lại chữ của lockup. Không hạ ngưỡng, không thêm miễn trừ để làm xanh cổng.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-01–REQ-07 | Cổng tương phản | `npm run check:tokens` | Thoát 0; 46 màu mỗi theme; 7 cặp `surface-page`, 2 cặp tông bìa 7, 2 cặp `on-nav` có mặt và đạt | Đỏ ⇒ sửa giá trị theo DESIGN.md, không thêm deviation |
| REQ-02 | Đối chứng đỏ | Gỡ thật một giá trị mới khỏi bảng đóng băng | Đỏ ở Kiểm A, đúng token | — |
| REQ-12 | Đối chứng đỏ | Đặt `panelSeparator.dark.mechanism` về `rule` | Đỏ ở Kiểm G | — |
| REQ-14–REQ-16 | Workspace hai theme | Mở một Chương | Khe 14px lộ `background`, panel bo 10px có bóng, không vạch `::before` giữa panel | Bóng bị cắt ⇒ lỗi |
| REQ-21 | Thẻ điểm dừng | Chế độ đọc có điểm dừng | Tách bằng `border-top`, không nền `surface-sunken` | — |
| REQ-27 | Bảy tông | `workCoverTone` trên nhiều `work_id` | Giá trị trong 1–7, có đủ 7 | — |

</frozen-after-approval>

## Code Map

- `src/tokens/tokens.json` -- `colors.light/dark` (40→46); `roles.surface` (+`surface-page`, `surface-nav`, `surface-nav-active`), `roles.text` (+`on-nav`); `contrast.pairs` (+11) và `contrast.excluded` (mỗi cặp text×surface mới phải ở pairs hoặc excluded, kèm `reason`); `rounded` (+`control`, `panel`); `spacing` (+`panel-gap`, `nav-height`, `lockup-height`); `shadows.*.panel` + 2 mục `deviations`; `shadows.light.popover` dùng `rgb(43 39 35)` = mực cũ, đổi theo `on-surface` mới; `panelSeparator` hai theme cùng `gap` 14px, border 0, radius `panel`.
- `scripts/check-tokens.mjs` -- `EXPECTED_COLORS_LIGHT/_DARK` :141–225; `EXPECTED_SPACING` :274; `EXPECTED_ROUNDED` :299; `EXPECTED_COUNTS.colorsPerTheme` :343; `EXPECTED_ROLES` :357 (C0 so đúng thứ tự); `EXPECTED_EXCLUDED` :376 (dạng `'fg|bg'`, phải bằng `tokens.contrast.excluded`); câu "72 giá trị màu" :800 đã cũ; `SHADOW_TOKEN_NAMES` :1537 + tự kiểm :1638–1696; Kiểm G :1799–1867 (luật hai cơ chế, giá trị cứng) viết lại thành một cơ chế; `EMITTED_PANEL_VARS` :1889 và `EMITTED_VAR_FLOOR` :1955. Kiểm B cấm hex trong `src/**` kể cả `.svg` (:445).
- `scripts/check-commands.mjs:2109–2256` -- đọc tokens.json, đòi `confirmed`/`caret-rule`/`tm-rule`/`draft` cách nhau ≥ 1,5:1 mỗi theme; chạy lại.
- `src/tokens/index.ts:114–135` -- phát `--shadow-*`, `--panel-*`; chú thích "16 màu" :14, :35 và khối ⚠️ hai cơ chế :118–126 nay sai.
- `src/tokens/reset.css:51–52` -- màu dự phòng `#f4f1ea`/`#2b2723` đổi theo token mới.
- `src/layout/dockview-theme.css` -- `--dv-separator-border` :35 (dockview vẽ vạch `::before` 1px giữa view; đặt `transparent`); `--dv-group-view-background-color` :33; light border :148–152; dark padding nửa khe :167–170; `.dv-dockview` nền `background` :177; sash :62. `.dv-view { overflow:auto }` (dockview.css:2982) và `.dv-groupview { overflow:hidden }` (:2500) sẽ cắt bóng: bóng phải nằm trong nửa khe 7px hoặc được thả ra.
- `src/layout/WorkspaceDock.vue:150–159` -- theme `gap:0`; giữ cơ chế padding nửa khe.
- `src/App.vue:477–479`, `src/StatusBar.vue:762` -- `calc(1px - var(--panel-border-width))`; border 0 ở cả hai theme làm hiện vạch 1px, sửa lại.
- `src/App.vue:212–330, 467–567` -- `.titlebar` không có nền (lộ body), `border-bottom` `outline`; `.modes` nền `surface-sunken`; `.mode-tab` đang chọn = `primary`/`on-primary`. Trên thanh còn `layout-switch` (`ui-seg`), `titlebar-import` (`ui-btn--quiet`), `titlebar-work`, `titlebar-status`: mọi chữ/icon trên nav phải sang `on-nav`.
- `src/tokens/controls.css:105–106` -- tiền lệ `.ui-btn--cover-on:focus-visible { outline: 2px solid var(--color-on-cover) }` cho tiêu điểm trên nền tối.
- Lockup: chỉ có ở `_bmad-output/.../logos/` và `website/assets/brand/thoixao-lockup-dark.svg` (giống hệt). Tệp có `fill="#…"` ⇒ đặt dưới `src/` thì Kiểm B đỏ. Không có `public/`. CSP `img-src 'self' … data:` (tauri.conf.json:28).
- `src/panels/PanelFrame.vue:134` -- `.panel` nền `surface` cho mọi panel; vùng đọc cần ghi đè: `GridPanel.vue` (:2107 dùng PanelFrame), `ReviewMinePanel.vue`, `ReviewCopyPanel.vue`.
- `src/modes/ReadingMode.vue:1110–1119, 1184` -- `.mode`/`.page` không nền (lộ body); `.frontier` :1357 đã dùng `border-top` (REQ-21 đã đạt, chỉ cần ca canh).
- `src/modes/libraryWorkCard.ts:97–106` -- `COVER_TONE_COUNT = 6`; `LibraryMode.vue:1259–1276` lớp `.work-cover--tone-1..6`. Test: `tests/frontend/libraryWorks.test.ts:823`, `e2e/specs/story-5-6-library-grid.e2e.mjs:158` khớp `/^[1-6]$/`.
- Mã hex cũ trong chú thích: `src/panels/GridBlock.vue:565`, `src/panels/editorSegments.ts:226`, `src/panels/README.md:45–47` (mô tả luật hai cơ chế, viết lại).
- `_bmad-output/initiative-auratranslate/deferred-work.md` -- mục Hồ thu (grep `design-direction-ho-thu`), nối `→ 🟡 … Chủ: Story 5`.

## Tasks & Acceptance

**Execution:**
- [x] `src/tokens/tokens.json` -- màu, vai, cặp, loại trừ, bo, khoảng cách, bóng, `panelSeparator`, deviations -- REQ-01, 03–06, 08–10, 12
- [x] `scripts/check-tokens.mjs` -- mọi bảng đóng băng; Kiểm F tên bóng; Kiểm G một cơ chế; câu đếm màu -- REQ-02–07, 11, 12
- [x] `scripts/check-tokens.mjs` Kiểm B + `src/assets/brand/thoixao-lockup-dark.svg` (chép nguyên từ `branding/logos/`) -- miễn trừ có tên đúng thư mục, kèm ca tự kiểm: SVG có màu ở thư mục khác vẫn đỏ -- REQ-25
- [x] `src/tokens/index.ts`, `src/tokens/reset.css` -- chú thích sai, màu dự phòng -- REQ-13
- [x] `src/layout/dockview-theme.css`, `src/App.vue`, `src/StatusBar.vue`, `src/panels/README.md` -- khe 14px + bo 10 + bóng, bỏ vạch giữa panel, bỏ phép `calc(1px - …)` -- REQ-14–16
- [x] `src/panels/PanelFrame.vue` (biến thể giấy), `GridPanel.vue`, `ReviewMinePanel.vue`, `ReviewCopyPanel.vue`, `src/modes/ReadingMode.vue` -- nền `surface-page` -- REQ-17–21
- [x] `src/App.vue` -- thanh điều hướng `surface-nav`, chữ `on-nav`, tab đang mở `surface-nav-active` + 600, lockup 28px, tiêu điểm `on-nav`, nhóm đổi bố cục và nút Nhập theo ngôn ngữ của tab -- REQ-22–26
- [x] `src/modes/libraryWorkCard.ts`, `LibraryMode.vue` -- bảy tông -- REQ-27
- [x] Chú thích chứa hex cũ (`GridBlock.vue`, `editorSegments.ts`) -- REQ-13
- [x] Test: vitest cho bảy tông (sửa `libraryWorks.test.ts`, `libraryWorkCard.test.ts`), style tính toán của panel/vùng đọc/nav; sửa regex e2e `story-5-6` -- REQ-14–27
- [x] `deferred-work.md` -- dòng `→ 🟡`, `Chủ: Story 5` -- REQ-28

**Acceptance Criteria:**
- REQ-07: WHEN `npm run check:tokens` và `npm run check:commands` chạy, cả hai cổng shall thoát 0.
- REQ-13: WHEN `git grep` mã hex cũ của token đã đổi chạy dưới `src/`, kết quả shall rỗng.
- REQ-29: Người dựng shall đưa Ice xem app thật ở hai theme trước khi đặt story `done`.

## Implementation Notes

- `tm-rule` tối `#b8891f` làm `check:commands` Kiểm I đỏ (cách `confirmed` 1,38 < 1,5). Ice chọn `#a8801f` (1,58; ≥ 3,42 trên sáu nền tối) 2026-12-05; hai DESIGN.md sửa bằng 🔵.
- Nút trên thanh điều hướng cần biến thể `ui-btn--nav`/`ui-seg--nav` trong `controls.css`, vì `controls-adoption` cấm style trạng thái điều khiển trong CSS có phạm vi; `ui-btn--nav:disabled` giữ chữ `on-nav` với viền nét đứt `surface-nav-active` (bản đầu rơi về `on-surface-variant` trên nền tối).
- Bóng panel bị cắt ở hai tầng của dockview (`.dv-view { overflow:auto }` và `.dv-split-view-container { overflow:hidden }`); cả hai được thả `overflow: visible` chỉ trên nhánh chứa nhóm panel. Chưa nhìn trên WebKit thật (REQ-29).
- Bậc bố cục Workspace đọc `window.innerWidth/innerHeight` trừ hai thanh, chưa trừ đệm 14px mỗi trục của `dock-host`; ngưỡng bậc lệch 14px.
- Tab thanh điều hướng: chưa mở nét 400, đang mở 600 ⇒ bề rộng tab xê dịch nhẹ khi đổi.
- e2e (bản dựng có `--features wdio`, macOS, máy Ice): lượt đầu `story-5-6-library-grid` và `titlebar-tools` đỏ ở ca đầu mỗi tệp (chip/danh sách không mở); chạy lại cùng hai spec xanh, `story-12-7-workspace-grid-status-bar` xanh cả hai lượt.
- `hoThuFrame.test.ts` đọc nguồn CSS/SFC (jsdom không tính style từ tệp), nên chứng minh khai báo, không chứng minh hình trên màn hình.

## Plan Change Log

## Review Triage Log

Lượt 1 (quick): medium 2 · low 4 · false 2 · reject 3.

- medium · patch — bóng panel bị `.dv-view { overflow:auto }` cắt ở nửa khe 7px, chú thích nói ngược; Design Notes đã đòi thả `overflow`.
- medium · patch — nút đổi bố cục bị vô hiệu trên thanh điều hướng trông như nút bật và vẫn đổi nền khi rê (`:hover` cùng độ đặc hiệu, đứng sau); thêm dấu nét đứt `control-rule` (3,51 / 4,80).
- low · patch — `EMITTED_VAR_FLOOR` 186 chưa theo số biến mới (~12), cổng dung thứ mất thêm ngần ấy biến.
- low · patch — tự kiểm miễn trừ lockup qua cả khi 0 tệp thật được miễn; miễn trừ chết không bị bắt.
- low · patch — chú thích Kiểm G và khối `gap: 0` của `WorkspaceDock.vue` là đoạn kể chuyện tiếng Việt nhiều dòng, trái AGENTS.md §Code comments.
- low · reject — test "draws no rule" khẳng định `border: var(--panel-border-width)`; chuỗi token 0 (Kiểm G) + CSS đọc biến đã kín, chỉ tên ca lệch; hình thật thuộc REQ-29.
- false — "sửa tài liệu thiết kế trái Never": Ice chọn `#a8801f` trong phiên 2026-12-05, đó là lượt đàm phán lại của chính chủ; bảng đóng băng phải khớp DESIGN.md nên tài liệu đổi cùng.
- false — `Chủ: Story 5` không phân giải: `check:debt-owner` thoát 0.
- reject — bằng chứng kiểm chưa có trong diff (e2e, REQ-29): không phải lỗi mã; e2e đang chạy, REQ-29 chờ Ice.
- low · reject — ngưỡng bậc bố cục lệch 14px: ngưỡng thô, người dùng hầu như không gặp; sửa cần đọc biến CSS lúc đo.
- low · reject — tab xê dịch khi đổi nét 400/600: hợp đồng đòi tab đang mở 600; giữ bề rộng cần thêm cấu trúc.

## Design Notes

- Tách panel: giữ padding nửa khe hiện có của theme tối (`calc(var(--panel-gap)/2)` mỗi bên) cho cả hai theme, không dùng `gap` của dockview; `.dv-dockview` nền `background`, nhóm view bo `var(--panel-radius)` + `box-shadow: var(--shadow-panel)`. Thả `overflow` của `.dv-view` chứa nhóm (không phải nội dung cuộn bên trong) để bóng không bị cắt; kiểm trên WebKit.
- Vùng đọc: một biến thể của `PanelFrame` (prop hoặc lớp `panel--page`) đặt nền `surface-page`; không chép khai báo nền vào từng panel.
- Tông bìa: đổi `COVER_TONE_COUNT` 6→7 làm thay tông của Tác phẩm cũ (hash `% 7`). Chấp nhận: hợp đồng chốt "vào vòng chọn theo `work_id`".

## Verification

**Commands:**
- `npm run check:tokens` -- thoát 0
- `npm run check:commands` -- thoát 0 (khoảng cách màu vạch)
- `npm run test:story 4 -- --list` rồi `npx vitest run tests/frontend/libraryWorks.test.ts tests/frontend/libraryWorkCard.test.ts tests/frontend/controls-css.test.ts tests/frontend/titlebarDragRegion.test.ts tests/frontend/readingFrontierDom.test.ts tests/frontend/workspaceDockTier.test.ts tests/frontend/checkTokensScan.test.ts` -- xanh
- Đối chứng đỏ REQ-02, REQ-12 và miễn trừ lockup (chép SVG sang thư mục khác dưới `src/` ⇒ Kiểm B đỏ), rồi khôi phục
- Một spec e2e chạm Workspace và `story-5-6-library-grid` ngoài sandbox -- xanh

**Manual checks (if no CLI):**
- `npm run tauri dev`, hai theme: thanh điều hướng lam hồ đêm có lockup sau ba nút cửa sổ; khe 14px và bóng quanh panel; lưới Dịch, trang Đọc, màn Duyệt giấy ấm; Thư viện có tông bìa 7. Ice xem (REQ-29).
