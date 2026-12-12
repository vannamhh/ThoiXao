//! Reads model prices from the vendor's own price page (AD-75): the fourth network exit point,
//! reached only when the user loads a model list. `fetch` touches the network and parses nothing;
//! `parse` reads bytes and touches nothing else.

pub mod fetch;
pub mod parse;

pub use fetch::{
    PriceFetchError, PriceFetchLog, PriceFetchOutcome, fetch, fetch_url, is_allowlisted,
    matches_page,
};
pub use parse::{parse, parse_anthropic, parse_gemini, parse_openai, parse_xai};

/// Price of one model in USD per one million tokens. Always above zero: an unknown price is a
/// missing row, never a 0.
#[derive(Debug, Clone, PartialEq)]
pub struct PriceRow {
    pub model_id: String,
    pub input_usd_per_million: f64,
    pub output_usd_per_million: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceVendor {
    Anthropic,
    Openai,
    Gemini,
    Xai,
}

/// One allowlisted page: exact host and path, https only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PricePage {
    pub host: &'static str,
    pub path: &'static str,
}

pub const PRICE_PAGES: [(PriceVendor, PricePage); 4] = [
    (
        PriceVendor::Anthropic,
        PricePage {
            host: "platform.claude.com",
            path: "/docs/en/about-claude/pricing",
        },
    ),
    (
        PriceVendor::Openai,
        PricePage {
            host: "developers.openai.com",
            path: "/api/docs/pricing",
        },
    ),
    (
        PriceVendor::Gemini,
        PricePage {
            host: "aistudio.google.com",
            path: "/docs/pricing",
        },
    ),
    (
        PriceVendor::Xai,
        PricePage {
            host: "docs.grok.com",
            path: "/developers/models",
        },
    ),
];

impl PriceVendor {
    /// The vendor whose page prices this provider. OpenRouter prices come with its model list,
    /// Mistral uses the bundled table, local runtimes and custom endpoints have no price.
    pub fn for_provider(provider: &str) -> Option<Self> {
        match provider.trim().to_ascii_lowercase().as_str() {
            "anthropic" => Some(Self::Anthropic),
            "openai" => Some(Self::Openai),
            "gemini" => Some(Self::Gemini),
            "xai" => Some(Self::Xai),
            _ => None,
        }
    }

    pub fn page(self) -> PricePage {
        PRICE_PAGES
            .iter()
            .find(|(vendor, _)| *vendor == self)
            .map(|(_, page)| *page)
            .expect("every vendor has a page")
    }
}
