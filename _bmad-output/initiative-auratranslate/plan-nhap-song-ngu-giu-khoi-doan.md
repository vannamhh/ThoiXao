---
title: 'Nhập song ngữ giữ nguyên khối đoạn, không tách câu'
type: 'feature'
ticket: ''
created: '2026-12-02'
status: done
baseline_revision: 'cc1c6352e17ab254831867c37481f3fd48404bb5'
route: 'full'
route_source: 'auto'
risk: 'medium'
review: 'quick'
review_source: 'pinned'
lenses_ran: ['quick']
review_loop_iteration: 0
context:
  - '{project-root}/src-tauri/AGENTS.md'
  - '{project-root}/src/AGENTS.md'
  - '{project-root}/e2e/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Importing a two-column review file (`.csv`/`.tsv`/`.docx` table) always splits both cells of each row into sentences (FR116) and locks confirm while a row's sentence counts differ. A reviewer who wants to read and edit the translation block by block gets sentence-sized segments plus a regrouping chore that they never asked for.

**Approach:** A switch on the bilingual preview, *Tách câu* / *Giữ khối đoạn*. In block mode each cell is cut at its paragraph breaks instead of its sentences, and paragraphs pair in order inside the row: one segment per paragraph. The switch travels through preview, rebuild and confirm like `has_header`, so the preview, the confirm lock and the written segments all match the shown mode.

**Success signal:** the repo's real `docs/…Chuộc tội…(Phần 1).docx` (1 row, 39 vs 40 non-empty paragraphs) opens in block mode with that row listed as mismatched; after regrouping it imports, and the Workspace grid shows one block per source paragraph with the translation beside each.

### Decisions (Ice, 2026-12-02)

- **Ice decides here, against FR23/FR116 for this mode.** The same commit appends a 🔵 note under FR116 in `prd-auratranslate.md`: in block mode the unit is the paragraph, not the sentence. No correct-course run.
- **Paragraph pairing, a mismatched row locks confirm.** A cell is cut into its non-empty lines after normalize (AD-39); equal counts pair in order; a row whose paragraph counts differ is listed and confirm stays locked, fixed with the 6.17 join/split UI and its machine proposal working on paragraphs instead of sentences. Joined paragraphs are joined with a space (`""` for zh), so no segment carries `\n`.
- **Block flags (Ice, 2026-12-02, after implementation).** In block mode every paragraph unit is a real paragraph: source and target paragraph-end flags are on for every segment except the last of the Chapter. Sentence mode keeps the row-end rule.
- **No mid-sentence line join in block mode (Ice, 2026-12-02, after implementation).** Block mode still runs normalize (CRLF, trim, blank-line collapse) but skips its mid-sentence line join, because inside a table cell each line is a paragraph. Measured on the real docx with the join on: title + author merged and `…字：荣哥忌日` glued to the next paragraph, 39 → 37.
- **Default is *Giữ khối đoạn*.** Every fresh bilingual open (and each docx text → bilingual switch, which 6.29 treats as a fresh open) starts in block mode; *Tách câu* is one click away.

## Boundaries & Constraints

**Always:**
- One AD-39 pipeline: the mode is a `PipelineInput` field read in `split_segments_step`. No second import path.
- AD-47: paired segments write `target_text`, baseline and `translation_origin = bilingual_import` in the same `INSERT` (`insert_bilingual_segments`, unchanged).
- AD-37/AD-46: the paragraph-end flags are off for the last segment of the Chapter in both modes; otherwise on for the last segment of each row (sentence mode) or for every segment (block mode).
- Block segments are not marked `segment_unlinked`. That marker means the sentence counts differed.
- Rebuild and switch never read the file (`ipc_contract` guard extended to the new argument). Destination (6.28), header, columns and table choice carry across a sentence ↔ block switch; regroupings are dropped on that switch (their units changed).
- Rust re-validates every paragraph regrouping at rebuild and confirm, as 6.17 does for sentences (`bilingual::resolve`).
- Sentence mode stays byte-identical to today.

**Never:**
- No `\n` inside a stored segment (`segment_contract.rs::no_segment_ever_carries_a_line_break`).
- No change to the plain-text import, reviewer re-import (AD-38, AD-52) or the AI batch limits.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| One paragraph per row | `.csv`, 3 rows, mode block | 3 segments, each the full cell on both sides | none |
| Several sentences, one paragraph | cell `A。B。` / `A. B.` | 1 segment holding both sentences | none |
| Empty target cell | row with source only | one segment, empty target, origin `none` | none |
| Empty source cell | row with target only | same refusal as sentence mode today | confirm locked, row listed |
| Equal paragraphs | one row, 3 vs 3 paragraphs, not the Chapter's last row | 3 segments, both paragraph-end flags on for all three | none |
| Unpunctuated line | cell `Title\nBody.` in block mode | 2 units, not joined | none |
| Mismatched paragraphs | real docx: 1 row, 39 vs 40 | row listed with a machine proposal | confirm locked until the proposal is accepted or the row regrouped by hand |
| Switch back | block → sentence | preview identical to a fresh sentence-mode open | none |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/segment/pipeline.rs` -- `PipelineInput` (:334–348) gains the mode with a builder beside `with_bilingual_columns` (:443); `split_segments_step` (:2200) passes the unit to `bilingual::derive_row`; the `ImportUnlinked` join (:2287–2301) shows the space/`""` joiner; Chapter-end flag off at :2329. ⚠️ Per-cell normalize (:1198–1218) joins lines that break mid-sentence, so paragraph counts after normalize may differ from the raw 39/40: measure on the real docx before writing the e2e numbers.
- `src-tauri/src/core/segment/bilingual.rs` -- `derive_row` (:234) takes the unit (sentence via `split_source_text`, or paragraph = non-empty line) so `BilingualMismatch` (:185), `machine_boundaries`/`propose_cuts`/`apply_cuts` (:258–372) and `resolve` (:454) serve both modes from one code path; `BilingualSegment` (:144) unchanged.
- `src-tauri/src/core/segment/split.rs` -- `split_source_text` (:225) treats `\n` as a hard break (:247); block mode must not call it.
- `src-tauri/src/commands/project/wire.rs` -- `preview_bilingual_import_from_file` (:1089), `rebuild_bilingual_import_preview` (:1233), `confirm_bilingual_import` (:1302), `preview_docx_import` (:1140), `switch_docx_import_shape` (:1183): add the mode argument.
- `src-tauri/src/commands/project/bilingual.rs` -- `preview_bilingual_import` (:222), `confirm_bilingual_import_with_policy` (:471), `confirm_bilingual_append_import_with_policy` (:540).
- `src-tauri/src/commands/segment/import.rs:144` -- `insert_bilingual_segments`: no change expected.
- `src/config/project.ts` -- wrappers :915, :1013, :1025, :1066.
- `src/bilingualImportPreviewState.ts` -- add a mode ref beside `hasHeader` (:72) with a setter like `setBilingualHasHeader` (:553) that calls `refresh()`; pass it at rebuild (:337) and confirm (:730).
- `src/BilingualImportPreviewOverlay.vue` -- the switch next to the header checkbox (:581–584).
- `src/i18n/vi.json:1296` -- labels beside `mode.library.preview.bilingual_has_header`.

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/core/segment/bilingual.rs` -- unit parameter on `derive_row` and the proposal/cut helpers; paragraph proposal cuts and joins at paragraph boundaries.
- [x] `src-tauri/src/core/segment/pipeline.rs` -- mode field + builder; `split_segments_step` passes the unit -- one seam, both new-Work and append paths read it.
- [x] `_bmad-output/initiative-auratranslate/prd-auratranslate/prd-auratranslate.md` -- 🔵 note under FR116 (decision 1).
- [x] `src-tauri/src/commands/project/{wire,bilingual}.rs` -- thread the mode through preview, rebuild, confirm, docx preview and switch.
- [x] `src/config/project.ts`, `src/bilingualImportPreviewState.ts`, `src/BilingualImportPreviewOverlay.vue`, `src/i18n/vi.json` -- switch, rebuild on change, pass at confirm.
- [x] `src-tauri/tests/bilingual_import_contract.rs` -- every matrix row; block-mode output passes `no_segment_ever_carries_a_line_break`'s check.
- [x] `src-tauri/tests/ipc_contract.rs` -- new argument on the three wires and the docx switch; rebuild still never reads the file.
- [x] `tests/frontend/importPreviewBilingualWireShape.test.ts` -- mode reaches rebuild and confirm; default is block.
- [x] `e2e/specs/bilingual-cut-mouse.e2e.mjs`, `story-6-28-…`, `story-6-29-…` -- switch to *Tách câu* explicitly where they assert sentence behaviour.
- [x] `e2e/specs/` -- one new spec: open the real docx, see the row locked, accept the proposal, confirm, grid shows 39 paragraph blocks with the translation.

**Acceptance Criteria:**
- Given a bilingual preview in sentence mode, when the user switches to *Giữ khối đoạn*, then the preview rebuilds from the stash and its segment count equals the block count.
- Given block mode, when the user confirms into a new or an existing Work, then the written segments equal what the preview showed.
- Given the block seam is removed from `split_segments_step`, when `bilingual_import_contract` runs, then the block-mode cases fail.

## Design Notes

- Unit, not branch: the mode only changes how a cell is cut into units; pairing, mismatch, proposal, regrouping and write stay one code path. A separate block branch would duplicate the 6.17 machinery.
- AI translate batches count segments (`TRANSLATE_CALL_MAX_SEGMENTS = 100`), not characters; block segments make larger calls. Reviewer files already carry their translation, so this is left as is and noted in the commit.

## Verification

**Commands:**
- `npm run build && cd src-tauri && cargo test --test bilingual_import_contract --test ipc_contract --test segment_contract` -- expected: green.
- `npx vitest run tests/frontend/importPreviewBilingual.test.ts tests/frontend/importPreviewBilingualWireShape.test.ts` -- expected: green.
- `npm run test:e2e -- --spec <new spec>` -- expected: green, run outside the sandbox.

## Implementation Notes

- The mode is `BilingualUnit` (`Sentence` | `Paragraph`) in `bilingual.rs`; `derive_row` and `resolve` take it, so pairing, proposal and regrouping stay one path. Wires carry it as `paragraph_blocks: bool`.
- Block cut = non-empty lines of the normalized cell, trimmed; any non-empty source with an empty target imports one untranslated segment per source paragraph (origin none).
- Legacy-signature callers (`confirm_bilingual_import` wrapper, `create_work`, `BilingualParams::NEUTRAL`, `create_work_with_progress` callers) pass `Sentence`; only the wires and the preview/append/confirm paths pass the user's mode.
- Flags: block mode sets both paragraph-end flags on every segment (`every_unit_ends_a_paragraph` in `split_segments_step`); the Chapter's last segment is still forced off.
- Line join: `normalize_keeping_lines` is a sibling of `normalize` over one private body (`normalize_lines`, a `join_mid_sentence` flag); the pipeline picks it per cell in block mode. Sentence mode and all other callers are untouched.
- Block cut ignores lines made only of whitespace and invisible format characters (U+FEFF, U+200B-U+200D, U+2060): the real docx has a lone U+FEFF line that otherwise shifted every pair. Measured on the real docx with it ignored and the join off: 39 source paragraphs against 40 target, row listed, confirm locked; the join-on count was 37. Block-mode proposals cut only at paragraph boundaries, adding word boundaries only when there are too few (source > target), which aligns `离开明媚如画的江南…` with `Rời khỏi vùng Giang Nam…` after accepting the proposal (39 segments). Sentence mode on this docx emits no FEFF-only segment (one sentence carries an inner U+FEFF), so nothing to log there.
- Counter-checks by real removal: flag seam forced off turned 2 block cases red; join seam forced on turned the unpunctuated-line case red; `derive_row` unit forced to `Sentence` turned 5 of 7 red (first pass).
- Frontend: default block (`BILINGUAL_PARAGRAPH_BLOCKS_DEFAULT`), radio pair `#bip-unit-sentence` / `#bip-unit-paragraph`, switching drops regroupings and rebuilds from the stash.
- 6-28 and 6-29 e2e specs use one sentence per row, so they were left in default block mode; `bilingual-cut-mouse` selects *Tách câu* explicitly. All four bilingual e2e specs were run on WKWebView (wdio build).
- Unrelated: `eslint` reports 2 `no-unnecessary-condition` errors in `src/glossaryQueueState.ts:527`, untouched here.
- 🔵 2026-12-02: the proposal result above held only for the early pairs; accepting it on the real docx shifted pairs 25–38 by one (14/39), because the one join landed between target paragraphs 25 and 26. Block mode no longer offers a proposal: `plan-nhap-song-ngu-khoi-doan-thao-tac-tay.md`.

## Plan Change Log

- 2026-12-02, after the first implementation pass: Ice renegotiated two frozen rows. (1) Block-mode flags were row-end only, so the real one-row docx would export as a single paragraph; now every block carries both flags. (2) Normalize's mid-sentence join merged real docx paragraphs (39 → 37); block mode now skips that join. KEEP: the `BilingualUnit` seam in `derive_row`/`resolve`, the 8 block cases, the counter-check.

## Review Triage Log

Pass 1 (quick, iteration 0): high 0 · medium 3 · low 6 · false 2 · maybe-false 0.

- medium · patch — `propose_cuts` block mode, source > target paragraphs: only target paragraph boundaries are candidates, so the proposal is short and bulk accept never resolves the row (read at `bilingual.rs` `propose_cuts`). Word boundaries added only when paragraph boundaries are too few.
- medium · patch — `untranslated_block` covers only a 1-paragraph source; an n-vs-0 row stays a mismatch with no proposal, against matrix row "Empty target cell". Generalised to any non-empty source.
- medium · defer — "Nhập không khớp" (`ImportUnlinked`) joins a whole mismatched row into one segment; on the one-row docx that is a 12 k segment with its paragraphs lost. Same outcome in sentence mode before this change, so pre-existing; logged in `deferred-work.md`.
- low · patch — `cut_cell` trims whitespace but not U+FEFF/U+200B–D/U+2060 at the ends of a text line.
- low · patch — added Vietnamese restatement in the `derive_row` doc comment (AGENTS.md comment rules).
- low · patch — new `// ═══` banner in `bilingual_import_contract.rs`.
- low · patch — e2e docblock with measured counts; one-line restating doc comments in `project.ts` and `bilingualImportPreviewState.ts`.
- low · reject — `#[expect(clippy::too_many_arguments)]` on `preview_docx_import_shape`: named, carries a reason, 29 precedents in `src/`; a parameter struct is more than a direct correction.
- low · reject — pair-count label switches unit before the rebuild returns: a transient label for one rebuild; fixing needs new state.
- low · reject — new e2e asserts written segments over IPC rather than grid DOM: the grid renders the same store; no defect shown.
- false — "`cargo fmt --check` rejects the long line at `bilingual_import_contract.rs:2514`": `cargo fmt --check` exits 0.
- false — "new e2e spec unrun": `bilingual-block-docx` and `bilingual-cut-mouse` ran and passed on WKWebView (wdio build, 2026-12-02). Plan checkbox/status remark names no code defect: rejected.
