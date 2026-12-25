//! The import scan thread, driven through a `MockRuntime` app: which outcome it emits, and whether
//! the Work still counts as waiting for its scan afterwards.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{Listener as _, Manager as _};
use thoixao_lib::commands::glossary::wire::glossary_import_scan_unfinished;
use thoixao_lib::commands::project::{
    GLOSSARY_IMPORT_SCAN_EVENT, ImportScanGeneration, OpenWorkState, create_work_from_text,
    open_work, rescan_open_work_glossary_superseding, spawn_import_scan,
};
use thoixao_lib::core::dict::DictLayers;
use thoixao_lib::core::library::indexer::IndexedWork;
use thoixao_lib::core::store::{Store, StoreSpec};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-glossary-import-scan-{}-{tag}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("tao {}: {e}", dir.display()));
    dir
}

struct ScanApp {
    app: tauri::App<MockRuntime>,
    root: PathBuf,
    work_id: String,
    chapter_id: i64,
}

fn scan_app(tag: &str) -> ScanApp {
    let root = temp_dir(tag);
    let opened = create_work_from_text(&root, tag, "zh", "", "萧炎在城中".to_owned())
        .unwrap_or_else(|e| panic!("create Work: {e:?}"));
    let work_id = opened.meta.work_id.clone();
    let chapter_id = opened.chapter_id.expect("open chapter");
    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("mock app");
    app.manage(ImportScanGeneration::default());
    app.manage(DictLayers::empty());
    app.manage(OpenWorkState::new(Some(opened)));
    ScanApp {
        app,
        root,
        work_id,
        chapter_id,
    }
}

impl ScanApp {
    fn manage_global(&self) {
        let spec = StoreSpec::global(self.root.join("global.db"));
        self.app.manage(Store::open(spec).expect("global.db"));
    }

    /// Runs one import scan and returns the outcome its event carried.
    fn scan(&self) -> String {
        let (sender, receiver) = std::sync::mpsc::channel();
        let listener = self.app.listen(GLOSSARY_IMPORT_SCAN_EVENT, move |event| {
            let _ = sender.send(event.payload().to_owned());
        });
        spawn_import_scan(
            self.app.handle().clone(),
            self.work_id.clone(),
            vec![self.chapter_id],
            "zh".to_owned(),
        )
        .expect("spawn");
        let payload = receiver
            .recv_timeout(std::time::Duration::from_secs(20))
            .expect("the scan emits one event");
        self.app.unlisten(listener);
        let wire: serde_json::Value = serde_json::from_str(&payload).expect("json");
        wire["outcome"].as_str().expect("outcome").to_owned()
    }

    fn unfinished(&self) -> bool {
        glossary_import_scan_unfinished(self.app.handle().clone()).expect("read the pending scans")
    }

    /// Closes the Work and opens it again from its folder, as the next launch does.
    fn reopen(&self) {
        let state = self.app.state::<OpenWorkState>();
        let mut guard = state.lock().expect("open work");
        let closed = guard.take().expect("a Work is open");
        let indexed = IndexedWork {
            work_id: closed.meta.work_id.clone(),
            atproj_path: closed.dir.clone(),
            name: closed.meta.name.clone(),
            source_lang: closed.meta.source_lang.clone(),
            genre: closed.meta.genre.clone(),
            created_at: closed.meta.created_at.clone(),
            updated_at: closed.meta.updated_at.clone(),
            chapter_count: closed.meta.chapter_count,
            status: closed.meta.status.clone(),
            status_is_override: closed.meta.status_is_override,
            chapter_done_count: closed.meta.chapter_done_count,
        };
        closed.store.close();
        *guard = Some(
            open_work(&self.work_id, Some(&indexed)).unwrap_or_else(|e| panic!("reopen: {e:?}")),
        );
    }

    fn finish(self) {
        *self.app.state::<OpenWorkState>().lock().expect("open work") = None;
        let root = self.root.clone();
        drop(self);
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn a_completed_import_scan_is_not_reported_as_unfinished() {
    let fx = scan_app("scan-completed");
    fx.manage_global();

    assert_eq!(fx.scan(), "completed");

    assert!(!fx.unfinished());
    fx.reopen();
    assert!(!fx.unfinished());
    fx.finish();
}

#[test]
fn a_failed_import_scan_stays_unfinished_until_a_rescan_completes() {
    let fx = scan_app("scan-failed");

    assert_eq!(fx.scan(), "scan_failed", "no global.db is managed yet");
    assert!(fx.unfinished());

    fx.manage_global();
    let result = rescan_open_work_glossary_superseding(
        &fx.app.state::<ImportScanGeneration>(),
        &fx.app.state::<OpenWorkState>(),
        &fx.app.state::<Store>(),
        &fx.app.state::<DictLayers>(),
    )
    .expect("rescan");
    assert_eq!(result.outcome, "completed");
    assert!(!fx.unfinished());
    fx.finish();
}

#[test]
fn an_import_scan_with_one_unreadable_chapter_stays_unfinished() {
    let fx = scan_app("scan-chapter-failed");
    fx.manage_global();
    fx.app
        .state::<OpenWorkState>()
        .lock()
        .expect("open work")
        .as_ref()
        .expect("a Work is open")
        .store
        .write(|tx| {
            tx.execute_batch("ALTER TABLE segment RENAME TO segment_hidden")?;
            Ok(())
        })
        .expect("hide the segment table");

    assert_eq!(fx.scan(), "scan_failed");

    assert!(fx.unfinished());
    fx.finish();
}

#[test]
fn a_scan_that_never_ran_is_still_unfinished_after_the_work_is_reopened() {
    let fx = scan_app("scan-quit");
    fx.reopen();
    assert!(fx.unfinished());
    fx.finish();
}
