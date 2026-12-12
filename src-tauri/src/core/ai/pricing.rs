//! Bundled price table keyed by model id: the fallback of the model list and the only source of
//! the post-translation cost line. Never touches the network; a listed price that changes makes a
//! row silently wrong until edited, so every row is dated by [`PRICES_AS_OF`].
//!
//! The table is keyed by name only, so a local model answering to a listed id is priced as the
//! cloud one; accepted, do not probe `localhost` to tell them apart.

/// Ngày mọi giá dưới đây được đọc từ trang niêm yết của nhà cung cấp — xem doc-comment đầu
/// tệp. Một test đọc hằng số này (`ai_translate_contract.rs`) để một hàng giá không âm thầm
/// trở thành cũ mà không ai thấy.
pub const PRICES_AS_OF: &str = "2026-12-12";

/// Một hàng của bảng giá — giá niêm yết trên MỘT TRIỆU token, tách input/output vì hai chiều
/// hầu như luôn khác giá nhau ở mọi nhà cung cấp tương thích OpenAI.
struct PriceRow {
    model_id: &'static str,
    input_usd_per_million_tokens: f64,
    output_usd_per_million_tokens: f64,
}

/// USD per million tokens. A local id (`qwen2.5:14b`, `llama3`) is absent on purpose.
/// `gemini-3.8-flash` carries the post-promotion price so the cost line never under-reports.
const PRICE_TABLE: &[PriceRow] = &[
    PriceRow {
        model_id: "claude-sonnet-5",
        input_usd_per_million_tokens: 2.0,
        output_usd_per_million_tokens: 10.0,
    },
    PriceRow {
        model_id: "claude-sonnet-5-5",
        input_usd_per_million_tokens: 2.0,
        output_usd_per_million_tokens: 10.0,
    },
    PriceRow {
        model_id: "gpt-6.1-sol",
        input_usd_per_million_tokens: 2.0,
        output_usd_per_million_tokens: 10.0,
    },
    PriceRow {
        model_id: "gemini-3.8-flash",
        input_usd_per_million_tokens: 1.5,
        output_usd_per_million_tokens: 7.5,
    },
    PriceRow {
        model_id: "grok-4.7",
        input_usd_per_million_tokens: 2.0,
        output_usd_per_million_tokens: 6.0,
    },
    PriceRow {
        model_id: "mistral-large-latest",
        input_usd_per_million_tokens: 0.5,
        output_usd_per_million_tokens: 1.5,
    },
];

pub fn bundled_price(model_id: &str) -> Option<(f64, f64)> {
    PRICE_TABLE
        .iter()
        .find(|r| r.model_id == model_id)
        .map(|r| {
            (
                r.input_usd_per_million_tokens,
                r.output_usd_per_million_tokens,
            )
        })
}

/// `(model_id, số token vào, số token ra) -> Option<chi phí USD>` — HÀM THUẦN, không I/O nào.
/// Nhận hai số token TRẦN (không nhận `TranslateUsage` trọn vẹn — kiểu đó, khai ở
/// `ports::translation_provider`, chính là NƠI `cost_usd` do hàm này tính ra sẽ được đặt vào;
/// nhận nó làm đầu vào sẽ vòng tròn ngược). `None` khi `model_id` không có hàng trong
/// [`PRICE_TABLE`] — đây LÀ quy tắc "mô hình cục bộ" của Quyết định Ice 2026-09-22 (spec 4.11
/// §Always): absence from the table is the only signal, không có bộ dò `localhost` nào ở đây
/// hay bất kỳ đâu khác trong module này.
///
/// Không làm tròn ở đây — số `f64` trần đi ra, làm tròn/định dạng (dấu phẩy thập phân) là
/// việc của webview (spec 4.11 §Code Map: "The decimal comma is produced as a param, by a
/// pure function" ở phía `src/`, không ở đây).
pub fn estimate_cost_usd(
    model_id: &str,
    prompt_tokens: u32,
    completion_tokens: u32,
) -> Option<f64> {
    let price = bundled_price(model_id)?;
    Some(cost_usd(price, prompt_tokens, completion_tokens))
}

/// Tokens times one already-looked-up `(input, output)` price per million.
pub fn cost_usd(price: (f64, f64), prompt_tokens: u32, completion_tokens: u32) -> f64 {
    f64::from(prompt_tokens) / 1_000_000.0 * price.0
        + f64::from(completion_tokens) / 1_000_000.0 * price.1
}
