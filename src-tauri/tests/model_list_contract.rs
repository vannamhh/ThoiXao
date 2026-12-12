//! Model list: which ids show, which price each carries and from where, in what order, and that
//! only a user-triggered load ever reaches the list transport or a price page (AD-15, AD-75).

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

use thoixao_lib::commands::aitranslate::{
    ModelListWire, PreparedModelList, PriceSourceWire, PriceStatusWire, run_model_list_wire,
};
use thoixao_lib::core::ai::client::{OpenAiChatClient, OpenAiClientError};
use thoixao_lib::core::ai::models::{
    PricePageReader, PriceSource, assemble_model_list, is_translation_model, recommended_model,
};
use thoixao_lib::core::ai::pricefetch::{
    PriceFetchError, PriceFetchLog, PriceFetchOutcome, PriceRow, PriceVendor,
};
use thoixao_lib::core::ai::pricing::PRICES_AS_OF;
use thoixao_lib::core::i18n::MessageKey;
use thoixao_lib::ports::translation_provider::{
    ListedModel, ModelListOutcome, ModelListRequest, ModelListing,
};

fn listed(id: &str) -> ListedModel {
    ListedModel {
        id: id.to_owned(),
        input_usd_per_million: None,
        output_usd_per_million: None,
    }
}

fn priced(id: &str, input: f64, output: f64) -> ListedModel {
    ListedModel {
        id: id.to_owned(),
        input_usd_per_million: Some(input),
        output_usd_per_million: Some(output),
    }
}

fn page_row(id: &str, input: f64, output: f64) -> PriceRow {
    PriceRow {
        model_id: id.to_owned(),
        input_usd_per_million: input,
        output_usd_per_million: output,
    }
}

#[test]
fn only_text_models_fit_for_translating_are_listed() {
    for id in [
        "text-embedding-3-large",
        "gemini-embedding-001",
        "whisper-1",
        "gpt-4o-mini-tts",
        "tts-1-hd",
        "gpt-image-1",
        "dall-e-3",
        "imagen-4.0-generate-001",
        "veo-3.0-generate-001",
        "sora-2",
        "gpt-5-codex",
        "codestral-latest",
        "devstral-small-latest",
        "gpt-4o-transcribe",
        "gpt-realtime",
        "gpt-4o-audio-preview",
        "omni-moderation-latest",
        "gpt-4o-search-preview",
        "claude-computer-use",
        "rerank-v3",
        "llama-guard-4",
        "mistral-ocr-latest",
        "qwen3-coder",
        "",
        "   ",
    ] {
        assert!(!is_translation_model(id), "`{id}` must not be listed");
    }
    for id in [
        "claude-sonnet-5-5",
        "gpt-6.1-sol",
        "gemini-3.8-flash",
        "mistral-large-latest",
        "grok-4.7",
        "qwen2.5:14b",
        "deepseek-chat",
        "gemma3:27b",
        "openai/gpt-6.1-sol",
        "Claude-Haiku-5-5",
    ] {
        assert!(is_translation_model(id), "`{id}` must be listed");
    }
}

#[test]
fn a_short_marker_hits_only_a_whole_word_never_the_middle_of_an_id() {
    assert!(is_translation_model("astro-vetted"));
    assert!(is_translation_model("mistral-stortsy"));
    assert!(!is_translation_model("gpt-4o-mini-tts"));
    assert!(!is_translation_model("openai/tts-1"));
}

#[test]
fn the_recommended_model_of_each_vendor_is_the_hand_picked_one() {
    assert_eq!(recommended_model("anthropic"), Some("claude-sonnet-5-5"));
    assert_eq!(recommended_model("OpenAI "), Some("gpt-6.1-sol"));
    assert_eq!(recommended_model("gemini"), Some("gemini-3.8-flash"));
    assert_eq!(recommended_model("mistral"), Some("mistral-large-latest"));
    assert_eq!(recommended_model("xai"), Some("grok-4.7"));
    for none in ["openrouter", "ollama", "lmstudio", "custom", ""] {
        assert_eq!(recommended_model(none), None, "{none}");
    }
}

#[test]
fn every_preset_model_is_the_recommended_model_of_its_provider() {
    let text = src("../src/config/aiProviderPresets.ts");
    let start = text.find("AI_PROVIDER_PRESETS").expect("presets table");
    let table = &text[start..];
    let mut seen = 0;
    let mut provider: Option<String> = None;
    for line in table.lines() {
        let trimmed = line.trim();
        if let Some((name, rest)) = trimmed.split_once(": { ")
            && let Some(after) = rest.split("model: '").nth(1)
        {
            let model = after.split('\'').next().unwrap_or("");
            assert_eq!(
                recommended_model(name),
                (!model.is_empty()).then_some(model),
                "preset `{name}` and `recommended_model` disagree"
            );
            seen += 1;
        } else if let Some(name) = trimmed.strip_suffix(": {")
            && !name.contains(' ')
        {
            provider = Some(name.to_owned());
        } else if let (Some(name), Some(rest)) = (&provider, trimmed.strip_prefix("model: '")) {
            let model = rest.trim_end_matches("',");
            assert_eq!(
                recommended_model(name),
                (!model.is_empty()).then_some(model),
                "preset `{name}` and `recommended_model` disagree"
            );
            seen += 1;
        }
    }
    assert_eq!(seen, 9, "every provider preset must be checked");
}

#[test]
fn a_page_price_beats_the_openrouter_price_beats_the_bundled_row_and_a_miss_is_none() {
    let pages = [page_row("m-page", 1.0, 2.0)];
    let view = assemble_model_list(
        "openrouter",
        "",
        &[
            priced("m-page", 9.0, 9.0),
            priced("m-or", 3.0, 4.0),
            listed("mistral-large-latest"),
            listed("m-none"),
        ],
        Some(&pages),
    );
    let by_id = |id: &str| view.rows.iter().find(|r| r.id == id).unwrap();
    let page = by_id("m-page").price.unwrap();
    assert_eq!(
        (
            page.source,
            page.input_usd_per_million,
            page.output_usd_per_million
        ),
        (PriceSource::Page, 1.0, 2.0)
    );
    let or = by_id("m-or").price.unwrap();
    assert_eq!(
        (or.source, or.output_usd_per_million),
        (PriceSource::Openrouter, 4.0)
    );
    let bundled = by_id("mistral-large-latest").price.unwrap();
    assert_eq!(bundled.source, PriceSource::Bundled);
    assert_eq!(by_id("m-none").price, None);
}

#[test]
fn openrouter_pricing_is_ignored_for_any_other_provider() {
    let view = assemble_model_list("custom", "", &[priced("m", 3.0, 4.0)], None);
    assert_eq!(view.rows[0].price, None);
}

#[test]
fn a_price_that_is_not_above_zero_is_none_and_never_reaches_the_list_as_0() {
    let pages = [
        page_row("zero-in", 0.0, 5.0),
        page_row("neg-out", 1.0, -1.0),
        page_row("nan", f64::NAN, 1.0),
        page_row("inf", 1.0, f64::INFINITY),
    ];
    let view = assemble_model_list(
        "anthropic",
        "",
        &[
            listed("zero-in"),
            listed("neg-out"),
            listed("nan"),
            listed("inf"),
            priced("or-zero", 0.0, 0.0),
        ],
        Some(&pages),
    );
    for row in &view.rows {
        assert_eq!(row.price, None, "{} must have no price", row.id);
    }
    let view = assemble_model_list("openrouter", "", &[priced("or-zero", 0.0, 1.0)], None);
    assert_eq!(view.rows[0].price, None);
}

#[test]
fn a_dated_alias_shares_the_price_row_of_its_undated_id() {
    let pages = [page_row("claude-sonnet-4-5", 3.0, 15.0)];
    let view = assemble_model_list(
        "anthropic",
        "",
        &[listed("claude-sonnet-4-5-20250929")],
        Some(&pages),
    );
    let price = view.rows[0].price.unwrap();
    assert_eq!(
        (price.source, price.output_usd_per_million),
        (PriceSource::Page, 15.0)
    );
}

#[test]
fn the_recommended_model_leads_then_priced_by_ascending_output_then_unpriced_by_name() {
    let pages = [
        page_row("claude-sonnet-5-5", 2.0, 10.0),
        page_row("cheap", 0.1, 0.5),
        page_row("mid", 1.0, 5.0),
        page_row("dear", 9.0, 90.0),
    ];
    let view = assemble_model_list(
        "anthropic",
        "",
        &[
            listed("zeta"),
            listed("dear"),
            listed("alpha"),
            listed("claude-sonnet-5-5"),
            listed("mid"),
            listed("cheap"),
            listed("whisper-1"),
        ],
        Some(&pages),
    );
    let ids: Vec<&str> = view.rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        ["claude-sonnet-5-5", "cheap", "mid", "dear", "alpha", "zeta"]
    );
    assert!(view.rows[0].recommended);
    assert_eq!(view.rows.iter().filter(|r| r.recommended).count(), 1);
}

#[test]
fn a_recommended_model_the_vendor_no_longer_lists_leaves_every_row_unmarked() {
    let view = assemble_model_list("anthropic", "", &[listed("claude-haiku-5-5")], None);
    assert!(view.rows.iter().all(|r| !r.recommended));
}

#[test]
fn a_saved_model_the_filter_hides_is_reported_as_not_listed() {
    let ids = [listed("gpt-5-codex"), listed("gpt-6.1-sol")];
    let view = assemble_model_list("openai", "gpt-5-codex", &ids, None);
    assert!(view.rows.iter().all(|r| r.id != "gpt-5-codex"));
    assert_eq!(view.saved_model_listed, Some(false));
}

#[test]
fn a_duplicated_id_shows_once() {
    let view = assemble_model_list("custom", "", &[listed("a"), listed("a")], None);
    assert_eq!(view.rows.len(), 1);
}

#[test]
fn the_saved_model_is_reported_only_when_one_is_saved() {
    let listed_ids = [listed("gemini-3.8-flash"), listed("qwen:latest")];
    let report =
        |saved: &str| assemble_model_list("gemini", saved, &listed_ids, None).saved_model_listed;
    assert_eq!(report(""), None);
    assert_eq!(report("  "), None);
    assert_eq!(report("gemini-3.8-flash"), Some(true));
    assert_eq!(report("models/gemini-3.8-flash"), Some(true));
    assert_eq!(report("qwen"), Some(true));
    assert_eq!(report("gemini-retired"), Some(false));
}

struct Scripted(Result<ModelListOutcome, OpenAiClientError>, Cell<usize>);

impl ModelListing for Scripted {
    type Error = OpenAiClientError;

    async fn list_models(
        &self,
        _request: ModelListRequest<'_>,
        _should_cancel: &dyn Fn() -> bool,
    ) -> Result<ModelListOutcome, OpenAiClientError> {
        self.1.set(self.1.get() + 1);
        self.0.clone()
    }
}

fn scripted(ids: &[&str]) -> Scripted {
    Scripted(
        Ok(ModelListOutcome::Listed(
            ids.iter().map(|i| listed(i)).collect(),
        )),
        Cell::new(0),
    )
}

struct Pages {
    reply: Result<Vec<u8>, PriceFetchError>,
    reads: Cell<usize>,
}

impl Pages {
    fn bytes(body: &[u8]) -> Self {
        Self {
            reply: Ok(body.to_vec()),
            reads: Cell::new(0),
        }
    }

    fn failing(error: PriceFetchError) -> Self {
        Self {
            reply: Err(error),
            reads: Cell::new(0),
        }
    }
}

impl PricePageReader for Pages {
    async fn read_page(
        &self,
        _vendor: PriceVendor,
        _should_cancel: &dyn Fn() -> bool,
    ) -> (Result<Vec<u8>, PriceFetchError>, Vec<PriceFetchLog>) {
        self.reads.set(self.reads.get() + 1);
        (
            self.reply.clone(),
            vec![PriceFetchLog {
                at_epoch_ms: 1,
                host: "platform.claude.com".to_owned(),
                allowed: true,
                outcome: Some(PriceFetchOutcome::Fetched),
            }],
        )
    }
}

fn prepared(provider: &str, saved_model: &str) -> PreparedModelList {
    PreparedModelList {
        provider: provider.to_owned(),
        endpoint: "https://example.invalid/v1".to_owned(),
        saved_model: saved_model.to_owned(),
        api_key: None,
    }
}

fn load(
    provider: &Scripted,
    pages: &Pages,
    prepared: &PreparedModelList,
) -> Result<(ModelListWire, Vec<PriceFetchLog>), thoixao_lib::core::i18n::IpcError> {
    tauri::async_runtime::block_on(run_model_list_wire(provider, pages, prepared, &|| false))
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/pricefetch")
            .join(format!("{name}.html")),
    )
    .unwrap()
}

#[allow(clippy::type_complexity)]
fn listed_parts(
    wire: ModelListWire,
) -> (
    Vec<thoixao_lib::commands::aitranslate::ModelListEntryWire>,
    Option<bool>,
    PriceStatusWire,
    Option<&'static str>,
    Option<u64>,
) {
    match wire {
        ModelListWire::Listed {
            models,
            saved_model_listed,
            price_status,
            price_host,
            price_read_at,
            ..
        } => (
            models,
            saved_model_listed,
            price_status,
            price_host,
            price_read_at,
        ),
        other => panic!("expected a list, got {other:?}"),
    }
}

#[test]
fn m1_a_cloud_load_lists_priced_models_with_the_recommended_one_first() {
    let provider = scripted(&[
        "claude-haiku-5-5",
        "claude-sonnet-5-5",
        "claude-3-legacy",
        "whisper-1",
    ]);
    let pages = Pages::bytes(&fixture("anthropic"));
    let (wire, log) = load(&provider, &pages, &prepared("anthropic", "")).unwrap();
    let (models, saved, status, host, read_at) = listed_parts(wire);
    let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        ["claude-sonnet-5-5", "claude-haiku-5-5", "claude-3-legacy"]
    );
    assert!(models[0].recommended);
    assert_eq!(models[0].price_source, Some(PriceSourceWire::Page));
    assert_eq!(
        (
            models[0].input_usd_per_million,
            models[0].output_usd_per_million
        ),
        (Some(2.0), Some(10.0))
    );
    assert_eq!(models[2].price_source, None);
    assert_eq!(models[2].input_usd_per_million, None);
    assert_eq!(saved, None);
    assert_eq!(status, PriceStatusWire::Read);
    assert_eq!(host, Some("platform.claude.com"));
    assert!(read_at.is_some());
    assert_eq!((provider.1.get(), pages.reads.get()), (1, 1));
    assert_eq!(log.len(), 1);
}

#[test]
fn m3_a_saved_model_the_vendor_dropped_is_reported_and_not_replaced() {
    let provider = scripted(&["claude-sonnet-5-5"]);
    let pages = Pages::bytes(&fixture("anthropic"));
    let (wire, _) = load(&provider, &pages, &prepared("anthropic", "claude-retired")).unwrap();
    let (models, saved, ..) = listed_parts(wire);
    assert_eq!(saved, Some(false));
    assert!(models.iter().all(|m| m.id != "claude-retired"));
}

#[test]
fn m4_a_models_prefixed_gemini_id_is_listed_without_the_prefix() {
    let provider = Scripted(
        Ok(ModelListOutcome::Listed(vec![listed("gemini-3.8-flash")])),
        Cell::new(0),
    );
    let pages = Pages::bytes(&fixture("gemini"));
    let (wire, _) = load(
        &provider,
        &pages,
        &prepared("gemini", "models/gemini-3.8-flash"),
    )
    .unwrap();
    let (models, saved, ..) = listed_parts(wire);
    assert_eq!(models[0].id, "gemini-3.8-flash");
    assert_eq!(saved, Some(true));
}

#[test]
fn m5_a_failed_list_is_an_error_and_never_reads_a_price_page() {
    for (error, key) in [
        (
            OpenAiClientError::NonSuccessStatus {
                status: 401,
                provider_message: None,
            },
            MessageKey::AiConfigTestKeyRejected,
        ),
        (
            OpenAiClientError::RequestFailed {
                detail: "timed out".to_owned(),
            },
            MessageKey::AiConfigTestUnreachable,
        ),
    ] {
        let provider = Scripted(Err(error), Cell::new(0));
        let pages = Pages::bytes(&fixture("anthropic"));
        let err = load(&provider, &pages, &prepared("anthropic", "x")).expect_err("error");
        assert_eq!(err.message_key(), key);
        assert_eq!(pages.reads.get(), 0, "no list, so no price page read");
    }
}

#[test]
fn m6_a_model_without_any_price_row_has_null_prices_never_zero() {
    let provider = scripted(&["brand-new-model"]);
    let pages = Pages::bytes(&fixture("anthropic"));
    let (wire, _) = load(&provider, &pages, &prepared("anthropic", "")).unwrap();
    let json = serde_json::to_value(&wire).unwrap();
    let row = &json["models"][0];
    assert!(row["input_usd_per_million"].is_null());
    assert!(row["output_usd_per_million"].is_null());
    assert!(row["price_source"].is_null());
    assert!(row["price_as_of"].is_null());
}

#[test]
fn m8_a_page_that_changed_shape_reads_zero_rows_and_falls_back_to_the_bundled_table() {
    let provider = scripted(&["claude-sonnet-5-5", "claude-haiku-5-5"]);
    let pages =
        Pages::bytes(b"<html><body><table><tr><td>Redesigned</td></tr></table></body></html>");
    let (wire, _) = load(&provider, &pages, &prepared("anthropic", "")).unwrap();
    let (models, _, status, host, read_at) = listed_parts(wire);
    assert_eq!(status, PriceStatusWire::Unreadable);
    assert_eq!(host, Some("platform.claude.com"));
    assert_eq!(read_at, None);
    assert_eq!(models.len(), 2);
    let sonnet = models.iter().find(|m| m.id == "claude-sonnet-5-5").unwrap();
    assert_eq!(sonnet.price_source, Some(PriceSourceWire::Bundled));
    assert_eq!(sonnet.price_as_of, Some(PRICES_AS_OF));
    assert!(sonnet.recommended);
    let haiku = models.iter().find(|m| m.id == "claude-haiku-5-5").unwrap();
    assert_eq!(haiku.price_source, None, "no bundled row, so no price");
}

#[test]
fn m9_a_page_network_failure_keeps_the_list_and_reports_it() {
    for error in [
        PriceFetchError::Timeout,
        PriceFetchError::HttpStatus { status: 503 },
        PriceFetchError::NotAllowlisted,
        PriceFetchError::TooLarge,
    ] {
        let provider = scripted(&["claude-sonnet-5-5"]);
        let pages = Pages::failing(error);
        let (wire, log) = load(&provider, &pages, &prepared("anthropic", "")).unwrap();
        let (models, _, status, ..) = listed_parts(wire);
        assert_eq!(status, PriceStatusWire::NetworkError);
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].price_source, Some(PriceSourceWire::Bundled));
        assert_eq!(log.len(), 1, "the hop reaches the network log");
    }
}

#[test]
fn m9_a_cancelled_page_read_is_cancelled_not_a_network_error() {
    let provider = scripted(&["claude-sonnet-5-5"]);
    let pages = Pages::failing(PriceFetchError::Cancelled);
    let (wire, log) = load(&provider, &pages, &prepared("anthropic", "")).unwrap();
    assert_eq!(wire, ModelListWire::Cancelled);
    assert_eq!(
        log.len(),
        1,
        "hops that already connected still reach the network log"
    );
}

#[test]
fn a_cancelled_list_is_cancelled_and_reads_no_page() {
    let provider = Scripted(Ok(ModelListOutcome::Cancelled), Cell::new(0));
    let pages = Pages::bytes(&fixture("anthropic"));
    let (wire, _) = load(&provider, &pages, &prepared("anthropic", "")).unwrap();
    assert_eq!(wire, ModelListWire::Cancelled);
    assert_eq!(pages.reads.get(), 0);
}

#[test]
fn m10_openrouter_prices_come_from_the_list_and_no_price_page_is_read() {
    let provider = Scripted(
        Ok(ModelListOutcome::Listed(vec![
            priced("anthropic/claude-sonnet-5-5", 2.0, 10.0),
            listed("meta/unpriced"),
        ])),
        Cell::new(0),
    );
    let pages = Pages::bytes(&fixture("anthropic"));
    let (wire, log) = load(&provider, &pages, &prepared("openrouter", "")).unwrap();
    let (models, _, status, host, _) = listed_parts(wire);
    assert_eq!(pages.reads.get(), 0);
    assert!(log.is_empty());
    assert_eq!((status, host), (PriceStatusWire::NotApplicable, None));
    assert_eq!(models[0].price_source, Some(PriceSourceWire::Openrouter));
    assert!(models.iter().all(|m| !m.recommended));
}

#[test]
fn mistral_local_and_custom_providers_read_no_price_page() {
    for provider_name in ["mistral", "ollama", "lmstudio", "custom"] {
        let provider = scripted(&["mistral-large-latest", "llama3"]);
        let pages = Pages::bytes(&fixture("anthropic"));
        let (wire, _) = load(&provider, &pages, &prepared(provider_name, "")).unwrap();
        let (models, _, status, ..) = listed_parts(wire);
        assert_eq!(pages.reads.get(), 0, "{provider_name}");
        assert_eq!(status, PriceStatusWire::NotApplicable, "{provider_name}");
        let large = models
            .iter()
            .find(|m| m.id == "mistral-large-latest")
            .unwrap();
        assert_eq!(
            large.price_source,
            Some(PriceSourceWire::Bundled),
            "{provider_name}"
        );
        assert_eq!(large.price_as_of, Some(PRICES_AS_OF));
    }
}

#[test]
fn m11_non_translation_models_never_reach_the_wire() {
    let provider = scripted(&[
        "gemini-3.8-flash",
        "text-embedding-3-large",
        "gpt-image-1",
        "codestral-latest",
    ]);
    let pages = Pages::bytes(&fixture("gemini"));
    let (wire, _) = load(&provider, &pages, &prepared("gemini", "")).unwrap();
    let (models, ..) = listed_parts(wire);
    assert_eq!(models.len(), 1);
}

#[test]
fn the_bundled_price_carries_its_date_and_a_page_price_carries_none() {
    let provider = scripted(&["gemini-3.8-flash"]);
    let pages = Pages::bytes(&fixture("gemini"));
    let (wire, _) = load(&provider, &pages, &prepared("gemini", "")).unwrap();
    let (models, ..) = listed_parts(wire);
    assert_eq!(models[0].price_source, Some(PriceSourceWire::Page));
    assert_eq!(models[0].price_as_of, None);
}

#[test]
fn the_wire_is_tagged_by_kind_with_the_documented_field_names() {
    let provider = scripted(&["claude-sonnet-5-5"]);
    let pages = Pages::bytes(&fixture("anthropic"));
    let (wire, _) = load(
        &provider,
        &pages,
        &prepared("anthropic", "claude-sonnet-5-5"),
    )
    .unwrap();
    let json = serde_json::to_value(&wire).unwrap();
    assert_eq!(json["kind"], "listed");
    assert_eq!(json["saved_model_listed"], true);
    assert_eq!(json["price_status"], "read");
    assert_eq!(json["price_host"], "platform.claude.com");
    assert!(json["price_read_at"].is_u64());
    assert_eq!(json["models"][0]["price_source"], "page");
    assert_eq!(
        serde_json::to_value(ModelListWire::NotConfigured).unwrap()["kind"],
        "not_configured"
    );
    assert_eq!(
        serde_json::to_value(ModelListWire::Cancelled).unwrap()["kind"],
        "cancelled"
    );
}

mod over_http {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    fn serve_once(body: &'static str, status: &'static str) -> (String, Arc<Mutex<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(String::new()));
        let sink = Arc::clone(&seen);
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut head = Vec::new();
                let mut chunk = [0u8; 2048];
                while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => head.extend_from_slice(&chunk[..n]),
                    }
                }
                *sink.lock().unwrap() = String::from_utf8_lossy(&head).into_owned();
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        (format!("http://127.0.0.1:{port}/v1"), seen)
    }

    #[test]
    fn m2_and_m4_the_real_client_lists_with_no_saved_model_and_strips_the_models_prefix() {
        let (endpoint, seen) = serve_once(
            r#"{"data":[{"id":"models/gemini-3.8-flash"},{"id":"models/text-embedding-004"}]}"#,
            "200 OK",
        );
        let prepared = PreparedModelList {
            provider: "custom".to_owned(),
            endpoint,
            saved_model: String::new(),
            api_key: Some("k-secret".to_owned()),
        };
        let pages = Pages::bytes(b"");
        let (wire, _) = tauri::async_runtime::block_on(run_model_list_wire(
            &OpenAiChatClient::new(),
            &pages,
            &prepared,
            &|| false,
        ))
        .unwrap();
        let (models, saved, ..) = listed_parts(wire);
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].id, "gemini-3.8-flash");
        assert_eq!(saved, None);
        let request = seen.lock().unwrap().to_lowercase();
        assert!(request.starts_with("get /v1/models "), "{request}");
        assert!(
            request.contains("authorization: bearer k-secret"),
            "{request}"
        );
    }

    #[test]
    fn m5_a_401_from_the_real_client_is_key_rejected_and_lists_nothing() {
        let (endpoint, _) = serve_once(r#"{"error":{"message":"bad key"}}"#, "401 Unauthorized");
        let prepared = PreparedModelList {
            provider: "custom".to_owned(),
            endpoint,
            saved_model: "x".to_owned(),
            api_key: Some("k".to_owned()),
        };
        let pages = Pages::bytes(b"");
        let err = tauri::async_runtime::block_on(run_model_list_wire(
            &OpenAiChatClient::new(),
            &pages,
            &prepared,
            &|| false,
        ))
        .expect_err("401");
        assert_eq!(err.message_key(), MessageKey::AiConfigTestKeyRejected);
    }
}

fn src(relative: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn code_lines(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn opening_settings_reaches_neither_the_model_list_nor_a_price_page() {
    let aiconfig = code_lines(&src("src/commands/aiconfig.rs"));
    for forbidden in [
        "run_model_list",
        "LivePricePages",
        "list_models",
        "pricefetch",
        "send_prepared_model_list",
    ] {
        assert!(
            !aiconfig.contains(forbidden),
            "`commands/aiconfig.rs` (ai_config_get and the Settings load path) must not reach `{forbidden}`"
        );
    }

    let src_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src_root.clone()];
    let mut hits = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = code_lines(&fs::read_to_string(&path).unwrap());
                if text.contains("LivePricePages") || text.contains("pricefetch::fetch(") {
                    hits.push(
                        path.strip_prefix(&src_root)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
    }
    hits.sort();
    assert_eq!(
        hits,
        ["commands/aitranslate.rs", "core/ai/models.rs"],
        "the live price reader may be named only by the two list commands and by the list module"
    );
}

#[test]
fn the_two_list_commands_alone_start_a_list_in_the_command_layer() {
    let text = code_lines(&src("src/commands/aitranslate.rs"));
    assert_eq!(
        text.matches("send_prepared_model_list(prepared,").count(),
        2,
        "exactly the main-tier and the quick-tier list commands call the sender"
    );
}
