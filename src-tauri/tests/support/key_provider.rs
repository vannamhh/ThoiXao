#![allow(dead_code)]

use thoixao_lib::commands::aiconfig::ai_config_get;
use thoixao_lib::core::aiconfig::store::{
    KeyProviderSlot, key_provider_record, write_key_provider,
};
use thoixao_lib::core::aiconfig::{AiConfigField, write_field};
use thoixao_lib::core::store::Store;

/// Records that the stored key belongs to the provider and endpoint `global` currently resolves.
pub fn bind_main_key(global: &Store) {
    let mut wire = ai_config_get(Some(global), None).expect("read config");
    if wire
        .fields
        .iter()
        .any(|f| f.field == "provider" && f.value.is_empty())
    {
        write_field(global, AiConfigField::Provider, "custom").expect("provider");
        wire = ai_config_get(Some(global), None).expect("read config");
    }
    let value = |name: &str| {
        wire.fields
            .iter()
            .find(|f| f.field == name)
            .map(|f| f.value.clone())
            .unwrap_or_default()
    };
    write_key_provider(
        global,
        KeyProviderSlot::Main,
        &key_provider_record(&value("provider"), &value("endpoint")),
    )
    .expect("write key provider record");
}

/// A throwaway `global.db` for key commands whose provider record the test does not read.
pub fn scratch_global() -> Store {
    use std::sync::atomic::{AtomicU64, Ordering};
    use thoixao_lib::core::store::StoreSpec;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-scratch-global-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    Store::open(StoreSpec::global(dir.join("global.db"))).expect("scratch global.db")
}
