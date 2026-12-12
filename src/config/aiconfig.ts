/**
 * Adapter IPC phía webview cho cấu hình nhà cung cấp AI — Story 4.2, FR68.
 *
 * Cùng khuôn `./pinned.ts`: một lời gọi `invoke`, một `try/catch`, không quy tắc nghiệp vụ
 * nào ở đây — quy tắc sống ở Rust (`commands/aiconfig.rs`).
 *
 * ⚠️ **`invoke()` gửi tham số ở dạng camelCase** — `tier`/`field`/`value` là một từ, nên
 * camelCase và snake_case trùng nhau ở đây; đừng đọc điều đó thành "quy ước không áp dụng".
 */
import { invoke } from '@tauri-apps/api/core'
import type { IpcError } from '../i18n'

/** Sáu trường — khớp NGUYÊN VĂN `AiConfigField::as_str()` phía Rust. */
export type AiConfigField =
  | 'provider'
  | 'endpoint'
  | 'model'
  | 'temperature'
  | 'max_tokens'
  | 'system_prompt'

/** Hai tầng (AD-18) — khớp NGUYÊN VĂN `AiConfigTierWire` phía Rust. */
export type AiConfigTierWire = 'global' | 'work'

/**
 * Hình dạng `AiConfigFieldWire` phía Rust — **`snake_case`, đúng như trên dây**.
 *
 * ⚠️ `commands/aiconfig.rs::AiConfigFieldWire` cố ý KHÔNG đặt
 * `#[serde(rename_all = "camelCase")]` — cùng luật với `PinnedEntry`/`GlossaryQuickAddEntry`.
 */
export type AiConfigFieldWire = {
  field: AiConfigField
  value: string
  tier: AiConfigTierWire
  /** Giá trị Global bị che, khi `tier === 'work'`. `null` nếu không có gì bị che. */
  shadowed: string | null
}

/**
 * Hình dạng `AiConfigGetWire` phía Rust — phong bì, KHÔNG một `AiConfigFieldWire[]` trần.
 *
 * ⚠️ `work_tier_available` tính TRỰC TIẾP từ `OpenWorkState` trong CHÍNH lượt gọi này (cùng
 * lý do `commands/glossary.rs::QuickAddLookup`) — đây là nguồn thật DUY NHẤT cho "có Tác
 * phẩm đang mở không" ở dải AI và mô hình. `aiConfigState.ts` KHÔNG được suy trạng thái đó từ
 * `currentMode`/`modes/modeState.ts` (chế độ UI có thể quay về `'library'` trong khi
 * `OpenWorkState` phía Rust vẫn `Some` — không IPC nào đóng một Tác phẩm ngoài
 * `RunEvent::Exit`).
 */
export type AiNotReadyReason = 'endpoint_missing' | 'model_missing' | 'key_missing'

type AiConfigGetWire = {
  work_tier_available: boolean
  fields: AiConfigFieldWire[]
  /** The app's built-in system prompt text; what `system_prompt` reads as when no tier has a row. */
  default_system_prompt: string
  /** `Option<bool>` phía Rust — `true`/`false` khi keychain trả lời được thăm dò
   * `configured`, `null` khi keychain TỪ CHỐI trả lời. Xem doc-comment
   * `commands/aiconfig.rs::AiConfigGetWire.key_configured`: `null` là một trạng thái THỨ BA,
   * không phải "chưa cấu hình" (`false`). */
  key_configured: boolean | null
  /** Raw record of the provider the stored key belongs to (`xai`, `custom|host`); absent for a key saved before records existed. */
  key_provider?: string | null
  /** Rust's verdict for a translate call: `null` only when the key cannot be asked. */
  ready: boolean | null
  not_ready: AiNotReadyReason[]
}

function isIpcError(value: unknown): value is IpcError {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Partial<IpcError>
  return (
    typeof v.code === 'string' &&
    typeof v.message_key === 'string' &&
    typeof v.retryable === 'boolean' &&
    typeof v.params === 'object' &&
    // eslint-disable-next-line @typescript-eslint/no-unnecessary-condition -- xem chú thích `./pinned.ts`
    v.params !== null
  )
}

function hasIpcBridge(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

const UNKNOWN_IPC_ERROR: IpcError = {
  code: 'ipc.unknown',
  message_key: 'err.unknown',
  params: {},
  retryable: false,
}

const CMD_GET = 'ai_config_get'
const CMD_SAVE_FIELD = 'ai_config_save_field'
const CMD_SAVE_FIELDS = 'ai_config_save_fields'
const CMD_CLEAR_OVERRIDE = 'ai_config_clear_override'
const CMD_SAVE_KEY = 'ai_config_save_key'
const CMD_DELETE_KEY = 'ai_config_delete_key'
const CMD_TEST_CONNECTION = 'ai_config_test_connection'
const CMD_TEST_CONNECTION_CANCEL = 'ai_config_test_connection_cancel'
const CMD_LIST_MODELS = 'ai_config_list_models'
const CMD_LIST_MODELS_CANCEL = 'ai_config_list_models_cancel'
const CMD_STORED_MODELS = 'ai_config_stored_models'

/**
 * Đọc năm trường, hai tầng đã phân giải, cộng `workTierAvailable` và `keyConfigured`. Không
 * ném. `fields: null` khi lượt gọi trượt (`workTierAvailable` khi đó là `false`, `keyConfigured`
 * là `null` — không có gì để đọc, chỗ gọi PHẢI kiểm `error`/`fields` trước khi dùng hai trường
 * kia). `keyConfigured: null` khi lượt gọi THÀNH CÔNG nhưng keychain từ chối trả lời thăm dò —
 * ba giá trị (`true`/`false`/`null`), không hai; xem `AiConfigGetWire.key_configured` ở trên.
 */
export async function aiConfigGet(): Promise<{
  fields: AiConfigFieldWire[] | null
  defaultSystemPrompt: string
  workTierAvailable: boolean
  keyConfigured: boolean | null
  keyProvider: string | null
  ready: boolean | null
  notReady: AiNotReadyReason[]
  error: IpcError | null
}> {
  try {
    const wire = await invoke<AiConfigGetWire>(CMD_GET)
    return {
      fields: wire.fields,
      defaultSystemPrompt: typeof wire.default_system_prompt === 'string' ? wire.default_system_prompt : '',
      workTierAvailable: wire.work_tier_available,
      keyConfigured: wire.key_configured,
      keyProvider: typeof wire.key_provider === 'string' ? wire.key_provider : null,
      ready: wire.ready,
      notReady: wire.not_ready,
      error: null,
    }
  } catch (err) {
    if (isIpcError(err)) return { fields: null, defaultSystemPrompt: '', workTierAvailable: false, keyConfigured: null, keyProvider: null, ready: null, notReady: [], error: err }
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_GET}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { fields: null, defaultSystemPrompt: '', workTierAvailable: false, keyConfigured: null, keyProvider: null, ready: null, notReady: [], error: UNKNOWN_IPC_ERROR }
    }
    console.info(`[aiconfig] không gọi được \`${CMD_GET}\` — chạy ngoài Tauri? ${String(err)}`)
    return { fields: null, defaultSystemPrompt: '', workTierAvailable: false, keyConfigured: null, keyProvider: null, ready: null, notReady: [], error: null }
  }
}

/** Ghi một trường ở tầng `tier`. Không ném. */
export async function aiConfigSaveField(
  tier: AiConfigTierWire,
  field: AiConfigField,
  value: string,
): Promise<IpcError | null> {
  try {
    await invoke(CMD_SAVE_FIELD, { tier, field, value })
    return null
  } catch (err) {
    if (isIpcError(err)) return err
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_SAVE_FIELD}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return UNKNOWN_IPC_ERROR
    }
    console.info(`[aiconfig] không gọi được \`${CMD_SAVE_FIELD}\` — chạy ngoài Tauri? ${String(err)}`)
    return null
  }
}

/** Writes every field in one transaction, all or none. Never throws. */
export async function aiConfigSaveFields(
  tier: AiConfigTierWire,
  fields: readonly { field: AiConfigField; value: string }[],
): Promise<IpcError | null> {
  try {
    await invoke(CMD_SAVE_FIELDS, { tier, fields })
    return null
  } catch (err) {
    if (isIpcError(err)) return err
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_SAVE_FIELDS}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return UNKNOWN_IPC_ERROR
    }
    console.info(`[aiconfig] không gọi được \`${CMD_SAVE_FIELDS}\` — chạy ngoài Tauri? ${String(err)}`)
    return null
  }
}

/** Trả một trường về kế thừa; `tier` bỏ trống là tầng Tác phẩm, `'global'` xoá dòng Toàn cục. Không ném. */
export async function aiConfigClearOverride(field: AiConfigField, tier?: AiConfigTierWire): Promise<IpcError | null> {
  try {
    await invoke(CMD_CLEAR_OVERRIDE, { field, tier })
    return null
  } catch (err) {
    if (isIpcError(err)) return err
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_CLEAR_OVERRIDE}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return UNKNOWN_IPC_ERROR
    }
    console.info(`[aiconfig] không gọi được \`${CMD_CLEAR_OVERRIDE}\` — chạy ngoài Tauri? ${String(err)}`)
    return null
  }
}

/**
 * Ghi (hoặc thay) khoá API — **luôn tầng Global** (spec 4.3, Quyết định 2026-09-17: một
 * entry keychain cho toàn ứng dụng, không theo Tác phẩm). Không nhận tham số tầng: màn hình
 * không có nút chọn tầng cho khoá, nên không có gì để chuyển tiếp — `tier: 'global'` là
 * hằng số của lời gọi này, không phải một quyết định của adapter. `commands/aiconfig.rs`
 * vẫn từ chối `tier !== Global` tại tầng lệnh (phòng thủ theo lớp); adapter này chỉ không
 * bao giờ tạo ra yêu cầu tầng khác để mà bị từ chối. Giá trị KHÔNG BAO GIỜ được trả về —
 * lời gọi thành công chỉ trả `null`, giống mọi adapter ghi khác ở tệp này.
 */
export async function aiConfigSaveKey(value: string): Promise<IpcError | null> {
  try {
    await invoke(CMD_SAVE_KEY, { tier: 'global', value })
    return null
  } catch (err) {
    if (isIpcError(err)) return err
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_SAVE_KEY}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return UNKNOWN_IPC_ERROR
    }
    console.info(`[aiconfig] không gọi được \`${CMD_SAVE_KEY}\` — chạy ngoài Tauri? ${String(err)}`)
    return null
  }
}

/** Xoá khoá API — luôn tầng Global, cùng lý lẽ [`aiConfigSaveKey`]. Xoá khi không có entry
 * nào vẫn là một lượt thành công (I/O Matrix spec 4.3 "Delete when none exists"). */
export async function aiConfigDeleteKey(): Promise<IpcError | null> {
  try {
    await invoke(CMD_DELETE_KEY, { tier: 'global' })
    return null
  } catch (err) {
    if (isIpcError(err)) return err
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_DELETE_KEY}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return UNKNOWN_IPC_ERROR
    }
    console.info(`[aiconfig] không gọi được \`${CMD_DELETE_KEY}\` — chạy ngoài Tauri? ${String(err)}`)
    return null
  }
}

/** Mirrors the Rust `ConnectionCheckOutcome` tagged by `kind`. */
export type AiConfigTestOutcome =
  | { kind: 'connected'; model_count: number }
  | { kind: 'not_configured' }
  | { kind: 'cancelled' }

function isTestOutcome(value: unknown): value is AiConfigTestOutcome {
  if (typeof value !== 'object' || value === null) return false
  const v = value as { kind?: unknown; model_count?: unknown }
  if (v.kind === 'connected') return typeof v.model_count === 'number'
  return v.kind === 'not_configured' || v.kind === 'cancelled'
}

/**
 * Tests the SAVED configuration of `tier` against the provider (`GET {endpoint}/models`).
 * Never throws. `outcome: null, error: null` == no IPC bridge.
 */
export async function aiConfigTestConnection(
  tier: AiConfigTierWire,
): Promise<{ outcome: AiConfigTestOutcome | null; error: IpcError | null }> {
  try {
    const wire = await invoke<unknown>(CMD_TEST_CONNECTION, { tier })
    if (isTestOutcome(wire)) return { outcome: wire, error: null }
    console.error(`[aiconfig] \`${CMD_TEST_CONNECTION}\` trả về hình dạng lạ.`)
    return { outcome: null, error: UNKNOWN_IPC_ERROR }
  } catch (err) {
    if (isIpcError(err)) return { outcome: null, error: err }
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_TEST_CONNECTION}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { outcome: null, error: UNKNOWN_IPC_ERROR }
    }
    console.info(`[aiconfig] không gọi được \`${CMD_TEST_CONNECTION}\` — chạy ngoài Tauri? ${String(err)}`)
    return { outcome: null, error: null }
  }
}

/** Cancels only the running connection test, never a translate run. Never throws. */
export async function aiConfigTestConnectionCancel(): Promise<void> {
  try {
    await invoke(CMD_TEST_CONNECTION_CANCEL)
  } catch (err) {
    console.warn(`[aiconfig] không huỷ được lượt thử kết nối: ${String(err)}`)
  }
}

export type AiModelPriceSource = 'page' | 'openrouter' | 'bundled'
export type AiModelPriceStatus = 'read' | 'unreadable' | 'network_error' | 'not_applicable'

export type AiListedModel = {
  id: string
  input_usd_per_million: number | null
  output_usd_per_million: number | null
  price_source: AiModelPriceSource | null
  price_as_of: string | null
  recommended: boolean
}

/** Mirrors the Rust `ModelListWire` tagged by `kind`; rows arrive filtered, priced and sorted. */
export type AiModelListOutcome =
  | {
      kind: 'listed'
      models: AiListedModel[]
      saved_model_listed: boolean | null
      price_status: AiModelPriceStatus
      price_host: string | null
      price_read_at: number | null
      listed_at: number | null
    }
  | { kind: 'not_configured' }
  | { kind: 'cancelled' }
  | { kind: 'none' }

const PRICE_SOURCES: readonly unknown[] = ['page', 'openrouter', 'bundled']
const PRICE_STATUSES: readonly unknown[] = ['read', 'unreadable', 'network_error', 'not_applicable']

function isNullableNumber(value: unknown): boolean {
  return value === null || (typeof value === 'number' && Number.isFinite(value))
}

function isListedModel(value: unknown): value is AiListedModel {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Record<string, unknown>
  return (
    typeof v.id === 'string' &&
    isNullableNumber(v.input_usd_per_million) &&
    isNullableNumber(v.output_usd_per_million) &&
    (v.price_source === null || PRICE_SOURCES.includes(v.price_source)) &&
    (v.price_as_of === null || typeof v.price_as_of === 'string') &&
    typeof v.recommended === 'boolean'
  )
}

export function isAiModelListOutcome(value: unknown): value is AiModelListOutcome {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Record<string, unknown>
  if (v.kind === 'not_configured' || v.kind === 'cancelled' || v.kind === 'none') return true
  return (
    v.kind === 'listed' &&
    Array.isArray(v.models) &&
    v.models.every(isListedModel) &&
    (v.saved_model_listed === null || typeof v.saved_model_listed === 'boolean') &&
    PRICE_STATUSES.includes(v.price_status) &&
    (v.price_host === null || typeof v.price_host === 'string') &&
    isNullableNumber(v.price_read_at) &&
    isNullableNumber(v.listed_at)
  )
}

/**
 * Lists the models of the SAVED configuration of `tier` (`GET {endpoint}/models`) with prices.
 * Never throws. `outcome: null, error: null` == no IPC bridge.
 */
export async function aiConfigListModels(
  tier: AiConfigTierWire,
): Promise<{ outcome: AiModelListOutcome | null; error: IpcError | null }> {
  try {
    const wire = await invoke<unknown>(CMD_LIST_MODELS, { tier })
    if (isAiModelListOutcome(wire)) return { outcome: wire, error: null }
    console.error(`[aiconfig] \`${CMD_LIST_MODELS}\` trả về hình dạng lạ.`)
    return { outcome: null, error: UNKNOWN_IPC_ERROR }
  } catch (err) {
    if (isIpcError(err)) return { outcome: null, error: err }
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_LIST_MODELS}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { outcome: null, error: UNKNOWN_IPC_ERROR }
    }
    console.info(`[aiconfig] không gọi được \`${CMD_LIST_MODELS}\` — chạy ngoài Tauri? ${String(err)}`)
    return { outcome: null, error: null }
  }
}

/** Reads the stored model list of `tier` for its effective `(provider, endpoint)`; no network. Never throws. */
export async function aiConfigStoredModels(
  tier: AiConfigTierWire,
): Promise<{ outcome: AiModelListOutcome | null; error: IpcError | null }> {
  try {
    const wire = await invoke<unknown>(CMD_STORED_MODELS, { tier })
    if (isAiModelListOutcome(wire)) return { outcome: wire, error: null }
    console.error(`[aiconfig] \`${CMD_STORED_MODELS}\` trả về hình dạng lạ.`)
    return { outcome: null, error: UNKNOWN_IPC_ERROR }
  } catch (err) {
    if (isIpcError(err)) return { outcome: null, error: err }
    if (hasIpcBridge()) {
      console.error(`[aiconfig] \`${CMD_STORED_MODELS}\` trượt bằng một lỗi không phải IpcError: ${String(err)}`)
      return { outcome: null, error: UNKNOWN_IPC_ERROR }
    }
    return { outcome: null, error: null }
  }
}

/** Cancels only the running model list, never a translate run or a connection test. Never throws. */
export async function aiConfigListModelsCancel(): Promise<void> {
  try {
    await invoke(CMD_LIST_MODELS_CANCEL)
  } catch (err) {
    console.warn(`[aiconfig] không huỷ được lượt tải danh sách mô hình: ${String(err)}`)
  }
}
