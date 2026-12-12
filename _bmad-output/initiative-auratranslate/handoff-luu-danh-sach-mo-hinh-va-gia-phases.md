# Handoff: luu-danh-sach-mo-hinh-va-gia

## Phase 1 (Rust) — done

- Migration 19 `AI_MODEL_LIST_DDL` (schema.rs); pinned-18 tests moved to 19 (store/genre/pinned/glossary/prompt_set_kind contracts; genre + prompt_set_kind downgrade fixtures also drop `ai_model_list`); `config_invariants` census 23 plain / 149 total.
- `core/ai/model_store.rs` (`save`, `load`); `core/ai/models.rs`: `StoredModelListRow`, `stored_row_from_result`, `result_from_stored_row(row, saved_model)`, `price_for_model(saved, model)` (saved non-bundled price, then bundled), `now_epoch_ms` now pub.
- `pricing::cost_usd(price, p, c)`; client `into_translate_usage()` takes no model and returns `cost_usd: None`.
- `commands/aitranslate.rs`: `PreparedTranslateCall.price_per_million` and `CallSettings.price_per_million` (looked up at prepare via `price_for_call`); `priced_usage(usage, price)` applied at the 5 `TranslateOutcome::Done` points (single, quick, quick batch, operation, proofread). Cost only when `TranslateUsage.split_reported` (new field, set by the client when both counts were reported).
- 400 + "api key" (case-insensitive) in `provider_message` -> key rejected in `openai_client_error_family` and `connection_check_error`; other 400 unchanged.
- Wire: `ModelListWire::Listed` gained `listed_at: Option<u64>` (epoch ms); new variant `Unsaved` serialised as `{"kind":"none"}`. `model_list_wire(result, listed_at)`.
- Commands registered in lib.rs: `ai_config_stored_models(tier)`, `quick_ai_config_stored_models()` (read-only, no network). Both list commands call `save_listed_models` after a successful load (`run_model_list_recorded` returns the row; errors/cancel give `None`). `send_prepared_model_list` now returns a 3-tuple.

## Phase 2 (webview) must

- Add `invoke` wrappers for the two stored commands (`src/config/aiconfig.ts`, `quickAiConfig.ts`); `ipc_argument_contract` is RED until they exist (expected: "registered but no invoke() found").
- Type `listed_at` and the `none` kind in the guards.

## Phase 2 (webview) — done

- Wrappers `aiConfigStoredModels(tier)` / `quickAiConfigStoredModels()`; outcome type gained `listed_at` (required nullable number in the guard) and `{kind:'none'}`.
- `aiModelListState.ts`: `showStoredAiModelList(scope)` (clear + read stored, 0 network, resolves true when stored), `loadAiModelList` now keeps the previous list while loading and after an error (status `error` with `listed` kept; `not_configured` keeps it too), `loadAiModelListIfUnsaved(scope)` (read stored, load only if none and no read error).
- Triggers: `loadAiConfigSection` and `settingsState.loadAiConfig` (via `showQuickAiModelList`) read stored on open; tier switch, provider/endpoint save, clear override: clear then read stored after reload; preset pick (any provider, local included): stored only; key save success => `loadAiModelListIfUnsaved`; reload button still `loadAiModelList`.
- Picker: button "Cập nhật" (`models_update`) when listed, "Tải danh sách mô hình" otherwise; line `models_listed_at` "Cập nhật lúc dd/MM/yyyy HH:mm" (`data-model-listed-at`); error alert now rendered above a kept list. `models_reload` key removed.
- Tests touched only for fixtures: `listed_at` added to listed outcomes in aiModelPicker/aiModelListState/quickAiConfig/aiConfigConnectionTest; aiConfigState mock gained `aiConfigStoredModels`. vue-tsc, check:i18n, check:lint, ipc_argument_contract green.
- Still red (assert old behaviour, Phase 3 rewrites for S1-S5): aiModelListState "loading both Settings sections ... lists nothing", "a saved key lists once ...", "choosing a provider lists only for a local runtime ...", "the quick key lists through the quick command only ...", "M5: a failed reload removes the list of the previous key" (now keeps it); aiModelPicker "a loaded list relabels the button as reload" (label is now "Cập nhật"). No vitest yet for `showStoredAiModelList`, `loadAiModelListIfUnsaved`, `listed_at` line.

## Phase 3 notes

- Not yet written: S6/S7 per path, S8/S9, no-overwrite-on-error, stored-read no-network, round-trip tests of `stored_row_from_result`/`result_from_stored_row`.
- Existing tests touched only for compile/pins: 5 `PreparedTranslateCall` literals got `price_per_million: None`; `ai_translate_contract` two `into_translate_usage` cases adjusted; `model_list_contract` Listed destructure uses `..`.
- Full suite not run (Phase 3). Targeted contracts above passed; `ipc_argument_contract` red as noted.

## Phase 3 (tests) — done

- New `tests/model_price_contract.rs` (9 cases): DDL columns + PK, save/load round trip and replace-own-pair, unreadable row = not saved, failed/cancelled load leaves the row unchanged, stored read opens no connection (listener accept stays WouldBlock), S6/S7 on single/batch/quick/proofread prepare (provider `ollama`, no keychain), S8/S9 on both mappers plus a real-client 400 body.
- Counter-check: `price_for_call(None, ..)` at the single-segment prepare turned S6 red on index 0 only.
- AD-13 gate `ai_boundary` was red after Phase 1 (command layer named `core::ai::model_store`, `pricing::cost_usd` and new `models` names bare). Fixed by re-exporting `load_stored_list`/`save_stored_list`/`cost_usd` from `core::ai::models` and widening `ALLOWED_AI_MODELS_NAMES_IN_COMMAND_SEAM` (9 -> 17 names): this is an approved-surface list, widened for AD-75, not an exemption.
- Vitest: `aiModelListState` S1-S5 rewritten (route mock answers the two stored commands), picker label "Cập nhật" + `data-model-listed-at`.
