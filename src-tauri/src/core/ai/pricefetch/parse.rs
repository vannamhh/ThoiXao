//! Pure readers of the four vendor price pages (AD-75 Rule 1). Bytes in, rows out; no network.
//! A reader that finds nothing returns an empty list: the caller reports "unreadable" and never
//! shows a missing price as 0 (Rule 5).

use std::collections::BTreeMap;

use dom_query::{Document as HtmlTree, Selection};
use regex::Regex;

use super::{PriceRow, PriceVendor};

pub fn parse(vendor: PriceVendor, body: &[u8]) -> Vec<PriceRow> {
    match vendor {
        PriceVendor::Anthropic => parse_anthropic(body),
        PriceVendor::Openai => parse_openai(body),
        PriceVendor::Gemini => parse_gemini(body),
        PriceVendor::Xai => parse_xai(body),
    }
}

/// A price is a finite number above zero; anything else is "unknown".
fn positive(value: f64) -> Option<f64> {
    (value.is_finite() && value > 0.0).then_some(value)
}

fn first_usd(text: &str) -> Option<f64> {
    let after = &text[text.find('$')? + 1..];
    let digits: String = after
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    positive(digits.parse().ok()?)
}

fn push_first(rows: &mut BTreeMap<String, PriceRow>, id: String, input: f64, output: f64) {
    rows.entry(id.clone()).or_insert(PriceRow {
        model_id: id,
        input_usd_per_million: input,
        output_usd_per_million: output,
    });
}

fn into_rows(rows: BTreeMap<String, PriceRow>) -> Vec<PriceRow> {
    rows.into_values().collect()
}

fn is_private_use(c: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&c)
}

fn anthropic_id(name: &str) -> Option<String> {
    let clean: String = name.chars().filter(|c| !is_private_use(*c)).collect();
    let mut parts = clean.split_whitespace();
    if parts.next()? != "Claude" {
        return None;
    }
    let family = parts.next()?;
    let version = parts.next()?;
    if parts.next().is_some()
        || !family.chars().all(|c| c.is_ascii_alphabetic())
        || !version.chars().all(|c| c.is_ascii_digit() || c == '.')
        || !version.starts_with(|c: char| c.is_ascii_digit())
    {
        return None;
    }
    Some(format!(
        "claude-{}-{}",
        family.to_ascii_lowercase(),
        version.replace('.', "-")
    ))
}

/// First table whose header says "Base tokens"; a row is a model when its first cell reads
/// "Claude <Family> <version>". A tier continuation row has no name and is skipped, so the base
/// tier price wins.
pub fn parse_anthropic(body: &[u8]) -> Vec<PriceRow> {
    let doc = HtmlTree::from(String::from_utf8_lossy(body).into_owned());
    let mut rows = BTreeMap::new();
    for table in doc.select("table").nodes() {
        let table = Selection::from(*table);
        if !table.text().contains("Base tokens") {
            continue;
        }
        for tr in table.select("tr").nodes() {
            let tr = Selection::from(*tr);
            let cells = tr.select("td");
            let cells = cells.nodes();
            if cells.len() < 3 {
                continue;
            }
            let name_cell = Selection::from(cells[0]);
            let anchor = name_cell.select("a");
            let name = if anchor.length() > 0 {
                anchor.text().to_string()
            } else {
                name_cell.text().to_string()
            };
            let Some(id) = anthropic_id(name.trim()) else {
                continue;
            };
            let input = first_usd(&Selection::from(cells[1]).text());
            let output = first_usd(&Selection::from(cells[2]).text());
            if let (Some(input), Some(output)) = (input, output) {
                push_first(&mut rows, id, input, output);
            }
        }
        break;
    }
    into_rows(rows)
}

fn astro_string(value: &serde_json::Value) -> Option<&str> {
    let inner = value.as_array()?.get(1)?;
    inner
        .as_str()
        .or_else(|| inner.get("label")?.as_array()?.get(1)?.as_str())
}

fn astro_number(value: &serde_json::Value) -> Option<f64> {
    positive(value.as_array()?.get(1)?.as_f64()?)
}

/// The `standard` tier island of the text-token table. Columns after the name are input, cached
/// input, an optional cache write, then output.
pub fn parse_openai(body: &[u8]) -> Vec<PriceRow> {
    let doc = HtmlTree::from(String::from_utf8_lossy(body).into_owned());
    let mut rows = BTreeMap::new();
    for island in doc.select("astro-island").nodes() {
        let island = Selection::from(*island);
        if island.attr("component-export").as_deref() != Some("TextTokenPricingTables") {
            continue;
        }
        let Some(props) = island.attr("props") else {
            continue;
        };
        let Ok(props) = serde_json::from_str::<serde_json::Value>(&props) else {
            continue;
        };
        if props.get("tier").and_then(astro_string) != Some("standard") {
            continue;
        }
        let Some(list) = props
            .get("rows")
            .and_then(|r| r.as_array())
            .and_then(|r| r.get(1))
            .and_then(|r| r.as_array())
        else {
            continue;
        };
        for row in list {
            let Some(cells) = row
                .as_array()
                .and_then(|r| r.get(1))
                .and_then(|c| c.as_array())
            else {
                continue;
            };
            if cells.len() < 3 {
                continue;
            }
            let Some(name) = astro_string(&cells[0]).and_then(|n| n.split_whitespace().next())
            else {
                continue;
            };
            if let (Some(input), Some(output)) = (
                astro_number(&cells[1]),
                astro_number(&cells[cells.len() - 1]),
            ) {
                push_first(&mut rows, name.to_owned(), input, output);
            }
        }
        break;
    }
    into_rows(rows)
}

fn unescape_entities(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// The page embeds its Markdoc source: one `## <Title>` section per model, ids in
/// `*[`id`](/docs/models/…)*`, and a Standard tab whose Input/Output rows carry
/// `Feature | Free Tier | Paid Tier`. The first dollar amount of the paid column is the price.
pub fn parse_gemini(body: &[u8]) -> Vec<PriceRow> {
    let text = unescape_entities(&String::from_utf8_lossy(body));
    let id_re = Regex::new(r"\*\[`([^`\s]+)`\]\(/docs/models/").expect("static regex");
    let tab_re =
        Regex::new(r#"(?s)\{% tab title="Standard" %\}(.*?)\{% /tab %\}"#).expect("static regex");
    let input_re =
        Regex::new(r"\* Input price[^\n]*\n\s*\* [^\n]*\n\s*\* ([^\n]*)").expect("static regex");
    let output_re =
        Regex::new(r"\* Output price[^\n]*\n\s*\* [^\n]*\n\s*\* ([^\n]*)").expect("static regex");
    let mut rows = BTreeMap::new();
    for section in text.split("\n## ").skip(1) {
        let Some(tab) = tab_re
            .captures(section)
            .map(|c| c.get(1).map_or("", |m| m.as_str()))
        else {
            continue;
        };
        let head = section.split("{% tabs %}").next().unwrap_or("");
        let price = |re: &Regex| {
            re.captures(tab)
                .and_then(|c| c.get(1))
                .and_then(|m| first_usd(m.as_str()))
        };
        let (Some(input), Some(output)) = (price(&input_re), price(&output_re)) else {
            continue;
        };
        for id in id_re.captures_iter(head).filter_map(|c| c.get(1)) {
            push_first(&mut rows, id.as_str().to_owned(), input, output);
        }
    }
    into_rows(rows)
}

/// Model objects in the page payload carry prices in units of $0.0001 per million tokens.
pub fn parse_xai(body: &[u8]) -> Vec<PriceRow> {
    const UNITS_PER_USD: f64 = 10_000.0;
    let text = String::from_utf8_lossy(body);
    let re = Regex::new(
        r#""name":"([^"]+)"[^{}]*?"promptTextTokenPrice":"(\d+)"[^{}]*?"completionTextTokenPrice":"(\d+)""#,
    )
    .expect("static regex");
    let mut rows = BTreeMap::new();
    for caps in re.captures_iter(&text) {
        let unit = |i: usize| {
            caps.get(i)
                .and_then(|m| m.as_str().parse::<f64>().ok())
                .and_then(|v| positive(v / UNITS_PER_USD))
        };
        if let (Some(input), Some(output)) = (unit(2), unit(3)) {
            push_first(&mut rows, caps[1].to_owned(), input, output);
        }
    }
    into_rows(rows)
}
