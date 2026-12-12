//! Saved model list and the cost line it prices (AD-75): `ai_model_list` in `global.db`, the
//! read that touches no network, a failed load that never overwrites, the price looked up at
//! prepare time on all four translate paths, and a Google 400 naming the API key.

use std::cell::Cell;
use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use thoixao_lib::commands::aiprompt::LastAssembledPromptState;
use thoixao_lib::commands::aitranslate::{
    AiTranslateScope, ModelListWire, PrepareOperationOutcome, PrepareOutcome, PreparedModelList,
    QuickPrepareOutcome, QuickTranslateTrigger, prepare_quick_call, prepare_translate_call,
    prepare_translate_operation, priced_usage, run_model_list_recorded, run_model_list_wire,
    save_listed_models, stored_model_list_for_tier, stored_model_list_wire,
    stored_quick_model_list,
};
use thoixao_lib::commands::project::{OpenWork, create_work_from_text};
use thoixao_lib::commands::promptset::prompt_set_create;
use thoixao_lib::commands::proofread::{ProofreadPrepareOutcome, prepare_proofread_call};
use thoixao_lib::commands::segment::{promote_ai_translation, read_open_chapter_segments};
use thoixao_lib::core::ai::client::{OpenAiChatClient, OpenAiClientError};
use thoixao_lib::core::ai::model_store;
use thoixao_lib::core::ai::models::{
    ModelListResult, ModelListView, ModelPrice, ModelRow, PricePageReader, PriceSource,
    PriceStatus, price_for_model, result_from_stored_row, stored_row_from_result,
};
use thoixao_lib::core::ai::pricefetch::{PriceFetchError, PriceFetchLog, PriceVendor};
use thoixao_lib::core::ai::pricing::{bundled_price, cost_usd};
use thoixao_lib::core::aiconfig::store::{write_quick_auto, write_quick_fields};
use thoixao_lib::core::aiconfig::{AiConfigField, AiConfigTier, QuickAiConfigField, write_field};
use thoixao_lib::core::i18n::{IpcError, MessageKey};
use thoixao_lib::core::promptset::{PromptSetKind, PromptSetTier};
use thoixao_lib::core::store::{Store, StoreSpec};
use thoixao_lib::ports::translation_provider::{
    ListedModel, ModelListOutcome, ModelListRequest, ModelListing, TranslateUsage,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-model-price-{}-{tag}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn open_global(tag: &str) -> (Store, PathBuf) {
    let dir = temp_dir(tag);
    let store = Store::open(StoreSpec::global(dir.join("global.db"))).expect("global.db");
    (store, dir)
}

const ENDPOINT: &str = "http://127.0.0.1:9/v1";
const PROVIDER: &str = "ollama";

fn page_price(id: &str, input: f64, output: f64) -> ModelRow {
    ModelRow {
        id: id.to_owned(),
        price: Some(ModelPrice {
            input_usd_per_million: input,
            output_usd_per_million: output,
            source: PriceSource::Page,
        }),
        recommended: false,
    }
}

fn result_of(rows: Vec<ModelRow>) -> ModelListResult {
    ModelListResult {
        view: ModelListView {
            rows,
            saved_model_listed: None,
        },
        price_status: PriceStatus::Read,
        price_host: Some("platform.claude.com"),
        price_read_at_epoch_ms: Some(1_700_000_000_000),
        price_log: Vec::new(),
    }
}

fn save_result(global: &Store, provider: &str, endpoint: &str, result: &ModelListResult, at: u64) {
    model_store::save(
        global,
        stored_row_from_result(provider, endpoint, result, at),
    )
    .expect("save list");
}

fn count_rows(global: &Store) -> i64 {
    global
        .read(|conn| conn.query_row("SELECT count(*) FROM ai_model_list", [], |r| r.get(0)))
        .expect("count")
}

#[test]
fn migration_19_creates_ai_model_list_keyed_by_provider_and_endpoint() {
    let (global, dir) = open_global("ddl");
    let (columns, key): (i64, String) = global
        .read(|conn| {
            conn.query_row(
                "SELECT (SELECT count(*) FROM pragma_table_info('ai_model_list')),
                        (SELECT group_concat(name) FROM
                           (SELECT name FROM pragma_table_info('ai_model_list')
                            WHERE pk > 0 ORDER BY pk))",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
        .expect("table_info");
    assert_eq!(columns, 7);
    assert_eq!(key, "provider,endpoint");
    drop(global);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_saved_list_reads_back_whole_and_a_second_save_replaces_only_its_own_pair() {
    let (global, dir) = open_global("roundtrip");
    let first = result_of(vec![
        page_price("gpt-a", 1.5, 6.0),
        ModelRow {
            id: "gpt-b".to_owned(),
            price: None,
            recommended: true,
        },
    ]);
    save_result(
        &global,
        "openai",
        "https://api.example.invalid/v1",
        &first,
        1000,
    );
    save_result(
        &global,
        "openai",
        "https://other.example.invalid/v1",
        &first,
        1000,
    );
    assert_eq!(count_rows(&global), 2);

    let row = model_store::load(&global, "openai", "https://api.example.invalid/v1")
        .unwrap()
        .expect("row");
    let stored = result_from_stored_row(&row, "gpt-a").expect("readable");
    assert_eq!(stored.listed_at_ms, 1000);
    assert_eq!(stored.result.view.rows, first.view.rows);
    assert_eq!(stored.result.view.saved_model_listed, Some(true));
    assert_eq!(stored.result.price_status, PriceStatus::Read);
    assert_eq!(stored.result.price_host, Some("platform.claude.com"));
    assert_eq!(
        stored.result.price_read_at_epoch_ms,
        Some(1_700_000_000_000)
    );

    let newer = result_of(vec![page_price("gpt-a", 9.0, 9.0)]);
    save_result(
        &global,
        "openai",
        "https://api.example.invalid/v1",
        &newer,
        2000,
    );
    assert_eq!(count_rows(&global), 2, "same pair is replaced, not added");
    let row = model_store::load(&global, "openai", "https://api.example.invalid/v1")
        .unwrap()
        .unwrap();
    let stored = result_from_stored_row(&row, "").unwrap();
    assert_eq!(stored.listed_at_ms, 2000);
    assert_eq!(stored.result.view.rows, newer.view.rows);
    let untouched = model_store::load(&global, "openai", "https://other.example.invalid/v1")
        .unwrap()
        .unwrap();
    assert_eq!(
        result_from_stored_row(&untouched, "").unwrap().listed_at_ms,
        1000
    );
    assert!(
        model_store::load(&global, "openai", "https://none.example.invalid/v1")
            .unwrap()
            .is_none()
    );
    drop(global);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_row_that_cannot_be_read_back_counts_as_not_saved() {
    let (global, dir) = open_global("broken");
    let mut row = stored_row_from_result(
        "openai",
        "e",
        &result_of(vec![page_price("m", 1.0, 2.0)]),
        1,
    );
    row.models_json = "not json".to_owned();
    assert!(result_from_stored_row(&row, "").is_none());
    row.models_json = "[]".to_owned();
    row.price_status = "weird".to_owned();
    assert!(result_from_stored_row(&row, "").is_none());
    drop(global);
    let _ = fs::remove_dir_all(dir);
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

struct NoPages;

impl PricePageReader for NoPages {
    async fn read_page(
        &self,
        _vendor: PriceVendor,
        _should_cancel: &dyn Fn() -> bool,
    ) -> (Result<Vec<u8>, PriceFetchError>, Vec<PriceFetchLog>) {
        (Err(PriceFetchError::Timeout), Vec::new())
    }
}

fn prepared(provider: &str) -> PreparedModelList {
    PreparedModelList {
        provider: provider.to_owned(),
        endpoint: ENDPOINT.to_owned(),
        saved_model: String::new(),
        api_key: None,
    }
}

fn record(
    provider: &Scripted,
    prepared: &PreparedModelList,
) -> Result<Option<thoixao_lib::core::ai::models::StoredModelListRow>, IpcError> {
    tauri::async_runtime::block_on(run_model_list_recorded(
        provider,
        &NoPages,
        prepared,
        &|| false,
    ))
    .map(|(_, _, row)| row)
}

#[test]
fn a_failed_load_leaves_the_saved_row_exactly_as_it_was() {
    let (global, dir) = open_global("no-overwrite");
    let old = result_of(vec![page_price("old-model", 3.0, 4.0)]);
    save_result(&global, PROVIDER, ENDPOINT, &old, 1000);
    let before = model_store::load(&global, PROVIDER, ENDPOINT)
        .unwrap()
        .unwrap();

    for error in [
        OpenAiClientError::NonSuccessStatus {
            status: 401,
            provider_message: None,
        },
        OpenAiClientError::NonSuccessStatus {
            status: 400,
            provider_message: Some("API key not valid".to_owned()),
        },
        OpenAiClientError::RequestFailed {
            detail: "timed out".to_owned(),
        },
    ] {
        let provider = Scripted(Err(error), Cell::new(0));
        let outcome = record(&provider, &prepared(PROVIDER));
        assert!(outcome.is_err());
        assert_eq!(provider.1.get(), 1);
        if let Ok(row) = outcome {
            let _ = save_listed_models(Some(&global), row, ModelListWire::Cancelled);
        }
    }
    let cancelled = Scripted(Ok(ModelListOutcome::Cancelled), Cell::new(0));
    let row = record(&cancelled, &prepared(PROVIDER)).expect("cancel is not an error");
    assert!(row.is_none(), "a cancelled load has no row to save");
    let _ = save_listed_models(Some(&global), row, ModelListWire::Cancelled);

    assert_eq!(count_rows(&global), 1);
    let after = model_store::load(&global, PROVIDER, ENDPOINT)
        .unwrap()
        .unwrap();
    assert_eq!(after, before);

    let ok = Scripted(
        Ok(ModelListOutcome::Listed(vec![ListedModel {
            id: "new-model".to_owned(),
            input_usd_per_million: None,
            output_usd_per_million: None,
        }])),
        Cell::new(0),
    );
    let row = record(&ok, &prepared(PROVIDER))
        .unwrap()
        .expect("a listed load yields a row");
    let _ = save_listed_models(Some(&global), Some(row), ModelListWire::Cancelled);
    let replaced = model_store::load(&global, PROVIDER, ENDPOINT)
        .unwrap()
        .unwrap();
    assert_ne!(replaced, before);
    assert!(replaced.models_json.contains("new-model"));
    drop(global);
    let _ = fs::remove_dir_all(dir);
}

fn ids_of(wire: &ModelListWire) -> Vec<String> {
    match wire {
        ModelListWire::Listed { models, .. } => models.iter().map(|m| m.id.clone()).collect(),
        other => panic!("expected a list, got {other:?}"),
    }
}

#[test]
fn reading_the_saved_list_opens_no_connection_to_the_endpoint() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!(
        "http://127.0.0.1:{}/v1",
        listener.local_addr().unwrap().port()
    );

    let (global, dir) = open_global("stored-read");
    write_field(&global, AiConfigField::Provider, PROVIDER).unwrap();
    write_field(&global, AiConfigField::Endpoint, &endpoint).unwrap();
    write_field(&global, AiConfigField::Model, "stored-model").unwrap();
    write_quick_fields(
        &global,
        &[
            (QuickAiConfigField::Provider, PROVIDER.to_owned()),
            (QuickAiConfigField::Endpoint, endpoint.clone()),
            (QuickAiConfigField::Model, "stored-model".to_owned()),
        ],
    )
    .unwrap();

    let unsaved = stored_model_list_for_tier(Some(&global), None, AiConfigTier::Global).unwrap();
    assert_eq!(unsaved, ModelListWire::Unsaved);
    assert_eq!(serde_json::to_value(&unsaved).unwrap()["kind"], "none");

    let saved = result_of(vec![page_price("stored-model", 1.0, 2.0)]);
    save_result(&global, PROVIDER, &endpoint, &saved, 4242);

    let main = stored_model_list_for_tier(Some(&global), None, AiConfigTier::Global).unwrap();
    assert_eq!(ids_of(&main), ["stored-model"]);
    let quick = stored_quick_model_list(Some(&global)).unwrap();
    assert_eq!(ids_of(&quick), ["stored-model"]);
    let by_pair = stored_model_list_wire(Some(&global), PROVIDER, &endpoint, "").unwrap();
    match by_pair {
        ModelListWire::Listed {
            listed_at,
            saved_model_listed,
            ..
        } => {
            assert_eq!(listed_at, Some(4242));
            assert_eq!(saved_model_listed, None);
        }
        other => panic!("{other:?}"),
    }
    let other_pair =
        stored_model_list_wire(Some(&global), PROVIDER, "http://127.0.0.1:1/other", "").unwrap();
    assert_eq!(other_pair, ModelListWire::Unsaved);

    assert!(
        matches!(listener.accept(), Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock),
        "reading the saved list must not connect to the endpoint"
    );
    drop(global);
    let _ = fs::remove_dir_all(dir);
}

const PAGE_PRICE: (f64, f64) = (1.25, 7.5);
const PRICED_MODEL: &str = "claude-sonnet-5";

fn configure(global: &Store, model: &str) {
    write_field(global, AiConfigField::Provider, PROVIDER).unwrap();
    write_field(global, AiConfigField::Endpoint, ENDPOINT).unwrap();
    write_field(global, AiConfigField::Model, model).unwrap();
    write_quick_fields(
        global,
        &[
            (QuickAiConfigField::Provider, PROVIDER.to_owned()),
            (QuickAiConfigField::Endpoint, ENDPOINT.to_owned()),
            (QuickAiConfigField::Model, model.to_owned()),
        ],
    )
    .unwrap();
    write_quick_auto(global, true).unwrap();
}

fn work_with_translations(root: &std::path::Path) -> OpenWork {
    let open = create_work_from_text(root, "Prices", "en", "", "One. Two.".to_owned())
        .expect("create work");
    for segment in read_open_chapter_segments(Some(&open)).unwrap().segments {
        promote_ai_translation(Some(&open), segment.id, "Một bản dịch", false).expect("promote");
    }
    open
}

fn create_plain_set(global: &Store, open: &OpenWork) {
    prompt_set_create(
        Some(global),
        Some(open),
        PromptSetTier::Global,
        PromptSetKind::Translate,
        "Plain",
        "{{source_segment}}",
    )
    .expect("prompt set");
}

/// The price each of the four translate paths carries after prepare: single segment, grouped
/// operation, quick translation, proofread.
fn prices_on_all_paths(global: &Store, open: &OpenWork) -> [Option<(f64, f64)>; 4] {
    let segment_id = read_open_chapter_segments(Some(open)).unwrap().segments[0].id;
    let record: LastAssembledPromptState = std::sync::Mutex::new(None);
    let single =
        match prepare_translate_call(Some(global), Some(open), &record, Some("Plain"), segment_id)
            .expect("single")
        {
            PrepareOutcome::Ready(call, _) => call.price_per_million,
            PrepareOutcome::NotConfigured => panic!("single: not configured"),
        };
    let batch = match prepare_translate_operation(
        Some(global),
        Some(open),
        Some("Plain"),
        &AiTranslateScope::Chapter,
    )
    .expect("batch")
    {
        PrepareOperationOutcome::Ready(op) => op.settings.price_per_million,
        PrepareOperationOutcome::NotConfigured => panic!("batch: not configured"),
    };
    let quick = match prepare_quick_call(
        Some(global),
        "prompt".to_owned(),
        None,
        QuickTranslateTrigger::Manual,
    )
    .expect("quick")
    {
        QuickPrepareOutcome::Ready(call) => call.price_per_million,
        _ => panic!("quick: not ready"),
    };
    let ids = [segment_id];
    let proofread = match prepare_proofread_call(Some(global), Some(open), &ids).expect("proofread")
    {
        ProofreadPrepareOutcome::Ready(run) => run.batches[0].call.price_per_million,
        ProofreadPrepareOutcome::NotConfigured => panic!("proofread: not configured"),
    };
    [single, batch, quick, proofread]
}

#[test]
fn s6_a_saved_page_price_beats_the_bundled_table_on_all_four_paths() {
    let (global, dir) = open_global("s6");
    let work_dir = temp_dir("s6-work");
    configure(&global, PRICED_MODEL);
    let open = work_with_translations(&work_dir);
    create_plain_set(&global, &open);
    let bundled = bundled_price(PRICED_MODEL).expect("the fixture model has a bundled row");
    assert_ne!(
        bundled, PAGE_PRICE,
        "the saved price must be distinguishable"
    );

    save_result(
        &global,
        PROVIDER,
        ENDPOINT,
        &result_of(vec![page_price(PRICED_MODEL, PAGE_PRICE.0, PAGE_PRICE.1)]),
        1,
    );
    let prices = prices_on_all_paths(&global, &open);
    assert_eq!(prices, [Some(PAGE_PRICE); 4]);

    let usage = TranslateUsage {
        prompt_tokens: 1_000_000,
        completion_tokens: 2_000_000,
        total_tokens: 3_000_000,
        cost_usd: None,
        split_reported: true,
    };
    let cost = priced_usage(Some(usage), prices[0]).unwrap().cost_usd;
    assert_eq!(cost, Some(cost_usd(PAGE_PRICE, 1_000_000, 2_000_000)));
    assert_eq!(cost, Some(1.25 + 15.0));

    drop(open);
    drop(global);
    let _ = fs::remove_dir_all(dir);
    let _ = fs::remove_dir_all(work_dir);
}

#[test]
fn s7_without_a_saved_price_the_bundled_table_answers_else_none_never_zero() {
    let (global, dir) = open_global("s7");
    let work_dir = temp_dir("s7-work");
    configure(&global, PRICED_MODEL);
    let open = work_with_translations(&work_dir);
    create_plain_set(&global, &open);
    let bundled = bundled_price(PRICED_MODEL).expect("bundled row");

    assert_eq!(
        prices_on_all_paths(&global, &open),
        [Some(bundled); 4],
        "no saved list"
    );

    save_result(
        &global,
        PROVIDER,
        ENDPOINT,
        &result_of(vec![ModelRow {
            id: PRICED_MODEL.to_owned(),
            price: Some(ModelPrice {
                input_usd_per_million: 99.0,
                output_usd_per_million: 99.0,
                source: PriceSource::Bundled,
            }),
            recommended: false,
        }]),
        1,
    );
    assert_eq!(
        prices_on_all_paths(&global, &open),
        [Some(bundled); 4],
        "a saved bundled-source row never shadows the table"
    );

    configure(&global, "model-nobody-prices");
    assert_eq!(prices_on_all_paths(&global, &open), [None; 4]);
    let usage = TranslateUsage {
        prompt_tokens: 10,
        completion_tokens: 10,
        total_tokens: 20,
        cost_usd: None,
        split_reported: true,
    };
    assert_eq!(priced_usage(Some(usage), None).unwrap().cost_usd, None);
    let unsplit = TranslateUsage {
        split_reported: false,
        ..usage
    };
    assert_eq!(
        priced_usage(Some(unsplit), Some(PAGE_PRICE))
            .unwrap()
            .cost_usd,
        None,
        "a total without the split never mints a cost"
    );
    assert_eq!(price_for_model(None, "model-nobody-prices"), None);

    drop(open);
    drop(global);
    let _ = fs::remove_dir_all(dir);
    let _ = fs::remove_dir_all(work_dir);
}

fn google_400(message: Option<&str>) -> OpenAiClientError {
    OpenAiClientError::NonSuccessStatus {
        status: 400,
        provider_message: message.map(str::to_owned),
    }
}

fn check_error(err: OpenAiClientError) -> IpcError {
    let provider = Scripted(Err(err), Cell::new(0));
    tauri::async_runtime::block_on(run_model_list_wire(
        &provider,
        &NoPages,
        &prepared("gemini"),
        &|| false,
    ))
    .expect_err("a failed list is an error")
}

#[test]
fn s8_s9_a_400_naming_the_api_key_is_a_rejected_key_on_both_mappers_and_any_other_400_is_not() {
    let named = "API key not valid. Please pass a valid API key.";
    let err = check_error(google_400(Some(named)));
    assert_eq!(err.message_key(), MessageKey::AiConfigTestKeyRejected);
    assert_eq!(err.code(), "ai_config.test_key_rejected");
    let lower = check_error(google_400(Some("please pass a valid api key")));
    assert_eq!(lower.message_key(), MessageKey::AiConfigTestKeyRejected);

    let translate = IpcError::from(google_400(Some(named)));
    assert_eq!(
        translate.message_key(),
        MessageKey::AiTranslateProviderKeyRejected
    );
    assert_eq!(translate.code(), "ai_translate.provider_key_rejected");
    assert!(!translate.retryable());

    for other in [Some("Invalid JSON payload"), None] {
        let err = check_error(google_400(other));
        assert_eq!(
            err.message_key(),
            MessageKey::AiConfigTestRefused,
            "{other:?}"
        );
        let translate = IpcError::from(google_400(other));
        assert_ne!(
            translate.message_key(),
            MessageKey::AiTranslateProviderKeyRejected,
            "{other:?}"
        );
    }
}

#[test]
fn s8_the_real_client_reads_a_google_400_body_as_a_rejected_key() {
    use std::io::{Read, Write};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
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
            let body = r#"[{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT"}}]"#;
            let _ = write!(
                stream,
                "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let prepared = PreparedModelList {
        provider: "gemini".to_owned(),
        endpoint: format!("http://127.0.0.1:{port}/v1"),
        saved_model: String::new(),
        api_key: Some("sk-ant-not-a-gemini-key".to_owned()),
    };
    let err = tauri::async_runtime::block_on(run_model_list_wire(
        &OpenAiChatClient::new(),
        &NoPages,
        &prepared,
        &|| false,
    ))
    .expect_err("400");
    assert_eq!(err.message_key(), MessageKey::AiConfigTestKeyRejected);
}

#[test]
fn a_list_whose_row_was_not_written_carries_no_listed_at() {
    let provider = Scripted(
        Ok(ModelListOutcome::Listed(vec![ListedModel {
            id: "m".to_owned(),
            input_usd_per_million: None,
            output_usd_per_million: None,
        }])),
        Cell::new(0),
    );
    let (wire, _, row) = tauri::async_runtime::block_on(run_model_list_recorded(
        &provider,
        &NoPages,
        &prepared(PROVIDER),
        &|| false,
    ))
    .unwrap();
    let listed_at = |w: &ModelListWire| match w {
        ModelListWire::Listed { listed_at, .. } => *listed_at,
        other => panic!("{other:?}"),
    };
    assert!(listed_at(&wire).is_some());

    let (global, dir) = open_global("save-ok");
    let shown = save_listed_models(Some(&global), row.clone(), wire.clone());
    assert!(listed_at(&shown).is_some(), "written row keeps listed_at");
    drop(global);
    let _ = fs::remove_dir_all(dir);

    let shown = save_listed_models(None, row, wire);
    assert_eq!(listed_at(&shown), None, "no store, no row, no listed_at");
}
