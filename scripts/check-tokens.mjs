#!/usr/bin/env node
/**
 * Cổng token của Story 1.4 — cưỡng chế AC1..AC7 bằng lệnh, mã thoát là phán quyết.
 *
 * ─────────────────────────────────────────────────────────────────────────────────
 * VÌ SAO ĐÂY LÀ NODE THUẦN CHỨ KHÔNG PHẢI ESLINT
 * ─────────────────────────────────────────────────────────────────────────────────
 * AC2 nói "khi **lint** chạy". Đọc thẳng ra sẽ là ESLint + một rule tự viết. Ba lý do
 * đo được nói không:
 *
 *   1. `ARCHITECTURE-SPINE.md §Consistency Conventions` chốt: mỗi phụ thuộc mới phải rà
 *      tương thích GPLv3 TRƯỚC khi thêm (NFR15), bằng cách MỞ TỆP GIẤY PHÉP trong nguồn
 *      đã tải. ESLint + `eslint-plugin-vue` + `typescript-eslint` kéo theo hàng trăm gói.
 *   2. Cây npm hiện là 59 gói. `check-deps.mjs` có ngưỡng sàn (`NPM_TREE_FLOOR = 30`) và
 *      quét mẫu trên TÊN GÓI; một cú nhảy lên vài trăm gói làm mọi con số nghiệm thu của
 *      Story 1.2 mất chỗ bám.
 *   3. Dự án đã có khuôn đang chạy tốt cho đúng loại việc này: `check-deps.mjs` (13 phép
 *      kiểm) · `check-scope.mjs` · `check-scope-bundled.mjs` · `config_invariants.rs`.
 *
 * `ARCHITECTURE-SPINE.md` gọi luật này là "lint cấm màu viết thẳng (AD-34)" — đó là TÊN
 * GỌI, không phải chỉ định công cụ. Script này *là* lint theo nghĩa AC2 dùng.
 *
 * ⚠️ Node, không phải bash: `npm run` trên Windows đi qua `cmd.exe`. Một cổng chỉ canh
 * được một nửa số nền tảng thì không canh được NFR14 (Ice chốt 2026-08-03).
 *
 * ─────────────────────────────────────────────────────────────────────────────────
 * BẢY PHÉP KIỂM
 * ─────────────────────────────────────────────────────────────────────────────────
 *   A (AC1) đối chiếu `tokens.json` với một bảng kỳ vọng ĐÓNG BĂNG trong chính script.
 *           Hai bản chép độc lập phải khớp; mọi chỗ lệch phải có mục ở `deviations`
 *           KÈM `question` và `reason` không rỗng.
 *   B (AC2) màu viết thẳng trong component — sáu cú pháp, không chỉ hex.
 *           Kèm B2: CỠ CHỮ viết thẳng. Câu chuyện của story là "mọi màu VÀ MỌI CỠ CHỮ
 *           đến từ một bộ token"; một cổng chỉ canh màu để lọt đúng nửa còn lại, và
 *           `App.vue:37-38` là bằng chứng có sẵn trong cây nguồn lúc story bắt đầu.
 *   C (AC3) tương phản WCAG 2.x cho MỌI cặp đã khai, cả hai theme. Kèm kiểm ĐẦY ĐỦ.
 *   D (AC4) MỌI `opacity` trung gian trong `src/**`, có miễn trừ có tên.
 *   E (AC5) giãn dòng bội 7px (trừ bốn token thân lưới) và sàn 1.6 cho token `wraps: true`.
 *   F (AC7) không bóng đổ, không gradient, không lớp nổi.
 *   G hai theme khai CÙNG một cơ chế tách panel: khe `panel-gap`, không đường kẻ.
 *
 * ─────────────────────────────────────────────────────────────────────────────────
 * NGUYÊN TẮC XƯƠNG SỐNG, thêm sau lượt rà soát 2026-08-03
 * ─────────────────────────────────────────────────────────────────────────────────
 * **KHÔNG một phán quyết nào của cổng được đọc tham số từ `tokens.json`.** Sàn WCAG,
 * danh sách vai, danh sách cặp loại trừ, danh sách màu đã loại — tất cả đóng băng ở đây.
 * Lượt rà soát chạy thật ba đường thoát và cả ba đều cho exit 0 trong khi sản phẩm mang
 * một cặp 4,245:1: hạ `contrast.floors` từ chính tệp bị kiểm · CHUYỂN cặp trượt sang
 * `excluded` với một chuỗi lý do bất kỳ · thêm một mục `deviations` không có lý do.
 * Một cổng đọc ngưỡng của mình từ thứ nó đang kiểm thì không phải cổng.
 *
 * Chạy:  npm run check:tokens
 */
import { readFileSync, readdirSync, lstatSync, existsSync, realpathSync } from 'node:fs'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { basename, dirname, join, relative, sep } from 'node:path'
import {
  maskCommentsAndStrings,
  lineOf,
  parseCssBlocks,
  inlineStyleBlocks,
  blockRecoloursBorderWithToken,
} from './lib/tokens-scan.mjs'
import { HEX6_RE, contrast } from './lib/contrast.mjs'
import { judgeFloor } from './lib/floor-judge.mjs'

/** @typedef {import('./lib/tokens-scan.mjs').CssDecl} CssDecl */
/** @typedef {import('./lib/tokens-scan.mjs').CssBlock} CssBlock */
/** @typedef {CssDecl & {file: string, text: string}} DeclWithFile */
/**
 * @typedef {object} ParsedSrcFile
 * @property {string} file
 * @property {string} text
 * @property {string} masked
 * @property {import('./lib/tokens-scan.mjs').MaskedComment[]} comments
 * @property {CssBlock[]} blocks
 * @property {boolean} isMarkup
 * @property {boolean} isCss
 * @property {{start: number, end: number}[]} cssRegions
 */

const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const SRC_ROOT = join(REPO_ROOT, 'src')
const TOKENS_PATH = join(SRC_ROOT, 'tokens', 'tokens.json')

/**
 * "Cây rỗng không phải cây sạch". Một lượt quét KHÔNG tìm thấy tệp nào phải là LỖI
 * QUÉT, không phải "đạt": mọi phép kiểm dưới đây đều xanh trên một danh sách rỗng.
 *
 * Hai sàn, không phải một. `FILE_FLOOR` canh cây nguồn; `COMPONENT_FILE_FLOOR` canh
 * đúng quần thể mà Kiểm B/B2 cưỡng chế trên đó — tệp KHÔNG thuộc `src/tokens/**`. Sàn
 * đầu không thay được sàn sau: khi `src/tokens/` mọc thêm tệp, `files.length` vẫn qua
 * sàn trong khi số component có thể về 0, và toàn bộ AD-34 xanh rỗng.
 *
 * Sàn tồn tại để bắt một cây bị CẮT MẤT, không phải để đếm tệp mới. `ceil(0.85 × live)`,
 * qua `judgeFloor`.
 */
const FILE_FLOOR = 245
const COMPONENT_FILE_FLOOR = 241

let failures = 0
/** @param {string} m */
const pass = (m) => console.log(`  \x1b[32mOK\x1b[0m   ${m}`)
/** @param {string} m */
const fail = (m) => {
  console.log(`  \x1b[31mFAIL\x1b[0m ${m}`)
  failures += 1
}
/** @param {string} m */
const detail = (m) => console.log(`       ${m}`)

/**
 * @param {unknown} err
 * @returns {string}
 */
const errorMessage = (err) => (err instanceof Error && err.message ? err.message : String(err))

/**
 * Lỗi hạ tầng ≠ phép kiểm đỏ. Dừng ngay, đừng báo cáo một kết quả không có thật.
 * @param {string} what
 * @param {unknown} err
 * @returns {never}
 */
function abort(what, err) {
  console.error(`\n\x1b[31mKhông đọc được ${what} — phép kiểm KHÔNG chạy được.\x1b[0m`)
  console.error('Đây là lỗi hạ tầng, không phải "đạt". Đọc lỗi dưới đây rồi chạy lại.\n')
  console.error(errorMessage(err).trim())
  process.exit(1)
}

// ═════════════════════════════════════════════════════════════════════════════════
// BẢNG KỲ VỌNG ĐÓNG BĂNG — bản chép ĐỘC LẬP thứ hai của DESIGN.md
//
// Đây KHÔNG phải chỗ để "sửa cho khớp" khi Kiểm A đỏ. Nó tồn tại chính vì hai bản
// chép độc lập bắt được lỗi mà một bản không bắt được. Nếu Kiểm A đỏ, một trong hai
// bản sai — mở `DESIGN.md §Bảng token màu` ra mà phân xử, đừng chép bản này sang bản kia.
// Cùng khuôn với `BANNED_CRATES` của `check-deps.mjs` và allowlist của
// `config_invariants.rs`.
// ═════════════════════════════════════════════════════════════════════════════════

const EXPECTED_COLORS_LIGHT = {
  background: '#eef2f2',
  surface: '#fbfcfb',
  'surface-page': '#fbf9f3',
  'surface-sunken': '#f2f5f5',
  'surface-accent': '#dcebf0',
  'surface-tm': '#fbf1d8',
  'on-surface': '#1a2730',
  'on-surface-variant': '#56656e',
  outline: '#dde4e6',
  'outline-faint': '#e9eeef',
  'control-rule': '#74838b',
  ornament: '#a3afb5',
  draft: '#b3bcc0',
  primary: '#0f6a86',
  'on-primary': '#fbfcfb',
  confirmed: '#4f6b3a',
  'tm-rule': '#aa7b02',
  'caret-rule': '#0a3140',
  'tm-text': '#7b5d04',
  'lookup-active': '#a8430c',
  error: '#8f2f22',
  'diff-add-bg': '#e7f0e4',
  'diff-add-ink': '#3f5b34',
  'diff-del-bg': '#f7e6e3',
  'diff-del-ink': '#8f2f22',
  'word-page': '#ffffff',
  'word-ink': '#1a1a1a',
  'word-rule': '#767676',
  'cover-1-from': '#3d4f52',
  'cover-1-to': '#26312f',
  'cover-2-from': '#5c4a3a',
  'cover-2-to': '#3a2f26',
  'cover-3-from': '#4a4658',
  'cover-3-to': '#2e2c3a',
  'cover-4-from': '#4e5a3c',
  'cover-4-to': '#2f3725',
  'cover-5-from': '#6b4339',
  'cover-5-to': '#3f2823',
  'cover-6-from': '#3a4c64',
  'cover-6-to': '#232f3f',
  'cover-7-from': '#0a3140',
  'cover-7-to': '#061f29',
  'on-cover': '#fbfaf6',
  'surface-nav': '#0a3140',
  'surface-nav-active': '#274a57',
  'on-nav': '#e9f1f3',
}

const EXPECTED_COLORS_DARK = {
  background: '#0b1a20',
  surface: '#10232b',
  'surface-page': '#22231f',
  'surface-sunken': '#0a161b',
  'surface-accent': '#163846',
  'surface-tm': '#2c2716',
  'on-surface': '#e3eaec',
  'on-surface-variant': '#93a4ab',
  outline: '#1d3540',
  'outline-faint': '#162b34',
  'control-rule': '#6a858f',
  ornament: '#4a626c',
  draft: '#3e555e',
  primary: '#62bcd6',
  'on-primary': '#0a161b',
  confirmed: '#9cb37a',
  'tm-rule': '#a8801f',
  'caret-rule': '#c4e2ee',
  'tm-text': '#f3c867',
  'lookup-active': '#fb923c',
  error: '#e5867a',
  'diff-add-bg': '#2b3a2a',
  'diff-add-ink': '#a9c99a',
  'diff-del-bg': '#3e2824',
  'diff-del-ink': '#e5867a',
  'word-page': '#ffffff',
  'word-ink': '#1a1a1a',
  'word-rule': '#767676',
  'cover-1-from': '#46595c',
  'cover-1-to': '#2f3b3a',
  'cover-2-from': '#66533f',
  'cover-2-to': '#42362b',
  'cover-3-from': '#534e63',
  'cover-3-to': '#363343',
  'cover-4-from': '#57643f',
  'cover-4-to': '#37402b',
  'cover-5-from': '#74493e',
  'cover-5-to': '#48302a',
  'cover-6-from': '#42566f',
  'cover-6-to': '#2a3747',
  'cover-7-from': '#0f6a86',
  'cover-7-to': '#0a4a5e',
  'on-cover': '#fbfaf6',
  'surface-nav': '#07131a',
  'surface-nav-active': '#252f35',
  'on-nav': '#e3eaec',
}

/** Cỡ / giãn dòng / nét / kiểu / giãn chữ — nguyên văn §Bảng token typography. */
const EXPECTED_TYPOGRAPHY = {
  'read-lg': { family: 'read', fontSize: '19px', lineHeight: '2.210526315789474', letterSpacing: '0.004em' },
  'read-md': { family: 'read', fontSize: '17.5px', lineHeight: '2' },
  'read-sm': { family: 'read', fontSize: '16px', lineHeight: '1.75' },
  'read-title': { family: 'read', fontSize: '23px', lineHeight: '1.5217391304347827', fontWeight: '600' },
  'source-cjk': { family: 'read-cjk', fontSize: '18px', lineHeight: '2.05' },
  'source-hanviet': {
    family: 'read',
    fontSize: '16px',
    lineHeight: '1.95',
    fontStyle: 'italic',
  },
  editor: { family: 'read', fontSize: '16px', lineHeight: '1.95' },
  'translation-ref': { family: 'read', fontSize: '15px', lineHeight: '1.8666666666666667' },
  'cover-name': { family: 'read', fontSize: '16px', lineHeight: '1.4375' },
  'lookup-headword': { family: 'read', fontSize: '24px', lineHeight: '1.4583333333333333' },
  'lookup-gloss': { family: 'read', fontSize: '14.5px', lineHeight: '1.4482758620689655' },
  'lookup-example': { family: 'read', fontSize: '13px', lineHeight: '1.6153846153846154', fontStyle: 'italic' },
  'ui-md': { family: 'ui', fontSize: '13px', lineHeight: '1.6153846153846154' },
  /*
   * ⚠️ `ui-md-strong` (Story 1.14 · AC10) CỐ Ý VẮNG MẶT ở đây.
   *
   * Nó tồn tại trong `tokens.json` nhưng KHÔNG có trong §Bảng token typography của
   * `DESIGN.md`, và bảng dưới đây là bản chép ĐỘC LẬP của bảng đó — 16 hàng, đúng 16.
   * Chữ ký cho hàng thứ 15 sống ở `tokens.deviations`, và `compare()` cưỡng chế rằng nó
   * phải có `question` + `reason` không rỗng. Xem lý lẽ đầy đủ ở phần `extra` của
   * `compare()`. Đừng "sửa" bằng cách thêm một hàng vào đây.
   */
  'ui-sm': { family: 'ui', fontSize: '13px', lineHeight: '1.6153846153846154' },
  'ui-label': {
    family: 'ui',
    fontSize: '13px',
    lineHeight: '1.6153846153846154',
    fontWeight: '700',
    letterSpacing: '0.08em',
  },
  'ui-mono': { family: 'mono', fontSize: '13px', lineHeight: '1.6153846153846154' },
}

const EXPECTED_FAMILIES = {
  read: '"Source Serif 4", "Noto Serif CJK TC", serif',
  'read-cjk': '"Noto Serif CJK TC", serif',
  ui: '"Source Sans 3", ui-sans-serif, -apple-system, "Segoe UI", system-ui, sans-serif',
  mono: 'ui-monospace, SFMono-Regular, Consolas, monospace',
}

const EXPECTED_SPACING = {
  unit: '7px',
  'panel-inline': '14px',
  'panel-block': '14px',
  'screen-inline': '21px',
  'overlay-max-width': '1120px',
  'head-height': '35px',
  'titlebar-height': '42px',
  'nav-height': '42px',
  'lockup-height': '24px',
  'panel-gap': '14px',
  'status-height': '35px',
  'gutter-width': '21px',
  'read-measure-lg': '62ch',
  'read-measure-md': '68ch',
  'read-measure-sm': '76ch',
  // DESIGN.md §Lưới 7px — Ngoại lệ: thân lưới Workspace giữ số đo cũ qua token `--space-grid-*`.
  'grid-cell-block': '4px',
  'grid-cell-inline': '8px',
  'grid-para-end': '16px',
  'grid-hv-gap': '4px',
  // Padding of `<rt>` in the Song song view: 8px under the base, 16px to the next line, per engine.
  'grid-hv-reading-above': '1px',
  'grid-hv-reading-below': '9px',
  'grid-hv-reading-above-chromium': '2px',
  'grid-hv-reading-below-chromium': '14px',
}

const EXPECTED_ROUNDED = {
  none: '0',
  DEFAULT: '4px',
  window: '9px',
  full: '9999px',
}

/**
 * Đếm bắt buộc — **17** / 17 / 16 / 4.
 *
 * 🔵 2026-08-14 (Story 2.5b): số màu mỗi theme **16 → 17**. Mệnh đề cũ — *"KHÔNG phải 17:
 * `tm-rule` cùng giá trị hai theme"* — nói về một cách đếm SAI (đếm `tm-rule` thành hai vì nó
 * trùng giá trị), và nó vẫn đúng phần của nó. Cái đổi là một token **thật** được thêm:
 * `draft`, giá trị vạch thứ sáu của UX-DR19. `DESIGN.md:196` cấm thêm token *"cho khớp một
 * con số cũ"* — đây là chiều ngược lại: con số đổi vì có một lý do đo được.
 *
 * ⚠️ `typography` là **17** kể từ Story 1.17 (`ui-md-wrap`, Quyết định #7) — trước đó đã
 * là **16** kể từ Story 1.16 (`source-latin`, Quyết định #6), và **15** kể từ Story 1.14
 * (`ui-md-strong`, AC10), không phải 14 như §Bảng token typography của `DESIGN.md` còn
 * ghi. Cả ba lệch đó CÓ CHỦ Ý và có chữ ký — xem `deviations` trong `tokens.json`. Sửa
 * `DESIGN.md` cho khớp là một lượt riêng của Ice.
 *
 * ⚠️ Con số này đã LÊN 18 rồi XUỐNG lại 17 trong ngày 2026-08-07: token
 * `source-cjk-parallel` được thêm để vá lỗi chồng chữ ở kiểu song song, rồi bị GỠ khi
 * `<ruby>` thay `position: absolute` làm cơ chế âm đọc — ruby chiếm chỗ thật nên không
 * cần một giãn dòng riêng. Ghi lại để lần sau không ai dựng lại token đó.
 *
 * `typography` lên lại 18 với `ui-sm-italic` — token nghiêng thật cho trạng thái rỗng cỡ
 * `ui` 13px, thay cho việc mượn `lookup-example`. Xem `tokens.deviations` trong `tokens.json`.
 *
 * 🔵 2026-10-30 (Ice): `typography` lên 19 với `translation-ref` — bản dịch tham khảo 15px,
 * một bậc dưới `editor` 16px; hàng 15 của bảng `DESIGN.md`.
 *
 * 🔵 2026-10-30 (Ice): `typography` lên 20 với `source-cjk-strong` — chữ Hán đậm 700 ở kiểu
 * Song song, nét thật từ `NotoSerifCJKtc-Bold.otf`; hàng 16 của bảng `DESIGN.md`.
 *
 * 🔵 2026-11-04 (Ice): `source-cjk-strong` gỡ, `typography` về 20. Kiểu Song song dùng lại
 * `source-cjk` ở `line-height: normal`; khoảng cách âm đọc đi qua `--space-grid-hv-reading-*`.
 *
 * 🔵 2026-11-01 (Ice): `typography` lên 21 với `cover-name` — tên Tác phẩm trên bìa 16px / 23px;
 * hàng 17 của bảng `DESIGN.md`.
 */
const EXPECTED_COUNTS = { colorsPerTheme: 46, typography: 20, families: 4 }

// ─────────────────────────────────────────────────────────────────────────────────
// Hằng số của phép kiểm tương phản — ĐÓNG BĂNG, không đọc từ `tokens.json`
//
// 🔴 Lượt rà soát 2026-08-03 chạy thật: khôi phục `colors.dark.surface-accent` về
// `#2c3a3b` (khớp bảng đóng băng nên KHÔNG cần một mục `deviations` nào) rồi hạ
// `tokens.contrast.floors.normal` xuống 3.0 ⇒ cổng in "[dark] 31 cặp đạt AA · thấp nhất
// 4.245:1" và exit 0. 4,5 và 3,0 là hằng số WCAG 2.x, không phải cấu hình dự án.
// ─────────────────────────────────────────────────────────────────────────────────
const CONTRAST_FLOORS = { normal: 4.5, large: 3.0 }
const LARGE_TEXT_MIN_PX = 24

/** Vai quyết định token được phép làm gì. Vai KHÔNG đổi theo theme, và KHÔNG đổi theo tệp. */
const EXPECTED_ROLES = {
  text: ['on-surface', 'on-surface-variant', 'primary', 'on-primary', 'confirmed', 'tm-text', 'lookup-active', 'error', 'on-nav'],
  surface: ['background', 'surface', 'surface-page', 'surface-sunken', 'surface-accent', 'surface-tm', 'primary', 'surface-nav', 'surface-nav-active'],
  stroke: ['outline', 'outline-faint', 'control-rule', 'ornament', 'draft', 'tm-rule', 'caret-rule'],
}

/**
 * 🔴 Danh sách cặp được LOẠI TRỪ, đóng băng.
 *
 * Story chừa sẵn đường thoát này ("một cặp không dùng thì không phải cặp") với điều kiện
 * phải VIẾT RA. Nhưng "viết ra" mà cổng chỉ đòi một chuỗi không rỗng thì nó là van xả áp:
 * lượt rà soát chạy thật — khôi phục `#2c3a3b` rồi CHUYỂN cặp `on-surface-variant` ×
 * `surface-accent` từ `pairs` sang `excluded` với lý do ba chữ "khong dung" ⇒ exit 0, cặp
 * 4,245:1 quay lại sản phẩm. XOÁ thì đỏ, CHUYỂN thì xanh — cùng một hậu quả.
 *
 * Thêm một hàng vào đây là một quyết định thiết kế phải qua rà soát, không phải một
 * lần sửa JSON. Mọi hàng dưới đây đều là hệ quả của cùng một mệnh đề: nền `primary` chỉ
 * mang đúng một màu chữ hợp lệ là `on-primary`, và `on-primary` chỉ đứng trên `primary`.
 */
const EXPECTED_EXCLUDED = new Set([
  'on-primary|background',
  'on-primary|surface',
  'on-primary|surface-sunken',
  'on-primary|surface-accent',
  'on-primary|surface-tm',
  'on-surface|primary',
  'on-surface-variant|primary',
  'primary|primary',
  'confirmed|primary',
  'tm-text|primary',
  'lookup-active|primary',
  'error|primary',
  'on-primary|surface-page',
  'on-primary|surface-nav',
  'on-primary|surface-nav-active',
  'on-nav|background',
  'on-nav|surface',
  'on-nav|surface-page',
  'on-nav|surface-sunken',
  'on-nav|surface-accent',
  'on-nav|surface-tm',
  'on-nav|primary',
  'on-surface|surface-nav',
  'on-surface|surface-nav-active',
  'on-surface-variant|surface-nav',
  'on-surface-variant|surface-nav-active',
  'primary|surface-nav',
  'primary|surface-nav-active',
  'confirmed|surface-nav',
  'confirmed|surface-nav-active',
  'tm-text|surface-nav',
  'tm-text|surface-nav-active',
  'lookup-active|surface-nav',
  'lookup-active|surface-nav-active',
  'error|surface-nav',
  'error|surface-nav-active',
])

/** Màu đã bị loại khỏi vai chữ — phải vắng mặt hoàn toàn. Khoá đóng băng, lý do đọc từ JSON. */
const EXPECTED_BANNED_VALUES = ['#7d766c']

/** Token là màu của NÉT, không bao giờ là màu của chữ — ở cả hai theme. */
const EXPECTED_NEVER_TEXT = ['ornament', 'tm-rule']

// ═════════════════════════════════════════════════════════════════════════════════
// Nạp tokens.json
// ═════════════════════════════════════════════════════════════════════════════════
let tokens
let tokensText = ''
try {
  tokensText = readFileSync(TOKENS_PATH, 'utf8')
  tokens = JSON.parse(tokensText)
} catch (err) {
  abort(`\`${relative(REPO_ROOT, TOKENS_PATH)}\``, err)
}
if (!tokens || typeof tokens !== 'object' || Array.isArray(tokens)) {
  abort(`\`${relative(REPO_ROOT, TOKENS_PATH)}\``, new Error('Gốc tệp phải là một object.'))
}

/** @param {string} k */
const isToken = (k) => k !== '$doc'
/**
 * Dữ liệu động của `tokens.json` (xem `asArray` ngay dưới) — `any` ở giá trị entry là chủ
 * ý, không phải một chỗ bỏ sót kiểu.
 * @param {Record<string, any> | undefined | null} obj
 * @returns {[string, any][]}
 */
const entriesOf = (obj) => Object.entries(obj ?? {}).filter(([k]) => isToken(k))
/** @param {Record<string, any> | undefined | null} obj */
const keysOf = (obj) => entriesOf(obj).map(([k]) => k)
/**
 * Dữ liệu động của `tokens.json` — hình dạng được kiểm LÚC CHẠY (đúng việc của cổng này),
 * không phải lúc biên dịch, nên `any[]` ở đây là chủ ý, không phải một chỗ bỏ sót kiểu.
 * @param {unknown} v
 * @param {string} what
 * @returns {any[]}
 */
const asArray = (v, what) => {
  if (v === undefined || v === null) return []
  if (!Array.isArray(v)) abort(`\`${what}\` trong tokens.json`, new Error('Phải là một mảng.'))
  return v
}

// ═════════════════════════════════════════════════════════════════════════════════
// Đọc cây nguồn MỘT LẦN
//
// ⚠️ Tầm quét là một phần của phán quyết. Trước lượt rà soát 2026-08-03 nó chỉ có
// `.vue`/`.ts`/`.css` dưới `src/`, nên `index.html` ở gốc repo — HÔM NAY đang là vỏ ứng
// dụng và là chỗ tự nhiên nhất để một `<style>` lọt vào — nằm ngoài mọi phép kiểm, cùng
// với `.svg`, `.js`, `.tsx`, `.scss`. Một cổng không nhìn thấy tệp thì không canh được nó.
// ═════════════════════════════════════════════════════════════════════════════════
const CSS_EXT = ['.css', '.scss']
const MARKUP_EXT = ['.vue', '.html', '.htm', '.svg']
const CODE_EXT = ['.ts', '.tsx', '.js', '.jsx', '.mjs', '.cjs']
const SCAN_EXT = [...CSS_EXT, ...MARKUP_EXT, ...CODE_EXT]

/** Tệp ngoài `src/**` vẫn thuộc bề mặt giao diện. `index.html` là vỏ ứng dụng thật. */
const EXTRA_FILES = [join(REPO_ROOT, 'index.html')]

/** @type {string[]} */
const skippedLinks = []

/**
 * ⚠️ `lstatSync`, KHÔNG phải `statSync`: `statSync` giải symlink, nên một liên kết trỏ về
 * thư mục cha làm đệ quy không dừng, và một liên kết gãy ném `ENOENT` bị `abort()` báo
 * thành "cây nguồn không đọc được" — một liên kết hỏng làm sập cả cổng dưới danh nghĩa
 * lỗi hạ tầng. Symlink bị BỎ QUA và ghi tên ra, để việc bỏ qua không im lặng.
 * @param {string} dir
 * @param {string[]} out
 * @param {Set<string>} seen
 * @returns {string[]}
 */
function walk(dir, out = [], seen = new Set()) {
  let key
  try {
    key = realpathSync(dir)
  } catch {
    key = dir
  }
  if (seen.has(key)) return out
  seen.add(key)
  for (const name of readdirSync(dir)) {
    const full = join(dir, name)
    const st = lstatSync(full)
    if (st.isSymbolicLink()) {
      skippedLinks.push(relative(REPO_ROOT, full))
      continue
    }
    if (st.isDirectory()) walk(full, out, seen)
    else if (SCAN_EXT.some((e) => name.toLowerCase().endsWith(e))) out.push(full)
  }
  return out
}

let files = []
try {
  files = walk(SRC_ROOT).sort()
  for (const extra of EXTRA_FILES) if (existsSync(extra)) files.push(extra)
} catch (err) {
  abort('cây nguồn `src/**`', err)
}
{
  const v = judgeFloor(FILE_FLOOR, files.length, 'FILE_FLOOR', 'tệp trong tầm quét')
  if (!v.ok) abort('cây nguồn `src/**`', new Error(v.message))
}

/** `src/tokens/**` là nơi màu ĐƯỢC PHÉP viết thẳng — đó là định nghĩa của chúng. */
const TOKENS_DIR_PREFIX = `src${sep}tokens${sep}`
/** @param {string} f */
const rel = (f) => relative(REPO_ROOT, f)
/** @param {string} f */
const isTokenSource = (f) => rel(f).startsWith(TOKENS_DIR_PREFIX)

/** BRAND.md §Logo forbids recolouring the logo, so its SVG keeps its own `fill` values. */
const BRAND_ASSET_DIR_PREFIX = `src${sep}assets${sep}brand${sep}`
/** @param {string} relPath */
const isBrandAssetPath = (relPath) =>
  relPath.startsWith(BRAND_ASSET_DIR_PREFIX) && relPath.toLowerCase().endsWith('.svg')
/** @param {string} f */
const isBrandAsset = (f) => isBrandAssetPath(rel(f))

const componentFiles = files.filter((f) => !isTokenSource(f))
{
  const v = judgeFloor(COMPONENT_FILE_FLOOR, componentFiles.length, 'COMPONENT_FILE_FLOOR', 'tệp component ngoài `src/tokens/**`')
  if (!v.ok) {
    abort(
      'quần thể component',
      new Error(
        `${v.message}\n` +
          'Kiểm B và B2 chỉ cưỡng chế trên quần thể này. `FILE_FLOOR` không thay được sàn này: ' +
          'khi `src/tokens/` mọc thêm tệp thì cây vẫn qua sàn trong khi số component về 0.',
      ),
    )
  }
}

// ── Che comment/chuỗi, phân tích khối CSS, `style=""` trong markup ───────────────
//
// `blankRange` · `maskCommentsAndStrings` · `lineOf` · `parseCssBlocks` · `inlineStyleBlocks`
// sống ở `scripts/lib/tokens-scan.mjs` (Decision 1, Story 11.1 lot C, L117) — cùng lý do
// `commands-scan.mjs` tồn tại: chúng không đụng `fs`/`process.exit` nên an toàn để
// `tests/frontend/checkTokensScan.test.ts` `import()` trực tiếp, còn bản thân tệp này thì
// không (top-level `await`, `process.exit`). Xem doc-comment đầy đủ của từng hàm tại đó.

/**
 * @param {string} file
 * @param {string} text
 */
function parseSource(file, text) {
  const low = file.toLowerCase()
  const isCss = CSS_EXT.some((e) => low.endsWith(e))
  const isMarkup = MARKUP_EXT.some((e) => low.endsWith(e))

  /** Vùng CSS thật của tệp: cả tệp `.css`, hoặc từng khối `<style>` của markup.
   * @type {{start: number, end: number}[]} */
  const cssRegions = []
  if (isCss) cssRegions.push({ start: 0, end: text.length })
  else if (isMarkup) {
    // ⚠️ `</style>` khớp KHÔNG phân biệt hoa thường và cho phép khoảng trắng — bản trước
    // dùng `indexOf('</style>')`, nên `</STYLE>` làm vùng kéo tới hết tệp và một `<style>`
    // sau đó mở một vùng chồng lấn được phân tích hai lần.
    const open = /<style[^>]*>/gi
    let m
    while ((m = open.exec(text))) {
      const start = m.index + m[0].length
      const close = /<\/\s*style\s*>/gi
      close.lastIndex = start
      const c = close.exec(text)
      const end = c ? c.index : text.length
      cssRegions.push({ start, end })
      open.lastIndex = end
    }
  }

  const { masked, comments } = maskCommentsAndStrings(text, { cssRanges: cssRegions })

  /** @type {CssBlock[]} */
  const blocks = []
  for (const r of cssRegions) {
    // Giữ offset tuyệt đối bằng cách đệm khoảng trắng phía trước vùng.
    const padded = ' '.repeat(r.start) + masked.slice(r.start, r.end)
    blocks.push(...parseCssBlocks(padded, file))
  }
  if (isMarkup) blocks.push(...inlineStyleBlocks(text, file))

  return { file, text, masked, comments, blocks, isMarkup, isCss, cssRegions }
}

const parsed = files.map((file) => {
  let text
  try {
    text = readFileSync(file, 'utf8')
  } catch (err) {
    abort(`tệp \`${rel(file)}\``, err)
  }
  return parseSource(file, text)
})

const allDecls = parsed.flatMap((p) =>
  p.blocks.flatMap((b) => b.decls.map((d) => ({ ...d, file: p.file, text: p.text }))),
)
/** @param {DeclWithFile} d */
const where = (d) => `${rel(d.file)}:${lineOf(d.text, d.index)}`

/**
 * Miễn trừ có tên: một comment `/* aura-allow-<gì>: <lý do> *\/` trong phạm vi một dòng.
 * @param {{ text: string, comments: { text: string, index: number }[] }} p
 * @param {number} index
 * @param {string} kind
 * @returns {boolean}
 */
const exemptAt = (p, index, kind) => {
  const line = lineOf(p.text, index)
  const re = new RegExp(`aura-allow-${kind}\\s*:\\s*(?!\\*\\/)\\S`)
  return p.comments.some((c) => re.test(c.text) && Math.abs(lineOf(p.text, c.index) - line) <= 1)
}

/** @type {[RegExp, string][]} */
const CUSTOM_PROP_SHADOW_OPACITY_ZINDEX_SUFFIX = [
  [/-box-shadow$/, 'box-shadow'],
  [/-text-shadow$/, 'text-shadow'],
  [/-opacity$/, 'opacity'],
  [/-z-index$/, 'z-index'],
]

/**
 * Một biến TUỲ CHỈNH (`--dv-floating-box-shadow`, …) mang
 * TÊN của thuộc tính nó phục vụ ở HẬU TỐ, nên Kiểm D/F trước đây không thấy nó: `d.prop` là
 * `--dv-floating-box-shadow`, không khớp `box-shadow`. Phân loại theo hậu tố đưa nó vào
 * ĐÚNG Kiểm mà giá trị của nó lẽ ra phải qua. Một thuộc tính CSS thật (không `--`) trả về
 * chính nó, không đổi hành vi hiện có.
 * @param {string} prop
 * @returns {string}
 */
function classifyCustomProp(prop) {
  if (!prop.startsWith('--')) return prop
  for (const [re, kind] of CUSTOM_PROP_SHADOW_OPACITY_ZINDEX_SUFFIX) if (re.test(prop)) return kind
  return prop
}

// ═════════════════════════════════════════════════════════════════════════════════
// Tương phản WCAG 2.x
// ═════════════════════════════════════════════════════════════════════════════════

// ⚠️ Tự kiểm công thức TRƯỚC khi tin bất cứ con số nào nó phát ra. `DESIGN.md §Sàn
// tương phản` công bố 5,2:1 cho `on-surface-variant #6b6459` trên nền giấy `#f4f1ea`;
// một cài đặt đúng phải tái lập được 5,18. Sai ở đây thì mọi phán quyết của Kiểm C là
// rác — và rác đi kèm hai chữ số thập phân trông rất thuyết phục.
{
  const probe = contrast('#6b6459', '#f4f1ea')
  if (Math.abs(probe - 5.18) > 0.02) {
    abort(
      'phép tự kiểm công thức tương phản',
      new Error(
        `contrast('#6b6459', '#f4f1ea') = ${probe.toFixed(4)}, kỳ vọng ≈ 5,18 ` +
          '(con số DESIGN.md công bố là 5,2). Công thức luminance đã hỏng.',
      ),
    )
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm A — đủ token, đúng giá trị (AC1)')
// ═════════════════════════════════════════════════════════════════════════════════

/**
 * Mọi chỗ lệch khỏi bảng đóng băng phải có mục ở `deviations`, KÈM LÝ DO.
 *
 * 🔴 Bản trước chỉ đối chiếu `designValue`/`value` — `question` và `reason` không hề được
 * đọc. Lượt rà soát chạy thật: đổi `colors.light.primary` rồi thêm một mục deviation
 * KHÔNG có trường `reason` nào ⇒ exit 0. Sổ deviation vừa *ghi nhận* vừa *cấp phép*, và
 * phần cấp phép không đòi gì cả.
 */
/** @type {Map<string, any>} */
const deviations = new Map(asArray(tokens.deviations, 'deviations').map((d) => [d?.path, d]))
/** @type {Set<string>} */
const deviationsUsed = new Set()

/**
 * @param {string} path
 * @param {unknown} wantV
 * @param {unknown} gotV
 * @returns {boolean}
 */
const deviationOk = (path, wantV, gotV) => {
  const dev = deviations.get(path)
  if (!dev) return false
  if (String(dev.designValue) !== String(wantV) || String(dev.value) !== String(gotV)) return false
  const reason = String(dev.reason ?? '').trim()
  const question = String(dev.question ?? '').trim()
  if (!reason || !question) {
    fail(`deviation \`${path}\` thiếu \`${!question ? 'question' : 'reason'}\` — một chỗ lệch không có lý do là một chỗ lệch không được phép`)
    detail('Sổ `deviations` là bằng chứng, không phải công tắc. Mỗi mục phải nêu ai quyết và vì sao.')
    return false
  }
  deviationsUsed.add(path)
  return true
}

/**
 * @param {string} group
 * @param {Record<string, unknown>} expected
 * @param {Record<string, unknown> | undefined} actual
 * @param {(v: unknown) => any} [pick]
 * @returns {number}
 */
function compare(group, expected, actual, pick = (v) => v) {
  const safeActual = actual ?? {}
  const expKeys = Object.keys(expected)
  const actKeys = keysOf(safeActual)
  const missing = expKeys.filter((k) => !actKeys.includes(k))
  const extra = actKeys.filter((k) => !expKeys.includes(k))
  let bad = 0

  if (missing.length) {
    fail(`${group}: thiếu ${missing.length} token — ${missing.join(', ')}`)
    bad += missing.length
  }
  /**
   * 🔴 TOKEN THỪA — token có trong `tokens.json` mà bảng của `DESIGN.md` KHÔNG có.
   *
   * ⚠️ Đây là một chỗ lệch THẬT và nó phải đi qua sổ `deviations` như mọi chỗ lệch khác.
   * Story 1.14 · AC10 là lần đầu tiên ca này xảy ra (`typography.ui-md-strong`), và
   * đường thoát dễ mà nó mở ra rất đắt: **thêm hàng vào bảng đóng băng ngay trên**. Làm
   * vậy là để bảng — thứ khối chú thích ở đầu tệp gọi là *"bản chép ĐỘC LẬP thứ hai của
   * DESIGN.md"* — lặng lẽ trôi khỏi `DESIGN.md`, và người sau đối chiếu hai bên sẽ thấy
   * lệch mà không có gì nói vì sao. Hai bản chép chỉ bắt được lỗi khi cả hai còn chép
   * cùng một thứ.
   *
   * ⇒ Bảng đóng băng ở lại đúng 16 hàng của `DESIGN.md`. Hàng thứ 17 sống trong
   * `tokens.json` và **được cấp phép bằng một mục `deviations` có `question` và `reason`
   * không rỗng** — tức một chữ ký, đúng như khối chú thích đầu bảng đòi.
   *
   * Quy ước `designValue`/`value` cho ca này, để mục deviation đọc được thành câu:
   *   designValue: "(không có trong bảng)"   value: "(token mới)"
   */
  const EXTRA_WANT = '(không có trong bảng)'
  const EXTRA_GOT = '(token mới)'
  const unsigned = extra.filter((k) => !deviationOk(`${group}.${k}`, EXTRA_WANT, EXTRA_GOT))
  for (const k of extra.filter((x) => !unsigned.includes(x))) {
    pass(`${group}.${k} — token NGOÀI bảng DESIGN.md, có deviation ký tên`)
  }
  if (unsigned.length) {
    fail(`${group}: thừa ${unsigned.length} token KHÔNG có chữ ký — ${unsigned.join(', ')}`)
    detail('Đừng thêm token để cho khớp một con số cũ. Mọi token mới phải qua Kiểm C.')
    detail(
      `Và đừng thêm hàng vào bảng đóng băng ở đầu tệp này: khai một mục \`deviations\` ` +
        `\`{ path: "${group}.${unsigned[0]}", designValue: "${EXTRA_WANT}", value: "${EXTRA_GOT}", question, reason }\`.`,
    )
    bad += unsigned.length
  }

  for (const key of expKeys) {
    if (missing.includes(key)) continue
    const want = expected[key]
    const got = pick(safeActual[key])
    if (want !== null && typeof want === 'object') {
      for (const [field, wantV] of Object.entries(want)) {
        const gotV = got?.[field] === undefined ? undefined : String(got[field])
        if (gotV === String(wantV)) continue
        if (deviationOk(`${group}.${key}.${field}`, wantV, gotV)) continue
        fail(`${group}.${key}.${field} = ${gotV} — bảng DESIGN.md ghi ${wantV}`)
        bad += 1
      }
    } else if (String(got) !== String(want)) {
      if (deviationOk(`${group}.${key}`, want, got)) continue
      fail(`${group}.${key} = ${got} — bảng DESIGN.md ghi ${want}`)
      bad += 1
    }
  }
  if (bad === 0) pass(`${group}: ${expKeys.length} token, khớp bảng DESIGN.md`)
  return bad
}

compare('colors.light', EXPECTED_COLORS_LIGHT, tokens.colors?.light)
compare('colors.dark', EXPECTED_COLORS_DARK, tokens.colors?.dark)
compare('typography', EXPECTED_TYPOGRAPHY, tokens.typography)
compare('families', EXPECTED_FAMILIES, tokens.families)
compare('spacing', EXPECTED_SPACING, tokens.spacing)
compare('rounded', EXPECTED_ROUNDED, tokens.rounded)
// DESIGN.md has no shadow table: every shadow token is an extra that the `deviations` ledger signs.
compare('shadows.light', {}, tokens.shadows?.light)
compare('shadows.dark', {}, tokens.shadows?.dark)
{
  const light = keysOf(tokens.shadows?.light).join(',')
  const dark = keysOf(tokens.shadows?.dark).join(',')
  if (light === dark) pass(`shadows: hai theme khai cùng ${keysOf(tokens.shadows?.light).length} token`)
  else fail(`shadows: theme sáng khai [${light}], theme tối khai [${dark}] — phải cùng một tập`)
}

// Đếm tường minh — mệnh đề 16/16/14/4 của AC1.
const counts = [
  ['colors.light', keysOf(tokens.colors?.light).length, EXPECTED_COUNTS.colorsPerTheme],
  ['colors.dark', keysOf(tokens.colors?.dark).length, EXPECTED_COUNTS.colorsPerTheme],
  ['typography', keysOf(tokens.typography).length, EXPECTED_COUNTS.typography],
  ['families', keysOf(tokens.families).length, EXPECTED_COUNTS.families],
]
for (const [name, got, want] of counts) {
  if (got === want) pass(`đếm ${name} = ${got}`)
  else fail(`đếm ${name} = ${got}, phải là ${want}`)
}

// Hình dạng giá trị màu — điều kiện để Kiểm C tính được gì đó có thật.
let shapeBad = 0
for (const theme of ['light', 'dark']) {
  for (const [name, value] of entriesOf(tokens.colors?.[theme])) {
    if (!HEX6_RE.test(String(value))) {
      fail(`colors.${theme}.${name} = \`${value}\` — phải là \`#rrggbb\` sáu chữ số`)
      detail('`#abc`, `rgb(…)` và tên màu làm phép tính tương phản ra `NaN`, và `NaN < 4.5` là `false`.')
      shapeBad += 1
    }
  }
}
if (shapeBad === 0) pass('92 giá trị màu đều đúng hình dạng `#rrggbb`')

// Mọi deviation đã khai phải THẬT SỰ được dùng. Một mục thừa nghĩa là hoặc ai đó đã
// lặng lẽ khôi phục giá trị gốc mà quên gỡ mục, hoặc mục được viết ra để chừa sẵn chỗ
// cho một lần lệch tương lai — cả hai đều làm sổ deviation mất giá trị làm bằng chứng.
for (const [path, dev] of deviations) {
  if (deviationsUsed.has(path)) {
    pass(`deviation đã khai và đang áp: ${path} (${dev.designValue} → ${dev.value})`)
  } else {
    fail(`deviation \`${path}\` khai trong tokens.json nhưng KHÔNG khớp chỗ lệch nào`)
    detail('Gỡ mục thừa, hoặc sửa `designValue`/`value` cho đúng chỗ lệch thật.')
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm B — màu viết thẳng trong component bị từ chối (AC2)')
// ═════════════════════════════════════════════════════════════════════════════════
//
// Chỉ quét hex là bỏ lọt bốn cú pháp: `rgb(43 39 35)` · `hsl(30 10% 15%)` ·
// `color(display-p3 …)` · và TÊN MÀU CSS. Cả bốn đều là màu viết thẳng.

const NAMED_COLORS = new Set(
  ('aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue ' +
    'blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk ' +
    'crimson cyan darkblue darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki ' +
    'darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen ' +
    'darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue ' +
    'dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite ' +
    'gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki ' +
    'lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan ' +
    'lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen ' +
    'lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen ' +
    'magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen ' +
    'mediumslateblue mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream ' +
    'mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid ' +
    'palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum ' +
    'powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown ' +
    'seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen ' +
    'steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow ' +
    'yellowgreen ' +
    // Màu HỆ THỐNG CSS — cũng là màu viết thẳng, và tệ hơn: chúng phớt lờ theme của
    // ứng dụng và đi theo theme của hệ điều hành, nên hai người dùng thấy hai giao diện.
    'canvas canvastext linktext visitedtext activetext buttonface buttontext buttonborder ' +
    'field fieldtext highlight highlighttext selecteditem selecteditemtext mark marktext ' +
    'graytext accentcolor accentcolortext').split(' '),
)

/**
 * Cú pháp màu chữ-và-số.
 *
 * ⚠️ Độ dài hex là 3, 4, 6 hoặc 8 — KHÔNG phải `{3,8}`. Bản trước bắt mọi dãy 3–8 ký tự
 * hex, nên `document.querySelector('#faded')` bị báo là màu viết thẳng (đã chạy thật).
 * Comment ở đầu tệp cảnh báo *"một cổng chỉ đường sai sẽ bị người sau thêm ngoại lệ cho
 * tới khi nó không bắt được gì"* — dương tính giả là cái đòn bẩy đó.
 *
 * `#dad` và `#decade` vẫn là hex hợp lệ nên vẫn khớp; đường ra cho chúng là miễn trừ CÓ
 * TÊN `/* aura-allow-literal: <lý do> *\/`, không phải nới regex.
 */
const LITERAL_COLOR_RE =
  /#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{4}|[0-9a-fA-F]{3})(?![0-9a-zA-Z_-])|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color|color-mix|device-cmyk)\s*\(/g

/** Thuộc tính mà giá trị BẮT BUỘC là một tham chiếu token — dạng danh sách CHO PHÉP. */
const PURE_COLOR_PROPS = new Set([
  'color',
  'background-color',
  'border-color',
  'border-top-color',
  'border-right-color',
  'border-bottom-color',
  'border-left-color',
  'outline-color',
  'fill',
  'stroke',
  'caret-color',
  'accent-color',
  'text-decoration-color',
  'column-rule-color',
  '-webkit-text-fill-color',
  '-webkit-text-stroke-color',
])

/** Thuộc tính có thể CHỨA màu trong một giá trị ghép. Chỉ áp phần danh sách CẤM. */
const COMPOSITE_COLOR_PROPS = new Set([
  'background',
  'border',
  'border-top',
  'border-right',
  'border-bottom',
  'border-left',
  'outline',
  'column-rule',
  'text-decoration',
  'scrollbar-color',
  'background-image',
])

const ALLOWED_COLOR_KEYWORDS = new Set([
  'inherit',
  'initial',
  'unset',
  'revert',
  'revert-layer',
  'currentcolor',
  'transparent',
  'none',
])

/**
 * `!important` là chỉ thị ưu tiên, không phải một phần của giá trị.
 * @param {string} v
 * @returns {string}
 */
const stripImportant = (v) => v.replace(/\s*!\s*important\s*$/i, '').trim()

/**
 * Tách giá trị thành các phần ở TẦNG NGOÀI — `border-color` hợp lệ nhận 1..4 giá trị.
 * @param {string} value
 * @returns {string[]}
 */
function topLevelParts(value) {
  /** @type {string[]} */
  const parts = []
  let depth = 0
  let buf = ''
  for (const ch of value) {
    if (ch === '(') depth += 1
    if (ch === ')') depth -= 1
    if (depth === 0 && /\s/.test(ch)) {
      if (buf.trim()) parts.push(buf.trim())
      buf = ''
    } else buf += ch
  }
  if (buf.trim()) parts.push(buf.trim())
  return parts
}

const COLOR_VAR_RE = /^var\(\s*--(?:color|panel-border-color)[a-z0-9-]*\s*(?:,[\s\S]*)?\)$/

let bLiteral = 0
let bAllowlist = 0
const componentDecls = allDecls.filter((d) => !isTokenSource(d.file))

for (const d of componentDecls) {
  const value = stripImportant(d.value)
  // Danh sách CẤM — sáu cú pháp chữ-và-số, ở bất kỳ thuộc tính nào.
  const hits = value.match(LITERAL_COLOR_RE)
  if (hits) {
    fail(`${where(d)} — màu viết thẳng trong \`${d.prop}: ${d.value}\` (${[...new Set(hits)].join(', ')})`)
    bLiteral += 1
  }
  // Tên màu CSS: chỉ soi giá trị của thuộc tính màu, và bỏ qua phần trong `var(…)`.
  if (PURE_COLOR_PROPS.has(d.prop) || COMPOSITE_COLOR_PROPS.has(d.prop)) {
    const outsideVar = value.replace(/var\([^)]*\)/g, ' ')
    for (const word of outsideVar.toLowerCase().match(/[a-z-]+/g) ?? []) {
      if (NAMED_COLORS.has(word) && !ALLOWED_COLOR_KEYWORDS.has(word)) {
        fail(`${where(d)} — tên màu CSS viết thẳng: \`${d.prop}: ${d.value}\` (\`${word}\`)`)
        bLiteral += 1
      }
    }
  }
  // Danh sách CHO PHÉP — `config_invariants.rs:92-94`: "một danh sách cấm chỉ chặn được
  // những hình dạng ai đó đã nghĩ ra". Ở thuộc tính màu thuần thì hỏi ngược lại được:
  // token nào đang được dùng ở đây?
  if (PURE_COLOR_PROPS.has(d.prop)) {
    const parts = topLevelParts(value.toLowerCase())
    const ok =
      parts.length > 0 &&
      parts.length <= 4 &&
      parts.every((p) => COLOR_VAR_RE.test(p) || ALLOWED_COLOR_KEYWORDS.has(p))
    if (!ok) {
      fail(`${where(d)} — \`${d.prop}\` phải là \`var(--color-…)\` hoặc từ khoá cho phép, đang là \`${d.value}\``)
      bAllowlist += 1
    }
  }
}

// Mã (`.ts`, `<script>` của markup) không có khối CSS nhưng vẫn dựng được màu bằng chuỗi.
// ⚠️ Vùng CSS bị LOẠI khỏi lượt quét này — nó đã được quét ở tầng khai báo phía trên.
// Bản trước dùng `scanned[m.index] === undefined` để làm việc đó, nhưng vùng `<style>`
// được thay bằng khoảng trắng CÙNG ĐỘ DÀI nên điều kiện đó không bao giờ đúng: một màu
// trong `<style>` của `.vue` bị báo BA lần và `failures` đếm vi phạm mà gọi là "phép kiểm".
let bTs = 0
for (const p of parsed) {
  if (isTokenSource(p.file) || isBrandAsset(p.file) || p.isCss) continue
  /** @param {number} i */
  const inCss = (i) => p.cssRegions.some((r) => i >= r.start && i < r.end)
  const re = new RegExp(LITERAL_COLOR_RE.source, 'g')
  /** @type {RegExpExecArray | null} */
  let m
  while ((m = re.exec(p.text))) {
    const match = m
    if (inCss(match.index)) continue
    const inComment = p.comments.some((c) => match.index >= c.index && match.index < c.index + c.text.length)
    if (inComment) continue
    if (exemptAt(p, match.index, 'literal')) {
      pass(`${rel(p.file)}:${lineOf(p.text, match.index)} — \`${match[0]}\` có miễn trừ có tên`)
      continue
    }
    fail(`${rel(p.file)}:${lineOf(p.text, match.index)} — màu viết thẳng trong mã: \`${match[0]}\``)
    detail('Nếu đây là một selector/anchor chứ không phải màu: thêm `/* aura-allow-literal: <lý do> */`.')
    bTs += 1
  }
}

{
  /** @type {[string, boolean][]} */
  const cases = [
    ['src/assets/brand/thoixao-lockup-dark.svg', true],
    ['src/assets/brand/nested/mark.SVG', true],
    ['src/assets/other/thoixao-lockup-dark.svg', false],
    ['src/assets/brandx/mark.svg', false],
    ['src/components/brand/mark.svg', false],
    ['src/assets/brand/Panel.vue', false],
  ]
  let bBrandBad = 0
  for (const [relPath, want] of cases) {
    const got = isBrandAssetPath(relPath.split('/').join(sep))
    if (got !== want) {
      fail(`tự kiểm miễn trừ thư mục brand — \`${relPath}\`: mong ${want ? 'MIỄN' : 'ĐỎ'}, nhận ${got ? 'MIỄN' : 'ĐỎ'}`)
      bBrandBad += 1
    }
  }
  if (bBrandBad === 0) {
    const exempt = parsed.filter((p) => isBrandAsset(p.file))
    if (exempt.length === 0) fail('tự kiểm miễn trừ thư mục brand — không tệp SVG thật nào được miễn: miễn trừ đã chết')
    else pass(`tự kiểm miễn trừ thư mục brand — ${cases.length} ca; ${exempt.length} tệp SVG thật được miễn: ${exempt.map((p) => rel(p.file)).join(', ')}`)
  }
}

// B2 — CỠ CHỮ viết thẳng. Cùng lập luận với màu: thứ cần kiểm tập trung thì không được
// rải rác. Không có phép kiểm này thì `App.vue:37-38` (`font-family: ui-monospace,
// monospace` + `font-size: 0.8125rem`) đứng yên trong cây nguồn qua chín epic.
const TYPE_PROPS = new Set([
  'font',
  'font-family',
  'font-size',
  'line-height',
  'font-weight',
  'font-style',
  'letter-spacing',
  'font-synthesis',
  'font-stretch',
  'font-variant',
  'font-size-adjust',
  'font-variation-settings',
])
const ALLOWED_TYPE_KEYWORDS = new Set(['inherit', 'initial', 'unset', 'revert', 'revert-layer', 'normal'])
let bType = 0
for (const d of componentDecls) {
  if (!TYPE_PROPS.has(d.prop)) continue
  if (d.prop === 'font') {
    fail(`${where(d)} — \`font\` shorthand không chở được \`letter-spacing\`/\`font-synthesis\`; dùng bảy biến của token`)
    bType += 1
    continue
  }
  const v = stripImportant(d.value).toLowerCase()
  const ok = /^var\(\s*--[a-z0-9-]+\s*(?:,[\s\S]*)?\)$/.test(v) || ALLOWED_TYPE_KEYWORDS.has(v)
  if (!ok) {
    fail(`${where(d)} — cỡ/họ chữ viết thẳng: \`${d.prop}: ${d.value}\``)
    detail('Mọi cỡ chữ đến từ token: `var(--font-…)` · `var(--face-…)` · `var(--leading-…)` …')
    bType += 1
  }
}

// Miễn trừ `src/tokens/**` là điều kiện của Kiểm B, nhưng một miễn trừ không được soi
// là một chỗ mù. Hôm nay nó RỖNG — giá trị màu sống trong `tokens.json` (không phải tệp
// được quét), còn `.ts`/`.css` của tầng token chỉ đọc lại chúng. Khẳng định điều đó
// thành một phép kiểm để nó không lặng lẽ thôi đúng.
/** @type {string[]} */
const tokenLayerLiterals = []
for (const p of parsed) {
  if (!isTokenSource(p.file)) continue
  const re = new RegExp(LITERAL_COLOR_RE.source, 'g')
  /** @type {RegExpExecArray | null} */
  let m
  while ((m = re.exec(p.text))) {
    const match = m
    const inComment = p.comments.some((c) => match.index >= c.index && match.index < c.index + c.text.length)
    if (!inComment) tokenLayerLiterals.push(`${rel(p.file)}:${lineOf(p.text, match.index)} \`${match[0]}\``)
  }
}

if (bLiteral + bAllowlist + bTs + bType === 0) {
  pass(
    `không màu viết thẳng — ${componentDecls.length} khai báo CSS trên ${componentFiles.length} tệp component`,
  )
  pass('không cỡ/họ chữ viết thẳng trong component (B2)')
  if (tokenLayerLiterals.length) {
    detail(`miễn trừ \`src/tokens/**\` đang che ${tokenLayerLiterals.length} giá trị: ${tokenLayerLiterals.join(' · ')}`)
  } else {
    pass('miễn trừ `src/tokens/**` hiện RỖNG — giá trị màu chỉ sống trong `tokens.json`')
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm C — tương phản WCAG AA, cả hai theme (AC3)')
// ═════════════════════════════════════════════════════════════════════════════════

const cfg = tokens.contrast ?? {}
let cBad = 0

// C0 — vai và ngưỡng phải khớp bảng đóng băng. `tokens.json` được phép NHẮC LẠI chúng cho
// người đọc, nhưng không được là nơi phán quyết đọc chúng ra.
{
  for (const [name, want] of Object.entries(EXPECTED_ROLES)) {
    const got = asArray(tokens.roles?.[name], `roles.${name}`).map(String)
    if (got.join('|') !== want.join('|')) {
      fail(`roles.${name} lệch bảng đóng băng — đang là [${got.join(', ')}], phải là [${want.join(', ')}]`)
      cBad += 1
    }
  }
  const fl = cfg.floors ?? {}
  if (Number(fl.normal) !== CONTRAST_FLOORS.normal || Number(fl.large) !== CONTRAST_FLOORS.large) {
    fail(
      `contrast.floors trong tokens.json (${JSON.stringify(fl)}) không khớp hằng số WCAG đóng băng ` +
        `(${JSON.stringify(CONTRAST_FLOORS)})`,
    )
    detail('Sàn AA không phải cấu hình dự án. Sửa cho khớp, hoặc gỡ khỏi tokens.json.')
    cBad += 1
  }
  if (Number(cfg.largeTextMinPx) !== LARGE_TEXT_MIN_PX) {
    fail(`contrast.largeTextMinPx = ${cfg.largeTextMinPx}, hằng số đóng băng là ${LARGE_TEXT_MIN_PX}`)
    cBad += 1
  }
  if (cBad === 0) pass(`vai và ngưỡng khớp bảng đóng băng — sàn ${CONTRAST_FLOORS.normal}:1 / ${CONTRAST_FLOORS.large}:1`)
}

// C1 — ĐẦY ĐỦ, và danh sách LOẠI TRỪ là danh sách ĐÓNG BĂNG.
// Đây là phép kiểm quan trọng nhất của Kiểm C: một danh sách tự rút gọn để cho xanh
// là đúng thứ AD-34 tồn tại để chặn — và "rút gọn" gồm cả việc CHUYỂN sang `excluded`.
{
  const pairs = asArray(cfg.pairs, 'contrast.pairs')
  const excluded = asArray(cfg.excluded, 'contrast.excluded')
  const declared = new Map()
  for (const p of pairs) declared.set(`${p.fg}|${p.bg}`, 'checked')

  const seenExcluded = new Set()
  for (const p of excluded) {
    const key = `${p.fg}|${p.bg}`
    seenExcluded.add(key)
    if (!EXPECTED_EXCLUDED.has(key)) {
      fail(`cặp loại trừ \`${p.fg}\` × \`${p.bg}\` KHÔNG có trong danh sách đóng băng của script`)
      detail('Loại một cặp là quyết định thiết kế, không phải một lần sửa JSON. Đưa qua rà soát trước.')
      cBad += 1
    }
    if (!String(p.reason ?? '').trim()) {
      fail(`cặp loại trừ \`${p.fg}\` × \`${p.bg}\` KHÔNG có lý do — im lặng bỏ một cặp là FAIL`)
      cBad += 1
    }
    declared.set(key, 'excluded')
  }
  for (const key of EXPECTED_EXCLUDED) {
    if (!seenExcluded.has(key)) {
      fail(`cặp loại trừ \`${key.replace('|', '` × `')}\` có trong script nhưng biến mất khỏi tokens.json`)
      cBad += 1
    }
  }

  const missing = []
  for (const fg of EXPECTED_ROLES.text) {
    for (const bg of EXPECTED_ROLES.surface) {
      if (!declared.has(`${fg}|${bg}`)) missing.push(`${fg} × ${bg}`)
    }
  }
  if (missing.length) {
    fail(`${missing.length} tổ hợp (chữ × nền) chưa khai ở \`pairs\` cũng chưa ở \`excluded\``)
    missing.forEach((m) => detail(m))
    cBad += missing.length
  } else {
    const n = EXPECTED_ROLES.text.length * EXPECTED_ROLES.surface.length
    pass(`đầy đủ: ${n} tổ hợp = ${pairs.length} cặp kiểm + ${excluded.length} cặp loại trừ đóng băng`)
  }
}

// C2 — tỉ lệ thật, cả hai theme.
for (const theme of ['light', 'dark']) {
  const palette = tokens.colors?.[theme] ?? {}
  let worst = { ratio: Infinity, label: '' }
  let themeBad = 0
  const pairs = asArray(cfg.pairs, 'contrast.pairs')
  for (const pair of pairs) {
    const fg = palette[pair.fg]
    const bg = palette[pair.bg]
    if (!fg || !bg) {
      fail(`cặp \`${pair.fg}\` × \`${pair.bg}\` trỏ tới token không tồn tại ở theme ${theme}`)
      themeBad += 1
      continue
    }
    // Sàn 3:1 chỉ dành cho chữ lớn, và một cặp muốn dùng nó phải NÊU TÊN token cỡ ≥ 24px.
    // Không có điều kiện này thì "large" trở thành cái van xả áp cho mọi cặp trượt.
    let floor = CONTRAST_FLOORS.normal
    if (pair.floor === 'large') {
      const t = tokens.typography?.[pair.token ?? '']
      const px = parseFloat(String(t?.fontSize ?? '0'))
      const bold = parseInt(String(t?.fontWeight ?? '400'), 10) >= 700
      const qualifies = px >= LARGE_TEXT_MIN_PX || (bold && px >= 18.66)
      if (!qualifies) {
        fail(
          `cặp \`${pair.fg}\` × \`${pair.bg}\` khai sàn "large" nhưng không nêu được token ` +
            `cỡ ≥ ${LARGE_TEXT_MIN_PX}px (đang là \`${pair.token ?? 'không khai'}\`)`,
        )
        themeBad += 1
      } else floor = CONTRAST_FLOORS.large
    }
    let r
    try {
      r = contrast(fg, bg)
    } catch (err) {
      fail(`cặp \`${pair.fg}\` × \`${pair.bg}\` [${theme}] không tính được: ${errorMessage(err)}`)
      themeBad += 1
      continue
    }
    if (r < worst.ratio) worst = { ratio: r, label: `${pair.fg} × ${pair.bg}` }
    if (r < floor) {
      fail(`[${theme}] ${pair.fg} (${fg}) trên ${pair.bg} (${bg}) = ${r.toFixed(3)}:1 — dưới sàn ${floor}:1`)
      themeBad += 1
    }
  }
  if (themeBad === 0) {
    pass(`[${theme}] ${pairs.length} cặp đạt AA · thấp nhất ${worst.ratio.toFixed(3)}:1 (${worst.label})`)
  }
  cBad += themeBad
}

// C3 — màu đã loại phải VẮNG MẶT hoàn toàn khỏi bề mặt giao diện.
//
// ⚠️ `tokens.json` NẰM TRONG tầm quét ở đây, dù nó không phải tệp `.css`/`.ts`. Mệnh đề
// của AC3 là "vắng mặt hoàn toàn"; một màu đã loại quay lại làm GIÁ TRỊ của một token là
// đúng chỗ tệ nhất, và đó là chỗ duy nhất lượt quét cũ không nhìn thấy.
/** @param {string} s */
const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

/**
 * Che ĐÚNG khối `"bannedColorValues": { … }` trong văn bản `tokens.json`.
 *
 * Chính chỗ khai lệnh cấm là nơi duy nhất được phép viết ra giá trị bị cấm — nếu không
 * thì lệnh cấm tự làm mình đỏ. Đừng nới bằng cách bỏ `tokens.json` khỏi tầm quét:
 * một màu đã loại quay lại làm GIÁ TRỊ của một token là đúng chỗ tệ nhất, và đó là chỗ
 * duy nhất lượt quét cũ không nhìn thấy. Che một khối tên rõ ràng, không che cả tệp.
 * @param {string} text
 * @returns {string}
 */
function maskBannedDeclaration(text) {
  const key = '"bannedColorValues"'
  const at = text.indexOf(key)
  if (at === -1) return text
  const open = text.indexOf('{', at)
  if (open === -1) return text
  let depth = 0
  let end = open
  for (let i = open; i < text.length; i++) {
    if (text[i] === '{') depth += 1
    else if (text[i] === '}') {
      depth -= 1
      if (depth === 0) {
        end = i + 1
        break
      }
    }
  }
  const region = text.slice(at, end)
  return text.slice(0, at) + region.replace(/[^\n]/g, ' ') + text.slice(end)
}
const tokensScanText = maskBannedDeclaration(tokensText)

for (const value of EXPECTED_BANNED_VALUES) {
  const why = String(cfg.bannedColorValues?.[value] ?? '').trim()
  if (!why) {
    fail(`màu đã loại \`${value}\` không có lý do trong \`contrast.bannedColorValues\``)
    cBad += 1
  }
  const hits = []
  const targets = [
    ...parsed.map((p) => ({ file: p.file, text: p.text })),
    { file: TOKENS_PATH, text: tokensScanText },
  ]
  for (const t of targets) {
    const re = new RegExp(escapeRe(value), 'gi')
    let m
    while ((m = re.exec(t.text))) {
      hits.push(`${rel(t.file)}:${lineOf(t.text, m.index)}`)
      if (m.index === re.lastIndex) re.lastIndex += 1
    }
  }
  if (hits.length) {
    fail(`màu đã loại \`${value}\` CÓ MẶT — ${hits.join(' · ')}`)
    if (why) detail(why)
    cBad += hits.length
  } else pass(`màu đã loại \`${value}\` vắng mặt hoàn toàn (kể cả trong \`tokens.json\`)`)
}

// C4 — `ornament` và `tm-rule` không bao giờ là màu chữ.
const TEXT_COLOR_PROPS = new Set(['color', '-webkit-text-fill-color'])

/**
 * Miễn trừ CÓ TÊN **kèm tham số là tên token** — Story 2.2 · Quyết định #5 · AC10.
 *
 * ═════════════════════════════════════════════════════════════════════════════════
 * VÌ SAO THAM SỐ, TRONG KHI `aura-allow-opacity`/`aura-allow-z-index` KHÔNG CÓ
 * ═════════════════════════════════════════════════════════════════════════════════
 * Hai miễn trừ kia canh **một** thuộc tính, nên khai báo mà chúng che là đúng khai báo mà
 * người viết đang nhìn. Miễn trừ này canh **một tập token dùng chung**
 * (`EXPECTED_NEVER_TEXT` = `ornament` · `tm-rule`), và một dấu miễn trừ không tham số sẽ
 * cấp cho **cả hai** cùng lúc. Một miễn trừ cấp nhầm là hai mệnh đề tương phản mất cùng lúc,
 * im lặng.
 *
 * 🔵 **2026-08-15 (Quyết định #9(a), thi hành ở lượt code review).** Đoạn trên trước đây viết:
 * *"`tokens.json:99` đặc tả ngoại lệ cho **đúng một** ký tự — ranh giới câu `⏐` màu
 * `ornament`"*. Mệnh đề đó **hết đúng**: ngoại lệ ấy thuộc UX-DR20, thứ đã RÚT 2026-08-14, nên
 * nó là một miễn trừ **chết** và đã được gỡ khỏi `tokens.json`. Hôm nay `neverTextTokens`
 * **không cấp ngoại lệ nào** — cả ba token *(`ornament` · `tm-rule` · `draft`)* không bao giờ
 * là màu chữ, không kèm điều kiện.
 *
 * ⚠️ Lý do miễn trừ này vẫn **hẹp** thì không đổi, và nó là vế phải giữ: nó che một **tập**
 * token dùng chung, nên nó vẫn phải mang tham số. Việc bảng ngoại lệ nay rỗng KHÔNG phải lý do
 * để nới nó thành một dấu miễn trừ trần.
 *
 * ⚠️ Hai đường tắt bị CẤM đích danh, và cả hai đều "làm cổng xanh":
 *   ① gỡ `ornament` khỏi `EXPECTED_NEVER_TEXT` ⇒ mất luôn vế `tm-rule` dùng chung tập đó;
 *   ② khai một biến CSS cục bộ chép giá trị hex ⇒ đúng thứ AD-34 tồn tại để chặn.
 *
 * Khuôn: `/* aura-allow-never-text: <tên token> — <lý do> *​/` **ngay trên** khai báo (cùng
 * luật khoảng cách một dòng của [`exemptAt`], nên một dấu đặt ở một `color:` KHÁC không cấp
 * cho khai báo này).
 * @param {{ text: string, comments: { text: string, index: number }[] }} p
 * @param {number} index
 * @param {string} token
 * @returns {boolean}
 */
const neverTextExemptAt = (p, index, token) => {
  const line = lineOf(p.text, index)
  // `\\b` sau tên token: một miễn trừ cho `tm-rule` KHÔNG được khớp khi token là `tm`.
  // `\\S` cuối: tên token một mình chưa đủ — phải có LÝ DO viết ra sau nó.
  const re = new RegExp(`aura-allow-never-text\\s*:\\s*${escapeRe(token)}\\b\\s*(?!\\*\\/)\\S`)
  return p.comments.some((c) => re.test(c.text) && Math.abs(lineOf(p.text, c.index) - line) <= 1)
}

/** @type {[string, string, boolean][]} */
const NEVER_TEXT_EXEMPT_CASES = [
  ['token and reason — exempt', '/* aura-allow-never-text: tm-rule — decorative rule */', true],
  ['token without a reason — not exempt', '/* aura-allow-never-text: tm-rule */', false],
  ['a different token — not exempt', '/* aura-allow-never-text: tm — reason */', false],
]
{
  let bad = 0
  for (const [name, comment, want] of NEVER_TEXT_EXEMPT_CASES) {
    const text = `${comment}\n.x { color: var(--color-tm-rule); }`
    const got = neverTextExemptAt({ text, comments: [{ text: comment, index: 0 }] }, text.indexOf('color'), 'tm-rule')
    if (got !== want) {
      fail(`tự kiểm miễn trừ never-text — ca \`${name}\`: mong ${want ? 'MIỄN' : 'KHÔNG MIỄN'}, nhận ${got ? 'MIỄN' : 'KHÔNG MIỄN'}`)
      bad += 1
    }
  }
  if (bad === 0) pass(`tự kiểm miễn trừ never-text — ${NEVER_TEXT_EXEMPT_CASES.length} ca`)
}

for (const token of EXPECTED_NEVER_TEXT) {
  // ⚠️ Đếm theo TỪNG token, không một biến chung: một bộ đếm dùng chung sẽ báo số miễn trừ
  // của `ornament` trong dòng kết luận của `tm-rule` — một con số đúng ở chỗ sai.
  let cExempt = 0
  const why = String(cfg.neverTextTokens?.[token] ?? '').trim()
  if (!why) {
    fail(`token \`${token}\` không có lý do trong \`contrast.neverTextTokens\``)
    cBad += 1
  }
  const candidates = allDecls.filter(
    (d) => TEXT_COLOR_PROPS.has(d.prop) && new RegExp(`--color-${escapeRe(token)}\\b`).test(d.value),
  )
  const hits = []
  for (const d of candidates) {
    const p = parsed.find((x) => x.file === d.file)
    if (p && neverTextExemptAt(p, d.index, token)) {
      pass(`${where(d)} — \`${token}\` làm màu chữ, có miễn trừ có tên cho ĐÚNG token này`)
      cExempt += 1
      continue
    }
    hits.push(d)
  }
  if (hits.length) {
    hits.forEach((d) => fail(`${where(d)} — \`${token}\` dùng làm màu chữ: \`${d.prop}: ${d.value}\``))
    if (why) detail(why)
    detail(
      `Nếu đây là ngoại lệ ĐÃ ĐẶC TẢ: thêm \`/* aura-allow-never-text: ${token} — <lý do> */\` ngay trên khai báo.`,
    )
    cBad += hits.length
  } else if (cExempt) {
    pass(`\`${token}\` sau \`color:\` chỉ ở ${cExempt} chỗ, và mỗi chỗ có miễn trừ có tên`)
  } else {
    pass(`\`${token}\` không xuất hiện sau \`color:\` ở bất kỳ đâu`)
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm D — lùi chữ bằng token, không bằng `opacity` (AC4)')
// ═════════════════════════════════════════════════════════════════════════════════
//
// Luật màu của Kiểm B KHÔNG bắt được luật này, và đó là lý do nó là một phép kiểm riêng.
// `DESIGN.md §Opacity không được dùng để làm mờ chữ` có số đo: `opacity: 0.4` trên chữ
// `on-surface-variant` (5,2:1) ra màn hình ở ≈ 2,3:1 — kiểm token vẫn xanh, mắt vẫn
// không đọc được. Phát hiện gốc: kiểm toán bảng chờ Glossary 2026-08-03.
//
// 🔴 PHẠM VI ĐÃ NỚI RỘNG (Ice chốt 2026-08-03, lượt rà soát). Bản trước chỉ đỏ khi
// `opacity` nằm CÙNG KHỐI với `color:` — đúng chữ của Task 2, nhưng lượt rà soát chạy
// thật: `.dimmed { opacity: 0.4 }` trên một thẻ bọc mà chữ con kế thừa màu ⇒ exit 0. Bọc
// rồi làm mờ là cách làm thông thường hơn trong Vue, và AC4 nói "`opacity` … không áp cho
// chữ", không nói "cùng khối với `color:`". Nên: MỌI giá trị trung gian là FAIL, và nét
// với nền hợp lệ đi qua miễn trừ CÓ TÊN — đường thoát đã có sẵn và đã nghiệm thu.

/**
 * `50%` là 0.5. `var(--x)` và `calc(…)` không chứng minh được ⇒ `NaN` ⇒ phải khai miễn trừ.
 * @param {string} v
 * @returns {number}
 */
function parseOpacity(v) {
  const s = stripImportant(v).toLowerCase()
  if (/^[+-]?(?:\d+\.?\d*|\.\d+)%$/.test(s)) return parseFloat(s) / 100
  if (/^[+-]?(?:\d+\.?\d*|\.\d+)$/.test(s)) return parseFloat(s)
  return NaN
}

let dBad = 0
let dChecked = 0
let dExempt = 0
for (const p of parsed) {
  for (const block of p.blocks) {
    for (const d of block.decls) {
      if (classifyCustomProp(d.prop) !== 'opacity') continue
      dChecked += 1
      const o = parseOpacity(d.value)
      if (o === 0 || o === 1) continue
      const line = lineOf(p.text, d.index)
      if (exemptAt(p, d.index, 'opacity')) {
        pass(`${rel(p.file)}:${line} — \`${d.prop}: ${d.value}\`, có miễn trừ có tên`)
        dExempt += 1
        continue
      }
      const why = Number.isFinite(o)
        ? `\`${d.prop}: ${d.value}\` là giá trị trung gian`
        : `\`${d.prop}: ${d.value}\` không tĩnh — cổng không chứng minh được nó là 0 hay 1`
      fail(`${rel(p.file)}:${line} — ${why}`)
      detail('Lùi chữ bằng cách đổi sang `var(--color-on-surface-variant)`.')
      detail('Nếu đây thật sự là nét/nền: thêm `/* aura-allow-opacity: <lý do> */` ngay trên khai báo.')
      dBad += 1
    }
  }
}
if (dBad === 0) {
  pass(`không \`opacity\` trung gian nào trong \`src/**\` (${dChecked} khai báo đã soi, ${dExempt} có miễn trừ)`)
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm E — giãn dòng: bội 7px và sàn 1.6 cho chữ có xuống dòng (AC5)')
// ═════════════════════════════════════════════════════════════════════════════════
//
// 🔴 AC5 KHÔNG được cài thành "mọi token họ `read` ≥ sàn". `read-title` và
// `lookup-headword` đều họ `read` và là tiêu đề một dòng — không có dòng dưới để dấu `ườ`
// chạm vào dấu `ộ`. Nên sàn áp theo cờ `wraps`, bất kể họ.
//
// DESIGN.md §Lưới 7px: giãn dòng ngoài thân lưới Workspace là bội 7px. Token lưu tỉ số không
// đơn vị, nên cổng nhân `fontSize × lineHeight` rồi đòi kết quả cách bội 7 không quá 0,01px.
// Bốn token thân lưới được miễn có tên và có lý do — không có danh sách tệp loại trừ.

const LINE_HEIGHT_FLOOR = 1.6
/** Chữ xuống dòng được phép dưới sàn (DESIGN.md §Giãn dòng — Ngoại lệ). */
const LINE_HEIGHT_WRAP_EXEMPT = new Map([
  ['lookup-gloss', 'nghĩa từ điển 21px ở 14,5px (≈ 1.45): Ice chọn bội 7 gần 1.5 nhất thay vì 28px (1.93)'],
  ['cover-name', 'tên Tác phẩm trên bìa 23px ở 16px (≈ 1.45): Ice chọn giữ cỡ 16px và thu hẹp ba dòng trên bìa'],
])
const LEADING_GRID_PX = 7
const LEADING_TOLERANCE_PX = 0.01
/** Giãn dòng ngoài lưới 7px ngoài thân lưới Workspace (DESIGN.md §Lưới 7px — Ngoại lệ). */
const LEADING_OFF_GRID_EXEMPT = new Map([
  ['cover-name', 'tên Tác phẩm trên bìa: 23px gần 1.45 Ice yêu cầu, bội 7 gần nhất là 21px (1.31) hoặc 28px (1.75)'],
])
/** Thân lưới Workspace giữ giãn dòng cũ (DESIGN.md §Lưới 7px — Ngoại lệ). */
const LEADING_GRID_BODY_EXEMPT = new Map([
  ['source-cjk', 'nguyên văn tiếng Trung ở thân lưới Workspace'],
  ['source-latin', 'nguyên văn tiếng Anh ở thân lưới Workspace'],
  ['source-hanviet', 'dòng Hán Việt ở thân lưới Workspace'],
  ['editor', 'bản dịch trong ô đang sửa ở thân lưới Workspace'],
])

/**
 * @param {string} name
 * @param {{ fontSize?: unknown, lineHeight?: unknown, wraps?: unknown }} t
 * @returns {string[]} lý do đỏ; rỗng nghĩa là xanh
 */
function leadingProblems(name, t) {
  // ⚠️ Giãn dòng phải KHÔNG ĐƠN VỊ. `parseFloat('20px')` là 20, vượt sàn trong khi
  // 20px trên chữ 16px là tỉ lệ 1,25 — con số qua sàn mà chữ vẫn chật.
  const lhRaw = String(t.lineHeight)
  if (!/^\d+(?:\.\d+)?$/.test(lhRaw)) {
    return [`typography.${name}.lineHeight = \`${lhRaw}\` — phải là một tỉ lệ KHÔNG ĐƠN VỊ`]
  }
  if (typeof t.wraps !== 'boolean') {
    return [`typography.${name} thiếu cờ \`wraps\` — không quyết được sàn giãn dòng`]
  }
  /** @type {string[]} */
  const out = []
  const lh = parseFloat(lhRaw)
  if (t.wraps && !(lh >= LINE_HEIGHT_FLOOR) && !LINE_HEIGHT_WRAP_EXEMPT.has(name)) {
    out.push(`typography.${name} — \`wraps: true\` nhưng lineHeight ${lhRaw} < ${LINE_HEIGHT_FLOOR}`)
  }
  const fs = parseFloat(String(t.fontSize))
  if (!LEADING_GRID_BODY_EXEMPT.has(name) && !LEADING_OFF_GRID_EXEMPT.has(name) && Number.isFinite(fs)) {
    const px = fs * lh
    const nearest = LEADING_GRID_PX * Math.round(px / LEADING_GRID_PX)
    if (Math.abs(px - nearest) > LEADING_TOLERANCE_PX) {
      out.push(`typography.${name} — ${fs}px × ${lhRaw} = ${px.toFixed(3)}px, không phải bội ${LEADING_GRID_PX} (gần nhất ${nearest}px)`)
    }
  }
  return out
}

let eBad = 0
for (const [name, t] of entriesOf(tokens.typography)) {
  const problems = leadingProblems(name, t)
  for (const m of problems) fail(m)
  eBad += problems.length
}
if (eBad === 0) {
  const wrapping = entriesOf(tokens.typography).filter(([, t]) => t.wraps)
  const single = entriesOf(tokens.typography).filter(([, t]) => !t.wraps)
  pass(`${wrapping.length} token \`wraps: true\` đều ≥ ${LINE_HEIGHT_FLOOR} trừ ${LINE_HEIGHT_WRAP_EXEMPT.size} token có tên (${[...LINE_HEIGHT_WRAP_EXEMPT.keys()].join(', ')}), và đều không đơn vị`)
  pass(`${single.length} token nhãn một dòng được ghìm dưới sàn hợp lệ: ${single.map(([n]) => n).join(', ')}`)
  pass(`mọi giãn dòng là bội ${LEADING_GRID_PX}px, trừ ${LEADING_GRID_BODY_EXEMPT.size} token thân lưới có tên: ${[...LEADING_GRID_BODY_EXEMPT.keys()].join(', ')} và ${LEADING_OFF_GRID_EXEMPT.size} ngoại lệ có tên: ${[...LEADING_OFF_GRID_EXEMPT.keys()].join(', ')}`)
}

/** @type {[string, string, { fontSize: string, lineHeight: string, wraps: boolean }, boolean][]} */
const E_CASES = [
  ['ui-md 13px × 21/13 — xanh', 'ui-md', { fontSize: '13px', lineHeight: String(21 / 13), wraps: false }, true],
  ['ui-md đổi cỡ chữ mà giữ tỉ số — đỏ', 'ui-md', { fontSize: '14px', lineHeight: String(21 / 13), wraps: false }, false],
  ['ui-md 13px × 1.5 = 19,5px — đỏ', 'ui-md', { fontSize: '13px', lineHeight: '1.5', wraps: false }, false],
  ['wraps ở 1.59 — đỏ', 'ui-md-wrap', { fontSize: '14px', lineHeight: '1.59', wraps: true }, false],
  ['wraps ở 1.6 trên bội 7 — xanh', 'ui-md-wrap', { fontSize: '17.5px', lineHeight: '1.6', wraps: true }, true],
  ['source-cjk 16.5 × 2.05 miễn thân lưới — xanh', 'source-cjk', { fontSize: '16.5px', lineHeight: '2.05', wraps: true }, true],
  ['cùng 16.5 × 2.05 ở token không miễn — đỏ', 'read-sm', { fontSize: '16.5px', lineHeight: '2.05', wraps: true }, false],
  ['giãn dòng có đơn vị — đỏ', 'ui-md', { fontSize: '13px', lineHeight: '21px', wraps: false }, false],
]
let eSelfBad = 0
for (const [name, tokenName, t, shouldPass] of E_CASES) {
  const ok = leadingProblems(tokenName, t).length === 0
  if (ok !== shouldPass) {
    fail(`tự kiểm Kiểm E — ca \`${name}\`: mong ${shouldPass ? 'XANH' : 'ĐỎ'}, nhận ${ok ? 'XANH' : 'ĐỎ'}`)
    eSelfBad += 1
  }
}
if (eSelfBad === 0) pass(`tự kiểm Kiểm E — ${E_CASES.length} ca`)

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm F — bóng đổ chỉ từ token, không gradient, `z-index` có miễn trừ có tên')
// ═════════════════════════════════════════════════════════════════════════════════
//
// A real `box-shadow`/`text-shadow` passes only as exactly one `var(--shadow-<name>)` with `<name>`
// in `SHADOW_TOKEN_NAMES`; handwritten values, `drop-shadow()` and gradients stay red.
//
// ⚠️ `z-index` có miễn trừ CÓ TÊN; `box-shadow`/`text-shadow` thì không có đường thoát
// ngoài token. Không có đường thoát có tên thì cái `z-index` hợp lệ đầu tiên sẽ được "sửa"
// bằng cách xoá nó khỏi `BANNED_PROPS`, và luật bóng dùng chung tập đó mất theo.
//
// Chỉ một biến TUỲ CHỈNH được `classifyCustomProp` gộp vào lớp `box-shadow`/
// `text-shadow` (`--dv-floating-box-shadow`, …) MỚI được phép qua `aura-allow-shadow: <lý
// do>` — thuộc tính THẬT vẫn không có đường thoát, đúng bất đối xứng ở trên.
const BANNED_PROPS = new Set(['box-shadow', 'text-shadow'])
const SHADOW_TOKEN_NAMES = new Set(['popover', 'panel'])
const SHADOW_TOKEN_VALUE_RE = /^var\(\s*--shadow-([a-z0-9-]+)\s*\)$/
/**
 * @param {string} prop
 * @param {string} value
 * @returns {boolean}
 */
const shadowFromToken = (prop, value) => {
  if (prop.startsWith('--')) return false
  const m = SHADOW_TOKEN_VALUE_RE.exec(value.trim())
  return m !== null && SHADOW_TOKEN_NAMES.has(m[1])
}
const EXEMPTABLE_PROPS = new Map([['z-index', 'z-index']])
const BANNED_VALUE_RE =
  /\b(?:drop-shadow|linear-gradient|radial-gradient|conic-gradient|repeating-linear-gradient|repeating-radial-gradient|repeating-conic-gradient)\s*\(/
let fBad = 0
let fExempt = 0
let fShadowTokens = 0
for (const theme of ['light', 'dark']) {
  const declared = keysOf(tokens.shadows?.[theme]).sort().join(', ')
  const frozen = [...SHADOW_TOKEN_NAMES].sort().join(', ')
  if (declared !== frozen) {
    fail(`tokens.shadows.${theme} khai [${declared}] — SHADOW_TOKEN_NAMES của Kiểm F ghìm [${frozen}]`)
    detail('Thêm hay bớt một token bóng là sửa cả `tokens.json` lẫn `SHADOW_TOKEN_NAMES` trong cùng một lượt.')
    fBad += 1
  }
}
for (const d of allDecls) {
  const p = parsed.find((x) => x.file === d.file)
  const eff = classifyCustomProp(d.prop)
  const isCustom = d.prop.startsWith('--')
  if (BANNED_PROPS.has(eff)) {
    if (shadowFromToken(d.prop, d.value)) {
      fShadowTokens += 1
    } else if (isCustom && p && exemptAt(p, d.index, 'shadow')) {
      pass(`${where(d)} — \`${d.prop}\` có miễn trừ có tên (aura-allow-shadow)`)
      fExempt += 1
    } else {
      fail(`${where(d)} — \`${d.prop}: ${d.value}\` — bóng đổ chỉ được là đúng một \`var(--shadow-<tên>)\` của \`tokens.shadows\``)
      if (isCustom) detail('Nếu đây là giá trị vô hiệu hoá bóng của thư viện: thêm `/* aura-allow-shadow: <lý do> */`.')
      fBad += 1
    }
  }
  if (EXEMPTABLE_PROPS.has(eff)) {
    if (p && exemptAt(p, d.index, EXEMPTABLE_PROPS.get(eff) ?? eff)) {
      pass(`${where(d)} — \`${d.prop}\` có miễn trừ có tên`)
      fExempt += 1
    } else {
      fail(`${where(d)} — \`${d.prop}\` cần miễn trừ có tên`)
      detail(`Nếu đây là ngữ cảnh xếp lớp cơ học: thêm \`/* aura-allow-${EXEMPTABLE_PROPS.get(eff)}: <lý do> */\`.`)
      fBad += 1
    }
  }
  if (BANNED_VALUE_RE.test(d.value)) {
    fail(`${where(d)} — gradient/bóng trong \`${d.prop}: ${d.value}\``)
    fBad += 1
  }
}
if (fBad === 0) {
  pass(
    `${fShadowTokens} bóng đổ lấy từ token · không bóng viết tay · \`drop-shadow\` · gradient · ` +
      `\`z-index\` không tên (${fExempt} miễn trừ có tên)`,
  )
}

// Tự kiểm F — phân loại hậu tố của biến tuỳ chỉnh và miễn trừ `aura-allow-shadow` (spec
// hàng "Shadow var" của I/O Matrix), qua ĐÚNG `classifyCustomProp`/`exemptAt`/`BANNED_PROPS`
// sản xuất dùng, không một bản chép riêng cho tự kiểm.
/** @type {[string, string, string][]} */
const F_CLASSIFY_CASES = [
  ['--x-box-shadow → box-shadow', '--x-box-shadow', 'box-shadow'],
  ['--x-text-shadow → text-shadow', '--x-text-shadow', 'text-shadow'],
  ['--x-opacity → opacity', '--x-opacity', 'opacity'],
  ['--x-z-index → z-index', '--x-z-index', 'z-index'],
  ['--x-color giữ nguyên', '--x-color', '--x-color'],
  ['box-shadow thật giữ nguyên', 'box-shadow', 'box-shadow'],
]
let fSelfBad = 0
for (const [name, prop, want] of F_CLASSIFY_CASES) {
  const got = classifyCustomProp(prop)
  if (got !== want) {
    fail(`tự kiểm Kiểm F — phân loại \`${name}\`: mong \`${want}\`, nhận \`${got}\``)
    fSelfBad += 1
  }
}
/** @type {[string, string, boolean][]} */
const F_SHADOW_EXEMPT_CASES = [
  ['--x-box-shadow: none không có marker — không miễn', '.x {\n  --x-box-shadow: none;\n}', false],
  [
    '--x-box-shadow: none có marker và lý do — miễn',
    '.x {\n  --x-box-shadow: none; /* aura-allow-shadow: vô hiệu hoá bóng thư viện */\n}',
    true,
  ],
  ['--x-box-shadow: none có marker nhưng không lý do — không miễn', '.x {\n  --x-box-shadow: none; /* aura-allow-shadow: */\n}', false],
  [
    'box-shadow thật mang marker — vẫn không miễn, không có đường thoát',
    '.x {\n  box-shadow: 0 1px 2px black; /* aura-allow-shadow: cố ý */\n}',
    false,
  ],
]
/** @type {[string, string, boolean][]} */
const F_SHADOW_TOKEN_CASES = [
  ['box-shadow: var(--shadow-popover) — xanh', '.x {\n  box-shadow: var(--shadow-popover);\n}', true],
  ['text-shadow: var(--shadow-popover) — xanh', '.x {\n  text-shadow: var(--shadow-popover);\n}', true],
  ['box-shadow viết tay — đỏ', '.x {\n  box-shadow: 0 1px 2px black;\n}', false],
  ['token cộng giá trị viết tay — đỏ', '.x {\n  box-shadow: var(--shadow-popover), 0 1px 2px black;\n}', false],
  ['token không có trong tokens.shadows — đỏ', '.x {\n  box-shadow: var(--shadow-nope);\n}', false],
  ['biến không phải bóng — đỏ', '.x {\n  box-shadow: var(--color-outline);\n}', false],
  ['biến tuỳ chỉnh mang token — vẫn đi đường miễn trừ', '.x {\n  --x-box-shadow: var(--shadow-popover);\n}', false],
]
/**
 * Đi qua ĐÚNG đường ống Kiểm F thật dùng (`maskCommentsAndStrings` → `parseCssBlocks`) rồi
 * áp ĐÚNG phán quyết từng khai báo của Kiểm F — canh cả phần NỐI DÂY từ parser tới phán
 * quyết, không chỉ gọi thẳng `classifyCustomProp`/`exemptAt` (root AGENTS.md: một ca gọi
 * thẳng hàm đã vá chỉ canh chính nó, không canh phần nối dây).
 * @param {string} text
 * @returns {boolean}
 */
function fShadowVerdictThroughPipeline(text) {
  const cssRanges = [{ start: 0, end: text.length }]
  const { masked, comments } = maskCommentsAndStrings(text, { cssRanges })
  const decls = parseCssBlocks(masked, 'fixture.css').flatMap((b) => b.decls)
  const d = decls.find((x) => BANNED_PROPS.has(classifyCustomProp(x.prop)))
  if (!d) return false
  const eff = classifyCustomProp(d.prop)
  const isCustom = d.prop.startsWith('--')
  return BANNED_PROPS.has(eff) && isCustom && exemptAt({ text, comments }, d.index, 'shadow')
}
for (const [name, text, shouldExempt] of F_SHADOW_EXEMPT_CASES) {
  const got = fShadowVerdictThroughPipeline(text)
  if (got !== shouldExempt) {
    fail(`tự kiểm Kiểm F — ca \`${name}\`: mong ${shouldExempt ? 'MIỄN' : 'KHÔNG MIỄN'}, nhận ${got ? 'MIỄN' : 'KHÔNG MIỄN'}`)
    fSelfBad += 1
  }
}
/**
 * Same pipeline as `fShadowVerdictThroughPipeline`, asking the token verdict Kiểm F applies first.
 * @param {string} text
 * @returns {boolean}
 */
function fShadowTokenVerdictThroughPipeline(text) {
  const cssRanges = [{ start: 0, end: text.length }]
  const { masked } = maskCommentsAndStrings(text, { cssRanges })
  const decls = parseCssBlocks(masked, 'fixture.css').flatMap((b) => b.decls)
  const d = decls.find((x) => BANNED_PROPS.has(classifyCustomProp(x.prop)))
  return d !== undefined && shadowFromToken(d.prop, d.value)
}
if (!SHADOW_TOKEN_NAMES.has('popover')) {
  fail('tự kiểm Kiểm F — `tokens.shadows.light.popover` không còn; các ca dưới mất điểm tựa')
  fSelfBad += 1
}
for (const [name, text, shouldPass] of F_SHADOW_TOKEN_CASES) {
  const got = fShadowTokenVerdictThroughPipeline(text) && !BANNED_VALUE_RE.test(text)
  if (got !== shouldPass) {
    fail(`tự kiểm Kiểm F — ca \`${name}\`: mong ${shouldPass ? 'XANH' : 'ĐỎ'}, nhận ${got ? 'XANH' : 'ĐỎ'}`)
    fSelfBad += 1
  }
}
if (fSelfBad === 0) {
  pass(`tự kiểm Kiểm F — ${F_CLASSIFY_CASES.length + F_SHADOW_EXEMPT_CASES.length + F_SHADOW_TOKEN_CASES.length} ca`)
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm H — focus ring: `outline: none` chỉ trên gốc `tabindex="-1"` hoặc khi cùng khối đổi viền bằng token (NFR17)')
// ═════════════════════════════════════════════════════════════════════════════════
//
// 🔴 ĐÓNG `deferred-work.md §*Deferred from: 1-6-commandregistry-ba-che-do-va-tieu-diem-ban-phim (2026-08-04)*` — Story 1.14 · AC11.2.
//
// Ghi chú của chính cổng này *(và của `check-commands.mjs`)* đã nêu tên lỗ suốt bốn story:
// *"Một `*:focus { outline: none }` phá NFR17 mà vẫn qua được cả cổng này lẫn
// `check-commands.mjs`"* (§Trap 4 của Story 1.6). Nó là một dòng CSS, nó xoá đường đi bàn
// phím của MỌI nút và ô nhập trong sản phẩm, và không một phép kiểm nào nhìn thấy.
//
// ─────────────────────────────────────────────────────────────────────────────────
// LUẬT — hẹp có chủ ý, và không phải một danh sách cấm
// ─────────────────────────────────────────────────────────────────────────────────
// `outline: none` *(hoặc `outline: 0`, hoặc `outline-style: none`)* HỢP LỆ trong hai ca.
// Ca 1: selector của nó chọn **gốc `tabindex="-1"` của một chế độ hoặc một panel** — tức những
// phần tử KHÔNG nằm trong thứ tự Tab của trình duyệt và chỉ nhận focus qua `el.focus()`
// của `focus.ts`. Vẽ một vòng focus quanh cả một chế độ là nhiễu thị giác cho một lượt dời
// focus mà chính ứng dụng vừa thực hiện.
//
// Ca 2: CÙNG khối rule đổi màu viền bằng đúng một token (`border-color: var(--color-…)` hoặc
// `border-<phía>-color`), mọi selector trong khối mang lớp hoặc thuộc tính và không có `*`
// (bộ chọn hậu duệ được phép trên đường này) — viền thay cho vòng focus.
//
// Mọi ca khác đi qua **miễn trừ CÓ TÊN** `/* aura-allow-outline-none: <lý do> */`, cùng
// khuôn `aura-allow-z-index` mà Kiểm F đã dùng và đã nghiệm thu.
//
// ⚠️ Cổng đọc SELECTOR, không đọc HTML — nó không chứng minh được rằng phần tử khớp
// selector đó THẬT SỰ mang `tabindex="-1"`. Nó chứng minh được điều quan trọng hơn và
// kiểm được: selector không quét rộng. `*:focus`, `:focus`, `button:focus`,
// `.panel *:focus` đều đỏ. Giới hạn này in ra ở cuối lượt chạy.

/** Lớp gốc của chế độ/panel — chúng mang `tabindex="-1"` và không vào thứ tự Tab. */
const FOCUS_ROOT_CLASSES = ['.mode', '.panel', '.dock']
const OUTLINE_OFF_RE = /^(?:none|0|0px)$/

/**
 * Selector có chọn ĐÚNG một gốc chế độ/panel, không quét rộng hơn?
 * @param {string} prelude
 * @returns {boolean}
 */
function isFocusRootSelector(prelude) {
  const parts = prelude
    .split(',')
    .map((s) => s.trim())
    .filter((s) => s !== '')
  if (parts.length === 0) return false
  return parts.every((sel) => {
    // Bộ chọn hậu duệ / anh em: `.panel *:focus`, `.mode > button:focus` — chúng chạm
    // tới phần tử CON, và con thì có nút, có ô nhập, có tab. Đó là đúng ca §Trap 4.
    if (/[\s>+~]/.test(sel)) return false
    if (!sel.endsWith(':focus') && !sel.endsWith(':focus-visible')) return false
    const base = sel.replace(/:focus(-visible)?$/, '')
    return FOCUS_ROOT_CLASSES.includes(base)
  })
}

let hBad = 0
let hExempt = 0
let hOk = 0
let hBorder = 0
for (const p of parsed) {
  for (const block of p.blocks) {
    for (const d of block.decls) {
      const isOutlineOff =
        (d.prop === 'outline' || d.prop === 'outline-style') &&
        OUTLINE_OFF_RE.test(stripImportant(d.value).toLowerCase())
      if (!isOutlineOff) continue
      const line = lineOf(p.text, d.index)
      if (isFocusRootSelector(block.prelude)) {
        hOk += 1
        continue
      }
      if (blockRecoloursBorderWithToken(block)) {
        hBorder += 1
        continue
      }
      if (exemptAt(p, d.index, 'outline-none')) {
        pass(`${rel(p.file)}:${line} — \`${d.prop}: ${d.value}\` có miễn trừ có tên`)
        hExempt += 1
        continue
      }
      fail(`${rel(p.file)}:${line} — \`${d.prop}: ${d.value}\` trên \`${block.prelude}\``)
      detail(`Tắt focus ring chỉ hợp lệ trên ${FOCUS_ROOT_CLASSES.join(' · ')} ở dạng \`<lớp>:focus\`,`)
      detail('hoặc khi CÙNG khối rule đổi màu viền bằng token (`border-color: var(--color-…)`).')
      detail('Nút, ô nhập và tab không viền PHẢI giữ vòng focus của trình duyệt — đó là nửa còn lại của NFR17.')
      detail('Nếu đây thật sự là một gốc `tabindex="-1"`: thêm `/* aura-allow-outline-none: <lý do> */`.')
      hBad += 1
    }
  }
}
if (hBad === 0) {
  pass(
    `${hOk} lượt tắt focus ring trên gốc chế độ/panel, ${hBorder} khối thay bằng viền đổi màu token ` +
      `(${hExempt} miễn trừ có tên) — ` +
      'không `*:focus`, không selector trần (button:focus), hậu duệ chỉ qua đường đổi viền',
  )
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm G — một cơ chế tách panel cho cả hai theme: khe `panel-gap`, không đường kẻ')
// ═════════════════════════════════════════════════════════════════════════════════
// Token-level only: both themes declare the same gap mechanism, no rule.

const PX_RE = /^(\d+(?:\.\d+)?)px$/
/** @param {unknown} v */
const px = (v) => (PX_RE.test(String(v)) ? parseFloat(String(v)) : NaN)
const sepL = tokens.panelSeparator?.light
const sepD = tokens.panelSeparator?.dark
let gBad = 0
if (!sepL || !sepD) {
  fail('`panelSeparator` thiếu một trong hai theme')
  gBad += 1
} else {
  for (const [theme, sep] of [['sáng', sepL], ['tối', sepD]]) {
    if (sep.mechanism !== 'gap') {
      fail(`theme ${theme} phải tách panel bằng KHE (\`gap\`), đang là \`${sep.mechanism}\``)
      gBad += 1
    }
    if (px(sep.gap) !== px(EXPECTED_SPACING['panel-gap'])) {
      fail(`khe theme ${theme} phải bằng \`panel-gap\` ${EXPECTED_SPACING['panel-gap']}, đang là \`${sep.gap}\``)
      gBad += 1
    }
    if (px(sep.borderWidth) !== 0) {
      fail(`theme ${theme} tách panel bằng KHE nên KHÔNG có đường kẻ, đang là \`${sep.borderWidth}\``)
      gBad += 1
    }
    if (sep.borderColor !== null) {
      fail(`theme ${theme} không có đường kẻ nên \`borderColor\` phải là \`null\`, đang là \`${sep.borderColor}\``)
      gBad += 1
    }
    if (sep.radius !== 'DEFAULT' || String(tokens.rounded?.[sep.radius]) !== EXPECTED_ROUNDED.DEFAULT) {
      fail(`panel theme ${theme} phải bo \`rounded.DEFAULT\` ${EXPECTED_ROUNDED.DEFAULT}, đang trỏ \`${sep.radius}\``)
      gBad += 1
    }
  }
  if (gBad === 0) {
    pass(`hai theme cùng cơ chế \`gap\` ${sepL.gap} lộ \`background\`, panel bo ${tokens.rounded?.[sepL.radius]}, không đường kẻ`)
  }
}

// ═════════════════════════════════════════════════════════════════════════════════
console.log("\nKiểm I — mọi `var(--x)` trong `src/**` trỏ tới biến có thật (deferred-work.md L4323)")
// ═════════════════════════════════════════════════════════════════════════════════
//
// Trước phép kiểm này một token CHẾT — `var(--space-inline-sm)` mà không token nào tên đó
// — render thành `gap: 0` (chuỗi CSS không hợp lệ ⇒ trình duyệt bỏ qua khai báo, giá trị
// kế thừa hoặc mặc định thắng) trên BA story liên tiếp, và không cổng nào thấy.
//
// ⚠️ Đối chiếu với MỘT DANH SÁCH LOẠI TRỪ ĐÓNG BĂNG sẽ không bắt được ca đó: một danh sách
// phải liệt kê trước mọi biến hợp lệ, và một biến `--panel-*`/`--dv-*` MỚI luôn cần thêm
// tay. Nên L4323 đối chiếu với HỢP CỦA BA NGUỒN THẬT, không một danh sách đóng băng nào:
//   (1) biến do `src/tokens/index.ts` PHÁT — tính lại từ chính `tokens.json` đã nạp ở trên
//       (không `import()` `index.ts`: nó `import`s `tokens.json` bằng cú pháp cần bundler,
//       và Node bóc kiểu mặc định từ chối cú pháp đó — xem thử ngay dưới);
//   (2) biến KHAI trong `src/**` (mọi khai báo `--tên: …` mà Kiểm B/D/F đã đọc được);
//   (3) biến do `dockview.css` của gói `dockview-vue` khai.
// Một `var(--panel-gapp)` gõ nhầm vẫn bị bắt vì nó không nằm trong CẢ BA.

/** Quy ước đặt tên của `src/tokens/index.ts` — đóng băng Ở ĐÂY, ĐO ĐƯỢC bằng tự kiểm dưới. */
const EMITTED_VAR_PREFIXES = ['color', 'family', 'font', 'leading', 'weight', 'style', 'tracking', 'synthesis', 'face', 'space', 'radius']
const EMITTED_PANEL_VARS = [
  '--panel-separator-mechanism',
  '--panel-gap',
  '--panel-border-width',
  '--panel-border-color',
  '--panel-radius',
]

const TOKENS_INDEX_TS = join(SRC_ROOT, 'tokens', 'index.ts')
let tokensIndexSource = ''
try {
  tokensIndexSource = readFileSync(TOKENS_INDEX_TS, 'utf8')
} catch (err) {
  abort(`\`${rel(TOKENS_INDEX_TS)}\``, err)
}

/**
 * Tự kiểm đồng bộ — không `import()` được `index.ts` (nó `import`s `tokens.json`; Node
 * bóc kiểu TypeScript mặc định đòi cú pháp `with { type: 'json' }` mà `index.ts` không
 * có, nên `import()` ném `ERR_IMPORT_ATTRIBUTE_MISSING` — đã thử thật). `EMITTED_VAR_PREFIXES`
 * và `EMITTED_PANEL_VARS` vì thế là một BẢN CHÉP quy ước đặt tên, và một bản chép không tự
 * kiểm là một bản chép sẽ trôi: nếu ai đổi tiền tố trong `index.ts` mà quên sửa ở đây, Kiểm
 * I bắt đầu LOẠI SAI mọi biến thật của tiền tố đó — im lặng, vì `abort()` không chạy, phép
 * kiểm chỉ đỏ. Tự kiểm dưới biến "im lặng" đó thành một FAIL đọc được.
 */
let iSyncBad = 0
for (const prefix of EMITTED_VAR_PREFIXES) {
  if (!tokensIndexSource.includes(`--${prefix}-`)) {
    fail(`tự kiểm Kiểm I — \`src/tokens/index.ts\` không còn phát biến tiền tố \`--${prefix}-\` — quy ước đặt tên đã đổi, \`EMITTED_VAR_PREFIXES\` lệch khỏi nguồn thật`)
    iSyncBad += 1
  }
}
for (const name of EMITTED_PANEL_VARS) {
  if (!tokensIndexSource.includes(name)) {
    fail(`tự kiểm Kiểm I — \`src/tokens/index.ts\` không còn phát \`${name}\` — \`EMITTED_PANEL_VARS\` lệch khỏi nguồn thật`)
    iSyncBad += 1
  }
}
if (iSyncBad === 0) {
  pass(`tự kiểm Kiểm I — ${EMITTED_VAR_PREFIXES.length} tiền tố + ${EMITTED_PANEL_VARS.length} biến panel đều còn thật trong \`tokens/index.ts\``)
}

/**
 * Biến do `tokens/index.ts` phát, tính lại từ `tokens.json` — KHÔNG chạy `applyTheme()`
 * thật (nó cần DOM). Cùng phép tính, đọc thẳng từ dữ liệu THẬT đã nạp, không phải một
 * bảng đóng băng các TÊN token — token nào tồn tại đến từ chính `tokens.json`, y hệt Kiểm A.
 * @param {Record<string, any>} tok
 * @returns {Set<string>}
 */
function emittedVarNames(tok) {
  /** @type {Set<string>} */
  const names = new Set()
  for (const k of keysOf(tok.colors?.light)) names.add(`--color-${k}`)
  for (const k of keysOf(tok.families)) names.add(`--family-${k}`)
  for (const k of keysOf(tok.typography)) {
    for (const p of ['font', 'leading', 'weight', 'style', 'tracking', 'synthesis', 'face']) names.add(`--${p}-${k}`)
  }
  for (const k of keysOf(tok.spacing)) names.add(`--space-${k}`)
  for (const k of keysOf(tok.rounded)) names.add(`--radius-${k === 'DEFAULT' ? 'default' : k}`)
  for (const k of keysOf(tok.shadows?.light)) names.add(`--shadow-${k}`)
  for (const name of EMITTED_PANEL_VARS) names.add(name)
  return names
}
const emittedVars = emittedVarNames(tokens)

/** `ceil(0.85 × live)`, qua `judgeFloor` — bắt một lượt tính RỖNG hoặc gãy nửa chừng. */
const EMITTED_VAR_FLOOR = 195
{
  const v = judgeFloor(EMITTED_VAR_FLOOR, emittedVars.size, 'EMITTED_VAR_FLOOR', 'biến do `tokens/index.ts` phát')
  if (!v.ok) {
    abort(
      'phép tính biến do `tokens/index.ts` phát',
      new Error(`${v.message}\nMột tập rỗng hoặc gãy nửa chừng làm Kiểm I loại SAI mọi biến thật.`),
    )
  }
}

/** Biến khai `--tên: …` ở bất kỳ đâu trong quần thể đã quét (`src/**` + `index.html`). */
const declaredLocally = new Set(allDecls.filter((d) => d.prop.startsWith('--')).map((d) => d.prop))

const DOCKVIEW_CSS_PATH = join(REPO_ROOT, 'node_modules', 'dockview-vue', 'dist', 'styles', 'dockview.css')
let dockviewCssText = ''
try {
  dockviewCssText = readFileSync(DOCKVIEW_CSS_PATH, 'utf8')
} catch (err) {
  abort(`\`${rel(DOCKVIEW_CSS_PATH)}\``, err)
}
const { masked: dockviewMasked } = maskCommentsAndStrings(dockviewCssText)
const dockviewBlocks = parseCssBlocks(dockviewMasked, DOCKVIEW_CSS_PATH)
const dockviewVars = new Set(
  dockviewBlocks.flatMap((b) => b.decls.filter((d) => d.prop.startsWith('--')).map((d) => d.prop)),
)
/**
 * Đo qua ĐÚNG pipeline (mask + parseCssBlocks) mà phép kiểm dưới đây dùng — không qua một
 * công cụ đo khác. `ceil(0.85 × live)`, qua `judgeFloor`.
 */
const DOCKVIEW_VAR_FLOOR = 94
{
  const v = judgeFloor(DOCKVIEW_VAR_FLOOR, dockviewVars.size, 'DOCKVIEW_VAR_FLOOR', `biến \`--dv-*\` đọc được từ \`${rel(DOCKVIEW_CSS_PATH)}\``)
  if (!v.ok) {
    abort(
      `\`${rel(DOCKVIEW_CSS_PATH)}\``,
      new Error(`${v.message}\nGói dockview-vue đổi hình dạng, hoặc phân tích CSS gãy nửa chừng.`),
    )
  }
}

const declaredVars = new Set([...emittedVars, ...declaredLocally, ...dockviewVars])

const VAR_REF_RE = /var\(\s*(--[a-zA-Z0-9-]+)/g

/**
 * Mọi tên biến tham chiếu qua `var(--x)` trong một giá trị — kể cả các fallback lồng nhau
 * (`var(--a, var(--b))` trả về CẢ HAI tên).
 * @param {string} value
 * @returns {string[]}
 */
function varRefsIn(value) {
  /** @type {string[]} */
  const names = []
  const re = new RegExp(VAR_REF_RE.source, 'g')
  let m
  while ((m = re.exec(value))) names.push(m[1])
  return names
}

/**
 * @param {{prop: string, value: string}[]} decls
 * @param {Set<string>} declared
 * @returns {{prop: string, value: string, varName: string}[]}
 */
function unresolvedVarRefs(decls, declared) {
  const bad = []
  for (const d of decls) {
    for (const name of varRefsIn(d.value)) {
      if (!declared.has(name)) bad.push({ prop: d.prop, value: d.value, varName: name })
    }
  }
  return bad
}

let iChecked = 0
let iBad = 0
for (const d of allDecls) {
  for (const name of varRefsIn(d.value)) {
    iChecked += 1
    if (!declaredVars.has(name)) {
      fail(`${where(d)} — \`var(${name})\` không trỏ tới biến nào có thật — \`${d.prop}: ${d.value}\``)
      detail('Biến phải do `tokens/index.ts` phát, khai trong `src/**`, hoặc khai bởi `dockview.css`.')
      iBad += 1
    }
  }
}
if (iBad === 0) {
  pass(
    `${iChecked} lượt tham chiếu \`var(--x)\` đều trỏ tới biến có thật ` +
      `(${emittedVars.size} do tokens phát · ${declaredLocally.size} khai trong src/** · ${dockviewVars.size} khai bởi dockview.css)`,
  )
}

// Tự kiểm I — mã tổng hợp, đối chiếu ĐÚNG bốn ca của I/O Matrix (spec L40-50), dùng lại
// `unresolvedVarRefs` (⇒ `varRefsIn`) — CÙNG hàm mà lượt quét thật ở trên gọi, không một
// bản chép riêng cho tự kiểm.
/** @type {[string, {prop: string, value: string}[], string[], string[]][]} */
const I_CASES = [
  ['token chết — không nguồn nào khai', [{ prop: 'gap', value: 'var(--space-inline-sm)' }], [], ['--space-inline-sm']],
  ['khai cục bộ trong src/** — xanh', [{ prop: 'height', value: 'var(--row-h)' }], ['--row-h'], []],
  ['biến dockview thật — xanh', [{ prop: 'color', value: 'var(--dv-tabs-and-actions-container-height)' }], ['--dv-tabs-and-actions-container-height'], []],
  ['biến do tokens phát — xanh', [{ prop: 'color', value: 'var(--color-primary)' }], ['--color-primary'], []],
  [
    'fallback lồng nhau — biến ngoài chết, biến trong (fallback) thật',
    [{ prop: 'color', value: 'var(--dead-outer, var(--space-unit))' }],
    ['--space-unit'],
    ['--dead-outer'],
  ],
]
let iSelfBad = 0
for (const [name, decls, declaredNames, wantBad] of I_CASES) {
  const got = unresolvedVarRefs(decls, new Set(declaredNames)).map((b) => b.varName)
  const gotSorted = [...got].sort()
  const wantSorted = [...wantBad].sort()
  if (JSON.stringify(gotSorted) !== JSON.stringify(wantSorted)) {
    fail(`tự kiểm Kiểm I — ca \`${name}\`: mong đỏ [${wantSorted.join(', ')}], nhận [${gotSorted.join(', ')}]`)
    iSelfBad += 1
  }
}
if (iSelfBad === 0) pass(`tự kiểm Kiểm I — ${I_CASES.length} ca (bốn hàng I/O Matrix + một ca fallback lồng)`)

// ═════════════════════════════════════════════════════════════════════════════════
console.log("\nKiểm J — `scroll-behavior` không được khác `auto` (deferred-work.md L4235)")
// ═════════════════════════════════════════════════════════════════════════════════
//
// `src/panels/LookupPanel.vue:269-287` ghi thẳng: mệnh đề "không `scroll-behavior` ở đâu
// trong `src/**`" sống trong HAI khối chú thích, KHÔNG một cổng nào canh — "Ai thêm một
// dòng `scroll-behavior: smooth` sẽ đi qua trọn cả mười một cổng". Kiểm J đóng đúng lỗ đó.
//
// ⚠️ Comment-an toàn là MIỄN PHÍ ở đây: `allDecls` đến từ văn bản đã `maskCommentsAndStrings`
// che trước khi `parseCssBlocks` chạy, nên một dòng `// scroll-behavior: smooth` trong
// comment (đúng ca `LookupPanel.vue`) không bao giờ tạo ra một khai báo — không cần luật
// riêng cho nó.

let jBad = 0
let jChecked = 0
for (const d of allDecls) {
  if (d.prop !== 'scroll-behavior') continue
  jChecked += 1
  const v = stripImportant(d.value).toLowerCase()
  if (v !== 'auto') {
    fail(`${where(d)} — \`scroll-behavior: ${d.value}\` — chỉ \`auto\` được phép, không hiệu ứng cuộn nào khác`)
    detail('`DESIGN.md` (bảng Motion của từng panel) đòi vị trí cuộn đổi TỨC THÌ, không bao giờ có hiệu ứng.')
    jBad += 1
  }
}
if (jBad === 0) {
  pass(`không \`scroll-behavior\` nào khác \`auto\` (${jChecked} khai báo đã soi trong \`src/**\`)`)
}

// Tự kiểm J — mã tổng hợp.
/** @type {[string, string, boolean][]} */
const J_CASES = [
  ['scroll-behavior: smooth — đỏ', '.x { scroll-behavior: smooth; }', false],
  ['scroll-behavior: auto — xanh', '.x { scroll-behavior: auto; }', true],
  ['comment nhắc scroll-behavior: smooth — không tính, xanh', '/* scroll-behavior: smooth */\n.x { color: red; }', true],
  ['không khai scroll-behavior nào — xanh (không có gì để soi)', '.x { color: red; }', true],
]
let jSelfBad = 0
for (const [name, css, shouldPass] of J_CASES) {
  const { masked } = maskCommentsAndStrings(css)
  const blocks = parseCssBlocks(masked, 'fixture')
  const decls = blocks.flatMap((b) => b.decls).filter((d) => d.prop === 'scroll-behavior')
  const ok = decls.every((d) => stripImportant(d.value).toLowerCase() === 'auto')
  if (ok !== shouldPass) {
    fail(`tự kiểm Kiểm J — ca \`${name}\`: mong ${shouldPass ? 'XANH' : 'ĐỎ'}, nhận ${ok ? 'XANH' : 'ĐỎ'}`)
    jSelfBad += 1
  }
}
if (jSelfBad === 0) pass(`tự kiểm Kiểm J — ${J_CASES.length} ca (smooth đỏ · auto xanh · comment không tính · vắng mặt xanh)`)

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm K — lưới 7px cho khoảng cách và kích thước cố định (DESIGN.md §Lưới 7px)')
// ═════════════════════════════════════════════════════════════════════════════════
//
// Mọi giá trị `padding`/`margin`/`gap` (kể cả các biến thể theo cạnh) phải là một token
// khoảng cách (`var(--space-*)`) hoặc một bội số NGUYÊN của `--space-unit` (7px, đã kiểm
// ở Kiểm A qua `EXPECTED_SPACING.unit`). Một giá trị lẻ (`8px`, `calc(var(--space-unit) *
// 2.75)`) là ĐỎ — trừ khi nó chỉ bù đúng một bề dày viền và mang miễn trừ có tên
// `/* aura-allow-spacing: <lý do> */` trong phạm vi một dòng (cùng khuôn `exemptAt` mà
// Kiểm D/F/H đã dùng).

const SPACE_UNIT_PX = 7 // `tokens.json` → `spacing.unit` = "7px", đã đối chiếu ở Kiểm A.
const GRID_PROPS = new Set([
  'padding',
  'padding-top',
  'padding-right',
  'padding-bottom',
  'padding-left',
  'margin',
  'margin-top',
  'margin-right',
  'margin-bottom',
  'margin-left',
  'gap',
  'row-gap',
  'column-gap',
])
/**
 * Thuộc tính kích thước: chỉ xét số `px`, kể cả bên trong `min()`/`minmax()`/`repeat()`;
 * `%` `fr` `vh` `ch` `em` `auto` `fit-content` `var()` cho qua. 0–3px là bề dày nét nên hợp lệ.
 * `ch` passes only inside `round(up, …, 7px)`.
 */
const SIZE_PROPS = new Set([
  'height',
  'min-height',
  'max-height',
  'width',
  'min-width',
  'max-width',
  'flex-basis',
  'grid-template-columns',
  'grid-template-rows',
  'grid-auto-rows',
  'top',
  'right',
  'bottom',
  'left',
  'inset',
])
const STROKE_PX_MAX = 3
const SIZE_PX_RE = /(?<![\w.])-?(?:\d+\.?\d*|\.\d+)px/g
const GRID_KEYWORDS = new Set(['auto', 'inherit', 'initial', 'unset', 'revert', 'revert-layer', 'normal'])
const SPACE_VAR_TOKEN_RE = /^var\(\s*--space-[a-z0-9-]+\s*(?:,[\s\S]*)?\)$/i
const NEG_SPACE_VAR_RE = /^calc\(\s*-1\s*\*\s*var\(\s*--space-[a-z0-9-]+\s*\)\s*\)$/i
const PX_TOKEN_RE = /^(-?\d+(?:\.\d+)?)px$/
const SPACE_UNIT_CALC_RE = /^calc\(\s*var\(\s*--space-unit\s*\)\s*\*\s*(-?\d+(?:\.\d+)?)\s*\)$/i

/**
 * Tách một giá trị shorthand (`padding: 8px 12px`) trên khoảng trắng Ở TẦNG NGOÀI CÙNG —
 * không tách bên trong `var(...)`/`calc(...)`.
 * @param {string} value
 * @returns {string[]}
 */
function splitTopLevelSpace(value) {
  /** @type {string[]} */
  const parts = []
  let depth = 0
  let buf = ''
  for (const ch of value) {
    if (ch === '(') depth += 1
    if (ch === ')') depth -= 1
    if (/\s/.test(ch) && depth === 0) {
      if (buf) parts.push(buf)
      buf = ''
    } else {
      buf += ch
    }
  }
  if (buf) parts.push(buf)
  return parts
}

/**
 * Một token đơn (sau khi tách shorthand) có nằm trên lưới 7px không.
 * Cú pháp không nhận ra được (`%`, `calc()` hình dạng khác, `var()` không phải `--space-*`)
 * ⇒ ĐỎ — cú pháp lạ không được coi là xanh mặc định (`scripts/AGENTS.md`).
 * @param {string} tok
 * @returns {boolean}
 */
function isOnGridToken(tok) {
  const low = tok.toLowerCase()
  if (GRID_KEYWORDS.has(low)) return true
  if (tok === '0' || tok === '0px') return true
  if (SPACE_VAR_TOKEN_RE.test(tok)) return true
  if (NEG_SPACE_VAR_RE.test(tok)) return true
  const calcM = SPACE_UNIT_CALC_RE.exec(tok)
  if (calcM) return Number.isInteger(parseFloat(calcM[1]))
  const pxM = PX_TOKEN_RE.exec(tok)
  if (pxM) return Number.isInteger(parseFloat(pxM[1]) / SPACE_UNIT_PX)
  return false
}

/**
 * Các số `px` lệch lưới trong giá trị của một thuộc tính kích thước.
 * @param {string} value
 * @returns {string[]}
 */
function offGridSizePx(value) {
  return (value.match(SIZE_PX_RE) ?? []).filter((m) => {
    const n = Math.abs(parseFloat(m))
    return n > STROKE_PX_MAX && !Number.isInteger(n / SPACE_UNIT_PX)
  })
}

const ROUND_UP_TO_UNIT_RE = /^round\(\s*up\s*,[\s\S]+,\s*7px\s*\)$/i
const CH_RE = /(?<![\w.-])-?(?:\d+\.?\d*|\.\d+)ch(?![\w-])/gi

/**
 * `ch` widths not wrapped in a balanced `round(up, …, 7px)`.
 * @param {string} value
 * @returns {string[]}
 */
function offGridSizeCh(value) {
  let rest = ''
  for (let i = 0; i < value.length; ) {
    const head = /^round\(/i.exec(value.slice(i))
    if (!head || (i > 0 && /[\w-]/.test(value[i - 1]))) {
      rest += value[i]
      i += 1
      continue
    }
    let depth = 0
    let end = -1
    for (let j = i + head[0].length - 1; j < value.length; j += 1) {
      if (value[j] === '(') depth += 1
      else if (value[j] === ')') {
        depth -= 1
        if (depth === 0) {
          end = j
          break
        }
      }
    }
    if (end < 0 || !ROUND_UP_TO_UNIT_RE.test(value.slice(i, end + 1))) {
      rest += value[i]
      i += 1
      continue
    }
    rest += ' '
    i = end + 1
  }
  return rest.match(CH_RE) ?? []
}

/**
 * @param {number} n
 * @returns {number}
 */
function nearestMultipleOfUnit(n) {
  return SPACE_UNIT_PX * Math.round(n / SPACE_UNIT_PX)
}

/**
 * Phán quyết của một khai báo: các token lệch lưới 7px; rỗng nghĩa là xanh.
 * @param {string} prop
 * @param {string} value
 * @returns {string[]}
 */
function declOffGrid(prop, value) {
  if (SIZE_PROPS.has(prop)) return [...offGridSizePx(value), ...offGridSizeCh(value)]
  if (GRID_PROPS.has(prop)) return splitTopLevelSpace(value).filter((t) => !isOnGridToken(t))
  return []
}

let kChecked = 0
let kBad = 0
let kExempted = 0
for (const p of parsed) {
  for (const b of p.blocks) {
    for (const d of b.decls) {
      const isSize = SIZE_PROPS.has(d.prop)
      if (!isSize && !GRID_PROPS.has(d.prop)) continue
      const value = stripImportant(d.value)
      if (!isSize && splitTopLevelSpace(value).length === 0) continue
      kChecked += 1
      const offGrid = declOffGrid(d.prop, value)
      if (offGrid.length === 0) continue
      if (exemptAt(p, d.index, 'spacing')) {
        kExempted += 1
        continue
      }
      fail(`${where({ ...d, file: p.file, text: p.text })} — \`${d.prop}: ${d.value}\` lệch lưới 7px — \`${offGrid.join(', ')}\``)
      detail(
        isSize
          ? `Bội 7 gần nhất: ${offGrid.map((t) => (/ch$/i.test(t) ? `round(up, ${t}, 7px)` : `${nearestMultipleOfUnit(parseFloat(t))}px`)).join(', ')}. Bề dày nét 0–${STROKE_PX_MAX}px không cần miễn trừ.`
          : 'Làm tròn tới bội số 7 gần nhất (hoà làm tròn lên), hoặc dùng một token `var(--space-*)`.',
      )
      detail('Nếu đây chỉ bù đúng một bề dày viền: thêm `/* aura-allow-spacing: <lý do> */` ngay trên khai báo.')
      kBad += 1
    }
  }
}
if (kBad === 0) {
  pass(
    `${kChecked} khai báo khoảng cách (\`padding\`/\`margin\`/\`gap\`, kể cả biến thể theo cạnh) và kích thước (${SIZE_PROPS.size} thuộc tính) đều trên lưới 7px` +
      (kExempted ? ` (${kExempted} miễn trừ có tên)` : ''),
  )
}

// Tự kiểm K — đúng bốn hàng I/O Matrix liên quan (spec L49-50) qua ĐÚNG hàm sản xuất dùng
// (`isOnGridToken`/`splitTopLevelSpace`), không một bản chép riêng cho tự kiểm.
/** @type {[string, string, string, boolean][]} */
const K_CASES = [
  ['8px lẻ lưới — đỏ', 'padding', '8px', false],
  ['calc(var(--space-unit) * 2.75) lẻ lưới — đỏ', 'padding', 'calc(var(--space-unit) * 2.75)', false],
  ['calc(var(--space-unit) * 3) đúng lưới — xanh', 'padding', 'calc(var(--space-unit) * 3)', true],
  ['var(--space-panel-inline) — xanh', 'padding', 'var(--space-panel-inline)', true],
  ['calc(-1 * var(--space-panel-inline)) — xanh', 'padding', 'calc(-1 * var(--space-panel-inline))', true],
  ['calc(-1 * var(--radius-default)) không phải token khoảng cách — đỏ', 'padding', 'calc(-1 * var(--radius-default))', false],
  ['calc(-2 * var(--space-panel-inline)) hình dạng khác — đỏ', 'padding', 'calc(-2 * var(--space-panel-inline))', false],
  ['14px (bội số 7) — xanh', 'padding', '14px', true],
  ['0 — xanh', 'padding', '0', true],
  ['7px 14px (shorthand, cả hai đúng lưới) — xanh', 'padding', '7px 14px', true],
  ['7px 8px (shorthand, một cạnh lệch) — đỏ', 'padding', '7px 8px', false],
  ['4px của lưới cũ — đỏ', 'padding', '4px', false],
]
let kSelfBad = 0
for (const [name, prop, value, shouldPass] of K_CASES) {
  const ok = declOffGrid(prop, value).length === 0
  if (ok !== shouldPass) {
    fail(`tự kiểm Kiểm K — ca \`${name}\`: mong ${shouldPass ? 'XANH' : 'ĐỎ'}, nhận ${ok ? 'XANH' : 'ĐỎ'}`)
    kSelfBad += 1
  }
}
/** @type {[string, string, string, boolean][]} */
const K_SIZE_CASES = [
  ['width: 200px — đỏ', 'width', '200px', false],
  ['width: 203px — xanh', 'width', '203px', true],
  ['height: 4px — đỏ', 'height', '4px', false],
  ['height: 1px — xanh', 'height', '1px', true],
  ['grid-template-columns: 300px 1fr — đỏ', 'grid-template-columns', '300px 1fr', false],
  ['grid-template-columns: minmax(0, 1fr) 301px — xanh', 'grid-template-columns', 'minmax(0, 1fr) 301px', true],
  ['calc(100% - 30px) — đỏ', 'width', 'calc(100% - 30px)', false],
  ['min(100%, 280px) — xanh', 'max-width', 'min(100%, 280px)', true],
  ['% fr vh em auto fit-content var() — xanh', 'min-width', '50% 1fr 100vh 8.5em auto fit-content var(--x)', true],
  ['width: 24ch — đỏ', 'width', '24ch', false],
  ['min-width: 12ch — đỏ', 'min-width', '12ch', false],
  ['grid-template-columns: minmax(12ch, 1fr) — đỏ', 'grid-template-columns', 'minmax(12ch, 1fr)', false],
  ['width: round(up, 24ch, 7px) — xanh', 'width', 'round(up, 24ch, 7px)', true],
  ['width: round(up, var(--reading-measure), 7px) — xanh', 'width', 'round(up, var(--reading-measure), 7px)', true],
  ['width: round(24ch, 7px) mặc định gần nhất — đỏ', 'width', 'round(24ch, 7px)', false],
  ['width: round(down, 24ch, 7px) — đỏ', 'width', 'round(down, 24ch, 7px)', false],
  ['width: round(up, 24ch, 4px) — đỏ', 'width', 'round(up, 24ch, 4px)', false],
  ['-1px (bề dày nét) — xanh', 'top', '-1px', true],
  ['top: -10px — đỏ', 'top', '-10px', false],
]
for (const [name, prop, value, shouldPass] of K_SIZE_CASES) {
  const ok = declOffGrid(prop, value).length === 0
  if (ok !== shouldPass) {
    fail(`tự kiểm Kiểm K — ca \`${name}\`: mong ${shouldPass ? 'XANH' : 'ĐỎ'}, nhận ${ok ? 'XANH' : 'ĐỎ'}`)
    kSelfBad += 1
  }
}
/** @type {[string, string, boolean][]} */
const K_EXEMPT_CASES = [
  ['margin: -1px with a named reason — exempt', '.x {\n  margin: -1px; /* aura-allow-spacing: sr-only clip */\n}', true],
  ['margin: -1px without a comment — not exempt', '.x {\n  margin: -1px;\n}', false],
  ['exemption without a reason — not exempt', '.x {\n  margin: -1px; /* aura-allow-spacing: */\n}', false],
]
for (const [name, text, shouldExempt] of K_EXEMPT_CASES) {
  const at = text.indexOf('/*')
  const fixture = { text, comments: at < 0 ? [] : [{ text: text.slice(at), index: at }] }
  const exempt = exemptAt(fixture, text.indexOf('margin'), 'spacing')
  if (exempt !== shouldExempt) {
    fail(`tự kiểm Kiểm K — ca \`${name}\`: mong ${shouldExempt ? 'MIỄN' : 'KHÔNG MIỄN'}, nhận ${exempt ? 'MIỄN' : 'KHÔNG MIỄN'}`)
    kSelfBad += 1
  }
}
if (kSelfBad === 0) pass(`tự kiểm Kiểm K — ${K_CASES.length + K_SIZE_CASES.length + K_EXEMPT_CASES.length} ca`)

// ═════════════════════════════════════════════════════════════════════════════════
console.log('\nKiểm L — khung lớp phủ một bề rộng, một vùng cuộn (R1, R4)')
// ═════════════════════════════════════════════════════════════════════════════════
//
// R1: a `src/*Overlay.vue` outside the two exemption lists carries `ui-overlay` and declares no width on
// the frame element. R4: a file on the frame declares no vertical scroller of its own.
// Multi-column screens are exempt from R4 here because their nesting is only measurable on the
// DOM (`measureOverlayFrame` in `e2e/support/overlayFrame.mjs`).

const OVERLAY_FILE_FLOOR = 22

/** Popups that hug their content: exempt from R1 and R4. */
const OVERLAY_POPUP_EXEMPT = new Map([
  ['PaletteOverlay', 'command palette popup, not a full-width screen'],
  ['ProofreadScopeOverlay', 'scope picker popup, not a full-width screen'],
])
/** Multi-column screens spanning the window: exempt from R1, and from R4 at source. */
const OVERLAY_MULTI_COLUMN_EXEMPT = new Map([
  ['AiPromptInspectorOverlay', 'multi-column, spans the window'],
  ['AttributionOverlay', 'multi-column, spans the window'],
  ['BilingualImportPreviewOverlay', 'multi-column, spans the window'],
  ['ExportOverlay', 'multi-column, spans the window'],
  ['ImportPreviewOverlay', 'multi-column, spans the window'],
])

const WIDTH_PROPS = new Set(['width', 'max-width', 'min-width'])
const LITERAL_LENGTH_RE = /\d(?:px|ch|rem|em|vw)\b/i

/**
 * The element carrying `ui-overlay` in the template.
 * @param {string} text
 * @returns {{tag: string, classes: string[]} | null} null when the file does not use the frame
 */
function frameElement(text) {
  const open = /<([a-zA-Z][\w-]*)\b[^<>]*?\sclass\s*=\s*"([^"]*)"/g
  let m
  while ((m = open.exec(text))) {
    const classes = m[2].split(/\s+/).filter(Boolean)
    if (classes.includes('ui-overlay')) return { tag: m[1].toLowerCase(), classes }
  }
  return null
}

/** @param {string} prelude @param {{tag: string, classes: string[]}} frame */
const preludeTargetsFrame = (prelude, frame) =>
  prelude.split(',').some((sel) => {
    const last = sel.trim().split(/[\s>+~]+/).pop() ?? ''
    const parts = last.split(/(?=[.:#[])/)
    return parts[0].toLowerCase() === frame.tag || frame.classes.some((c) => parts.includes(`.${c}`))
  })

/**
 * Does this block's overflow make a vertical scroller? Per CSS Overflow 3 a non-`visible`/`clip`
 * `overflow-x` with `overflow-y` left `visible` computes `overflow-y: auto`.
 * @param {import('./lib/tokens-scan.mjs').CssBlock} block
 * @returns {import('./lib/tokens-scan.mjs').CssDecl | null}
 */
function verticalScrollerDecl(block) {
  /** @param {string} prop */
  const last = (prop) => block.decls.findLast((d) => d.prop === prop) ?? null
  const ov = last('overflow')
  const ovX = last('overflow-x')
  const ovY = last('overflow-y')
  if (!ov && !ovX && !ovY) return null
  const tokens = ov ? stripImportant(ov.value).toLowerCase().split(/\s+/) : []
  const y = ovY ? stripImportant(ovY.value).toLowerCase() : ov ? (tokens[1] ?? tokens[0]) : null
  const x = ovX ? stripImportant(ovX.value).toLowerCase() : ov ? tokens[0] : null
  const yScrolls = y === 'auto' || y === 'scroll'
  const xPromotes = (y === null || y === 'visible') && x !== null && x !== 'visible' && x !== 'clip'
  return yScrolls || xPromotes ? (ovY ?? ovX ?? ov) : null
}

/**
 * R1 + R4 verdict for one overlay file; the real run and the self-check both go through it.
 * @param {ReturnType<typeof parseSource>} p
 * @param {string} name file name without extension
 * @param {{popup: Map<string, string>, multi: Map<string, string>}} lists
 * @returns {string[]}
 */
function overlayVerdict(p, name, lists) {
  const problems = []
  for (const [listName, list] of Object.entries(lists)) {
    if (list.has(name) && !(list.get(name) ?? '').trim()) problems.push(`list \`${listName}\` carries no reason for this file`)
  }
  const frame = frameElement(p.text)
  const multi = lists.multi.has(name)
  if (lists.popup.has(name) || (multi && frame === null)) return problems
  if (frame === null) {
    problems.push('no `ui-overlay` class in the template and not in an exemption list')
    return problems
  }
  if (!multi) {
    for (const b of p.blocks) {
      if (!preludeTargetsFrame(b.prelude, frame)) continue
      for (const d of b.decls) {
        if (WIDTH_PROPS.has(d.prop) && stripImportant(d.value) !== '100%') {
          problems.push(`\`${d.prop}: ${d.value}\` on \`${b.prelude}\` — the frame width comes only from \`--space-overlay-max-width\``)
        }
      }
    }
  }
  if (!multi) {
    for (const b of p.blocks) {
      const d = verticalScrollerDecl(b)
      if (d === null || exemptAt(p, d.index, 'scroll')) continue
      problems.push(`\`${d.prop}: ${d.value}\` on \`${b.prelude}\` — nested scroll region: the frame body is the only vertical scroller`)
    }
  }
  return problems
}

/**
 * `.ui-overlay` in `controls.css`: width only from the token, and at least one such declaration.
 * @param {ReturnType<typeof parseSource>} p
 * @returns {string[]}
 */
function frameCssVerdict(p) {
  const problems = []
  let viaToken = 0
  for (const b of p.blocks) {
    if (!b.prelude.split(',').some((s) => s.trim() === '.ui-overlay')) continue
    for (const d of b.decls) {
      if (!WIDTH_PROPS.has(d.prop)) continue
      if (LITERAL_LENGTH_RE.test(d.value)) problems.push(`\`${d.prop}: ${d.value}\` on \`.ui-overlay\` — literal width`)
      if (d.value.includes('var(--space-overlay-max-width)')) viaToken += 1
    }
  }
  if (viaToken === 0) problems.push('`.ui-overlay` takes no width from `var(--space-overlay-max-width)`')
  return problems
}

const overlayFiles = parsed.filter((p) => /^src[\\/][^\\/]+Overlay\.vue$/.test(rel(p.file)))
{
  const v = judgeFloor(OVERLAY_FILE_FLOOR, overlayFiles.length, 'OVERLAY_FILE_FLOOR', 'tệp `src/*Overlay.vue`')
  if (!v.ok) abort('quần thể lớp phủ', new Error(v.message))
}
const REAL_LISTS = { popup: OVERLAY_POPUP_EXEMPT, multi: OVERLAY_MULTI_COLUMN_EXEMPT }
const overlayNames = new Set(overlayFiles.map((p) => basename(p.file, '.vue')))
let lBad = 0
for (const [listName, list] of Object.entries(REAL_LISTS)) {
  for (const n of list.keys()) {
    if (!overlayNames.has(n)) {
      fail(`list \`${listName}\` names \`${n}\` but there is no \`src/${n}.vue\``)
      lBad += 1
    }
  }
}
for (const n of overlayNames) {
  const hits = Object.values(REAL_LISTS).filter((l) => l.has(n)).length
  if (hits > 1) {
    fail(`\`${n}\` is in ${hits} lists — exactly one allowed`)
    lBad += 1
  }
}
let lMigrated = 0
for (const p of overlayFiles) {
  const name = basename(p.file, '.vue')
  const problems = overlayVerdict(p, name, REAL_LISTS)
  if (frameElement(p.text) !== null) lMigrated += 1
  for (const msg of problems) {
    fail(`${rel(p.file)} — ${msg}`)
    lBad += 1
  }
}
const controlsParsed = parsed.find((p) => rel(p.file) === join('src', 'tokens', 'controls.css'))
if (controlsParsed === undefined) abort('`src/tokens/controls.css`', new Error('not in the scan.'))
else {
  for (const msg of frameCssVerdict(controlsParsed)) {
    fail(`src/tokens/controls.css — ${msg}`)
    lBad += 1
  }
}
if (lBad === 0) {
  pass(
    `${overlayFiles.length} tệp lớp phủ: ${lMigrated} trên khung, ` +
      `${OVERLAY_POPUP_EXEMPT.size} popup + ${OVERLAY_MULTI_COLUMN_EXEMPT.size} màn nhiều cột miễn`,
  )
}

const L_TPL = '<section class="x-panel ui-overlay"><div class="x-body"></div></section>\n'
/** @type {[string, string, string, {popup?: string[], multi?: string[], reason?: string}, string | null][]} */
const L_CASES = [
  ['clean — green', 'X', `${L_TPL}<style>\n.x-panel { padding: 0; }\n</style>`, {}, null],
  ['nested scroller — red', 'X', `${L_TPL}<style>\n.x-body { overflow-y: auto; }\n</style>`, {}, 'nested scroll'],
  ['overflow: hidden auto — red', 'X', `${L_TPL}<style>\n.x-body { overflow: hidden auto; }\n</style>`, {}, 'nested scroll'],
  ['overflow-x: auto computes overflow-y auto — red', 'X', `${L_TPL}<style>\n.x-body { overflow-x: auto; }\n</style>`, {}, 'nested scroll'],
  ['overflow-x: auto with overflow-y: hidden — green', 'X', `${L_TPL}<style>\n.x-body { overflow-x: auto; overflow-y: hidden; }\n</style>`, {}, null],
  [
    'named exemption — green',
    'X',
    `${L_TPL}<style>\n.x-ta {\n  overflow: auto; /* aura-allow-scroll: multi-line input */\n}\n</style>`,
    {},
    null,
  ],
  ['exemption without a reason — red', 'X', `${L_TPL}<style>\n.x-ta {\n  overflow: auto; /* aura-allow-scroll: */\n}\n</style>`, {}, 'nested scroll'],
  ['no frame, in no list — red', 'X', '<section class="x-panel"></section>', {}, 'no `ui-overlay`'],
  ['popup without frame — green', 'X', '<section class="x-panel"></section>', { popup: ['X'] }, null],
  ['max-width on the frame own class — red', 'X', `${L_TPL}<style>\n.x-panel { max-width: 721px; }\n</style>`, {}, 'frame width comes only'],
  ['max-width on scoped .ui-overlay — red', 'X', `${L_TPL}<style>\n.ui-overlay { max-width: 900px; }\n</style>`, {}, 'frame width comes only'],
  ['max-width on the frame tag — red', 'X', `${L_TPL}<style>\nsection { max-width: 900px; }\n</style>`, {}, 'frame width comes only'],
  ['max-width on another class — green', 'X', `${L_TPL}<style>\n.x-field { max-width: 721px; }\n</style>`, {}, null],
  ['multi-column, scroll inside a column — green', 'X', `${L_TPL}<style>\n.x-col { overflow-y: auto; }\n</style>`, { multi: ['X'] }, null],
  ['list entry without a reason — red', 'X', '<section class="x-panel"></section>', { popup: ['X'], reason: '' }, 'carries no reason'],
]
let lSelfBad = 0
for (const [name, file, text, lists, wantMsg] of L_CASES) {
  /** @param {string[] | undefined} names */
  const asMap = (names) => new Map((names ?? []).map((n) => [n, lists.reason ?? 'fixture']))
  const got = overlayVerdict(parseSource(`${file}.vue`, text), file, {
    popup: asMap(lists.popup),
    multi: asMap(lists.multi),
  })
  const ok = wantMsg === null ? got.length === 0 : got.some((g) => g.includes(wantMsg))
  if (!ok) {
    fail(`self-check Kiểm L — case \`${name}\`: expected ${wantMsg === null ? 'GREEN' : `RED (${wantMsg})`}, got ${got.length === 0 ? 'GREEN' : got.join(' | ')}`)
    lSelfBad += 1
  }
}
/** @type {[string, string, boolean][]} */
const L_CSS_CASES = [
  ['.ui-overlay takes its width from the token — green', '.ui-overlay {\n  max-width: var(--space-overlay-max-width);\n}', false],
  ['.ui-overlay literal max-width — red', '.ui-overlay {\n  max-width: 1120px;\n}', true],
  ['.ui-overlay declares no width — red', '.ui-overlay {\n  padding: 0;\n}', true],
]
for (const [name, css, wantRed] of L_CSS_CASES) {
  const red = frameCssVerdict(parseSource('controls.css', css)).length > 0
  if (red !== wantRed) {
    fail(`self-check Kiểm L — case \`${name}\`: expected ${wantRed ? 'RED' : 'GREEN'}, got ${red ? 'RED' : 'GREEN'}`)
    lSelfBad += 1
  }
}
if (lSelfBad === 0) pass(`tự kiểm Kiểm L — ${L_CASES.length + L_CSS_CASES.length} ca, qua cùng hàm \`overlayVerdict\`/\`frameCssVerdict\` với phép kiểm thật`)

// ═════════════════════════════════════════════════════════════════════════════════
console.log('')
if (skippedLinks.length) {
  console.log(`\x1b[33mĐã BỎ QUA ${skippedLinks.length} symlink trong cây nguồn:\x1b[0m ${skippedLinks.join(' · ')}`)
  console.log('')
}
if (failures !== 0) {
  console.log(`\x1b[31m${failures} vi phạm.\x1b[0m`)
  process.exit(1)
}
console.log('\x1b[32mTất cả phép kiểm token đạt.\x1b[0m')
console.log('')
console.log(`Tầm quét: ${files.length} tệp (${componentFiles.length} component) · ${allDecls.length} khai báo CSS.`)
console.log('')
console.log('Ghi chú cho người rà soát — bốn giới hạn, ghi thẳng thay vì để người sau tự phát hiện:')
console.log('  1. Kiểm G nghiệm thu Ở TẦNG TOKEN: nó chứng minh cơ chế khe đã khai ở cả hai theme,')
console.log('     KHÔNG chứng minh khe hiện ra đúng trên màn hình (hoThuFrame.test.ts).')
console.log('  2. Kiểm C kiểm DANH SÁCH ĐÃ KHAI, không phải những cặp tình cờ tồn tại trong mã.')
console.log('     Khi Story 1.14 dựng panel thật, cặp mới phải được thêm vào `contrast.pairs` —')
console.log('     phép kiểm đầy đủ (C1) là thứ bắt việc quên thêm.')
console.log('  3. MƯỜI MỘT deviation khỏi bảng DESIGN.md đang được áp: `spacing.traffic-light-inset`,')
console.log('     `typography.ui-md-strong` (Story 1.14 · AC10),')
console.log('     `typography.source-latin` (Story 1.16 · QĐ #6), `typography.ui-md-wrap`')
console.log('     (Story 1.17 · QĐ #7), hai mục `source-hanviet` (`fontSize` 12,5→14,5px · `fontStyle`')
console.log('     nghiêng→thường; Ice chốt 2026-08-07 vì âm Hán Việt quá nhỏ và khó đọc khi in nghiêng),')
console.log('     `typography.ui-sm-italic` (trạng thái rỗng nghiêng) hai bóng `shadows.*.popover` và hai bóng `shadows.*.panel`.')
console.log('     `DESIGN.md` chưa được sửa cho khớp — đó là một lượt riêng của Ice, không phải')
console.log('     của dev. Xem `deviations` trong `tokens.json`.')
console.log('  4. Cờ `wraps` là mệnh đề về NỘI DUNG sẽ chạy qua token; không phép kiểm tĩnh nào')
console.log('     phân xử được nó khi chưa có component. Cổng chỉ bắt được việc THIẾU cờ.')
process.exit(0)
