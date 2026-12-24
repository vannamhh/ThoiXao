# Review guide

- Not a finding: unticked tasks or empty logs in the plan of the build under review.
- WebKit gives a clicked button no focus. For any new button near the grid or in an overlay, check where focus and the caret go on mousedown, and after the button is disabled or removed.
- When a Rust signature, IPC parameter, UI label or class changes, grep `src-tauri/tests` and `e2e/specs` for the old text: `ipc_contract.rs` pins source strings, and specs pin labels and selectors.
- When a diff deletes CSS rules, read the selectors left beside the cut: a dangling `.a,` merges into the next rule and no gate sees it.
