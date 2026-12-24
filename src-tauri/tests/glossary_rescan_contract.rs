//! Rescan of the open Work: the undecided import-scan candidates are replaced by what the
//! current rules produce, and nothing is touched unless every Chapter scanned to completion.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use thoixao_lib::commands::chapter::{delete_chapter, merge_chapters, split_chapter_at_segment};
use thoixao_lib::commands::project::{
    OpenWork, OpenWorkState, create_work_from_text, rescan_open_work_glossary,
};
use thoixao_lib::core::dict::DictLayers;
use thoixao_lib::core::glossary::scan::ScanCandidate;
use thoixao_lib::core::glossary::{
    Category, approve_candidate, has_scan_pending, insert_import_scan_candidates,
    pending_candidates,
};
use thoixao_lib::core::i18n::MessageKey;
use thoixao_lib::core::store::{Store, StoreSpec};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "thoixao-glossary-rescan-{}-{tag}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("tao {}: {e}", dir.display()));
    dir
}

fn han(plane: u32, i: u32) -> char {
    char::from_u32(0x4E00 + plane * 0x400 + i).expect("code point hop le")
}

fn candidate(term: &str) -> ScanCandidate {
    ScanCandidate {
        source_term: term.to_owned(),
        occurrence_count: 9,
        context_example: "x".to_owned(),
    }
}

fn work_text() -> String {
    (1..=8)
        .map(|i| format!("{}法輪功{}。", han(0, i), han(1, i)))
        .collect::<Vec<_>>()
        .join("\n")
}

struct Fixture {
    root: PathBuf,
    global: Store,
    state: OpenWorkState,
}

fn fixture(tag: &str) -> Fixture {
    let root = temp_dir(tag);
    let global = Store::open(StoreSpec::global(root.join("global.db"))).expect("mo global.db");
    let open: OpenWork = create_work_from_text(&root, tag, "zh", "", work_text())
        .unwrap_or_else(|e| panic!("tao Tac pham that bai: {e:?}"));
    Fixture {
        root,
        global,
        state: Mutex::new(Some(open)),
    }
}

impl Fixture {
    fn with_store<T>(&self, f: impl FnOnce(&Store) -> T) -> T {
        let guard = self.state.lock().expect("khoa");
        f(&guard.as_ref().expect("Tac pham dang mo").store)
    }

    fn pending_terms(&self) -> Vec<String> {
        let mut terms: Vec<String> = self.with_store(|store| {
            pending_candidates(store)
                .expect("doc bang cho")
                .into_iter()
                .map(|c| c.source_term)
                .collect()
        });
        terms.sort();
        terms
    }

    fn scan_pending(&self) -> bool {
        self.with_store(|store| has_scan_pending(store).expect("read glossary_scan_pending"))
    }

    fn ids(&self, sql: &'static str) -> Vec<i64> {
        self.with_store(|store| {
            store
                .read(move |conn| {
                    let mut stmt = conn.prepare(sql)?;
                    let rows = stmt.query_map([], |row| row.get(0))?;
                    rows.collect()
                })
                .expect("read ids")
        })
    }

    fn waiting(&self) -> Vec<i64> {
        self.ids("SELECT chapter_id FROM glossary_scan_pending ORDER BY chapter_id")
    }

    fn stop_waiting(&self, chapter_id: i64) {
        self.with_store(|store| {
            store
                .write(move |tx| {
                    tx.execute(
                        "DELETE FROM glossary_scan_pending WHERE chapter_id = ?1",
                        [chapter_id],
                    )
                })
                .expect("clear one row")
        });
    }

    fn split_at_fifth_sentence(&self) -> (i64, i64) {
        let segments = self.ids("SELECT id FROM segment ORDER BY ord, id");
        split_chapter_at_segment(self.state.lock().expect("khoa").as_mut(), segments[4])
            .expect("split");
        let chapters = self.ids("SELECT id FROM chapter ORDER BY ord");
        assert_eq!(chapters.len(), 2);
        (chapters[0], chapters[1])
    }

    fn finish(self) {
        drop(self.state);
        drop(self.global);
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_rescan_swaps_stale_fragments_for_the_longest_phrase_and_leaves_decided_rows_alone() {
    let fx = fixture("success");
    fx.with_store(|store| {
        insert_import_scan_candidates(store, &[candidate("輪功"), candidate("國鎮")])
            .expect("chen ung vien cu");
        let id = pending_candidates(store)
            .expect("doc")
            .into_iter()
            .find(|c| c.source_term == "國鎮")
            .expect("co 國鎮")
            .id;
        approve_candidate(store, id, Some("Quoc Tran"), Category::Other).expect("nhan 國鎮");
    });
    let before_decided: (String, Option<String>) = fx.with_store(|store| {
        store
            .read(|conn| {
                conn.query_row(
                    "SELECT source_term, resolution FROM glossary_candidate WHERE source_term = '國鎮'",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
            })
            .expect("doc hang da nhan")
    });

    let result = rescan_open_work_glossary(&fx.state, &fx.global, &DictLayers::empty(), &|| true)
        .expect("quet lai");

    assert_eq!(result.outcome, "completed");
    assert_eq!(result.removed, 1, "{result:?}");
    let pending = fx.pending_terms();
    assert!(pending.contains(&"法輪功".to_owned()), "{pending:?}");
    assert!(!pending.contains(&"輪功".to_owned()), "{pending:?}");
    assert_eq!(i64::try_from(pending.len()).unwrap(), result.inserted);
    let after_decided: (String, Option<String>) = fx.with_store(|store| {
        store
            .read(|conn| {
                conn.query_row(
                    "SELECT source_term, resolution FROM glossary_candidate WHERE source_term = '國鎮'",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
            })
            .expect("doc lai hang da nhan")
    });
    assert_eq!(before_decided, after_decided);
    fx.finish();
}

#[test]
fn a_failing_dictionary_layer_writes_and_deletes_nothing() {
    let fx = fixture("inconclusive");
    fx.with_store(|store| {
        insert_import_scan_candidates(store, &[candidate("輪功")]).expect("chen ung vien cu");
    });
    let dict_dir = fx.root.join("dict");
    fs::create_dir_all(&dict_dir).expect("tao thu muc tu dien");
    fs::write(dict_dir.join("broken.db"), b"not a sqlite database").expect("ghi lop hong");
    let layers = DictLayers::open(&dict_dir);
    assert!(!layers.skipped().is_empty(), "lop hong phai bi bo qua");

    let before = fx.pending_terms();
    let result = rescan_open_work_glossary(&fx.state, &fx.global, &layers, &|| true)
        .expect("quet lai tra ket qua");

    assert_eq!(result.outcome, "dictionary_inconclusive");
    assert_eq!((result.inserted, result.removed), (0, 0));
    assert_eq!(fx.pending_terms(), before);
    fx.finish();
}

#[test]
fn a_rescan_without_an_open_work_fails_with_a_coded_error() {
    let root = temp_dir("no-work");
    let global = Store::open(StoreSpec::global(root.join("global.db"))).expect("mo global.db");
    let state: OpenWorkState = Mutex::new(None);

    let err = rescan_open_work_glossary(&state, &global, &DictLayers::empty(), &|| true)
        .expect_err("khong co Tac pham nao dang mo");

    assert_eq!(err.message_key(), MessageKey::WorkNoneOpen);
    drop(global);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn only_a_completed_rescan_ends_the_wait_for_an_import_scan() {
    let fx = fixture("pending");
    assert!(fx.scan_pending(), "the import itself records the wait");

    let cancelled =
        rescan_open_work_glossary(&fx.state, &fx.global, &DictLayers::empty(), &|| false)
            .expect("cancelled rescan");
    assert_eq!(cancelled.outcome, "cancelled");
    assert!(fx.scan_pending());

    fx.split_at_fifth_sentence();
    let done = rescan_open_work_glossary(&fx.state, &fx.global, &DictLayers::empty(), &|| true)
        .expect("rescan");
    assert_eq!(done.outcome, "completed");
    assert_eq!(fx.waiting(), Vec::<i64>::new());
    fx.finish();
}

#[test]
fn the_wait_for_a_scan_follows_the_text_when_chapters_are_split_and_merged() {
    let fx = fixture("pending-regroup");
    let (first, second) = fx.split_at_fifth_sentence();
    assert_eq!(fx.waiting(), vec![first, second]);

    fx.stop_waiting(first);
    merge_chapters(fx.state.lock().expect("khoa").as_mut(), &[first, second]).expect("merge");
    assert_eq!(
        fx.waiting(),
        vec![first],
        "the merged Chapter holds text that was never scanned"
    );

    fx.stop_waiting(first);
    fx.split_at_fifth_sentence();
    assert_eq!(fx.waiting(), Vec::<i64>::new());
    fx.finish();
}

#[test]
fn deleting_the_only_unscanned_chapter_ends_the_wait() {
    let fx = fixture("pending-delete");
    let (first, second) = fx.split_at_fifth_sentence();
    fx.stop_waiting(first);

    delete_chapter(&mut fx.state.lock().expect("khoa"), second).expect("delete");

    assert_eq!(fx.waiting(), Vec::<i64>::new());
    fx.finish();
}

#[test]
fn a_work_from_an_earlier_build_opens_without_claiming_an_unfinished_scan() {
    let dir = temp_dir("pending-migration");
    let db = dir.join("project.db");
    let mut spec = StoreSpec::project(db.clone());
    let before = spec.migrations.iter().position(|m| m.to_version == 47);
    spec.migrations = &spec.migrations[..before.expect("step 47")];
    let old = Store::open(spec).expect("a Work at version 46");
    old.write(|tx| {
        tx.execute(
            "INSERT INTO chapter (ord, title, source_text, status, created_at, updated_at) \
             VALUES (1, NULL, 'x', 'not_started', 'x', 'x')",
            [],
        )
    })
    .expect("a Chapter");
    old.close();

    let store = Store::open(StoreSpec::project(db)).expect("migrate");

    assert_eq!(store.schema_version(), 47);
    assert!(!has_scan_pending(&store).expect("read"));
    store.close();
    let _ = fs::remove_dir_all(&dir);
}
