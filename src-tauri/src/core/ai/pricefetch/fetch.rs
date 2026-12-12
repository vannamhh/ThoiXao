//! The only network call of `pricefetch`. Sends no key, cookie or Work data. A host or path
//! outside the allowlist is refused before a connection opens, at the first hop and at every
//! redirect hop.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{PRICE_PAGES, PriceVendor};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_PAGE_BYTES: usize = 4 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;
const USER_AGENT: &str = "ThoiXao";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriceFetchError {
    NotAllowlisted,
    HttpStatus { status: u16 },
    Timeout,
    ConnectFailed { detail: String },
    TooLarge,
    Cancelled,
    Other { detail: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceFetchOutcome {
    Fetched,
    Redirected,
    HttpStatus,
    Timeout,
    ConnectFailed,
    TooLarge,
    Other,
}

/// One hop, for the network log. `outcome` is `None` for a hop refused before connecting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceFetchLog {
    pub at_epoch_ms: u64,
    pub host: String,
    pub allowed: bool,
    pub outcome: Option<PriceFetchOutcome>,
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

pub fn matches_page(vendor: PriceVendor, url: &reqwest::Url) -> bool {
    let page = vendor.page();
    url.scheme() == "https"
        && url.port().is_none()
        && url.host_str() == Some(page.host)
        && url.path() == page.path
}

pub fn is_allowlisted(url: &reqwest::Url) -> bool {
    PRICE_PAGES
        .iter()
        .any(|(vendor, _)| matches_page(*vendor, url))
}

/// Reads the price page of `vendor`; only that vendor's exact page is accepted at any hop.
pub async fn fetch(
    vendor: PriceVendor,
    should_cancel: &dyn Fn() -> bool,
) -> (Result<Vec<u8>, PriceFetchError>, Vec<PriceFetchLog>) {
    let page = vendor.page();
    let url = format!("https://{}{}", page.host, page.path);
    fetch_url(
        &url,
        &|candidate| matches_page(vendor, candidate),
        should_cancel,
    )
    .await
}

/// Follows redirects by hand so `allowed` is asked before every hop.
pub async fn fetch_url(
    url: &str,
    allowed: &dyn Fn(&reqwest::Url) -> bool,
    should_cancel: &dyn Fn() -> bool,
) -> (Result<Vec<u8>, PriceFetchError>, Vec<PriceFetchLog>) {
    let mut log: Vec<PriceFetchLog> = Vec::new();
    let mut current = match reqwest::Url::parse(url) {
        Ok(parsed) => parsed,
        Err(e) => {
            log.push(PriceFetchLog {
                at_epoch_ms: now_epoch_ms(),
                host: url.to_owned(),
                allowed: false,
                outcome: Some(PriceFetchOutcome::Other),
            });
            return (
                Err(PriceFetchError::Other {
                    detail: e.to_string(),
                }),
                log,
            );
        }
    };
    let client = match reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(USER_AGENT)
        .build()
    {
        Ok(client) => client,
        Err(e) => {
            log.push(PriceFetchLog {
                at_epoch_ms: now_epoch_ms(),
                host: current.host_str().unwrap_or(url).to_owned(),
                allowed: false,
                outcome: Some(PriceFetchOutcome::Other),
            });
            return (
                Err(PriceFetchError::Other {
                    detail: e.to_string(),
                }),
                log,
            );
        }
    };

    let mut hops = 0usize;
    loop {
        let host = current.host_str().unwrap_or(url).to_owned();
        if !allowed(&current) {
            log.push(PriceFetchLog {
                at_epoch_ms: now_epoch_ms(),
                host,
                allowed: false,
                outcome: None,
            });
            return (Err(PriceFetchError::NotAllowlisted), log);
        }
        if should_cancel() {
            return (Err(PriceFetchError::Cancelled), log);
        }
        let mut entry = PriceFetchLog {
            at_epoch_ms: now_epoch_ms(),
            host,
            allowed: true,
            outcome: None,
        };
        let mut response = match client.get(current.clone()).send().await {
            Ok(response) => response,
            Err(e) => {
                let (error, outcome) = if e.is_timeout() {
                    (PriceFetchError::Timeout, PriceFetchOutcome::Timeout)
                } else if e.is_connect() {
                    (
                        PriceFetchError::ConnectFailed {
                            detail: e.to_string(),
                        },
                        PriceFetchOutcome::ConnectFailed,
                    )
                } else {
                    (
                        PriceFetchError::Other {
                            detail: e.to_string(),
                        },
                        PriceFetchOutcome::Other,
                    )
                };
                entry.outcome = Some(outcome);
                log.push(entry);
                return (Err(error), log);
            }
        };
        let status = response.status();
        if status.is_redirection() {
            let next = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|location| current.join(location).ok());
            hops += 1;
            match next {
                Some(next) if hops <= MAX_REDIRECTS => {
                    entry.outcome = Some(PriceFetchOutcome::Redirected);
                    log.push(entry);
                    current = next;
                    continue;
                }
                _ => {
                    entry.outcome = Some(PriceFetchOutcome::HttpStatus);
                    log.push(entry);
                    return (
                        Err(PriceFetchError::HttpStatus {
                            status: status.as_u16(),
                        }),
                        log,
                    );
                }
            }
        }
        if !status.is_success() {
            entry.outcome = Some(PriceFetchOutcome::HttpStatus);
            log.push(entry);
            return (
                Err(PriceFetchError::HttpStatus {
                    status: status.as_u16(),
                }),
                log,
            );
        }
        let mut body: Vec<u8> = Vec::new();
        loop {
            if should_cancel() {
                entry.outcome = Some(PriceFetchOutcome::Other);
                log.push(entry);
                return (Err(PriceFetchError::Cancelled), log);
            }
            match response.chunk().await {
                Ok(Some(bytes)) => {
                    body.extend_from_slice(&bytes);
                    if body.len() > MAX_PAGE_BYTES {
                        entry.outcome = Some(PriceFetchOutcome::TooLarge);
                        log.push(entry);
                        return (Err(PriceFetchError::TooLarge), log);
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    let (error, outcome) = if e.is_timeout() {
                        (PriceFetchError::Timeout, PriceFetchOutcome::Timeout)
                    } else {
                        (
                            PriceFetchError::Other {
                                detail: e.to_string(),
                            },
                            PriceFetchOutcome::Other,
                        )
                    };
                    entry.outcome = Some(outcome);
                    log.push(entry);
                    return (Err(error), log);
                }
            }
        }
        entry.outcome = Some(PriceFetchOutcome::Fetched);
        log.push(entry);
        return (Ok(body), log);
    }
}
