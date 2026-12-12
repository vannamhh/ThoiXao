//! Cài đặt DUY NHẤT của [`crate::ports::TranslationProvider`] hôm nay — một client streaming
//! tương thích OpenAI (chat-completions, `stream: true`). Spec 4.8, Phase 2, Task 1.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 CLIENT ASYNC, KHÔNG BLOCKING — đo trên nguồn đã ghim, không suy đoán
//! ─────────────────────────────────────────────────────────────────────────────
//! `read_timeout` (khoảng CÁCH giữa hai lần đọc, không phải trần TOÀN BỘ request) chỉ tồn tại
//! trên `reqwest::ClientBuilder` ở `async_impl/client.rs:1456` — **0** lần xuất hiện trong
//! `src/blocking/client.rs` của cùng crate (`reqwest-0.13.4`, đọc trong nguồn đã tải,
//! `~/.cargo/registry/src/…`). Một client blocking chỉ chặn được TOÀN BỘ request, nên một trần
//! đủ ngắn để bắt một kết nối treo cũng giết một lượt sinh dài mà lành, còn một trần đủ dài để
//! cho lượt sinh dài đi qua thì không phân biệt được một lượt treo với một lượt đang chạy —
//! xem thêm §Design Notes spec 4.8. KHÔNG sao chép hồ bơi client/`REQUEST_TIMEOUT`/vòng lặp
//! chuyển hướng/allowlist của `core/webimport/fetcher.rs` — AD-41 là luật của web-import, và
//! endpoint AI là một host người dùng tự gõ vào, không phải một URL bóc từ trang lạ.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 KHÔNG CRATE MỚI, KHÔNG FEATURE MỚI
//! ─────────────────────────────────────────────────────────────────────────────
//! `Cargo.toml` ghim `reqwest = { version = "=0.13.4", features = ["blocking"] }` — feature đó
//! CỘNG THÊM vào bộ mặc định (`default-tls`, `charset`, `http2`, `system-proxy`), không thay
//! thế; `reqwest::Client` (async) đã sẵn sàng dùng mà không cần khai thêm gì. Streaming ở đây
//! đọc từng khối qua [`reqwest::Response::chunk`] (`async_impl/response.rs:310`), hàm này
//! KHÔNG nằm sau feature `stream` — chỉ `bytes_stream()` (`:351`) mới cần feature đó, và spine
//! CAP-4 vẫn để mọi crate SSE (`reqwest-sse`, `sseer`) ở trạng thái chưa rà NFR15. Thân JSON
//! dựng bằng `serde_json::to_string` (crate đã có sẵn) rồi đặt thẳng làm `body()` — không cần
//! bật feature `json` của `reqwest` (feature đó chỉ thêm một hàm tiện `.json()`, không phải
//! điều kiện để gửi được JSON).
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 KHUNG SSE ĐƯỢC TÁCH BỞI MỘT HÀM THUẦN TRÊN BỘ ĐỆM BYTE
//! ─────────────────────────────────────────────────────────────────────────────
//! [`split_sse_frames`] nhận trọn bộ đệm đã tích luỹ (phần còn lại của lượt gọi trước, cộng
//! khối byte mới nhất) và trả về CẢ danh sách sự kiện đã tách được LẪN phần dư CHƯA đủ một sự
//! kiện — không `Store`, không `reqwest`, không đồng hồ. Đây là điều kiện để ma trận I/O của
//! spec 4.8 (một khung chia làm hai khối mạng, một khung tới trong hai lượt đọc, một luồng
//! ĐÓNG mà không có `[DONE]`) kiểm được bằng test thuần, không cần mở cổng nghe cục bộ nào —
//! AD-45 cấm cổng nghe trong bộ test, và một nhị phân test tự mở cổng đã gây đỏ giả trên máy
//! này hai lần (root `AGENTS.md`).
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! ⚠️ MỖI LƯỢT GỌI DỰNG MỘT `reqwest::Client` RIÊNG, KHÔNG MỘT HỒ BƠI DÙNG CHUNG
//! ─────────────────────────────────────────────────────────────────────────────
//! Khác `core/webimport/fetcher.rs::shared_client` (nhiều host đổi liên tục, tần suất cao), một
//! lượt dịch là MỘT hành động người dùng chủ động bấm — chi phí bắt tay TLS thêm một lần không
//! phải nút thắt khi chính lượt đó đã trả token qua độ trễ mạng của nhà cung cấp, và giữ một
//! client dùng chung đòi thêm khoá/`OnceLock` cho một lợi ích chưa đo được (root `AGENTS.md`:
//! đo trước khi tối ưu). Batch dịch (Story 4.9) tự quyết lại nếu số đo thật đòi hồ bơi.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! Vì SAO `Error` KHÔNG MANG `TranslateRequest`/khoá API
//! ─────────────────────────────────────────────────────────────────────────────
//! Không biến thể nào dưới đây giữ `request.api_key` hay chính `TranslateRequest` — mọi chẩn
//! đoán chỉ mang mã trạng thái HTTP hoặc một chuỗi từ `reqwest`/`serde_json` (chẩn đoán KHÔNG
//! DẤU, cùng khuôn `PromptSetError`, `src-tauri/AGENTS.md`). Vì vậy kiểu này `derive(Debug)`
//! an toàn — luật cấm `derive(Debug)` chỉ nhắm `ApiKeySecret`/`TranslateRequest`/bất cứ gì BỌC
//! khoá đã lộ, không nhắm kiểu lỗi của module này.

use crate::ports::translation_provider::{
    ConnectionCheck, ConnectionCheckOutcome, ConnectionCheckRequest, ListedModel, ModelListOutcome,
    ModelListRequest, ModelListing, TranslateOutcome, TranslateRequest, TranslateUsage,
    TranslationProvider,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Khoảng cách CHO PHÉP giữa hai lần đọc liên tiếp từ thân phản hồi — không phải trần toàn bộ
/// request (xem doc-comment đầu tệp). Số ban đầu, chưa có một lượt đo thật trên một nhà cung
/// cấp thật nào (Phase 2 không có chỗ gọi sản phẩm) — Phase 2/3 (chỗ gọi thật, `commands::aitranslate`)
/// hoặc một lượt đo sau khi có người dùng thật là nơi đúng để xét lại con số này.
const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// Trần cho bộ đệm tích luỹ CHƯA-ĐỦ-một-sự-kiện của [`split_sse_frames`] — cùng khuôn
/// `core::webimport::fetcher::MAX_RESPONSE_BYTES`, ở quy mô NHỎ hơn nhiều vì đây chỉ là MỘT
/// khung SSE còn dang dở (payload JSON một delta, thường dưới 1 KB), không phải thân trang.
///
/// 🔵 **THÊM (review) —** không có trần, một endpoint sai hình hoặc ác ý không bao giờ gửi dấu
/// phân cách `\n\n`/`\r\n\r\n` khiến `buf` phình VÔ HẠN (`translate()` vẫn `.chunk().await` đều
/// đặn, mỗi khối lại `extend_from_slice` thêm vào cùng một `Vec` không giới hạn). Số ban đầu,
/// chưa có một lượt đo thật — xét lại cùng lúc với [`READ_TIMEOUT`] khi có người dùng thật.
const MAX_SSE_BUFFER_BYTES: usize = 1024 * 1024;

/// Cài đặt [`TranslationProvider`] cho một provider tương thích chat-completions của OpenAI.
/// Không giữ trạng thái nào giữa các lượt gọi (xem doc-comment đầu tệp — không hồ bơi client).
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenAiChatClient;

impl OpenAiChatClient {
    pub fn new() -> Self {
        Self
    }
}

/// Mọi cách [`OpenAiChatClient::translate`] có thể thất bại — KHÔNG mang `TranslateRequest`
/// lẫn khoá API (xem doc-comment đầu tệp). Cấu trúc đủ để tầng lệnh (Phase 2 của story này,
/// `commands::aitranslate`, NGOÀI phạm vi Phase 2 hiện tại) đóng gói thành `IpcError` (AD-21)
/// mà không cần biết chi tiết bên trong.
#[derive(Clone, PartialEq, Eq)]
pub enum OpenAiClientError {
    /// Dựng `reqwest::Client` thất bại (backend TLS thiếu, …) — chưa từng đo được trên máy
    /// nào, nhưng `Result` không được bỏ qua.
    ClientBuildFailed { detail: String },
    /// Gửi request thất bại TRƯỚC khi có phản hồi — DNS, từ chối kết nối, hoặc `read_timeout`
    /// hết hạn giữa hai khung (`reqwest::Error::is_timeout()`/`is_connect()` đều rơi vào đây,
    /// chẩn đoán giữ nguyên từ `reqwest`).
    RequestFailed { detail: String },
    /// Khoá API đã lưu không vào được giá trị header HTTP (`HeaderValue::from_str` thất bại) —
    /// TÁCH RIÊNG khỏi [`RequestFailed`] (Story 4.10, Quyết định 2): một khoá không hợp lệ theo
    /// hình dạng header thất bại GIỐNG HỆT mỗi lần thử lại, không phải một sự cố mạng tạm thời.
    ApiKeyHeaderInvalid { detail: String },
    /// Máy chủ trả một mã KHÔNG phải 2xx — I/O Matrix spec 4.8 "Provider returns a non-2xx".
    /// `provider_message` đã qua [`redact_api_key`] (AD-59 Rule 3); không bao giờ vào `Display`/`Debug`.
    NonSuccessStatus {
        status: u16,
        provider_message: Option<String>,
    },
    /// Đọc thân phản hồi lỗi GIỮA CHỪNG, sau khi đã nhận 2xx.
    ReadFailed { detail: String },
    /// Kết nối ĐÓNG lại trước khi thấy khung kết thúc `[DONE]` — I/O Matrix spec 4.8 "Stream
    /// ends without `[DONE]`". KHÔNG tự động thử lại (AD-22) — trả `Err`, chỗ gọi tự quyết.
    StreamEndedWithoutDone,
    /// Một khung `data:` không phải JSON hợp lệ, hoặc thiếu đúng hình dạng chunk
    /// chat-completions — không `unwrap`/`expect` trên dữ liệu từ mạng (`panic = "abort"`,
    /// `src-tauri/AGENTS.md`).
    MalformedEvent { detail: String },
    /// Bộ đệm tích luỹ SSE vượt [`MAX_SSE_BUFFER_BYTES`] mà vẫn chưa thấy dấu phân cách sự
    /// kiện nào — một endpoint sai hình/ác ý, không phải một lượt sinh dài lành mạnh (nội dung
    /// SINH ra nằm trong `data:` của TỪNG sự kiện đã tách xong, không nằm trong phần dư CHƯA
    /// tách được).
    BufferOverflow { size: usize },
    /// Luồng kết thúc sạch (`[DONE]`) mà không có chữ nào ngoài khoảng trắng. `finish_reason`
    /// là giá trị nhà cung cấp gửi, nguyên văn.
    EmptyReply { finish_reason: Option<String> },
}

impl std::fmt::Display for OpenAiClientError {
    /// KHÔNG DẤU (NFR16) — chẩn đoán cho log, không phải văn bản hiển thị.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenAiClientError::ClientBuildFailed { detail } => {
                write!(f, "ai_client[client_build_failed] detail={detail}")
            }
            OpenAiClientError::RequestFailed { detail } => {
                write!(f, "ai_client[request_failed] detail={detail}")
            }
            OpenAiClientError::ApiKeyHeaderInvalid { detail } => {
                write!(f, "ai_client[api_key_header_invalid] detail={detail}")
            }
            OpenAiClientError::NonSuccessStatus { status, .. } => {
                write!(f, "ai_client[non_success_status] status={status}")
            }
            OpenAiClientError::ReadFailed { detail } => {
                write!(f, "ai_client[read_failed] detail={detail}")
            }
            OpenAiClientError::StreamEndedWithoutDone => {
                write!(f, "ai_client[stream_ended_without_done]")
            }
            OpenAiClientError::MalformedEvent { detail } => {
                write!(f, "ai_client[malformed_event] detail={detail}")
            }
            OpenAiClientError::BufferOverflow { size } => {
                write!(f, "ai_client[buffer_overflow] size={size}")
            }
            OpenAiClientError::EmptyReply { finish_reason } => {
                write!(f, "ai_client[empty_reply] finish_reason={finish_reason:?}")
            }
        }
    }
}

impl std::fmt::Debug for OpenAiClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenAiClientError::ClientBuildFailed { detail } => f
                .debug_struct("ClientBuildFailed")
                .field("detail", detail)
                .finish(),
            OpenAiClientError::RequestFailed { detail } => f
                .debug_struct("RequestFailed")
                .field("detail", detail)
                .finish(),
            OpenAiClientError::ApiKeyHeaderInvalid { detail } => f
                .debug_struct("ApiKeyHeaderInvalid")
                .field("detail", detail)
                .finish(),
            OpenAiClientError::NonSuccessStatus { status, .. } => f
                .debug_struct("NonSuccessStatus")
                .field("status", status)
                .finish_non_exhaustive(),
            OpenAiClientError::ReadFailed { detail } => f
                .debug_struct("ReadFailed")
                .field("detail", detail)
                .finish(),
            OpenAiClientError::StreamEndedWithoutDone => f.write_str("StreamEndedWithoutDone"),
            OpenAiClientError::MalformedEvent { detail } => f
                .debug_struct("MalformedEvent")
                .field("detail", detail)
                .finish(),
            OpenAiClientError::BufferOverflow { size } => f
                .debug_struct("BufferOverflow")
                .field("size", size)
                .finish(),
            OpenAiClientError::EmptyReply { finish_reason } => f
                .debug_struct("EmptyReply")
                .field("finish_reason", finish_reason)
                .finish(),
        }
    }
}

impl std::error::Error for OpenAiClientError {}

const MAX_ERROR_BODY_BYTES: usize = 16 * 1024;
const MAX_PROVIDER_MESSAGE_CHARS: usize = 300;
const KEY_FRAGMENT_CHARS: usize = 12;

/// Replaces every full occurrence of `api_key` with `***`; `None` when a run of
/// [`KEY_FRAGMENT_CHARS`] or more characters of the key still remains. An empty key redacts nothing.
pub fn redact_api_key(text: &str, api_key: &str) -> Option<String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Some(text.to_owned());
    }
    let redacted = text.replace(key, "***");
    let chars: Vec<char> = key.chars().collect();
    if chars.len() >= KEY_FRAGMENT_CHARS {
        for window in chars.windows(KEY_FRAGMENT_CHARS) {
            let fragment: String = window.iter().collect();
            if redacted.contains(&fragment) {
                return None;
            }
        }
    } else if redacted.contains(key) {
        return None;
    }
    Some(redacted)
}

/// Reads `error.message` from the three accepted error shapes: `{"error":{"message":..}}`, the
/// same wrapped in a one-element array, and `{"error":".."}`. Anything else yields `None`.
pub fn extract_provider_message(body: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let object = match &value {
        serde_json::Value::Array(items) if items.len() == 1 => &items[0],
        other => other,
    };
    let error = object.get("error")?;
    let raw = match error {
        serde_json::Value::String(text) => text.as_str(),
        serde_json::Value::Object(map) => map.get("message")?.as_str()?,
        _ => return None,
    };
    let cleaned: String = raw
        .chars()
        .filter_map(|c| {
            if c.is_whitespace() {
                Some(' ')
            } else if c.is_control() {
                None
            } else {
                Some(c)
            }
        })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = collapsed.chars().take(MAX_PROVIDER_MESSAGE_CHARS).collect();
    if cut.is_empty() { None } else { Some(cut) }
}

async fn read_provider_message(response: &mut reqwest::Response, api_key: &str) -> Option<String> {
    let mut body: Vec<u8> = Vec::new();
    loop {
        let chunk = response.chunk().await.ok()?;
        let Some(bytes) = chunk else { break };
        body.extend_from_slice(&bytes);
        if body.len() > MAX_ERROR_BODY_BYTES {
            return None;
        }
    }
    redact_api_key(&extract_provider_message(&body)?, api_key)
}

/// Thân JSON gửi đi — MỘT tin nhắn `user` mang `request.prompt` NGUYÊN VĂN (AD-14, §Always
/// spec 4.8: *"never a second assembly, never a concatenation at the call site"*). `content`
/// đi qua `serde_json` để mã hoá JSON (thoát dấu ngoặc kép/`\n`/…) — đây KHÔNG phải một lượt
/// lắp lại prompt, chỉ là bước mã hoá bắt buộc để đặt một chuỗi bất kỳ vào một thân JSON hợp
/// lệ; giá trị `content` vẫn đúng CHÍNH XÁC `request.prompt`, từng byte.
/// `pub` (không `pub(crate)`) và không mang trường `pub` nào -- chỉ để KIỂU này (không phải
/// nội dung của nó) đi qua được chữ ký của [`build_request_body`], hàm `pub` mà
/// `tests/ai_translate_contract.rs` gọi để đối chứng Quyết định 6 (`skip_serializing_if` bỏ
/// hẳn `temperature`/`max_tokens` khỏi JSON khi `None`) mà KHÔNG cần một lượt gọi mạng thật
/// (AD-45 cấm một cổng nghe trong bộ test) -- serde tự sinh `impl Serialize` với đầy đủ quyền
/// đọc trường riêng tư ngay trong module này, nên các trường không cần `pub` để
/// `serde_json::to_string(&body)` chạy được từ một crate khác.
#[derive(Serialize)]
pub struct ChatCompletionsRequestBody<'a> {
    model: &'a str,
    /// Quyet dinh 6 spec 4.8 -- bo HAN truong nay khoi JSON khi nguoi dung chua dat, thay vi
    /// gui mot so thay ho. Endpoint tuong thich OpenAI coi ca hai la tuy chon.
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    stream: bool,
    /// Story 4.11 -- LUÔN có mặt, LUÔN `include_usage: true`. Đây là cách DUY NHẤT provider
    /// biết phải gửi một khung `usage` trước `[DONE]` (doc-comment đầu tệp, §Design Notes spec
    /// 4.11: "the residual risk is named: an OpenAI-compatible endpoint that rejects unknown
    /// request fields would fail the call outright ... most such servers ignore unknown
    /// fields"). Không bọc `Option`/`skip_serializing_if` như hai trường trên -- đây không phải
    /// một lựa chọn của người dùng, nó là một phần CỐ ĐỊNH của mọi request từ client này.
    stream_options: StreamOptions,
    messages: Vec<ChatMessage<'a>>,
}

/// `{ "include_usage": true }` -- thân JSON tối thiểu để yêu cầu một khung `usage` cuối cùng
/// (spec chat-completions tương thích OpenAI). HẰNG SỐ CHỨC NĂNG duy nhất trong request body:
/// không trường nào khác trong kiểu này, vì client chỉ cần DÙNG một hành vi, không cần BẬT/TẮT
/// nó theo cấu hình.
#[derive(Serialize)]
struct StreamOptions {
    include_usage: bool,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

/// Dựng thân JSON -- tách THUẦN khỏi [`OpenAiChatClient::translate`] (bản thân hàm đó không
/// đổi hành vi, chỉ gọi qua hàm này) đúng lý do doc-comment [`ChatCompletionsRequestBody`] nêu:
/// đây là seam DUY NHẤT để một test đối chứng `skip_serializing_if` mà không cần mở cổng nghe
/// nào. `request.prompt` đi NGUYÊN VĂN vào `content` -- không lắp lại, không nối thêm (AD-14).
pub fn build_request_body<'a>(request: &TranslateRequest<'a>) -> ChatCompletionsRequestBody<'a> {
    let mut messages = Vec::with_capacity(2);
    if let Some(system) = request.system.filter(|s| !s.trim().is_empty()) {
        messages.push(ChatMessage {
            role: "system",
            content: system,
        });
    }
    messages.push(ChatMessage {
        role: "user",
        content: request.prompt,
    });
    ChatCompletionsRequestBody {
        model: request.model,
        temperature: request.temperature,
        max_tokens: request.max_tokens,
        stream: true,
        stream_options: StreamOptions {
            include_usage: true,
        },
        messages,
    }
}

/// Hình dạng TỐI THIỂU của một chunk chat-completions cần đọc — `choices[0].delta.content`
/// cộng `usage` (Story 4.11, đọc được nhờ `stream_options.include_usage`). Mọi trường khác
/// nhà cung cấp gửi thêm (`id`, …) bị `serde` bỏ qua mặc định.
///
/// 🔴 **SỬA (Story 4.11)** — khung `usage` cuối cùng mang `choices: []` (mảng RỖNG, không
/// vắng mặt trường): trước bản sửa này, `parse_chunk_content` chỉ đọc `choices`, không đọc
/// `usage`, nên khung này rơi thẳng vào `SseEventOutcome::Ignore` một cách IM LẶNG (doc-comment
/// đầu tệp §"Code Map"). `usage: Option<ChunkUsage>` đọc ĐƯỢC field đó trước khi `choices`
/// từng được xét tới.
#[derive(Deserialize)]
struct ChatCompletionsChunk {
    #[serde(default)]
    choices: Vec<ChunkChoice>,
    #[serde(default)]
    usage: Option<ChunkUsage>,
}

#[derive(Deserialize, Default)]
struct ChunkChoice {
    #[serde(default)]
    delta: ChunkDelta,
    #[serde(default)]
    finish_reason: Option<String>,
}

#[derive(Deserialize, Default)]
struct ChunkDelta {
    #[serde(default)]
    content: Option<String>,
}

/// Số liệu sử dụng THÔ đọc trực tiếp từ payload JSON `usage` của provider — CHƯA gắn
/// `cost_usd` (đòi `model_id`, thứ hàm THUẦN `interpret_sse_event` không biết và không nên
/// biết — nó chỉ đọc MỘT sự kiện). `OpenAiChatClient::translate` gắn giá qua
/// `core::ai::pricing::estimate_cost_usd` ngay khi khung `Done` tới, dùng `request.model` nó
/// đã có sẵn trong tay — xem [`SseChunk`].
///
/// 🔴 **SỬA (rà soát coordinator, Story 4.11)** — ba trường đổi từ `u32` sang `Option<u32>`.
/// Bản trước dùng `u32` với `#[serde(default)]`: một trường VẮNG MẶT trong JSON (không phải
/// nhà cung cấp nào cũng gửi đủ cả ba) đọc thành `0`, và `0` đó không phân biệt được với một
/// số `0` THẬT. Hậu quả đo được hai lớp: một khung `{"usage":{}}` (không trường nào) đọc thành
/// `ChunkUsage { 0, 0, 0 }` — một usage "có" nhưng mọi con số đều `0`, đúng thứ frozen §Always
/// cấm thẳng ("never `0`"); và một khung THIẾU một phần (`{"total_tokens":412}`, hai trường kia
/// vắng mặt) làm `total_tokens` đúng nhưng khiến `cost_usd` tính ra từ HAI SỐ 0 GIẢ (không phải
/// nhà cung cấp thật sự báo `prompt_tokens: 0`) — một chi phí BỊA đứng cạnh một số token THẬT.
/// `Option<u32>` giữ đúng ba trạng thái JSON thật sự có: vắng mặt (`None`), có và bằng `0`
/// (`Some(0)`, một provider thật CÓ THỂ báo đúng vậy cho một câu rỗng), có và khác `0`.
/// [`ChunkUsage::has_any_token_count`] là vị từ THUẦN phân biệt "hoàn toàn không báo gì"
/// (mọi trường `None`) khỏi "có báo, dù một phần" — dùng ở [`interpret_sse_event`].
///
/// `pub` (không chỉ `pub(crate)`) vì `tests/ai_translate_contract.rs` (crate KHÁC) đối chứng
/// trực tiếp [`interpret_sse_event`] trên một khung usage dựng tay (đúng khuôn mọi hàm thuần
/// khác của tệp này).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Default)]
pub struct ChunkUsage {
    #[serde(default)]
    pub prompt_tokens: Option<u32>,
    #[serde(default)]
    pub completion_tokens: Option<u32>,
    #[serde(default)]
    pub total_tokens: Option<u32>,
}

impl ChunkUsage {
    /// `false` ⇔ CẢ BA trường đều `None` — đối tượng `usage` có mặt trong JSON (`{"usage":{}}`
    /// hoặc tương đương) nhưng không báo được lấy một số token nào. [`interpret_sse_event`]
    /// đọc `false` ở đây như "không có khung usage nào tới", không như một `Usage` mang toàn
    /// số `0`.
    fn has_any_token_count(&self) -> bool {
        self.prompt_tokens.is_some()
            || self.completion_tokens.is_some()
            || self.total_tokens.is_some()
    }

    /// Đúc [`TranslateUsage`] từ số liệu THÔ này — gọi ở `OpenAiChatClient::translate` khi
    /// khung `Done` tới, `model_id` là `request.model` nó đã có sẵn.
    ///
    /// `total_tokens` ưu tiên giá trị provider THẬT SỰ báo; chỉ rơi về tổng hai chiều đã biết
    /// khi provider báo `prompt_tokens`/`completion_tokens` mà KHÔNG báo `total_tokens` (một
    /// hình dạng hợp lệ khác của cùng API).
    ///
    /// 🔴 `cost_usd` CHỈ được tính khi CẢ HAI `prompt_tokens` LẪN `completion_tokens` đều
    /// `Some` — công thức giá (`core::ai::pricing::estimate_cost_usd`) nhân RIÊNG từng chiều
    /// vào/ra; một trong hai vắng mặt nghĩa là không có đủ dữ liệu thật cho phép nhân đó, và
    /// dùng `0` thay cho phần vắng mặt sẽ đúc một chi phí BỊA đứng cạnh một số token THẬT —
    /// đúng khuyết tật rà soát coordinator nêu tên: một khung `{"total_tokens":412}` (thiếu
    /// hai trường kia) trước bản sửa này cho ra `~0,0000 USD` giả, không phải `cost_usd: None`.
    pub fn into_translate_usage(self, model_id: &str) -> TranslateUsage {
        let total_tokens = self.total_tokens.unwrap_or_else(|| {
            self.prompt_tokens.unwrap_or(0) + self.completion_tokens.unwrap_or(0)
        });
        let cost_usd = match (self.prompt_tokens, self.completion_tokens) {
            (Some(p), Some(c)) => crate::core::ai::pricing::estimate_cost_usd(model_id, p, c),
            _ => None,
        };
        TranslateUsage {
            prompt_tokens: self.prompt_tokens.unwrap_or(0),
            completion_tokens: self.completion_tokens.unwrap_or(0),
            total_tokens,
            cost_usd,
        }
    }
}

impl TranslationProvider for OpenAiChatClient {
    type Error = OpenAiClientError;

    fn is_empty_reply(err: &Self::Error) -> bool {
        matches!(err, OpenAiClientError::EmptyReply { .. })
    }

    async fn translate(
        &self,
        request: TranslateRequest<'_>,
        on_token: &mut dyn FnMut(&str),
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<TranslateOutcome, Self::Error> {
        let client = reqwest::Client::builder()
            .read_timeout(READ_TIMEOUT)
            .build()
            .map_err(|e| OpenAiClientError::ClientBuildFailed {
                detail: e.to_string(),
            })?;

        let body = build_request_body(&request);
        // `serde_json::to_string` trên một kiểu dựng tay, đủ trường hợp lệ -- khong that bai
        // tren du lieu that; giu Result thay vi unwrap dung dung `AGENTS.md` (khong panic tren
        // duong nong), khong phai vi mong doi mot loi that.
        let body_json =
            serde_json::to_string(&body).map_err(|e| OpenAiClientError::RequestFailed {
                detail: e.to_string(),
            })?;

        // 🔴 **SUA 2026-09-21 (Story 4.8, Phase 2) -- `HeaderValue::set_sensitive(true)`, khong
        // con mot chuoi `format!` tran.** Mot `HeaderValue` KHONG danh dau nhay cam in nguyen
        // van gia tri cua no khi bi debug-print (vd. mot `{:?}` tren `RequestBuilder`/`Request`
        // trong mot lan go loi trong tuong lai) -- danh dau `sensitive` la dieu kien CAU TRUC
        // khien dieu do KHONG the xay ra, thay vi mot loi hua rang khong ai tung debug-print
        // request nay (§Always spec 4.8: "The API key never crosses IPC, never enters a log
        // line, an error message, an `IpcError` param, or a `Debug` output").
        // 🔵 SỬA 2026-09-22 (Story 4.10, Phase 1) -- biến thể riêng `ApiKeyHeaderInvalid`, không
        // còn dùng chung `RequestFailed`: thất bại ở đây là hình dạng khoá đã lưu, không phải
        // một sự cố mạng tạm thời -- xem doc-comment `OpenAiClientError::ApiKeyHeaderInvalid`.
        let mut call = client.post(chat_completions_url(request.endpoint));
        if !request.api_key.is_empty() {
            let mut auth_value =
                reqwest::header::HeaderValue::from_str(&format!("Bearer {}", request.api_key))
                    .map_err(|e| OpenAiClientError::ApiKeyHeaderInvalid {
                        detail: e.to_string(),
                    })?;
            auth_value.set_sensitive(true);
            call = call.header(reqwest::header::AUTHORIZATION, auth_value);
        }

        let mut response = call
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .body(body_json)
            .send()
            .await
            .map_err(|e| OpenAiClientError::RequestFailed {
                detail: e.to_string(),
            })?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let provider_message = read_provider_message(&mut response, request.api_key).await;
            return Err(OpenAiClientError::NonSuccessStatus {
                status,
                provider_message,
            });
        }

        let mut buf: Vec<u8> = Vec::new();
        // Story 4.11 -- so lieu THO cua khung `usage` GAN NHAT tung thay, neu co. `None` cho
        // toi khi (neu) mot khung usage that su toi -- day la trang thai "nha cung cap chua
        // tung gui usage" ma I/O Matrix spec 4.11 doi phan biet voi mot `0` gia.
        let mut last_usage: Option<ChunkUsage> = None;
        let mut last_finish_reason: Option<String> = None;
        let mut has_text = false;
        loop {
            // `should_cancel` duoc hoi GIUA moi khung nhan duoc -- ca truoc khi doc khung ke
            // tiep tu mang (o day) LAN truoc khi phat tung su kien da tach duoc trong khung do
            // (vong lap ben duoi) -- xem doc-comment `TranslationProvider::translate`.
            if should_cancel() {
                return Ok(TranslateOutcome::Cancelled);
            }

            let chunk = response
                .chunk()
                .await
                .map_err(|e| OpenAiClientError::ReadFailed {
                    detail: e.to_string(),
                })?;

            let Some(bytes) = chunk else {
                // Ket noi dong lai -- khong `[DONE]` nao tung thay (neu da thay, vong lap da
                // return o nhanh ben duoi TRUOC khi toi day). I/O Matrix spec 4.8 "Stream ends
                // without [DONE]".
                return Err(OpenAiClientError::StreamEndedWithoutDone);
            };

            buf.extend_from_slice(&bytes);
            let (events, remaining) = split_sse_frames(&buf);
            buf = remaining;
            enforce_sse_buffer_cap(&buf)?;

            for event in events {
                if should_cancel() {
                    return Ok(TranslateOutcome::Cancelled);
                }
                match interpret_sse_event(&event)? {
                    SseEventOutcome::Done => {
                        if !has_text {
                            return Err(OpenAiClientError::EmptyReply {
                                finish_reason: last_finish_reason,
                            });
                        }
                        let usage = last_usage.map(|u| u.into_translate_usage(request.model));
                        return Ok(TranslateOutcome::Done {
                            usage,
                            finish_reason: last_finish_reason,
                        });
                    }
                    SseEventOutcome::Chunk(frame) => {
                        if let Some(text) = &frame.text {
                            on_token(text);
                            if !text.trim().is_empty() {
                                has_text = true;
                            }
                        }
                        if let Some(usage) = frame.usage {
                            last_usage = Some(usage);
                        }
                        if let Some(reason) = frame.finish_reason {
                            last_finish_reason = Some(reason);
                        }
                    }
                    SseEventOutcome::Ignore => {}
                }
            }
        }
    }
}

const CONNECTION_CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_MODEL_LIST_BYTES: usize = 4 * 1024 * 1024;

const CHAT_COMPLETIONS_SUFFIX: &str = "/chat/completions";

/// The endpoint without a trailing `/chat/completions` or `/`: a saved base URL and a saved full
/// chat URL name the same server.
fn endpoint_base(endpoint: &str) -> &str {
    let trimmed = endpoint.trim().trim_end_matches('/');
    trimmed
        .strip_suffix(CHAT_COMPLETIONS_SUFFIX)
        .unwrap_or(trimmed)
        .trim_end_matches('/')
}

/// URL a translate call posts to: a saved full `/chat/completions` URL is kept, a base URL gets
/// the suffix.
pub fn chat_completions_url(endpoint: &str) -> String {
    format!("{}{CHAT_COMPLETIONS_SUFFIX}", endpoint_base(endpoint))
}

pub fn models_url(endpoint: &str) -> String {
    format!("{}/models", endpoint_base(endpoint))
}

#[derive(Deserialize)]
struct ModelList {
    data: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    id: String,
    #[serde(default)]
    pricing: Option<ModelEntryPricing>,
}

#[derive(Deserialize)]
struct ModelEntryPricing {
    #[serde(default)]
    prompt: Option<serde_json::Value>,
    #[serde(default)]
    completion: Option<serde_json::Value>,
}

/// OpenRouter prices per token as a decimal string; per million tokens, rounded to the cent of a
/// cent. Not a number, or not above zero (`-1` marks routed models, `0` free ones), is unknown.
fn per_million_usd(value: Option<&serde_json::Value>) -> Option<f64> {
    let per_token = match value? {
        serde_json::Value::String(text) => text.trim().parse::<f64>().ok()?,
        serde_json::Value::Number(number) => number.as_f64()?,
        _ => return None,
    };
    let per_million = (per_token * 1_000_000.0 * 10_000.0).round() / 10_000.0;
    (per_million.is_finite() && per_million > 0.0).then_some(per_million)
}

/// Reads an OpenAI-style `{"data":[{"id":..}]}` model list into ids with a leading `models/`
/// removed (Gemini lists ids that way), keeping the price a response carries.
pub fn parse_model_list(body: &[u8]) -> Result<Vec<ListedModel>, OpenAiClientError> {
    let list: ModelList =
        serde_json::from_slice(body).map_err(|e| OpenAiClientError::MalformedEvent {
            detail: e.to_string(),
        })?;
    Ok(list
        .data
        .into_iter()
        .map(|entry| {
            let (input, output) = entry.pricing.as_ref().map_or((None, None), |p| {
                (
                    per_million_usd(p.prompt.as_ref()),
                    per_million_usd(p.completion.as_ref()),
                )
            });
            ListedModel {
                id: entry
                    .id
                    .strip_prefix("models/")
                    .unwrap_or(&entry.id)
                    .to_owned(),
                input_usd_per_million: input,
                output_usd_per_million: output,
            }
        })
        .collect())
}

/// Reads an OpenAI-style `{"data":[{"id":..}]}` model list. Gemini lists ids as `models/<id>`; the
/// prefix is ignored. A model saved without a tag matches
/// the same id with `:latest` (Ollama lists untagged pulls that way).
pub fn check_model_list(
    body: &[u8],
    model: &str,
) -> Result<ConnectionCheckOutcome, OpenAiClientError> {
    let list: ModelList =
        serde_json::from_slice(body).map_err(|e| OpenAiClientError::MalformedEvent {
            detail: e.to_string(),
        })?;
    let wanted = model.trim();
    let wanted = wanted.strip_prefix("models/").unwrap_or(wanted);
    let tagged = format!("{wanted}:latest");
    let found = list.data.iter().any(|m| {
        let id = m.id.strip_prefix("models/").unwrap_or(&m.id);
        id == wanted || id == tagged
    });
    Ok(if found {
        ConnectionCheckOutcome::Connected {
            model_count: list.data.len(),
        }
    } else {
        ConnectionCheckOutcome::ModelMissing
    })
}

/// `GET {endpoint}/models` with the 10 s timeout, a 4 MiB cap and `Authorization: Bearer`. `None`
/// when cancelled.
async fn get_model_list_body(
    endpoint: &str,
    api_key: Option<&str>,
    should_cancel: &dyn Fn() -> bool,
) -> Result<Option<Vec<u8>>, OpenAiClientError> {
    if should_cancel() {
        return Ok(None);
    }
    let client = reqwest::Client::builder()
        .timeout(CONNECTION_CHECK_TIMEOUT)
        .build()
        .map_err(|e| OpenAiClientError::ClientBuildFailed {
            detail: e.to_string(),
        })?;

    let mut builder = client
        .get(models_url(endpoint))
        .header(reqwest::header::ACCEPT, "application/json");
    if let Some(key) = api_key {
        let mut auth_value = reqwest::header::HeaderValue::from_str(&format!("Bearer {key}"))
            .map_err(|e| OpenAiClientError::ApiKeyHeaderInvalid {
                detail: e.to_string(),
            })?;
        auth_value.set_sensitive(true);
        builder = builder.header(reqwest::header::AUTHORIZATION, auth_value);
    }

    let mut response = builder
        .send()
        .await
        .map_err(|e| OpenAiClientError::RequestFailed {
            detail: e.to_string(),
        })?;
    if !response.status().is_success() {
        let status = response.status().as_u16();
        let provider_message = read_provider_message(&mut response, api_key.unwrap_or("")).await;
        return Err(OpenAiClientError::NonSuccessStatus {
            status,
            provider_message,
        });
    }

    let mut body: Vec<u8> = Vec::new();
    loop {
        if should_cancel() {
            return Ok(None);
        }
        let chunk = response
            .chunk()
            .await
            .map_err(|e| OpenAiClientError::ReadFailed {
                detail: e.to_string(),
            })?;
        let Some(bytes) = chunk else { break };
        body.extend_from_slice(&bytes);
        if body.len() > MAX_MODEL_LIST_BYTES {
            return Err(OpenAiClientError::BufferOverflow { size: body.len() });
        }
    }
    Ok(Some(body))
}

impl ConnectionCheck for OpenAiChatClient {
    type Error = OpenAiClientError;

    async fn check_connection(
        &self,
        request: ConnectionCheckRequest<'_>,
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<ConnectionCheckOutcome, Self::Error> {
        match get_model_list_body(request.endpoint, request.api_key, should_cancel).await? {
            Some(body) => check_model_list(&body, request.model),
            None => Ok(ConnectionCheckOutcome::Cancelled),
        }
    }
}

impl ModelListing for OpenAiChatClient {
    type Error = OpenAiClientError;

    async fn list_models(
        &self,
        request: ModelListRequest<'_>,
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<ModelListOutcome, Self::Error> {
        match get_model_list_body(request.endpoint, request.api_key, should_cancel).await? {
            Some(body) => parse_model_list(&body).map(ModelListOutcome::Listed),
            None => Ok(ModelListOutcome::Cancelled),
        }
    }
}

/// Từ chối `buf` một khi nó đã vượt [`MAX_SSE_BUFFER_BYTES`] mà vẫn chưa tách được sự kiện nào
/// — HÀM THUẦN, tách khỏi `translate()` đúng lý do [`build_request_body`] đã tách: một test đối
/// chứng được trần này mà không cần mở một kết nối mạng nào (AD-45).
pub fn enforce_sse_buffer_cap(buf: &[u8]) -> Result<(), OpenAiClientError> {
    if buf.len() > MAX_SSE_BUFFER_BYTES {
        Err(OpenAiClientError::BufferOverflow { size: buf.len() })
    } else {
        Ok(())
    }
}

/// Kết quả đọc MỘT payload `data:` đã tách bởi [`split_sse_frames`] — HÀM THUẦN, tách khỏi
/// `translate()` đúng lý do [`build_request_body`] đã tách: một test đối chứng được trực tiếp
/// mà không cần mở một kết nối mạng nào (AD-45).
///
/// 🔵 **SỬA (review) — một payload RỖNG (`"data:"`/`"data: "`, không mang gì thật) bị BỎ QUA,
/// không đi qua `parse_chunk_content`.** Một số nhà cung cấp gửi dòng này làm nhịp giữ kết nối
/// GIỮA các token thật; trước bản sửa này nó đi thẳng vào `serde_json::from_str("")`, luôn thất
/// bại (chuỗi rỗng không phải JSON hợp lệ), biến một nhịp giữ kết nối vô hại thành
/// `MalformedEvent` và huỷ NGANG một lượt gọi đã trả tiền. Một khung CHỈ-CHÚ-THÍCH (`": ping"`)
/// không đi tới đây bằng đường khác — nó không mang dòng `data:` nào nên
/// [`extract_data_payload`] đã lọc nó ra từ trước, `split_sse_frames` không bao giờ tạo một sự
/// kiện cho nó.
#[derive(Debug, Clone, PartialEq)]
pub enum SseEventOutcome {
    /// Không có gì để làm — payload rỗng (hoặc toàn khoảng trắng), hoặc một chunk hợp lệ nhưng
    /// không mang `delta.content` (vd. chunk mở đầu chỉ mang `role`).
    Ignore,
    /// `"[DONE]"` — luồng kết thúc SẠCH.
    Done,
    /// Một khung mang ít nhất một trong: chữ, `usage` (có số token), `finish_reason`.
    Chunk(SseChunk),
}

/// Mọi thứ một khung `data:` mang, đọc cùng lúc: Gemini gửi `usage` kèm mọi khung có chữ.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SseChunk {
    pub text: Option<String>,
    pub usage: Option<ChunkUsage>,
    pub finish_reason: Option<String>,
}

pub fn interpret_sse_event(event: &str) -> Result<SseEventOutcome, OpenAiClientError> {
    if event.trim().is_empty() {
        return Ok(SseEventOutcome::Ignore);
    }
    if event.trim() == "[DONE]" {
        return Ok(SseEventOutcome::Done);
    }
    let chunk: ChatCompletionsChunk =
        serde_json::from_str(event).map_err(|e| OpenAiClientError::MalformedEvent {
            detail: e.to_string(),
        })?;
    // `{"usage":{}}` (không trường token nào) không phải một `Usage` mang toàn số `0` giả.
    let usage = chunk.usage.filter(ChunkUsage::has_any_token_count);
    let choice = chunk.choices.into_iter().next().unwrap_or_default();
    let text = choice.delta.content.filter(|t| !t.is_empty());
    let finish_reason = choice.finish_reason.filter(|r| !r.is_empty());
    if text.is_none() && usage.is_none() && finish_reason.is_none() {
        return Ok(SseEventOutcome::Ignore);
    }
    Ok(SseEventOutcome::Chunk(SseChunk {
        text,
        usage,
        finish_reason,
    }))
}

/// Tách MỌI sự kiện SSE TRỌN VẸN hiện có trong `buf`, theo đúng thứ tự tới — HÀM THUẦN, không
/// `reqwest`, không đồng hồ, không `Store` (xem doc-comment đầu tệp). Trả về payload `data:`
/// của mỗi sự kiện (nối nhiều dòng `data:` liên tiếp bằng `\n`, đúng đặc tả SSE) cộng phần dư
/// CHƯA đủ một sự kiện — chỗ gọi tích luỹ phần dư đó vào khối byte KẾ TIẾP rồi gọi lại hàm này
/// trên TOÀN BỘ bộ đệm đã gộp, đây là điều kiện để một ranh giới sự kiện bị CHIA làm hai khối
/// mạng vẫn được nhận ra đúng ở lượt gọi kế tiếp.
///
/// Một sự kiện kết thúc bằng một dòng TRẮNG — `"\n\n"` hoặc `"\r\n\r\n"`: SSE thường chỉ dùng
/// LF, nhưng một tầng trung gian viết lại xuống dòng thành CRLF không phải điều hàm này cần từ
/// chối đọc. Một khung không mang dòng `data:` nào (chỉ `event:`/`id:`/chú thích) bị bỏ qua —
/// không nhà cung cấp tương thích OpenAI nào cần tới chúng ở đây.
pub fn split_sse_frames(buf: &[u8]) -> (Vec<String>, Vec<u8>) {
    let mut events = Vec::new();
    let mut rest = buf;

    while let Some((frame_end, delim_len)) = find_event_boundary(rest) {
        let frame = &rest[..frame_end];
        if let Some(data) = extract_data_payload(frame) {
            events.push(data);
        }
        rest = &rest[frame_end + delim_len..];
    }

    (events, rest.to_vec())
}

/// Vị trí TƯƠNG ĐỐI (trong `buf`) của ranh giới sự kiện SỚM NHẤT, cộng độ dài dấu phân cách đã
/// khớp (2 cho `"\n\n"`, 4 cho `"\r\n\r\n"`) — `None` khi `buf` chưa mang đủ một sự kiện TRỌN
/// VẸN nào.
fn find_event_boundary(buf: &[u8]) -> Option<(usize, usize)> {
    let lf_lf = buf.windows(2).position(|w| w == b"\n\n");
    let crlf_crlf = buf.windows(4).position(|w| w == b"\r\n\r\n");
    match (lf_lf, crlf_crlf) {
        (Some(a), Some(b)) => {
            if b <= a {
                Some((b, 4))
            } else {
                Some((a, 2))
            }
        }
        (Some(a), None) => Some((a, 2)),
        (None, Some(b)) => Some((b, 4)),
        (None, None) => None,
    }
}

/// Nối mọi dòng `data:`/`data: ` bên trong MỘT khung sự kiện (không mang dấu phân cách kết
/// thúc) thành một chuỗi, đúng đặc tả SSE ("nhiều dòng `data:` nối bằng `\n`) — `None` khi
/// khung không mang dòng `data:` nào (heartbeat/comment/`event:` đơn độc).
fn extract_data_payload(frame: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(frame);
    let mut data_lines: Vec<&str> = Vec::new();
    for raw_line in text.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if let Some(value) = line.strip_prefix("data:") {
            data_lines.push(value.strip_prefix(' ').unwrap_or(value));
        }
    }
    if data_lines.is_empty() {
        None
    } else {
        Some(data_lines.join("\n"))
    }
}
