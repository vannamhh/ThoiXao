//! What the model list shows: the one place that decides which listed ids are translation models,
//! which price each carries and where it came from, which is recommended, and in what order.

use super::pricefetch::{self, PriceFetchError, PriceRow, PriceVendor};
use super::pricing;
use crate::ports::translation_provider::{
    ListedModel, ModelListOutcome, ModelListRequest, ModelListing,
};

pub use super::model_store::{load as load_stored_list, save as save_stored_list};
pub use super::pricefetch::{PriceFetchLog, PriceFetchOutcome};
pub use super::pricing::{PRICES_AS_OF, cost_usd};

/// Lowercase fragments that mark a model as not suited to translating text.
const EXCLUDED_FRAGMENTS: &[&str] = &[
    "embed",
    "whisper",
    "audio",
    "realtime",
    "transcribe",
    "speech",
    "image",
    "dall-e",
    "imagen",
    "moderation",
    "code",
    "devstral",
    "search",
    "computer-use",
    "rerank",
    "guard",
];

/// Short markers matched as whole `-`/`_`/`:`/`/`/`.`-separated words so they do not hit the
/// middle of an unrelated id.
const EXCLUDED_WORDS: &[&str] = &["tts", "veo", "sora", "ocr"];

pub fn is_translation_model(id: &str) -> bool {
    let id = id.trim().to_ascii_lowercase();
    if id.is_empty() {
        return false;
    }
    if EXCLUDED_FRAGMENTS.iter().any(|f| id.contains(f)) {
        return false;
    }
    !id.split(['-', '_', ':', '/', '.'])
        .any(|word| EXCLUDED_WORDS.contains(&word))
}

/// Per provider, the hand-picked model shown as "Đề xuất"; OpenRouter and local providers have none.
pub fn recommended_model(provider: &str) -> Option<&'static str> {
    match provider.trim().to_ascii_lowercase().as_str() {
        "anthropic" => Some("claude-sonnet-5-5"),
        "openai" => Some("gpt-6.1-sol"),
        "gemini" => Some("gemini-3.8-flash"),
        "mistral" => Some("mistral-large-latest"),
        "xai" => Some("grok-4.7"),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceSource {
    Page,
    Openrouter,
    Bundled,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelPrice {
    pub input_usd_per_million: f64,
    pub output_usd_per_million: f64,
    pub source: PriceSource,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelRow {
    pub id: String,
    pub price: Option<ModelPrice>,
    pub recommended: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelListView {
    pub rows: Vec<ModelRow>,
    /// `None` when no model is saved, so there is nothing to report.
    pub saved_model_listed: Option<bool>,
}

fn strip_models_prefix(id: &str) -> &str {
    id.trim().strip_prefix("models/").unwrap_or(id.trim())
}

/// Same match the connection check uses: the id, or the id with `:latest`.
fn saved_model_is_listed(saved: &str, listed: &[ListedModel]) -> bool {
    let wanted = strip_models_prefix(saved);
    let tagged = format!("{wanted}:latest");
    listed.iter().any(|m| m.id == wanted || m.id == tagged)
}

/// A dated alias such as `claude-sonnet-4-5-20250929` shares the row of `claude-sonnet-4-5`.
fn without_date_suffix(id: &str) -> &str {
    match id.rsplit_once('-') {
        Some((head, tail)) if tail.len() == 8 && tail.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => id,
    }
}

fn price_of(
    provider: &str,
    model: &ListedModel,
    page_prices: Option<&[PriceRow]>,
) -> Option<ModelPrice> {
    let positive = |v: f64| v.is_finite() && v > 0.0;
    let candidates = [model.id.as_str(), without_date_suffix(&model.id)];
    if let Some(rows) = page_prices {
        for id in candidates {
            if let Some(row) = rows.iter().find(|r| r.model_id == id)
                && positive(row.input_usd_per_million)
                && positive(row.output_usd_per_million)
            {
                return Some(ModelPrice {
                    input_usd_per_million: row.input_usd_per_million,
                    output_usd_per_million: row.output_usd_per_million,
                    source: PriceSource::Page,
                });
            }
        }
    }
    if provider.trim().eq_ignore_ascii_case("openrouter")
        && let (Some(input), Some(output)) =
            (model.input_usd_per_million, model.output_usd_per_million)
        && positive(input)
        && positive(output)
    {
        return Some(ModelPrice {
            input_usd_per_million: input,
            output_usd_per_million: output,
            source: PriceSource::Openrouter,
        });
    }
    for id in candidates {
        if let Some((input, output)) = pricing::bundled_price(id) {
            return Some(ModelPrice {
                input_usd_per_million: input,
                output_usd_per_million: output,
                source: PriceSource::Bundled,
            });
        }
    }
    None
}

/// Filters, prices (page, then OpenRouter, then bundled table, then none), marks the recommended
/// model and sorts: recommended first, then priced by ascending output price, then unpriced by id.
pub fn assemble_model_list(
    provider: &str,
    saved_model: &str,
    listed: &[ListedModel],
    page_prices: Option<&[PriceRow]>,
) -> ModelListView {
    let recommended = recommended_model(provider);
    let mut rows: Vec<ModelRow> = listed
        .iter()
        .filter(|m| is_translation_model(&m.id))
        .map(|m| ModelRow {
            id: m.id.clone(),
            price: price_of(provider, m, page_prices),
            recommended: recommended == Some(m.id.as_str()),
        })
        .collect();
    rows.sort_by(|a, b| {
        let rank = |r: &ModelRow| match (&r.price, r.recommended) {
            (_, true) => 0,
            (Some(_), false) => 1,
            (None, false) => 2,
        };
        rank(a)
            .cmp(&rank(b))
            .then_with(|| match (&a.price, &b.price) {
                (Some(pa), Some(pb)) if !a.recommended => pa
                    .output_usd_per_million
                    .total_cmp(&pb.output_usd_per_million)
                    .then_with(|| a.id.cmp(&b.id)),
                _ => a.id.cmp(&b.id),
            })
    });
    rows.dedup_by(|a, b| a.id == b.id);
    let saved = saved_model.trim();
    let shown: Vec<ListedModel> = listed
        .iter()
        .filter(|m| is_translation_model(&m.id))
        .cloned()
        .collect();
    ModelListView {
        rows,
        saved_model_listed: (!saved.is_empty()).then(|| saved_model_is_listed(saved, &shown)),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceStatus {
    /// The vendor page was read and yielded rows.
    Read,
    /// The page was fetched but the reader found no rows (the page changed shape).
    Unreadable,
    /// The page could not be fetched.
    NetworkError,
    /// This provider has no price page (OpenRouter, Mistral, local runtimes, custom endpoints).
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelListResult {
    pub view: ModelListView,
    pub price_status: PriceStatus,
    pub price_host: Option<&'static str>,
    pub price_read_at_epoch_ms: Option<u64>,
    pub price_log: Vec<PriceFetchLog>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModelListRun {
    Listed(ModelListResult),
    /// `price_log` keeps the hops that already connected.
    Cancelled {
        price_log: Vec<PriceFetchLog>,
    },
}

/// Where the price page bytes come from; a test supplies its own.
pub trait PricePageReader {
    #[expect(
        async_fn_in_trait,
        reason = "driven by `block_on` inside `spawn_blocking`, like `translate`"
    )]
    async fn read_page(
        &self,
        vendor: PriceVendor,
        should_cancel: &dyn Fn() -> bool,
    ) -> (Result<Vec<u8>, PriceFetchError>, Vec<PriceFetchLog>);
}

pub struct LivePricePages;

impl PricePageReader for LivePricePages {
    async fn read_page(
        &self,
        vendor: PriceVendor,
        should_cancel: &dyn Fn() -> bool,
    ) -> (Result<Vec<u8>, PriceFetchError>, Vec<PriceFetchLog>) {
        pricefetch::fetch(vendor, should_cancel).await
    }
}

pub fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

/// One user-triggered load: the model list from the endpoint, then at most one read of the
/// vendor price page. A failed or unreadable price read never hides the list.
pub async fn run_model_list<P: ModelListing, R: PricePageReader>(
    provider: &P,
    pages: &R,
    provider_name: &str,
    endpoint: &str,
    api_key: Option<&str>,
    saved_model: &str,
    should_cancel: &dyn Fn() -> bool,
) -> Result<ModelListRun, P::Error> {
    let listed = match provider
        .list_models(ModelListRequest { endpoint, api_key }, should_cancel)
        .await?
    {
        ModelListOutcome::Listed(listed) => listed,
        ModelListOutcome::Cancelled => {
            return Ok(ModelListRun::Cancelled {
                price_log: Vec::new(),
            });
        }
    };

    let mut price_log = Vec::new();
    let mut price_host = None;
    let mut price_read_at_epoch_ms = None;
    let mut page_prices: Option<Vec<PriceRow>> = None;
    let price_status = match PriceVendor::for_provider(provider_name) {
        None => PriceStatus::NotApplicable,
        Some(vendor) => {
            price_host = Some(vendor.page().host);
            let (read, log) = pages.read_page(vendor, should_cancel).await;
            price_log = log;
            match read {
                Err(PriceFetchError::Cancelled) => {
                    return Ok(ModelListRun::Cancelled { price_log });
                }
                Err(_) => PriceStatus::NetworkError,
                Ok(body) => {
                    let rows = pricefetch::parse(vendor, &body);
                    if rows.is_empty() {
                        PriceStatus::Unreadable
                    } else {
                        price_read_at_epoch_ms = Some(now_epoch_ms());
                        page_prices = Some(rows);
                        PriceStatus::Read
                    }
                }
            }
        }
    };

    Ok(ModelListRun::Listed(ModelListResult {
        view: assemble_model_list(provider_name, saved_model, &listed, page_prices.as_deref()),
        price_status,
        price_host,
        price_read_at_epoch_ms,
        price_log,
    }))
}

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredModelRow {
    id: String,
    input: Option<f64>,
    output: Option<f64>,
    source: Option<String>,
    recommended: bool,
}

/// One `ai_model_list` row as the database holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredModelListRow {
    pub provider: String,
    pub endpoint: String,
    pub listed_at_ms: i64,
    pub price_status: String,
    pub price_host: Option<String>,
    pub price_read_at_ms: Option<i64>,
    pub models_json: String,
}

/// A saved list read back; `result.price_log` is always empty.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredModelList {
    pub listed_at_ms: u64,
    pub result: ModelListResult,
}

impl PriceStatus {
    fn as_stored(self) -> &'static str {
        match self {
            PriceStatus::Read => "read",
            PriceStatus::Unreadable => "unreadable",
            PriceStatus::NetworkError => "network_error",
            PriceStatus::NotApplicable => "not_applicable",
        }
    }

    fn from_stored(text: &str) -> Option<Self> {
        match text {
            "read" => Some(PriceStatus::Read),
            "unreadable" => Some(PriceStatus::Unreadable),
            "network_error" => Some(PriceStatus::NetworkError),
            "not_applicable" => Some(PriceStatus::NotApplicable),
            _ => None,
        }
    }
}

fn source_as_stored(source: PriceSource) -> &'static str {
    match source {
        PriceSource::Page => "page",
        PriceSource::Openrouter => "openrouter",
        PriceSource::Bundled => "bundled",
    }
}

fn source_from_stored(text: &str) -> Option<PriceSource> {
    match text {
        "page" => Some(PriceSource::Page),
        "openrouter" => Some(PriceSource::Openrouter),
        "bundled" => Some(PriceSource::Bundled),
        _ => None,
    }
}

fn epoch_ms_to_i64(ms: u64) -> i64 {
    i64::try_from(ms).unwrap_or(i64::MAX)
}

/// The row to save for one successful load. A failed or cancelled load never reaches this.
pub fn stored_row_from_result(
    provider: &str,
    endpoint: &str,
    result: &ModelListResult,
    listed_at_ms: u64,
) -> StoredModelListRow {
    let rows: Vec<StoredModelRow> = result
        .view
        .rows
        .iter()
        .map(|row| StoredModelRow {
            id: row.id.clone(),
            input: row.price.map(|p| p.input_usd_per_million),
            output: row.price.map(|p| p.output_usd_per_million),
            source: row.price.map(|p| source_as_stored(p.source).to_owned()),
            recommended: row.recommended,
        })
        .collect();
    StoredModelListRow {
        provider: provider.to_owned(),
        endpoint: endpoint.to_owned(),
        listed_at_ms: epoch_ms_to_i64(listed_at_ms),
        price_status: result.price_status.as_stored().to_owned(),
        price_host: result.price_host.map(str::to_owned),
        price_read_at_ms: result.price_read_at_epoch_ms.map(epoch_ms_to_i64),
        models_json: serde_json::to_string(&rows).unwrap_or_else(|_| "[]".to_owned()),
    }
}

fn saved_model_listed_in(saved: &str, rows: &[ModelRow]) -> bool {
    let wanted = strip_models_prefix(saved);
    let tagged = format!("{wanted}:latest");
    rows.iter().any(|r| r.id == wanted || r.id == tagged)
}

/// `None` when the row cannot be read back (unknown status or broken JSON): the caller then
/// treats the list as not saved.
pub fn result_from_stored_row(
    row: &StoredModelListRow,
    saved_model: &str,
) -> Option<StoredModelList> {
    let price_status = PriceStatus::from_stored(&row.price_status)?;
    let parsed: Vec<StoredModelRow> = serde_json::from_str(&row.models_json).ok()?;
    let mut rows = Vec::with_capacity(parsed.len());
    for stored in parsed {
        let price = match (stored.input, stored.output, stored.source.as_deref()) {
            (Some(input), Some(output), Some(source)) => Some(ModelPrice {
                input_usd_per_million: input,
                output_usd_per_million: output,
                source: source_from_stored(source)?,
            }),
            _ => None,
        };
        rows.push(ModelRow {
            id: stored.id,
            price,
            recommended: stored.recommended,
        });
    }
    let saved = saved_model.trim();
    let saved_model_listed = (!saved.is_empty()).then(|| saved_model_listed_in(saved, &rows));
    let price_host = row.price_host.as_deref().and_then(|host| {
        pricefetch::PRICE_PAGES
            .iter()
            .map(|(_, page)| page.host)
            .find(|h| *h == host)
    });
    Some(StoredModelList {
        listed_at_ms: u64::try_from(row.listed_at_ms).ok()?,
        result: ModelListResult {
            view: ModelListView {
                rows,
                saved_model_listed,
            },
            price_status,
            price_host,
            price_read_at_epoch_ms: row.price_read_at_ms.and_then(|ms| u64::try_from(ms).ok()),
            price_log: Vec::new(),
        },
    })
}

/// Per-million `(input, output)` price of `model`: a price read from a page or OpenRouter in
/// the saved list first, then the bundled table, else `None` (never 0).
pub fn price_for_model(saved: Option<&StoredModelList>, model: &str) -> Option<(f64, f64)> {
    let id = strip_models_prefix(model);
    let candidates = [id, without_date_suffix(id)];
    if let Some(list) = saved {
        for candidate in candidates {
            let hit = list
                .result
                .view
                .rows
                .iter()
                .find(|r| r.id == candidate)
                .and_then(|r| r.price)
                .filter(|p| p.source != PriceSource::Bundled);
            if let Some(price) = hit {
                return Some((p_in(&price), p_out(&price)));
            }
        }
    }
    candidates.into_iter().find_map(pricing::bundled_price)
}

fn p_in(p: &ModelPrice) -> f64 {
    p.input_usd_per_million
}

fn p_out(p: &ModelPrice) -> f64 {
    p.output_usd_per_million
}
