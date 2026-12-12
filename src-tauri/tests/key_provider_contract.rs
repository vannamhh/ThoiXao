//! A stored API key is bound to the provider it was saved for: every path that sends a key
//! compares the call's provider with the saved record first and opens no connection on a
//! mismatch or a missing record.

use std::collections::HashMap;
use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use keyring_core::api::CredentialStoreApi;
use thoixao_lib::commands::aiconfig::{
    ai_config_delete_key, ai_config_get, ai_config_save_key, quick_ai_config_delete_key,
    quick_ai_config_get, quick_ai_config_save_key,
};
use thoixao_lib::commands::aiprompt::LastAssembledPromptState;
use thoixao_lib::commands::aitranslate::{
    AiTranslateScope, ApiKeySource, PrepareOperationOutcome, PrepareOutcome, QuickPrepareOutcome,
    QuickTranslateTrigger, prepare_connection_check, prepare_model_list_with_key,
    prepare_quick_call, prepare_quick_connection_check, prepare_quick_model_list,
    prepare_resend_call, prepare_translate_call, prepare_translate_operation, run_translate_call,
};
use thoixao_lib::commands::project::{OpenWork, create_work_from_text};
use thoixao_lib::commands::promptset::prompt_set_create;
use thoixao_lib::commands::proofread::{ProofreadPrepareOutcome, prepare_proofread_call};
use thoixao_lib::commands::segment::{promote_ai_translation, read_open_chapter_segments};
use thoixao_lib::core::ai::client::OpenAiChatClient;
use thoixao_lib::core::aiconfig::store::{
    KeyProviderSlot, clear_key_provider, read_key_provider, write_quick_auto, write_quick_fields,
};
use thoixao_lib::core::aiconfig::{AiConfigField, AiConfigTier, QuickAiConfigField, write_field};
use thoixao_lib::core::i18n::{IpcError, MessageKey};
use thoixao_lib::core::promptset::{PromptSetKind, PromptSetTier};
use thoixao_lib::core::store::{Store, StoreSpec};

const SERVICE: &str = "com.ztavi.thoixao";
const MAIN_ACCOUNT: &str = "ai_provider_api_key";
const QUICK_ACCOUNT: &str = "ai_quick_provider_api_key";

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
static KEYCHAIN_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug)]
struct SearchableMockStore(Arc<keyring_core::mock::Store>);

impl CredentialStoreApi for SearchableMockStore {
    fn vendor(&self) -> String {
        self.0.vendor()
    }
    fn id(&self) -> String {
        self.0.id()
    }
    fn build(
        &self,
        service: &str,
        user: &str,
        modifiers: Option<&HashMap<&str, &str>>,
    ) -> keyring_core::Result<keyring_core::Entry> {
        self.0.build(service, user, modifiers)
    }
    fn search(&self, spec: &HashMap<&str, &str>) -> keyring_core::Result<Vec<keyring_core::Entry>> {
        let mut live = Vec::new();
        for entry in self.0.search(spec)? {
            match entry.get_password() {
                Ok(_) => live.push(entry),
                Err(keyring_core::Error::NoEntry) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(live)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn install_mock_keychain_once() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        assert!(keyring::Entry::store_status().is_ok());
        let inner = keyring_core::mock::Store::new().expect("mock store");
        keyring_core::set_default_store(Arc::new(SearchableMockStore(inner)));
    });
}

fn deny_next_read_or_write(account: &str) {
    keyring_core::Entry::new(SERVICE, account)
        .expect("entry")
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential")
        .set_error(keyring_core::Error::Invalid("mock".into(), "denied".into()));
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-key-provider-{}-{tag}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// A loopback server that counts accepted connections and closes each at once.
fn counting_listener() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let accepted = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&accepted);
    std::thread::spawn(move || {
        while let Ok((stream, _)) = listener.accept() {
            counter.fetch_add(1, Ordering::SeqCst);
            drop(stream);
        }
    });
    (
        format!("http://127.0.0.1:{port}/v1/chat/completions"),
        accepted,
    )
}

struct Fx {
    _guard: std::sync::MutexGuard<'static, ()>,
    global: Store,
    open: OpenWork,
    endpoint: String,
    accepted: Arc<AtomicUsize>,
    dirs: [PathBuf; 2],
}

impl Drop for Fx {
    fn drop(&mut self) {
        let _ = ai_config_delete_key(Some(&self.global), AiConfigTier::Global);
        let _ = quick_ai_config_delete_key(Some(&self.global), AiConfigTier::Global);
        for dir in &self.dirs {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

fn fx(tag: &str, provider: &str) -> Fx {
    let guard = KEYCHAIN_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    install_mock_keychain_once();
    let global_dir = temp_dir(&format!("{tag}-global"));
    let work_dir = temp_dir(&format!("{tag}-work"));
    let global = Store::open(StoreSpec::global(global_dir.join("global.db"))).expect("global");
    let (endpoint, accepted) = counting_listener();
    write_field(&global, AiConfigField::Provider, provider).expect("provider");
    write_field(&global, AiConfigField::Endpoint, &endpoint).expect("endpoint");
    write_field(&global, AiConfigField::Model, "model-x").expect("model");
    let open =
        create_work_from_text(&work_dir, "Keys", "en", "", "One. Two.".to_owned()).expect("work");
    for segment in read_open_chapter_segments(Some(&open)).unwrap().segments {
        promote_ai_translation(Some(&open), segment.id, "Một bản dịch", false).expect("promote");
    }
    prompt_set_create(
        Some(&global),
        Some(&open),
        PromptSetTier::Global,
        PromptSetKind::Translate,
        "Plain",
        "{{source_segment}}",
    )
    .expect("prompt set");
    let fx = Fx {
        _guard: guard,
        global,
        open,
        endpoint,
        accepted,
        dirs: [global_dir, work_dir],
    };
    ai_config_delete_key(Some(&fx.global), AiConfigTier::Global).expect("reset main key");
    quick_ai_config_delete_key(Some(&fx.global), AiConfigTier::Global).expect("reset quick key");
    fx
}

fn set_provider(fx: &Fx, provider: &str) {
    write_field(&fx.global, AiConfigField::Provider, provider).expect("provider");
}

fn save_main_key(fx: &Fx) {
    ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-main").expect("save key");
}

fn set_quick(fx: &Fx, provider: &str, endpoint: &str) {
    write_quick_fields(
        &fx.global,
        &[
            (QuickAiConfigField::Provider, provider.to_owned()),
            (QuickAiConfigField::Endpoint, endpoint.to_owned()),
            (QuickAiConfigField::Model, "quick-model".to_owned()),
        ],
    )
    .expect("quick fields");
    write_quick_auto(&fx.global, true).expect("quick auto");
}

fn segment_id(fx: &Fx) -> i64 {
    read_open_chapter_segments(Some(&fx.open)).unwrap().segments[0].id
}

type PathResult = (&'static str, Result<bool, IpcError>);

fn settle() {
    std::thread::sleep(Duration::from_millis(150));
}

fn populate_resend_record(fx: &Fx) -> LastAssembledPromptState {
    let record: LastAssembledPromptState = Mutex::new(None);
    prepare_translate_call(
        Some(&fx.global),
        Some(&fx.open),
        &record,
        Some("Plain"),
        segment_id(fx),
    )
    .expect("populate record");
    record
}

/// Runs every path that reads the main key (and the quick path that falls back to it).
/// `Ok(true)` is a call ready to send; the single-segment path then really sends it.
fn main_key_paths(fx: &Fx, record: &LastAssembledPromptState) -> Vec<PathResult> {
    let mut out: Vec<PathResult> = Vec::new();
    let single = prepare_translate_call(
        Some(&fx.global),
        Some(&fx.open),
        &LastAssembledPromptState::default(),
        Some("Plain"),
        segment_id(fx),
    )
    .map(|outcome| match outcome {
        PrepareOutcome::Ready(call, _) => {
            let channel = tauri::ipc::Channel::new(|_| Ok(()));
            let _ = tauri::async_runtime::block_on(run_translate_call(
                &OpenAiChatClient::new(),
                &call,
                "One.",
                &channel,
                &|| false,
            ));
            true
        }
        PrepareOutcome::NotConfigured => false,
    });
    out.push(("single", single));
    out.push((
        "resend",
        prepare_resend_call(Some(&fx.global), Some(&fx.open), record)
            .map(|(_, o)| matches!(o, PrepareOutcome::Ready(..))),
    ));
    out.push((
        "batch",
        prepare_translate_operation(
            Some(&fx.global),
            Some(&fx.open),
            Some("Plain"),
            &AiTranslateScope::Selection {
                segment_ids: vec![segment_id(fx)],
            },
        )
        .map(|o| matches!(o, PrepareOperationOutcome::Ready(_))),
    ));
    out.push((
        "proofread",
        prepare_proofread_call(Some(&fx.global), Some(&fx.open), &[segment_id(fx)])
            .map(|o| matches!(o, ProofreadPrepareOutcome::Ready(_))),
    ));
    out.push((
        "model list",
        prepare_model_list_with_key(
            Some(&fx.global),
            Some(&fx.open),
            AiConfigTier::Global,
            &mut ApiKeySource::keychain(),
        )
        .map(|o| {
            matches!(
                o,
                thoixao_lib::commands::aitranslate::ModelListPrep::Ready(_)
            )
        }),
    ));
    out.push((
        "connection check",
        prepare_connection_check(Some(&fx.global), Some(&fx.open), AiConfigTier::Global).map(|o| {
            matches!(
                o,
                thoixao_lib::commands::aitranslate::ConnectionCheckPrep::Ready(_)
            )
        }),
    ));
    out.push((
        "quick (main key)",
        prepare_quick_call(
            Some(&fx.global),
            "prompt".to_owned(),
            None,
            QuickTranslateTrigger::Manual,
        )
        .map(|o| matches!(o, QuickPrepareOutcome::Ready(_))),
    ));
    out
}

fn assert_mismatch(results: &[PathResult], saved: &str, wanted: &str) {
    for (path, result) in results {
        let err = result.as_ref().expect_err(path);
        assert_eq!(
            err.message_key(),
            MessageKey::AiConfigKeyProviderMismatch,
            "{path}"
        );
        assert_eq!(
            err.params().get("key_provider").map(String::as_str),
            Some(saved),
            "{path}"
        );
        assert_eq!(
            err.params().get("provider").map(String::as_str),
            Some(wanted),
            "{path}"
        );
        assert!(!err.retryable(), "{path}");
    }
}

#[test]
fn k1_a_key_saved_for_the_same_provider_is_sent_on_every_path() {
    let fx = fx("k1", "xai");
    save_main_key(&fx);
    let record = populate_resend_record(&fx);
    for (path, result) in main_key_paths(&fx, &record) {
        assert!(result.unwrap_or_else(|e| panic!("{path}: {e:?}")), "{path}");
    }
    settle();
    assert!(
        fx.accepted.load(Ordering::SeqCst) >= 1,
        "the matching single path connects"
    );
}

#[test]
fn k2_a_key_saved_for_another_provider_is_refused_on_every_path_with_zero_connections() {
    let fx = fx("k2", "openai");
    save_main_key(&fx);
    let record = populate_resend_record(&fx);
    set_provider(&fx, "xai");
    let results = main_key_paths(&fx, &record);
    assert_eq!(results.len(), 7);
    assert_mismatch(&results, "openai", "xai");
    settle();
    assert_eq!(fx.accepted.load(Ordering::SeqCst), 0);
}

#[test]
fn k2_the_dedicated_quick_key_is_checked_on_its_three_paths() {
    let fx = fx("k2-quick", "ollama");
    set_quick(&fx, "openai", &fx.endpoint);
    quick_ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-quick").expect("save");
    set_quick(&fx, "xai", &fx.endpoint);
    let results: Vec<PathResult> = vec![
        (
            "quick call",
            prepare_quick_call(
                Some(&fx.global),
                "prompt".to_owned(),
                None,
                QuickTranslateTrigger::Manual,
            )
            .map(|o| matches!(o, QuickPrepareOutcome::Ready(_))),
        ),
        (
            "quick check",
            prepare_quick_connection_check(Some(&fx.global)).map(|_| true),
        ),
        (
            "quick list",
            prepare_quick_model_list(Some(&fx.global)).map(|_| true),
        ),
    ];
    assert_mismatch(&results, "openai", "xai");
    settle();
    assert_eq!(fx.accepted.load(Ordering::SeqCst), 0);
}

#[test]
fn k3_a_key_with_no_record_is_refused_on_every_path_with_zero_connections() {
    let fx = fx("k3", "xai");
    save_main_key(&fx);
    let record = populate_resend_record(&fx);
    clear_key_provider(&fx.global, KeyProviderSlot::Main).expect("clear record");
    let results = main_key_paths(&fx, &record);
    for (path, result) in &results {
        let err = result.as_ref().expect_err(path);
        assert_eq!(
            err.message_key(),
            MessageKey::AiConfigKeyProviderUnknown,
            "{path}"
        );
        assert_eq!(
            err.params().get("provider").map(String::as_str),
            Some("xai"),
            "{path}"
        );
        assert!(!err.retryable(), "{path}");
    }
    settle();
    assert_eq!(fx.accepted.load(Ordering::SeqCst), 0);
}

#[test]
fn k4_saving_a_key_records_the_effective_global_provider_after_the_keychain_write() {
    let fx = fx("k4", "gemini");
    save_main_key(&fx);
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Main)
            .unwrap()
            .as_deref(),
        Some("gemini")
    );
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Quick).unwrap(),
        None
    );

    set_quick(&fx, "Mistral ", &fx.endpoint);
    quick_ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-q").expect("quick save");
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Quick)
            .unwrap()
            .as_deref(),
        Some("mistral")
    );
}

#[test]
fn k4_a_keychain_failure_writes_no_record() {
    let fx = fx("k4-fail", "gemini");
    deny_next_read_or_write(MAIN_ACCOUNT);
    let err =
        ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-x").expect_err("denied");
    assert_eq!(err.message_key(), MessageKey::AiConfigKeychainUnavailable);
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Main).unwrap(),
        None
    );

    set_quick(&fx, "gemini", &fx.endpoint);
    deny_next_read_or_write(QUICK_ACCOUNT);
    quick_ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-x").expect_err("denied");
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Quick).unwrap(),
        None
    );
}

#[test]
fn k5_deleting_a_key_deletes_its_own_record_only() {
    let fx = fx("k5", "gemini");
    save_main_key(&fx);
    set_quick(&fx, "xai", &fx.endpoint);
    quick_ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-q").expect("quick save");
    ai_config_delete_key(Some(&fx.global), AiConfigTier::Global).expect("delete");
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Main).unwrap(),
        None
    );
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Quick)
            .unwrap()
            .as_deref(),
        Some("xai")
    );
    quick_ai_config_delete_key(Some(&fx.global), AiConfigTier::Global).expect("delete quick");
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Quick).unwrap(),
        None
    );
}

#[test]
fn k6_a_work_override_of_the_provider_is_refused_like_a_global_change() {
    let fx = fx("k6", "openai");
    save_main_key(&fx);
    write_field(&fx.open.store, AiConfigField::Provider, "anthropic").expect("override");
    let outcome = prepare_translate_call(
        Some(&fx.global),
        Some(&fx.open),
        &LastAssembledPromptState::default(),
        Some("Plain"),
        segment_id(&fx),
    );
    let err = match outcome {
        Err(err) => err,
        Ok(_) => panic!("the override must be refused"),
    };
    assert_eq!(err.message_key(), MessageKey::AiConfigKeyProviderMismatch);
    assert_eq!(
        err.params().get("key_provider").map(String::as_str),
        Some("openai")
    );
    assert_eq!(
        err.params().get("provider").map(String::as_str),
        Some("anthropic")
    );
    settle();
    assert_eq!(fx.accepted.load(Ordering::SeqCst), 0);
}

#[test]
fn k7_a_custom_endpoint_is_bound_to_its_host() {
    let fx = fx("k7", "custom");
    write_field(
        &fx.global,
        AiConfigField::Endpoint,
        "http://a.example/v1/chat/completions",
    )
    .expect("endpoint");
    save_main_key(&fx);
    let call = |fx: &Fx| {
        prepare_connection_check(Some(&fx.global), Some(&fx.open), AiConfigTier::Global).map(|_| ())
    };
    write_field(
        &fx.global,
        AiConfigField::Endpoint,
        "http://a.example/other/path",
    )
    .expect("path");
    call(&fx).expect("same host, other path");
    write_field(
        &fx.global,
        AiConfigField::Endpoint,
        "http://b.example/v1/chat/completions",
    )
    .expect("endpoint");
    let err = call(&fx).expect_err("other host");
    assert_eq!(err.message_key(), MessageKey::AiConfigKeyProviderMismatch);
    assert_eq!(
        err.params().get("key_provider").map(String::as_str),
        Some("custom|a.example")
    );
    assert_eq!(
        err.params().get("provider").map(String::as_str),
        Some("custom|b.example")
    );
    settle();
    assert_eq!(fx.accepted.load(Ordering::SeqCst), 0);
}

#[test]
fn k8_a_provider_that_needs_no_key_is_never_blocked() {
    let fx = fx("k8", "openai");
    save_main_key(&fx);
    for provider in ["ollama", "lmstudio"] {
        set_provider(&fx, provider);
        let call = prepare_translate_call(
            Some(&fx.global),
            Some(&fx.open),
            &LastAssembledPromptState::default(),
            Some("Plain"),
            segment_id(&fx),
        )
        .expect(provider);
        assert!(matches!(call, PrepareOutcome::Ready(..)), "{provider}");
    }
    clear_key_provider(&fx.global, KeyProviderSlot::Main).expect("clear");
    let call = prepare_translate_call(
        Some(&fx.global),
        Some(&fx.open),
        &LastAssembledPromptState::default(),
        Some("Plain"),
        segment_id(&fx),
    )
    .expect("no record");
    assert!(matches!(call, PrepareOutcome::Ready(..)));
}

#[test]
fn k9_an_incomplete_quick_configuration_still_asks_the_keychain_and_names_the_key_provider() {
    let fx = fx("k9", "ollama");
    write_quick_fields(
        &fx.global,
        &[
            (QuickAiConfigField::Provider, "openai".to_owned()),
            (QuickAiConfigField::Endpoint, fx.endpoint.clone()),
        ],
    )
    .expect("quick fields");
    quick_ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-q").expect("save");

    let wire = quick_ai_config_get(Some(&fx.global)).expect("get");
    assert_eq!(
        wire.source,
        thoixao_lib::core::aiconfig::QuickConfigSource::Incomplete
    );
    assert_eq!(wire.key_configured, Some(true));
    assert_eq!(wire.key_provider.as_deref(), Some("openai"));
    assert_eq!(
        serde_json::to_value(&wire).unwrap()["key_provider"],
        "openai"
    );

    deny_next_read_or_write(QUICK_ACCOUNT);
    let wire = quick_ai_config_get(Some(&fx.global)).expect("get");
    assert_eq!(wire.key_configured, None);
    assert_eq!(wire.key_provider, None);

    quick_ai_config_delete_key(Some(&fx.global), AiConfigTier::Global).expect("delete");
    let wire = quick_ai_config_get(Some(&fx.global)).expect("get");
    assert_eq!(wire.key_configured, Some(false));
    assert_eq!(wire.key_provider, None);
}

#[test]
fn the_main_status_read_carries_the_provider_the_key_was_saved_for() {
    let fx = fx("status", "xai");
    let none = ai_config_get(Some(&fx.global), None).expect("get");
    assert_eq!(none.key_provider, None);
    save_main_key(&fx);
    let wire = ai_config_get(Some(&fx.global), None).expect("get");
    assert_eq!(wire.key_configured, Some(true));
    assert_eq!(wire.key_provider.as_deref(), Some("xai"));
    clear_key_provider(&fx.global, KeyProviderSlot::Main).expect("clear");
    let legacy = ai_config_get(Some(&fx.global), None).expect("get");
    assert_eq!(legacy.key_configured, Some(true));
    assert_eq!(legacy.key_provider, None);
}

#[test]
fn a_failed_overwrite_leaves_the_key_unknown_never_matched_to_the_old_provider() {
    let fx = fx("overwrite-fail", "openai");
    save_main_key(&fx);
    set_provider(&fx, "xai");
    deny_next_read_or_write(MAIN_ACCOUNT);
    ai_config_save_key(Some(&fx.global), AiConfigTier::Global, "sk-new").expect_err("denied");
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Main).unwrap(),
        None
    );
    set_provider(&fx, "openai");
    let err = prepare_connection_check(Some(&fx.global), Some(&fx.open), AiConfigTier::Global)
        .map(|_| ())
        .expect_err("old key must not match");
    assert_eq!(err.message_key(), MessageKey::AiConfigKeyProviderUnknown);
}

#[test]
fn an_empty_provider_at_save_time_writes_no_record_and_an_empty_value_reads_as_none() {
    let fx = fx("empty-provider", "");
    save_main_key(&fx);
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Main).unwrap(),
        None
    );
    thoixao_lib::core::aiconfig::store::write_key_provider(&fx.global, KeyProviderSlot::Quick, "")
        .expect("write empty");
    assert_eq!(
        read_key_provider(&fx.global, KeyProviderSlot::Quick).unwrap(),
        None
    );
}
