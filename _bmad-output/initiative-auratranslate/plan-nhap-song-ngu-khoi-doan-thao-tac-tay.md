---
title: 'Giữ khối đoạn: bỏ đề xuất máy, thêm "đoạn nguồn chưa dịch" và "bỏ đoạn dịch thừa"'
type: 'feature'
ticket: ''
created: '2026-12-02'
status: done
baseline_revision: '37e3f5dd97143e5b73702b49e2cfd5ab2eb9f3a7'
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
  - '{project-root}/_bmad-output/initiative-auratranslate/plan-nhap-song-ngu-giu-khoi-doan.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** In *Giữ khối đoạn*, accepting the machine proposal on the repo's real `docs/…Chuộc tội…(Phần 1).docx` imports 14 of 39 pairs shifted by one, silently: the proposal places its one join by cumulative length, between target paragraphs 25 and 26. The real differences in that file are a source paragraph with no translation (`……`) and two extra target lines at the end (`(Còn tiếp)`, `Dịch từ: …`), which target-side join/split cannot express. Commit `37e3f5dd` described the result as correct; its e2e checked one pair near the top.

**Approach:** Block mode drops the machine proposal. A mismatched row gets two manual actions beside the existing target join/split: mark a source paragraph *Chưa dịch* (imported with an empty target) and mark a target piece *Bỏ* (not imported, counted in the preview). Rust re-validates every action at rebuild and confirm; the row resolves only when kept pieces equal non-untranslated source paragraphs, and pairs them in order.

**Success signal:** on the real docx, marking `……` *Chưa dịch* and dropping `(Còn tiếp)` and `Dịch từ: …` unlocks confirm with no join, and the import writes 39 segments: pairs 0–36 one-to-one (through `三天后…` ↔ `Ba ngày sau…`), `……` with an empty target, `雨雪…` ↔ `Mưa tuyết…`.

### Decisions (Ice, 2026-12-02)

- **Manual actions, no machine proposal in block mode.** Sentence mode keeps its proposal and bulk accept unchanged.
- **Follow-up commit**, not an amend; its message says plainly that `37e3f5dd` overstated the result.

## Boundaries & Constraints

**Always:**
- One regrouping per row, validated by `bilingual::resolve`; the two new lists travel in it. A stale snapshot (source units or `target_line` changed) drops the whole regrouping, as today.
- A *Chưa dịch* segment is written like the existing untranslated case: empty target, origin `none`, not `segment_unlinked` (AD-47).
- Dropped target pieces are counted per Chapter and shown in the preview before confirm, worded in paragraphs in block mode.
- Block-mode flags as in the prior plan: both paragraph-end flags on every segment, off for the Chapter's last.
- Every action is a focusable button (AD-34) with a pointer path (AD-62); confirm stays locked while any row is unresolved.

**Never:**
- No change to sentence mode's proposal, bulk accept, `Skip`, or wire payloads: the new wire fields default to empty.
- No new import path, no source-side join, no automatic alignment.
- *Chưa dịch* and *Bỏ* are refused (row stays listed) in sentence mode.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|---|---|---|---|
| Real docx | 39 vs 40; `……` Chưa dịch; drop the last two pieces | 39 segments as in Success signal | none |
| Real docx, nothing marked | block mode open | row listed, no proposal line, no bulk-accept button, confirm locked | none |
| Counts still differ | marks leave kept pieces ≠ translated sources | row stays listed | confirm locked |
| Out-of-range or duplicate index | wire carries index ≥ len or repeated | row stays listed, nothing written | no panic |
| All sources Chưa dịch | every source marked, every piece dropped | every segment untranslated, dropped count = piece count | none |
| Stale regrouping | toggle header after marking | marks dropped, row listed again | none |
| Sentence mode with new lists | lists non-empty, unit Sentence | row stays listed | confirm locked |

</frozen-after-approval>

## Code Map

- `src-tauri/src/core/segment/bilingual.rs` -- `BilingualRegrouping` :449 gains `untranslated_sources: Vec<usize>` (source unit indices) and `dropped_targets: Vec<usize>` (piece indices after cuts); `resolve` :486 Cuts branch: `apply_cuts` → drop pieces → check count → pair in order, `""` for untranslated; refuse non-empty lists when `unit == Sentence`. `propose_cuts` :346 returns empty in `Paragraph` (the source>target fallback at :367 goes). Unit tests :587–933 use helper `reg`.
- `src-tauri/src/core/segment/pipeline.rs` -- `split_segments_step` :2222; resolve call :2309; dropped pieces add to `skipped_target_sentence_count` (:2331, the same counter the preview already shows; rename not needed).
- `src-tauri/src/commands/project/bilingual.rs` -- `BilingualRegroupingWire` :67 gains the two fields with `#[serde(default)]`; `From` :75–89.
- `src/config/project.ts` -- `BilingualRegroupingInput` :774 gains the two optional arrays.
- `src/bilingualImportPreviewState.ts` -- `regroupings` Map :89; builders `setRegroupingCuts` :296 / `setRegroupingSkip` :306; add toggles for source *Chưa dịch* and piece *Bỏ*; `acceptAllBilingualProposals` :730 and its `A` key not offered in block mode.
- `src/BilingualImportPreviewOverlay.vue` -- source `<ol>` :828–836 and target pieces `<ol>` :837–845 get one toggle button per item; proposal line :875–882 and "Áp mọi đề xuất" :884–902 hidden in block mode; skipped count `<p>` :770–778.
- `src/i18n/vi.json` -- labels near :1305–1314; a block-mode variant of `skip_dropped_target_count` (:1314) in paragraphs.
- Tests: `src-tauri/tests/bilingual_import_contract.rs` helpers `cuts_regrouping` :36, block cases :3721–4120 (the three proposal-based block cases are rewritten to the new actions); `tests/frontend/importPreviewBilingual.test.ts`; `e2e/specs/bilingual-block-docx.e2e.mjs` (today clicks "Áp mọi đề xuất").

## Tasks & Acceptance

**Execution:**
- [x] `src-tauri/src/core/segment/bilingual.rs` -- two lists on `BilingualRegrouping`, resolve rules, no proposal in Paragraph mode; unit tests for each matrix row.
- [x] `src-tauri/src/core/segment/pipeline.rs` -- count dropped pieces into the existing counter.
- [x] `src-tauri/src/commands/project/bilingual.rs` -- wire fields, default empty.
- [x] `src/config/project.ts`, `src/bilingualImportPreviewState.ts`, `src/BilingualImportPreviewOverlay.vue`, `src/i18n/vi.json` -- toggles, hidden proposal UI in block mode, paragraph wording of the dropped count.
- [x] `src-tauri/tests/bilingual_import_contract.rs` -- real-docx case read via `CARGO_MANIFEST_DIR`: the three marks give 39 segments and the eight anchor pairs below; plus the matrix rows; wire decode of a payload without the new fields.
- [x] `tests/frontend/importPreviewBilingual.test.ts` -- toggles reach the rebuild payload; cut toggle clears that row's drops; no bulk accept in block mode.
- [x] `e2e/specs/bilingual-block-docx.e2e.mjs` -- click the three marks, confirm, assert ALL 39 written pairs against a literal fixture of (source prefix, target prefix) pairs.

**Acceptance Criteria:**
- Given the real docx in block mode, when the three marks are made and the import confirmed, then pairs 3 `离开明媚如画的江南`↔`Rời khỏi vùng Giang Nam`, 15 `的确不错`↔`Quả thực rất tốt`, 16 `那天回去很晚`↔`Hôm đó vì giúp Hoa`, 25 `──大不了`↔`.... Cùng lắm thì`, 26 `一阵《西游记》`↔`Một tràng nhạc chuông`, 36 `三天后`↔`Ba ngày sau`, 37 `……`↔empty, 38 `雨雪`↔`Mưa tuyết` hold, and the preview showed 2 dropped paragraphs.
- Given the *Chưa dịch* or *Bỏ* seam is removed from `resolve`, when `bilingual_import_contract` runs, then the real-docx case fails.

## Design Notes

- Drops index pieces after cuts because the user sees pieces; a cut toggle on a row re-numbers its pieces, so the webview clears that row's drop marks on a cut toggle (one click to re-mark). Untranslated marks index source units, which cuts never change.
- Pairing rule, golden example (3 sources, 4 pieces): untranslated `{1}`, dropped `{3}` → kept pieces `[p0, p1, p2]`, translated sources `[s0, s2]` → count 3 ≠ 2 ⇒ unresolved; with dropped `{2, 3}` → `(s0,p0) (s1,"") (s2,p1)`.

## Verification

**Commands:**
- `npm run build && cd src-tauri && cargo test --test bilingual_import_contract --test ipc_contract --test segment_contract` -- expected: green.
- `cd src-tauri && cargo test --lib core::segment::bilingual` -- expected: green.
- `npx vitest run tests/frontend/importPreviewBilingual.test.ts tests/frontend/importPreviewBilingualWireShape.test.ts` -- expected: green.
- `npx wdio run e2e/wdio.conf.mjs --spec e2e/specs/bilingual-block-docx.e2e.mjs --spec e2e/specs/bilingual-cut-mouse.e2e.mjs --spec e2e/specs/story-6-28-bilingual-into-existing.e2e.mjs --spec e2e/specs/story-6-29-docx-detect.e2e.mjs` after `cargo build --features wdio` -- expected: 4 passed, outside the sandbox.

## Implementation Notes

- `resolve` returns a new `RegroupResolution::PairedDropping(pairs, dropped)` only when marks are present; `Paired` is unchanged. `index_set` rejects out-of-range and repeated indices (row stays listed).
- `propose_cuts` returns empty in `Paragraph`; the `A` key, bulk accept and proposal line are off in block mode. Two commands (`import.preview.bilingual_toggle_untranslated`, `..._toggle_dropped`) act on the aimed button (mousedown or focus), same shape as the cut toggle.
- The webview sets `activeMismatchRow` before the rebuild so a row resolved by a mark stays on screen (held); a cut toggle clears that row's drops.
- The real-docx contract case reads `docs/` (git-ignored) and skips when absent. Counter-check: forcing `marked = false` in `resolve` turned 5 block cases red, including the real-docx one.
- The real docx lives in git-ignored `docs/`, so CI guards a synthetic twin (Rust `synthetic_twin_of_the_real_docx_...` via `docx_rs`, e2e via `e2e/support/miniDocx.mjs`) with the real file's traits; the real file is checked only locally (the real-docx Rust case skips when absent). Counter-check: removing the drop filter in `resolve` turns the twin red.
- Existing sentence-behaviour vitest cases now switch to *Tách câu* explicitly. e2e: the four specs passed on WKWebView (wdio build).

## Plan Change Log

## Review Triage Log

Pass 1 (quick, iteration 0): high 0 · medium 1 · low 7 · false 0 · maybe-false 0.

- medium · patch — the two mark buttons set `aria-pressed` and swap their label, so assistive tech announces the opposite state (AD-34). `aria-pressed` removed; action labels kept.
- low · patch — block-mode dropped-count text names "Bỏ" as the cause, but the counter also sums target paragraphs dropped by Skip on an empty-source row. Reworded without a cause.
- low · patch — literal zero-width characters in the e2e `invisible` regex; written as escapes.
- low · reject — "e2e and CI no longer exercise the real file / 39 pairs; twin is 10 vs 11": `docs/` is git-ignored, so CI cannot hold the file; the real-docx Rust case runs in `cargo test` of `pre-push` on Ice's machine where the file exists (passed in the full run 2026-12-02). The pair-25 shift came from the machine proposal, which block mode no longer offers (`paragraph_proposal_is_always_empty`).
- low · reject — arrow keys idle while a mark button has focus: `onMismatchKeydown` returns for every button target so Enter activates the focused button; same rule as the existing cut buttons; changing key routing is more than a direct correction.
- low · reject — `.bip-mark` has no own rule: the buttons use the repo's `ui-btn`; no rendering defect shown.
- low · reject — duplicate of the real-file finding (twin counts).
- reject — Tasks checklist unticked while `in-review`: names no code defect; ticked at step 5.
