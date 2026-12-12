# Handoff: chon nha cung cap va mo hinh (plan-chon-nha-cung-cap-va-mo-hinh-chi-nhap-khoa.md)

## Phase 1 (Rust) — DONE, for the Phase 2 agent

### Rust surface (all under `src-tauri/`)
- `src/ports/translation_provider.rs`: `ModelListRequest`, `ListedModel`, `ModelListOutcome`, trait `ModelListing` (separate from `ConnectionCheck`, so the `Scripted` fake in `connection_check_contract.rs` is untouched).
- `src/core/ai/client.rs`: `get_model_list_body` is the one transport for Thu ket noi and the list; `parse_model_list` (strips `models/`, reads OpenRouter `pricing` as per-million, <= 0 or non-number => None); `check_model_list` unchanged.
- `src/core/ai/models.rs`: `is_translation_model`, `recommended_model`, `assemble_model_list`, `run_model_list` (+ `PricePageReader` / `LivePricePages` seam, `PriceStatus`, `ModelListResult`). Also the facade the command layer may import (frozen name list in `tests/ai_boundary.rs`, `ALLOWED_AI_MODELS_NAMES_IN_COMMAND_SEAM`).
- `src/core/ai/pricefetch/{mod,fetch,parse}.rs`: `PRICE_PAGES` allowlist, `fetch(vendor, cancel)`, `fetch_url(url, allowed_predicate, cancel)` (test seam: the predicate is the host check; remove the `if !allowed(&current)` branch for the red counter-check), `matches_page`, `is_allowlisted`, `parse_{anthropic,openai,gemini,xai}`.
- `src/core/ai/pricing.rs`: `PRICES_AS_OF = 2026-12-12`, rows for the five recommended models, `bundled_price(id)`. `estimate_cost_usd` unchanged.
- `src/core/webimport/allowlist.rs`: `ResourceKind::PriceTable` (serialises `"price_table"`; `Allowlist::decide` always Denied). Price hops land in `DomainLogState` with that kind, tier `Allowed(Tier::One)`.
- `src/commands/aitranslate.rs` (+ `lib.rs`): commands `ai_config_list_models(tier)`, `ai_config_list_models_cancel`, `quick_ai_config_list_models`, `quick_ai_config_list_models_cancel`; states `ModelListGeneration`, `QuickModelListGeneration`; seam `run_model_list_wire(provider, pages, prepared, cancel)`; `prepare_model_list_with_key`, `prepare_quick_model_list`; `model_list_wire`, `price_log_entries`.
- Tests touched (to stay green): `tests/ai_boundary.rs` (AI_FLOOR 9, models seam), `tests/config_invariants.rs` (4 more plain commands: 21 in aitranslate.rs, 147 tree-wide).

### Wire (JSON, serde `tag = "kind"`)
- `{kind:'listed', models:[{id, input_usd_per_million|null, output_usd_per_million|null, price_source:'page'|'openrouter'|'bundled'|null, price_as_of:'2026-12-12'|null (only for 'bundled'), recommended}], saved_model_listed: boolean|null, price_status:'read'|'unreadable'|'network_error'|'not_applicable', price_host: string|null, price_read_at: epoch-ms|null}`
- `{kind:'not_configured'}` (no endpoint, or provider needs a key and none is stored), `{kind:'cancelled'}`.
- `saved_model_listed` is `null` when no model is saved (plan said boolean; null is the honest "nothing to report"). Phase 2 shows the M3 sentence only on `false`.
- Rows arrive already filtered, priced and sorted; the webview must not re-sort or re-filter.
- Errors are `IpcError` via the connection-check mapping (`ai_config.test_key_rejected`, `test_unreachable`, ...).
- Quick tier lists from `quick_provider`/`quick_endpoint` plus the Quick keychain account only, never the main config.

### What Phase 2 must do that Phase 1 left red or open
- `tests/ipc_argument_contract.rs` is RED until the TS wrappers exist: it needs an `invoke()` for each of the four new commands in `src/**/*.ts` (`invoke('ai_config_list_models', { tier })`, the `_cancel` ones, and the quick pair). Everything else I ran is green.
- Domain log UI: `src/settingsState.ts` `domainLogKindLabelKey` needs a `'price_table'` case (label "Bang gia") and `DomainLogEntryWire['kind']` the new value; reason column: `domainLogReasonKey(tier)` says "tier1 = host of a pasted link", wrong for price hops, so show a price-specific reason for that kind. Add the `vi.json` keys.
- Preset `model` values must stay equal to `recommended_model` in `core/ai/models.rs` (anthropic `claude-sonnet-5-5`, openai `gpt-6.1-sol`, gemini `gemini-3.8-flash`, mistral `mistral-large-latest`, xai `grok-4.7`; openrouter none) — they already do.
- A load can take up to ~10 s for the list plus ~10 s for the price page: show a busy state and call the matching `_cancel` command when scope or provider changes.

### FINDING that needs Ice (not decided by me)
AD-75 Rule 2 allowlist: two of the four pages now answer 301 to another host, measured 2026-12-12 with `curl -I` (same with UA `ThoiXao` and `Mozilla/5.0`):
- `ai.google.dev/gemini-api/docs/pricing` -> `https://aistudio.google.com/docs/pricing`
- `docs.x.ai/docs/models` -> `https://docs.grok.com/docs/models` -> 308 `https://docs.grok.com/developers/models`. Ice chọn 2026-12-12: allowlist gọi thẳng hai URL đích (AD-75 Rule 2 🔵); đã sửa `PRICE_PAGES`.
Rule 2 says a redirect outside the pair is refused, and `fetch` does exactly that, so Gemini and xAI report `price_status: 'network_error'` and fall back to the bundled table (page prices only for Anthropic and OpenAI, both fetched live OK). The parsers were verified against the redirect-target HTML (curl -L), which is what the ad-brief sizes (159 KB, 229 KB) match. Fix = amend AD-75 allowlist to the redirect targets (new AD text, Winston/Ice), or accept bundled-only for those two. Do not widen the allowlist in code.

### Facts for Phase 3
- Live checks (2026-12-12): `parse_*` on real pages gave Anthropic 21 rows (`claude-sonnet-5-5` 2/10, `claude-haiku-5-5` 0.1/0.5), OpenAI 24 (`gpt-6.1-sol` 2/10), Gemini 32 (`gemini-3.8-flash` 0.75/3.75, promotional price through 2026-12-31; first `$` of the paid column), xAI 7 (`grok-4.7` 2/6; page units are $0.0001/M). The Mistral page gives 0 rows for all four parsers. Real pages are in the scratchpad only; Phase 3 must save trimmed fixtures under `src-tauri/tests/fixtures/pricefetch/` (Anthropic: first `<table>` containing "Base tokens", name cell `<a>Claude Sonnet 5.5</a>`; OpenAI: `<astro-island component-export="TextTokenPricingTables" props=...>` with `tier` standard (the HTML table is collapsed to 4 rows, the island holds all); Gemini: escaped Markdoc source, `## Title`, `*[`id`](/docs/models/id)*`, `{% tab title="Standard" %}`; xAI: JSON objects with `promptTextTokenPrice`/`completionTextTokenPrice`).
- Known parser limits: Gemini `gemini-3.1-pro-preview-customtools` gets no price (id not in link form, falls to "chua co gia"); Anthropic ids are derived from names ("Claude Sonnet 5.5" -> `claude-sonnet-5-5`), so legacy ids like `claude-3-5-haiku` have no page row; tier rows (Haiku long prompt) use the base tier.
- Bundled Mistral price (0.5/1.5) is from the FAQ sentence on mistral.ai/pricing ("Mistral Large costs $0.5 /M tokens in and $1.5 /M tokens out").
- Counter-check target for the allowlist guard: `fetch_url` in `core/ai/pricefetch/fetch.rs`, the `if !allowed(&current)` block; a local `TcpListener` with `matches_page(PriceVendor::Anthropic, ..)` as predicate sees 0 accepts today (checked by hand once).
- Not yet tested by me: M3 through the wire, cancel mid-flight, 0 `read_page` calls on `ai_config_get`/open Settings (true by construction: only the two list commands reach `read_page`; add a counting `PricePageReader` to prove it).
- Phase 3 runs the full suite once (lib.rs touched).

## Phase 2 (Webview) — DONE, for the Phase 3 agent

### What exists
- `src/config/aiProviderPresets.ts`: `AI_PROVIDERS`, `AI_PROVIDER_PRESETS`, `AiProviderPreset`. `aiConfigState.ts` re-exports `AI_PROVIDERS`/`AI_PROVIDER_PRESETS`/`AiProvider`, so old imports still work.
- `src/config/aiconfig.ts`: `aiConfigListModels(tier)`, `aiConfigListModelsCancel()`, types `AiListedModel`/`AiModelListOutcome`, guard `isAiModelListOutcome`. `src/config/quickAiConfig.ts`: `quickAiConfigListModels()`, `quickAiConfigListModelsCancel()` (reuse the guard). `tests/ipc_argument_contract.rs` is green now.
- `src/aiModelListState.ts`: scopes `global|work|quick`; `loadAiModelList(scope)` (the only network trigger), `clearAiModelList(scope)` (cancels a running load), `resetAiModelLists()`, readonly `aiModelLists` (entry: `status` idle|loading|listed|not_configured|error, `listed`, `error`). A failed or cancelled load leaves no list (M5).
- Triggers (all user actions): `saveAiConfigKey` / `saveQuickAiConfigKey` success; preset applied when `keyConfigured === true` or provider is ollama/lmstudio (main: in `applyAiConfigPreset`; quick: in `applyQuickAiPreset`); reload button (`reloadAiConfigModelList`, `reloadQuickAiModelList`). Clears: tier switch, key delete, saving `provider`/`endpoint` (manual or preset), `resetAiConfigSection`/`resetQuickAiConfig`.
- Pick: `pickAiConfigModel(id)` (sets the `model` draft then `saveAiConfigField('model')` through `trackSave`), `pickQuickAiModel(id)` (calls `quickAiConfigSaveFields([{quick_model}])` directly, one field only).
- Quick section: `selectQuickAiProvider`, `confirmQuickAiPreset`, `cancelQuickAiPreset`, `quickAiPresetConfirm`; writes only `quick_provider`/`quick_endpoint`/`quick_model`; confirmation when stored endpoint or model differs from the preset. The `quick_provider` text input is gone (buttons `data-quick-ai-provider`), `quick_endpoint`/`quick_model` inputs stay.
- `src/AiModelPicker.vue` (props `scope`, `savedModel`, `disabled`; emits `pick`, `reload`). Hooks: `data-model-picker`, `data-model-reload`, `data-model-list="loading|error|not_configured|empty|listed"`, `data-model-id`, `data-model-recommended`, `data-model-price`, `data-model-source`, `data-model-saved-missing`. Placed under the `model` field in `SettingsOverlay.vue` (scope = `aiConfigViewTier`) and in `SettingsQuickAiSection.vue` (scope `quick`, disabled while locked/saving).
- Domain log: `DomainLogEntryWire.kind` and its guard accept `price_table`; `domainLogKindLabelKey` and `domainLogReasonKey(tier, kind?)` handle it; `vi.json` keys `settings.privacy.kind_price_table` / `reason_price_table`.
- `vi.json`: `settings.ai_config.models_*`, `settings.quick_ai.preset_*`.
- `scripts/check-commands.mjs`: five `@submit` handlers added to `HANDLER_TABLE` (`R_SUBMIT_DIRECT`), `HANDLER_ATTR_FLOOR` 206 -> 221 (the gate itself demanded it).

### Tests I touched / what Phase 3 must still do
- Added `aiConfigListModels`/`aiConfigListModelsCancel` stubs to the `vi.mock('../../src/config/aiconfig')` factories in `aiConfigState.test.ts`, `settingsOverlayAiConfigTierRender.test.ts`, `settingsOverlayAiConfigKeyRender.test.ts` (a factory without them throws inside `loadAiModelList`). Green: aiConfigConnectionTest, quickAiConfig, aiConfigState, both settingsOverlay render tests. Gates green: check:i18n, check:tokens, check:commands, check:panel-refs, check:lint, vue-tsc.
- No new vitest yet: `aiModelListState`, `AiModelPicker`, quick preset buttons/confirmation (M1-M11, M7 lock, "open Settings = 0 list calls", pick writes only `model`/`quick_model`), `domainLogKindLabelKey('price_table')`.
- Price text: `vao $2 · ra $10 moi 1M token` (comma decimals, `<0,0001` floor, never 0; a row with a null/<=0 price shows "chua co gia"; bundled rows append the date). The webview never re-sorts or re-filters.
- Not verified in a running app (no real key); the Success signal is Ice's manual debt item.

## Phase 3 (Tests) — DONE

### Added
- Rust: `tests/model_list_contract.rs` (29: `is_translation_model`, price precedence page > OpenRouter > bundled > None, sort, M1-M11 through `run_model_list_wire` with a counting `PricePageReader`, real client over a local fake server for M2/M4/M5, source scans: `commands/aiconfig.rs` never names the list/price seam, `LivePricePages`/`pricefetch::fetch(` only in `commands/aitranslate.rs` + `core/ai/models.rs`); `tests/pricefetch_contract.rs` (18: four `parse_*` on `tests/fixtures/pricefetch/{anthropic,openai,gemini,xai}.html` saved 2026-12-12 from the redirect-target pages, 0 rows on a changed page, price <= 0 or NaN never a row, allowlist exact https page, `fetch_url` redirect outside allowlist never connects, no auth/cookie header, 4 MiB cap, cancel); `ipc_contract.rs::the_model_list_wires_are_registered` (4 commands + 2 `manage`d generation states).
- Counter-check done: removing the `if !allowed(&current)` block in `fetch_url` turned `an_unlisted_host_is_refused_before_any_connection_opens` and `a_redirect_to_a_host_outside_the_allowlist_is_refused_and_never_followed` red (stranger host accepted a connection); restored, 18/18 green.
- Vitest: new `aiModelListState.test.ts` (21: triggers only by user action, M5, stale/overlapping loads, cancel per scope, pick writes one field) and `aiModelPicker.test.ts` (19: M1/M3-M10 sentences, no `$0`, comma decimals, M7 disabled); extended `quickAiConfig.test.ts` (provider buttons, confirm, pick writes only `quick_model`, locked), `aiConfigConnectionTest.test.ts` (Thu ket noi unchanged beside the list), `settingsState.test.ts` (`price_table`), `settingsOverlayAiConfigTierRender.test.ts` (open Settings = 0 list calls).
- Fixture quirks: the trimmed Gemini page keeps one Standard-tab section plus decoys; xAI fixture has a zero-price decoy `grok-free-zero`; the OpenAI fixture holds a `fast` island before the `standard` one with a different `gpt-6.1-sol` price so tier selection is proven.

### Behaviour noted
- Quick list stays displayed (rows disabled) when the view tier switches to Work; only global/work lists are cleared on a tier switch. Not a bug in the plan's terms (M7 only asks for disabled).
- `cargo test --lib core::ai` has no in-lib unit tests; the coverage lives in the two integration binaries above.
