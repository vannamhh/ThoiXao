//! AD-75: the four page readers on trimmed pages saved 2026-12-12, and the allowlist of the one
//! function that touches the network.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use thoixao_lib::core::ai::pricefetch::{
    PRICE_PAGES, PriceFetchError, PriceFetchOutcome, PriceRow, PriceVendor, fetch_url,
    is_allowlisted, matches_page, parse, parse_anthropic, parse_gemini, parse_openai, parse_xai,
};

fn fx(name: &str) -> Vec<u8> {
    fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/pricefetch")
            .join(format!("{name}.html")),
    )
    .unwrap()
}

fn price(rows: &[PriceRow], id: &str) -> Option<(f64, f64)> {
    rows.iter()
        .find(|r| r.model_id == id)
        .map(|r| (r.input_usd_per_million, r.output_usd_per_million))
}

#[test]
fn anthropic_reads_names_into_ids_and_takes_the_base_tier_not_the_continuation_row() {
    let rows = parse_anthropic(&fx("anthropic"));
    assert_eq!(price(&rows, "claude-sonnet-5-5"), Some((2.0, 10.0)));
    assert_eq!(price(&rows, "claude-haiku-5-5"), Some((0.1, 0.5)));
    assert_eq!(price(&rows, "claude-sonnet-4-6"), Some((3.0, 15.0)));
    assert_eq!(rows.len(), 3, "{rows:?}");
}

#[test]
fn anthropic_ignores_a_table_that_has_no_base_tokens_header() {
    assert!(price(&parse_anthropic(&fx("anthropic")), "claude-decoy-9").is_none());
}

#[test]
fn openai_reads_only_the_standard_tier_island() {
    let rows = parse_openai(&fx("openai"));
    assert_eq!(price(&rows, "gpt-6.1-sol"), Some((2.0, 10.0)));
    assert_eq!(price(&rows, "gpt-5.4-mini"), Some((0.75, 4.5)));
    assert_eq!(price(&rows, "gpt-5.2-pro"), Some((21.0, 168.0)));
    assert_eq!(
        price(&rows, "gpt-5.4-nano"),
        Some((0.2, 1.25)),
        "a deprecated row keeps its label as the id"
    );
}

#[test]
fn gemini_takes_the_first_dollar_amount_of_the_paid_standard_column() {
    let rows = parse_gemini(&fx("gemini"));
    assert_eq!(price(&rows, "gemini-3.8-flash"), Some((0.75, 3.75)));
    assert!(rows.iter().all(|r| r.input_usd_per_million > 0.0));
}

#[test]
fn xai_converts_page_units_of_a_ten_thousandth_dollar() {
    let rows = parse_xai(&fx("xai"));
    assert_eq!(price(&rows, "grok-4.7"), Some((2.0, 6.0)));
    assert_eq!(
        price(&rows, "grok-4.20-0309-non-reasoning"),
        Some((1.25, 2.5))
    );
}

#[test]
fn xai_drops_a_model_whose_price_is_zero() {
    let rows = parse_xai(&fx("xai"));
    assert!(price(&rows, "grok-free-zero").is_none());
}

#[test]
fn every_reader_returns_no_rows_for_a_page_that_changed_shape() {
    let redesigned: &[u8] = b"<html><body><div class=\"pricing-v2\"><span>Sonnet</span><b>$2</b></div><script>window.__x={\"a\":1}</script></body></html>";
    for vendor in [
        PriceVendor::Anthropic,
        PriceVendor::Openai,
        PriceVendor::Gemini,
        PriceVendor::Xai,
    ] {
        assert!(parse(vendor, redesigned).is_empty(), "{vendor:?}");
        assert!(parse(vendor, b"").is_empty(), "{vendor:?} on empty");
        assert!(
            parse(vendor, &[0xff, 0xfe, 0x00]).is_empty(),
            "{vendor:?} on bytes"
        );
    }
}

#[test]
fn a_page_of_another_vendor_yields_nothing() {
    assert!(parse_anthropic(&fx("openai")).is_empty());
    assert!(parse_openai(&fx("xai")).is_empty());
    assert!(parse_gemini(&fx("anthropic")).is_empty());
    assert!(parse_xai(&fx("gemini")).is_empty());
}

#[test]
fn a_price_at_or_below_zero_or_not_a_number_is_never_a_row() {
    let anthropic = |input: &str, output: &str| {
        format!(
            "<table><thead><tr><th>Base tokens</th></tr></thead><tbody><tr><td><a>Claude Sonnet 9</a></td><td>{input}</td><td>{output}</td></tr></tbody></table>"
        )
    };
    for (input, output) in [("$0", "$10"), ("$2", "$0.0"), ("free", "$10"), ("$2", "-")] {
        assert!(
            parse_anthropic(anthropic(input, output).as_bytes()).is_empty(),
            "{input} / {output}"
        );
    }
    assert_eq!(parse_anthropic(anthropic("$2", "$10").as_bytes()).len(), 1);
    let island = |input: &str| {
        let props = format!(
            "{{&quot;tier&quot;:[0,&quot;standard&quot;],&quot;rows&quot;:[1,[[1,[[0,&quot;m-1&quot;],[0,{input}],[0,0.1],[0,5]]]]]}}"
        );
        format!(
            "<astro-island component-export=\"TextTokenPricingTables\" props=\"{props}\"></astro-island>"
        )
    };
    assert!(parse_openai(island("0").as_bytes()).is_empty());
    assert!(parse_openai(island("-1").as_bytes()).is_empty());
    assert!(parse_openai(island("\"-\"").as_bytes()).is_empty());
    assert_eq!(parse_openai(island("1").as_bytes()).len(), 1);
}

fn url(text: &str) -> reqwest::Url {
    reqwest::Url::parse(text).unwrap()
}

#[test]
fn the_allowlist_is_four_exact_https_pages() {
    assert_eq!(PRICE_PAGES.len(), 4);
    for (vendor, page) in PRICE_PAGES {
        let exact = url(&format!("https://{}{}", page.host, page.path));
        assert!(matches_page(vendor, &exact));
        assert!(is_allowlisted(&exact));
        assert!(!is_allowlisted(&url(&format!(
            "http://{}{}",
            page.host, page.path
        ))));
        assert!(!is_allowlisted(&url(&format!(
            "https://{}:8443{}",
            page.host, page.path
        ))));
        assert!(!is_allowlisted(&url(&format!(
            "https://{}{}/extra",
            page.host, page.path
        ))));
        assert!(!is_allowlisted(&url(&format!(
            "https://{}/other",
            page.host
        ))));
        assert!(!is_allowlisted(&url(&format!(
            "https://sub.{}{}",
            page.host, page.path
        ))));
        assert!(!is_allowlisted(&url(&format!(
            "https://{}.evil.test{}",
            page.host, page.path
        ))));
    }
    for other in [
        "https://openrouter.ai/api/v1/models",
        "https://mistral.ai/pricing",
        "https://openai.com/api/pricing",
        "https://api.anthropic.com/v1/models",
    ] {
        assert!(!is_allowlisted(&url(other)), "{other}");
    }
}

#[test]
fn a_page_is_accepted_only_for_its_own_vendor() {
    let (vendor, page) = PRICE_PAGES[0];
    let own = url(&format!("https://{}{}", page.host, page.path));
    for (other, _) in PRICE_PAGES.iter().filter(|(v, _)| *v != vendor) {
        assert!(!matches_page(*other, &own), "{other:?}");
    }
}

struct Server {
    base: String,
    accepts: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

fn serve(responder: impl Fn(u16) -> String + Send + 'static) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let accepts = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (count, sink) = (Arc::clone(&accepts), Arc::clone(&seen));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            count.fetch_add(1, Ordering::SeqCst);
            let mut head = Vec::new();
            let mut chunk = [0u8; 2048];
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => head.extend_from_slice(&chunk[..n]),
                }
            }
            sink.lock()
                .unwrap()
                .push(String::from_utf8_lossy(&head).into_owned());
            let _ = stream.write_all(responder(port).as_bytes());
        }
    });
    Server {
        base: format!("http://127.0.0.1:{port}"),
        accepts,
        seen,
    }
}

fn ok(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn redirect(to: &str) -> String {
    format!(
        "HTTP/1.1 301 Moved Permanently\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
}

fn run(
    start: &str,
    allowed: &(dyn Fn(&reqwest::Url) -> bool + Sync),
) -> (
    Result<Vec<u8>, PriceFetchError>,
    Vec<thoixao_lib::core::ai::pricefetch::PriceFetchLog>,
) {
    tauri::async_runtime::block_on(fetch_url(start, allowed, &|| false))
}

#[test]
fn an_unlisted_host_is_refused_before_any_connection_opens() {
    let stranger = serve(|_| ok("secret"));
    let page = serve(|_| ok("page"));
    let page_port = page.base.rsplit(':').next().unwrap().to_owned();
    let allowed =
        move |u: &reqwest::Url| u.port().map(|p| p.to_string()) == Some(page_port.clone());
    let (result, log) = run(&format!("{}/docs", stranger.base), &allowed);
    assert_eq!(result, Err(PriceFetchError::NotAllowlisted));
    assert_eq!(
        stranger.accepts.load(Ordering::SeqCst),
        0,
        "the stranger host was called"
    );
    assert_eq!(log.len(), 1);
    assert!(!log[0].allowed);
    assert_eq!(log[0].outcome, None);
}

#[test]
fn a_redirect_to_a_host_outside_the_allowlist_is_refused_and_never_followed() {
    let stranger = serve(|_| ok("secret"));
    let stranger_base = stranger.base.clone();
    let page = serve(move |_| redirect(&format!("{stranger_base}/landing")));
    let page_port = page.base.rsplit(':').next().unwrap().to_owned();
    let allowed =
        move |u: &reqwest::Url| u.port().map(|p| p.to_string()) == Some(page_port.clone());
    let (result, log) = run(&format!("{}/docs", page.base), &allowed);
    assert_eq!(result, Err(PriceFetchError::NotAllowlisted));
    assert_eq!(page.accepts.load(Ordering::SeqCst), 1);
    assert_eq!(
        stranger.accepts.load(Ordering::SeqCst),
        0,
        "the redirect target was called"
    );
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].outcome, Some(PriceFetchOutcome::Redirected));
    assert!(log[0].allowed);
    assert!(!log[1].allowed);
}

#[test]
fn an_allowed_page_is_read_with_no_key_cookie_or_body_sent() {
    let page = serve(|_| ok("<html>prices</html>"));
    let (result, log) = run(&format!("{}/docs", page.base), &|_| true);
    assert_eq!(result.unwrap(), b"<html>prices</html>");
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].outcome, Some(PriceFetchOutcome::Fetched));
    let request = page.seen.lock().unwrap()[0].to_lowercase();
    assert!(request.starts_with("get /docs "), "{request}");
    for header in ["authorization", "cookie", "x-api-key"] {
        assert!(!request.contains(header), "{header} was sent: {request}");
    }
}

#[test]
fn a_redirect_between_allowed_pages_is_followed() {
    let target = serve(|_| ok("moved"));
    let target_base = target.base.clone();
    let origin = serve(move |_| redirect(&format!("{target_base}/new")));
    let (result, log) = run(&format!("{}/old", origin.base), &|_| true);
    assert_eq!(result.unwrap(), b"moved");
    assert_eq!(log.len(), 2);
}

#[test]
fn a_server_error_and_a_redirect_loop_are_errors_not_pages() {
    let broken = serve(|_| {
        "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .to_owned()
    });
    let (result, log) = run(&format!("{}/docs", broken.base), &|_| true);
    assert_eq!(result, Err(PriceFetchError::HttpStatus { status: 503 }));
    assert_eq!(log[0].outcome, Some(PriceFetchOutcome::HttpStatus));

    let looping = serve(|port| redirect(&format!("http://127.0.0.1:{port}/again")));
    let (result, _) = run(&format!("{}/docs", looping.base), &|_| true);
    assert!(
        matches!(result, Err(PriceFetchError::HttpStatus { status: 301 })),
        "{result:?}"
    );
}

#[test]
fn a_cancel_before_the_first_hop_reaches_no_server() {
    let page = serve(|_| ok("page"));
    let (result, _) = tauri::async_runtime::block_on(fetch_url(
        &format!("{}/docs", page.base),
        &|_| true,
        &|| true,
    ));
    assert_eq!(result, Err(PriceFetchError::Cancelled));
    assert_eq!(page.accepts.load(Ordering::SeqCst), 0);
}

#[test]
fn a_page_over_four_mib_is_too_large() {
    let big = "x".repeat(4 * 1024 * 1024 + 1024);
    let page = serve(move |_| ok(&big));
    let (result, _) = run(&format!("{}/docs", page.base), &|_| true);
    assert_eq!(result, Err(PriceFetchError::TooLarge));
}

#[test]
fn fetch_hands_fetch_url_the_predicate_of_its_own_vendor_page() {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/core/ai/pricefetch/fetch.rs"),
    )
    .unwrap();
    let code: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let start = code.find("pub async fn fetch(").expect("fn fetch");
    let body = &code[start..];
    let end = body.find("\n}\n").expect("end of fn fetch");
    let body: String = body[..end].split_whitespace().collect();
    assert!(
        body.contains("fetch_url(&url,&|candidate|matches_page(vendor,candidate),should_cancel,)"),
        "`fetch` must pass `matches_page(vendor, ..)` as the host check: {body}"
    );
}
