//! The Work-tier Translation Memory is written exactly at the draft -> confirmed
//! transition, as a pair independent of `segment.id` (FR56, AD-6, AD-31).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::Manager as _;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use thoixao_lib::commands::project::{
    OpenWork, OpenWorkState, confirm_bilingual_import, create_work_from_text,
    stash_pending_import_source_for,
};
use thoixao_lib::commands::segment::{
    SegmentTargetEdit, TRANSLATION_ORIGIN_BILINGUAL_IMPORT, TRANSLATION_ORIGIN_OTHER,
    TRANSLATION_ORIGIN_SELF, TmPrefillStatus, confirm_segment, flush_segment_targets,
    merge_segments, promote_ai_translation, read_open_chapter_segments, split_segment, wire,
};
use thoixao_lib::core::i18n::MessageKey;
use thoixao_lib::core::scope::ScopeResolver;
use thoixao_lib::core::segment::import::import_bilingual_file;
use thoixao_lib::core::store::{GLOBAL_MIGRATIONS, Store, StoreSpec, Transaction};
use thoixao_lib::core::tm::{
    PairOrigin, PairSide, TmPair, TmSidePolicy, TmStoreError, TmTier, pairs_for_source,
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("thoixao-tm-{}-{}-{}", std::process::id(), tag, n));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("tao {}: {e}", dir.display()));
    dir
}

struct DirGuard(PathBuf);

impl Drop for DirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(Path::new(&self.0));
    }
}

/// `(id, source_text, target_text, translation_origin, created_at)` of every `tm_unit` row.
type TmRow = (i64, String, String, String, String);

fn tm_rows(open: &OpenWork) -> Vec<TmRow> {
    open.store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, source_text, target_text, translation_origin, created_at FROM tm_unit ORDER BY id",
            )?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .expect("doc tm_unit")
}

fn pairs(open: &OpenWork) -> Vec<(String, String)> {
    tm_rows(open).into_iter().map(|r| (r.1, r.2)).collect()
}

fn segment_ids(open: &OpenWork) -> (i64, Vec<i64>) {
    let chapter = read_open_chapter_segments(Some(open)).expect("nap chuong");
    (
        chapter.chapter_id,
        chapter.segments.iter().map(|s| s.id).collect(),
    )
}

fn source_of(open: &OpenWork, id: i64) -> String {
    open.store
        .read(move |conn| {
            conn.query_row("SELECT source_text FROM segment WHERE id = ?1", [id], |r| {
                r.get(0)
            })
        })
        .expect("doc source_text")
}

fn state_of(open: &OpenWork, id: i64) -> (String, String, i64) {
    open.store
        .read(move |conn| {
            let (status, pair_origin): (String, String) = conn.query_row(
                "SELECT status, translation_origin FROM segment WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            let versions: i64 = conn.query_row(
                "SELECT COUNT(*) FROM segment_version WHERE segment_id = ?1",
                [id],
                |r| r.get(0),
            )?;
            Ok((status, pair_origin, versions))
        })
        .expect("doc trang thai")
}

fn type_text(open: &OpenWork, chapter_id: i64, id: i64, text: &str) {
    flush_segment_targets(
        Some(open),
        chapter_id,
        &[SegmentTargetEdit {
            id,
            target_text: text.to_owned(),
        }],
    )
    .expect("ghi lo that bai");
}

fn set_role(open: &OpenWork, id: i64, role: &'static str) {
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute("UPDATE segment SET role = ?1 WHERE id = ?2", (role, id))
        })
        .expect("dat role that bai");
}

fn work(tag: &str, text: &str) -> (PathBuf, OpenWork) {
    let root = temp_dir(tag);
    let open = create_work_from_text(&root, tag, "zh", "", text.to_owned()).expect("tao tac pham");
    (root, open)
}

#[test]
fn the_first_confirm_writes_one_pair_with_the_origin_written_to_the_segment() {
    let (root, open) = work("first", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    type_text(&open, chapter_id, id, "Ban dich B.");
    assert!(tm_rows(&open).is_empty(), "go chu khong ghi cap nao");

    confirm_segment(Some(&open), id).expect("xac nhan");

    let rows = tm_rows(&open);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].1, source_of(&open, id));
    assert_eq!(rows[0].2, "Ban dich B.");
    assert_eq!(
        rows[0].3,
        state_of(&open, id).1,
        "origin cua cap la origin vua ghi vao segment"
    );
    assert!(!rows[0].3.is_empty());
    assert!(!rows[0].4.is_empty());
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn confirming_again_without_an_edit_writes_no_pair_and_no_version() {
    let (root, open) = work("again", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    type_text(&open, chapter_id, ids[0], "B");
    confirm_segment(Some(&open), ids[0]).expect("xac nhan");
    let before = tm_rows(&open);

    let outcome = confirm_segment(Some(&open), ids[0]).expect("xac nhan lai");

    assert!(!outcome.version_created);
    assert_eq!(tm_rows(&open), before);
    assert_eq!(state_of(&open, ids[0]).2, 1);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn editing_then_reconfirming_adds_a_pair_and_leaves_the_first_one_untouched() {
    let (root, open) = work("edit", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    let source = source_of(&open, id);
    type_text(&open, chapter_id, id, "B");
    confirm_segment(Some(&open), id).expect("xac nhan B");
    let first = tm_rows(&open);

    type_text(&open, chapter_id, id, "C");
    assert_eq!(
        state_of(&open, id).0,
        "draft",
        "sua mot segment da ky dua no ve nhap"
    );
    confirm_segment(Some(&open), id).expect("xac nhan C");

    let rows = tm_rows(&open);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], first[0], "hang dau khong bi sua");
    assert_eq!(
        (rows[1].1.as_str(), rows[1].2.as_str()),
        (source.as_str(), "C")
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_same_pair_confirmed_twice_over_a_detour_is_stored_three_times() {
    let (root, open) = work("dup", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    let source = source_of(&open, id);
    for text in ["B", "C", "B"] {
        type_text(&open, chapter_id, id, text);
        confirm_segment(Some(&open), id).expect("xac nhan");
    }

    let got = pairs(&open);
    assert_eq!(got.len(), 3);
    assert_eq!(
        got.iter()
            .filter(|p| **p == (source.clone(), "B".to_owned()))
            .count(),
        2
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn an_empty_or_whitespace_target_is_refused_and_writes_no_pair() {
    let (root, open) = work("empty", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    for text in ["", "  "] {
        type_text(&open, chapter_id, id, text);
        let err = confirm_segment(Some(&open), id).expect_err("phai bi tu choi");
        assert_eq!(err.message_key(), MessageKey::SegmentNothingToConfirm);
    }
    assert!(tm_rows(&open).is_empty());
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_missing_or_retired_segment_writes_no_pair() {
    let (root, open) = work("gone", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    type_text(&open, chapter_id, ids[1], "B");
    merge_segments(Some(&open), ids[1]).expect("gop");

    let retired = confirm_segment(Some(&open), ids[1]).expect_err("segment da ve huu");
    assert_eq!(retired.message_key(), MessageKey::SegmentRetired);
    let missing = confirm_segment(Some(&open), 9_999_999).expect_err("segment khong co");
    assert_eq!(missing.message_key(), MessageKey::SegmentNotFound);
    assert!(tm_rows(&open).is_empty());
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn merging_or_splitting_prose_after_confirm_leaves_every_pair_byte_identical() {
    let (root, open) = work("regroup", "一。二。三。四。");
    let (chapter_id, ids) = segment_ids(&open);
    for (i, id) in ids.iter().take(3).enumerate() {
        type_text(&open, chapter_id, *id, &format!("Ban dich {i}"));
        confirm_segment(Some(&open), *id).expect("xac nhan");
    }
    let before = tm_rows(&open);
    assert_eq!(before.len(), 3);

    let merged = merge_segments(Some(&open), ids[1]).expect("gop");
    assert_eq!(
        tm_rows(&open),
        before,
        "gop ve huu hang segment nhung khong cham cap"
    );

    let new_id = merged.new_segments[0].id;
    split_segment(Some(&open), new_id, vec![1]).expect("tach");
    assert_eq!(
        tm_rows(&open),
        before,
        "tach ve huu hang segment nhung khong cham cap"
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn alt_and_caption_segments_write_pairs_like_prose() {
    let (root, open) = work("roles", "一。二。三。");
    let (chapter_id, ids) = segment_ids(&open);
    set_role(&open, ids[0], "alt");
    set_role(&open, ids[1], "caption");
    for (i, id) in ids.iter().take(2).enumerate() {
        type_text(&open, chapter_id, *id, &format!("Vai {i}"));
        confirm_segment(Some(&open), *id).expect("xac nhan");
    }

    let got = pairs(&open);
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].0, source_of(&open, ids[0]));
    assert_eq!(got[1].1, "Vai 1");
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn merging_or_splitting_with_a_role_segment_is_refused_and_writes_nothing() {
    let (root, open) = work("role-refuse", "一。二。三。");
    let (_, ids) = segment_ids(&open);
    set_role(&open, ids[1], "caption");
    let rows_before = || -> Vec<(i64, Option<String>, bool)> {
        open.store
            .read(|conn| {
                let mut stmt = conn
                    .prepare("SELECT id, role, retired_at IS NOT NULL FROM segment ORDER BY id")?;
                let rows = stmt
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(rows)
            })
            .expect("doc segment")
    };
    let before = rows_before();

    for (label, result) in [
        ("gop voi hang tren", merge_segments(Some(&open), ids[1])),
        (
            "gop hang duoi vao hang vai",
            merge_segments(Some(&open), ids[2]),
        ),
        ("tach", split_segment(Some(&open), ids[1], vec![1])),
    ] {
        let err = result.expect_err(label);
        assert_eq!(err.code(), "segment.has_role", "{label}");
        assert_eq!(err.message_key(), MessageKey::SegmentHasRole, "{label}");
        assert!(!err.retryable(), "{label}");
    }
    assert_eq!(rows_before(), before, "khong hang nao bi ve huu hay them");
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn promoting_onto_a_confirmed_segment_returns_it_to_draft_and_the_next_confirm_writes_a_pair() {
    let (root, open) = work("promote", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    type_text(&open, chapter_id, id, "B");
    confirm_segment(Some(&open), id).expect("xac nhan");
    assert_eq!(tm_rows(&open).len(), 1);

    let out = promote_ai_translation(Some(&open), id, "AI van ban", false).expect("nang");

    assert!(!out.needs_confirmation);
    assert_eq!(out.status, "draft");
    assert_eq!(out.translation_origin, TRANSLATION_ORIGIN_OTHER);
    let (status, pair_origin, _) = state_of(&open, id);
    assert_eq!(
        (status.as_str(), pair_origin.as_str()),
        ("draft", TRANSLATION_ORIGIN_OTHER)
    );
    assert_eq!(tm_rows(&open).len(), 1, "nang cap khong ghi cap");

    confirm_segment(Some(&open), id).expect("xac nhan lai");
    let got = pairs(&open);
    assert_eq!(got.len(), 2);
    assert_eq!(got[1].1, "AI van ban");
    assert_eq!(tm_rows(&open)[1].3, TRANSLATION_ORIGIN_OTHER);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_held_back_promote_writes_nothing_and_keeps_the_status() {
    let (root, open) = work("held", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    type_text(&open, chapter_id, id, "Chua ky");
    let before = state_of(&open, id);

    let out = promote_ai_translation(Some(&open), id, "AI van ban", false).expect("nang");

    assert!(out.needs_confirmation);
    assert_eq!(out.status, "draft");
    assert_eq!(state_of(&open, id), before);
    assert!(tm_rows(&open).is_empty());
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_failing_pair_insert_rolls_the_whole_confirm_back() {
    let (root, open) = work("rollback", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    type_text(&open, chapter_id, id, "B");
    open.store
        .write(|tx: &Transaction<'_>| {
            tx.execute_batch(
                "CREATE TRIGGER tm_unit_refuse BEFORE INSERT ON tm_unit \
                 BEGIN SELECT RAISE(ABORT, 'tm refused'); END;",
            )
        })
        .expect("dat trigger");

    confirm_segment(Some(&open), id).expect_err("insert tm hong thi confirm hong");

    assert_eq!(state_of(&open, id), ("draft".to_owned(), String::new(), 0));
    assert!(tm_rows(&open).is_empty());
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn tm_unit_carries_no_reference_to_segment_chapter_or_position() {
    let (root, open) = work("schema", "一。");
    let cols: Vec<String> = open
        .store
        .read(|conn| {
            let mut stmt =
                conn.prepare("SELECT name FROM pragma_table_info('tm_unit') ORDER BY cid")?;
            let rows = stmt
                .query_map([], |r| r.get(0))?
                .collect::<Result<Vec<String>, _>>()?;
            Ok(rows)
        })
        .expect("doc cot");
    assert_eq!(
        cols,
        [
            "id",
            "source_text",
            "target_text",
            "translation_origin",
            "created_at"
        ]
    );
    let fks: i64 = open
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM pragma_foreign_key_list('tm_unit')",
                [],
                |r| r.get(0),
            )
        })
        .expect("doc fk");
    assert_eq!(fks, 0);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_wire_confirm_writes_the_pair_through_the_command_shell() {
    let dir = temp_dir("wire");
    let open = create_work_from_text(&dir, "wire", "en", "", "A dragon roared.".to_owned())
        .expect("tao tac pham");
    let app: tauri::App<MockRuntime> = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("dung app");
    app.manage(OpenWorkState::new(Some(open)));
    let _guard = DirGuard(dir);

    let id = {
        let state = app.state::<OpenWorkState>();
        let guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let open = guard.as_ref().expect("dang mo");
        let (chapter_id, ids) = segment_ids(open);
        type_text(open, chapter_id, ids[0], "Rong gam.");
        ids[0]
    };

    let outcome = wire::confirm_segment(app.handle().clone(), id).expect("xac nhan");
    assert!(outcome.version_created);

    let state = app.state::<OpenWorkState>();
    let guard = state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rows = pairs(guard.as_ref().expect("dang mo"));
    assert_eq!(
        rows,
        [("A dragon roared.".to_owned(), "Rong gam.".to_owned())]
    );
}

fn bilingual_work(tag: &str, rows: usize) -> (PathBuf, OpenWork) {
    let root = temp_dir(tag);
    let csv: String = (0..rows)
        .map(|i| format!("Nguon {i}.,Dich {i}.\n"))
        .collect();
    let path = root.join("song-ngu.csv");
    fs::write(&path, csv).expect("ghi csv");
    let shape = import_bilingual_file(&path).expect("doc csv");
    let state = std::sync::Mutex::new(None);
    stash_pending_import_source_for(&state, shape, None, None);
    let open = confirm_bilingual_import(
        &root,
        &state,
        tag,
        "en",
        "",
        "UTF-8",
        Vec::new(),
        None,
        0,
        1,
        false,
        Vec::new(),
        None,
    )
    .expect("tao tac pham song ngu");
    (root, open)
}

#[test]
fn a_typed_then_confirmed_pair_is_mine() {
    let (root, open) = work("typed-self", "一。");
    let (chapter_id, ids) = segment_ids(&open);
    type_text(&open, chapter_id, ids[0], "B");
    confirm_segment(Some(&open), ids[0]).expect("xac nhan");
    assert_eq!(tm_rows(&open)[0].3, TRANSLATION_ORIGIN_SELF);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_verbatim_bilingual_confirm_keeps_the_bilingual_import_origin() {
    let (root, open) = bilingual_work("bi-verbatim", 1);
    let (_, ids) = segment_ids(&open);
    confirm_segment(Some(&open), ids[0]).expect("xac nhan");
    let rows = tm_rows(&open);
    assert_eq!(
        (rows[0].2.as_str(), rows[0].3.as_str()),
        ("Dich 0.", TRANSLATION_ORIGIN_BILINGUAL_IMPORT)
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_rewritten_bilingual_confirm_is_mine() {
    let (root, open) = bilingual_work("bi-rewrite", 1);
    let (chapter_id, ids) = segment_ids(&open);
    type_text(&open, chapter_id, ids[0], "C");
    confirm_segment(Some(&open), ids[0]).expect("xac nhan");
    let rows = tm_rows(&open);
    assert_eq!(
        (rows[0].2.as_str(), rows[0].3.as_str()),
        ("C", TRANSLATION_ORIGIN_SELF)
    );
    assert_eq!(state_of(&open, ids[0]).1, TRANSLATION_ORIGIN_SELF);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn an_ai_promoted_sentence_is_other_verbatim_and_mine_when_rewritten() {
    let (root, open) = work("other-two", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    for id in [ids[0], ids[1]] {
        promote_ai_translation(Some(&open), id, "B", false).expect("nang");
    }
    confirm_segment(Some(&open), ids[0]).expect("nguyen van");
    type_text(&open, chapter_id, ids[1], "C");
    confirm_segment(Some(&open), ids[1]).expect("viet lai");
    let rows = tm_rows(&open);
    assert_eq!(
        (rows[0].2.as_str(), rows[0].3.as_str()),
        ("B", TRANSLATION_ORIGIN_OTHER)
    );
    assert_eq!(
        (rows[1].2.as_str(), rows[1].3.as_str()),
        ("C", TRANSLATION_ORIGIN_SELF)
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn an_edited_bilingual_work_writes_one_pair_per_confirm_each_with_its_own_origin() {
    let (root, open) = bilingual_work("bi-many", 60);
    let (chapter_id, ids) = segment_ids(&open);
    assert_eq!(ids.len(), 60);
    for (i, id) in ids.iter().enumerate() {
        if i % 3 == 0 {
            type_text(&open, chapter_id, *id, &format!("Viet lai {i}."));
        }
        confirm_segment(Some(&open), *id).expect("xac nhan");
    }
    let rows = tm_rows(&open);
    assert_eq!(rows.len(), 60, "khong cap nao bi bo");
    for (i, row) in rows.iter().enumerate() {
        if i % 3 == 0 {
            assert_eq!(
                (row.2.clone(), row.3.as_str()),
                (format!("Viet lai {i}."), TRANSLATION_ORIGIN_SELF),
                "cau {i}"
            );
        } else {
            assert_eq!(
                (row.2.clone(), row.3.as_str()),
                (format!("Dich {i}."), TRANSLATION_ORIGIN_BILINGUAL_IMPORT),
                "cau {i}"
            );
        }
    }
    drop(open);
    let _ = fs::remove_dir_all(root);
}

fn set_baseline(open: &OpenWork, id: i64, text: &'static str, pair_origin: &'static str) {
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET baseline_target_text = ?1, baseline_translation_origin = ?2 WHERE id = ?3",
                (text, pair_origin, id),
            )
        })
        .expect("dat moc that bai");
}

fn indexed_of(open: &OpenWork) -> thoixao_lib::core::library::indexer::IndexedWork {
    thoixao_lib::core::library::indexer::IndexedWork {
        work_id: open.meta.work_id.clone(),
        atproj_path: open.dir.clone(),
        name: open.meta.name.clone(),
        source_lang: open.meta.source_lang.clone(),
        genre: open.meta.genre.clone(),
        created_at: open.meta.created_at.clone(),
        updated_at: open.meta.updated_at.clone(),
        chapter_count: open.meta.chapter_count,
        status: open.meta.status.clone(),
        status_is_override: open.meta.status_is_override,
        chapter_done_count: open.meta.chapter_done_count,
    }
}

fn reopen(open: OpenWork) -> OpenWork {
    let indexed = indexed_of(&open);
    drop(open);
    thoixao_lib::commands::project::open_work(&indexed.work_id, Some(&indexed))
        .expect("mo lai tac pham")
}

#[test]
fn an_out_of_set_baseline_origin_on_unchanged_text_is_refused_and_writes_nothing() {
    let (root, open) = bilingual_work("bad-baseline", 1);
    let (_, ids) = segment_ids(&open);
    let first = ids[0];
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET baseline_translation_origin = 'unknown' WHERE id = ?1",
                [first],
            )
        })
        .expect("dung fixture");
    let before = state_of(&open, ids[0]);
    let err = confirm_segment(Some(&open), ids[0]).expect_err("phai tu choi");
    assert_eq!(err.code(), "segment.unknown_translation_origin");
    assert!(
        tm_rows(&open).is_empty(),
        "khong cap nao voi origin ngoai tap"
    );
    assert_eq!(state_of(&open, ids[0]), before);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_rewrite_flushed_before_a_chapter_reload_and_an_app_restart_is_still_mine() {
    let (root, open) = bilingual_work("reload", 1);
    let (chapter_id, ids) = segment_ids(&open);
    type_text(&open, chapter_id, ids[0], "C");

    let chapter = read_open_chapter_segments(Some(&open)).expect("nap lai chuong");
    assert_eq!(chapter.segments[0].target_text, "C");
    let open = reopen(open);

    confirm_segment(Some(&open), ids[0]).expect("xac nhan");
    let rows = tm_rows(&open);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].2.as_str(), rows[0].3.as_str()),
        ("C", TRANSLATION_ORIGIN_SELF)
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn merging_two_rewritten_unconfirmed_bilingual_drafts_then_confirming_is_mine() {
    let (root, open) = bilingual_work("merge-rewritten", 2);
    let (chapter_id, ids) = segment_ids(&open);
    type_text(&open, chapter_id, ids[0], "Viet lai mot.");
    type_text(&open, chapter_id, ids[1], "Viet lai hai.");

    let merged = merge_segments(Some(&open), ids[1]).expect("gop");
    let merged_id = merged.new_segments[0].id;
    confirm_segment(Some(&open), merged_id).expect("xac nhan");

    let rows = tm_rows(&open);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].3, TRANSLATION_ORIGIN_SELF);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn merging_two_verbatim_bilingual_drafts_keeps_the_bilingual_import_origin() {
    let (root, open) = bilingual_work("merge-verbatim", 2);
    let (_, ids) = segment_ids(&open);

    let merged = merge_segments(Some(&open), ids[1]).expect("gop");
    confirm_segment(Some(&open), merged.new_segments[0].id).expect("xac nhan");

    assert_eq!(tm_rows(&open)[0].3, TRANSLATION_ORIGIN_BILINGUAL_IMPORT);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn restoring_an_older_version_then_confirming_unchanged_takes_that_versions_origin_not_the_baseline()
 {
    let (root, open) = work("restore-baseline", "一。二。");
    let (chapter_id, ids) = segment_ids(&open);
    let id = ids[0];
    type_text(&open, chapter_id, id, "A");
    confirm_segment(Some(&open), id).expect("xac nhan A");
    type_text(&open, chapter_id, id, "C");
    confirm_segment(Some(&open), id).expect("xac nhan C");
    set_baseline(&open, id, "C", TRANSLATION_ORIGIN_SELF);
    let version_a: i64 = open
        .store
        .read(move |conn| {
            conn.query_row(
                "SELECT id FROM segment_version WHERE segment_id = ?1 AND target_text = 'A'",
                [id],
                |r| r.get(0),
            )
        })
        .expect("tim phien ban A");

    thoixao_lib::commands::segment::restore_segment_version(Some(&open), id, version_a, false)
        .expect("khoi phuc");
    confirm_segment(Some(&open), id).expect("xac nhan sau khoi phuc");

    let rows = tm_rows(&open);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        (rows[2].2.as_str(), rows[2].3.as_str()),
        ("A", TRANSLATION_ORIGIN_SELF)
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_row_typed_before_step_28_is_mine_after_migration_when_confirmed_unchanged() {
    let (root, open) = work("migrated", "一。");
    let (chapter_id, ids) = segment_ids(&open);
    type_text(&open, chapter_id, ids[0], "Viet truoc buoc 28.");
    open.store
        .write(|tx: &Transaction<'_>| {
            tx.execute_batch(
                "ALTER TABLE segment DROP COLUMN baseline_target_text; \
                 ALTER TABLE segment DROP COLUMN baseline_translation_origin; \
                 DROP INDEX tm_unit_source_text; \
                 DROP INDEX idx_glossary_candidate_import_scan; DROP INDEX idx_glossary_candidate_review_harvest; CREATE UNIQUE INDEX idx_glossary_candidate_source_term ON glossary_candidate (source_term); ALTER TABLE glossary_candidate DROP COLUMN seen_count; ALTER TABLE glossary_candidate DROP COLUMN changed_count; ALTER TABLE glossary_candidate DROP COLUMN proposed_translation; ALTER TABLE glossary_candidate DROP COLUMN replaced_translation; DROP INDEX idx_prompt_set_kind_name; CREATE UNIQUE INDEX idx_prompt_set_name ON prompt_set (name); ALTER TABLE prompt_set DROP COLUMN kind; ALTER TABLE work DROP COLUMN chosen_proofread_prompt_set_name; ALTER TABLE work DROP COLUMN proofread_instruction_off; ALTER TABLE proof_scan DROP COLUMN instruction_set_name; ALTER TABLE proof_scan DROP COLUMN instruction_set_tier; ALTER TABLE work DROP COLUMN chosen_prompt_set_name; ALTER TABLE work DROP COLUMN tm_only_mine; DROP TABLE segment_unlinked; DROP TABLE proof_decision; DROP TABLE proof_scan; DROP TABLE proof_ignore; DROP TABLE review_decision; DROP TABLE alignment_member; DROP TABLE alignment_group; DROP TABLE review_row; DROP TABLE review_chapter; DROP TRIGGER segment_version_requires_translation_origin; ALTER TABLE segment_version DROP COLUMN translation_origin; \
                 DROP TRIGGER glossary_entry_edit_clears_unconfirm; DROP TRIGGER glossary_entry_lifecycle_is_one_way; ALTER TABLE glossary_entry DROP COLUMN pending_confirmed_at; CREATE TRIGGER glossary_entry_lifecycle_is_one_way BEFORE UPDATE OF translation ON glossary_entry WHEN OLD.translation IS NOT NULL AND NEW.translation IS NULL BEGIN SELECT RAISE(ABORT, 'glossary lifecycle is one-way'); END; DROP TABLE glossary_scan_pending; DROP TABLE chapter_deleted; DROP TABLE convention_ignore; DROP TABLE convention_rule; DELETE FROM schema_migration_log WHERE version IN (28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47); \
                 PRAGMA user_version = 27;",
            )
        })
        .expect("ha ve buoc 27");
    let open = reopen(open);
    assert_eq!(
        open.store.schema_version(),
        47,
        "mo lai phai chay buoc 28 den 47 that"
    );

    confirm_segment(Some(&open), ids[0]).expect("xac nhan");
    let rows = tm_rows(&open);
    assert_eq!(
        (rows[0].2.as_str(), rows[0].3.as_str()),
        ("Viet truoc buoc 28.", TRANSLATION_ORIGIN_SELF)
    );
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_step_28_backfill_copies_target_and_origin_into_the_baseline_of_every_row_retired_included() {
    let (root, open) = bilingual_work("migrated-backfill", 2);
    let (_, ids) = segment_ids(&open);
    let (draft, retired) = (ids[0], ids[1]);
    open.store
        .write(move |tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE segment SET target_text = 'Cu cua nguoi khac.', translation_origin = ?1, \
                 retired_at = '2026-08-12T00:00:00.000Z' WHERE id = ?2",
                (TRANSLATION_ORIGIN_OTHER, retired),
            )?;
            tx.execute_batch(
                "ALTER TABLE segment DROP COLUMN baseline_target_text; \
                 ALTER TABLE segment DROP COLUMN baseline_translation_origin; \
                 DROP INDEX tm_unit_source_text; \
                 DROP INDEX idx_glossary_candidate_import_scan; DROP INDEX idx_glossary_candidate_review_harvest; CREATE UNIQUE INDEX idx_glossary_candidate_source_term ON glossary_candidate (source_term); ALTER TABLE glossary_candidate DROP COLUMN seen_count; ALTER TABLE glossary_candidate DROP COLUMN changed_count; ALTER TABLE glossary_candidate DROP COLUMN proposed_translation; ALTER TABLE glossary_candidate DROP COLUMN replaced_translation; DROP INDEX idx_prompt_set_kind_name; CREATE UNIQUE INDEX idx_prompt_set_name ON prompt_set (name); ALTER TABLE prompt_set DROP COLUMN kind; ALTER TABLE work DROP COLUMN chosen_proofread_prompt_set_name; ALTER TABLE work DROP COLUMN proofread_instruction_off; ALTER TABLE proof_scan DROP COLUMN instruction_set_name; ALTER TABLE proof_scan DROP COLUMN instruction_set_tier; ALTER TABLE work DROP COLUMN chosen_prompt_set_name; ALTER TABLE work DROP COLUMN tm_only_mine; DROP TABLE segment_unlinked; DROP TABLE proof_decision; DROP TABLE proof_scan; DROP TABLE proof_ignore; DROP TABLE review_decision; DROP TABLE alignment_member; DROP TABLE alignment_group; DROP TABLE review_row; DROP TABLE review_chapter; DROP TRIGGER segment_version_requires_translation_origin; ALTER TABLE segment_version DROP COLUMN translation_origin; \
                 DROP TRIGGER glossary_entry_edit_clears_unconfirm; DROP TRIGGER glossary_entry_lifecycle_is_one_way; ALTER TABLE glossary_entry DROP COLUMN pending_confirmed_at; CREATE TRIGGER glossary_entry_lifecycle_is_one_way BEFORE UPDATE OF translation ON glossary_entry WHEN OLD.translation IS NOT NULL AND NEW.translation IS NULL BEGIN SELECT RAISE(ABORT, 'glossary lifecycle is one-way'); END; DROP TABLE glossary_scan_pending; DROP TABLE chapter_deleted; DROP TABLE convention_ignore; DROP TABLE convention_rule; DELETE FROM schema_migration_log WHERE version IN (28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47); \
                 PRAGMA user_version = 27;",
            )
        })
        .expect("ha ve buoc 27");
    let open = reopen(open);
    assert_eq!(open.store.schema_version(), 47);

    let rows: Vec<(i64, String, String, String, String)> = open
        .store
        .read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, target_text, translation_origin, baseline_target_text, \
                 baseline_translation_origin FROM segment ORDER BY id",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .expect("doc hang");
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter().any(|r| r.0 == retired),
        "hang da nghi huu phai nam trong phep doc"
    );
    for row in &rows {
        assert_eq!(
            (&row.3, &row.4),
            (&row.1, &row.2),
            "moc phai bang (target_text, translation_origin) o hang {}",
            row.0
        );
    }

    confirm_segment(Some(&open), draft).expect("xac nhan");
    let pairs = tm_rows(&open);
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].3, TRANSLATION_ORIGIN_BILINGUAL_IMPORT);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_pair_origin_projection_pins_all_three_values() {
    for (stored, pair_origin, side) in [
        (
            TRANSLATION_ORIGIN_SELF,
            PairOrigin::SelfTranslated,
            PairSide::Mine,
        ),
        (
            TRANSLATION_ORIGIN_OTHER,
            PairOrigin::Other,
            PairSide::Others,
        ),
        (
            TRANSLATION_ORIGIN_BILINGUAL_IMPORT,
            PairOrigin::BilingualImport,
            PairSide::Others,
        ),
    ] {
        assert_eq!(PairOrigin::from_stored(stored), Some(pair_origin));
        assert_eq!(pair_origin.as_str(), stored);
        assert_eq!(pair_origin.side(), side);
    }
    assert_eq!(PairOrigin::from_stored(""), None);
    assert_eq!(PairOrigin::from_stored("unknown"), None);
}

fn open_global_db(dir: &Path) -> Store {
    Store::open(StoreSpec::global(dir.join("global.db"))).expect("mo global.db")
}

fn seed(store: &Store, rows: &[(&str, &str, &str)]) {
    let rows: Vec<(String, String, String)> = rows
        .iter()
        .map(|(a, b, c)| ((*a).to_owned(), (*b).to_owned(), (*c).to_owned()))
        .collect();
    store
        .write(move |tx: &Transaction<'_>| {
            for (source, target, pair_origin) in &rows {
                tx.execute(
                    "INSERT INTO tm_unit (source_text, target_text, translation_origin, created_at) \
                     VALUES (?1, ?2, ?3, '2026-01-01T00:00:00.000Z')",
                    (source, target, pair_origin),
                )?;
            }
            Ok(())
        })
        .expect("gieo tm_unit");
}

fn lookup(
    global: &Store,
    open: Option<&OpenWork>,
    source: &str,
) -> Result<Vec<TmPair>, TmStoreError> {
    let resolver = open.map_or_else(ScopeResolver::global_only, |o| o.scope.clone());
    let policy = TmSidePolicy::from_work(open.map(|o| &o.store))?;
    Ok(
        pairs_for_source(&resolver, global, open.map(|o| &o.store), source, policy)?
            .into_parts()
            .0,
    )
}

fn shape(pairs: &[TmPair]) -> Vec<(&str, TmTier)> {
    pairs
        .iter()
        .map(|p| (p.target_text.as_str(), p.tier))
        .collect()
}

#[test]
fn both_tiers_hit_lists_work_then_global() {
    let (root, open) = work("dual-both", "一。");
    let global = open_global_db(&root);
    seed(&open.store, &[("S", "w", "self")]);
    seed(&global, &[("S", "g", "self")]);
    let got = lookup(&global, Some(&open), "S").expect("tra");
    assert_eq!(shape(&got), [("w", TmTier::Work), ("g", TmTier::Global)]);
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn origin_beats_tier_so_a_global_mine_pair_precedes_a_work_others_pair() {
    let (root, open) = work("dual-origin", "一。");
    let global = open_global_db(&root);
    seed(&open.store, &[("S", "w", "other")]);
    seed(&global, &[("S", "g", "self")]);
    let got = lookup(&global, Some(&open), "S").expect("tra");
    assert_eq!(shape(&got), [("g", TmTier::Global), ("w", TmTier::Work)]);
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn within_the_others_side_the_work_tier_comes_first() {
    let (root, open) = work("dual-side", "一。");
    let global = open_global_db(&root);
    seed(&open.store, &[("S", "w", "bilingual_import")]);
    seed(&global, &[("S", "g", "other")]);
    let got = lookup(&global, Some(&open), "S").expect("tra");
    assert_eq!(shape(&got), [("w", TmTier::Work), ("g", TmTier::Global)]);
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

fn seed_dated(store: &Store, rows: &[(&str, &str, &str, &str)]) {
    let rows: Vec<(String, String, String, String)> = rows
        .iter()
        .map(|(a, b, c, d)| {
            (
                (*a).to_owned(),
                (*b).to_owned(),
                (*c).to_owned(),
                (*d).to_owned(),
            )
        })
        .collect();
    store
        .write(move |tx: &Transaction<'_>| {
            for (source, target, pair_origin, created_at) in &rows {
                tx.execute(
                    "INSERT INTO tm_unit (source_text, target_text, translation_origin, created_at) \
                     VALUES (?1, ?2, ?3, ?4)",
                    (source, target, pair_origin, created_at),
                )?;
            }
            Ok(())
        })
        .expect("gieo tm_unit co ngay");
}

#[test]
fn same_side_and_tier_orders_newest_first_then_highest_id() {
    let (root, open) = work("dual-date", "一。");
    let global = open_global_db(&root);
    seed_dated(
        &open.store,
        &[
            ("S", "newest-low-id", "self", "2026-08-03T00:00:00.000Z"),
            ("T", "x", "self", "2026-08-03T00:00:00.000Z"),
            ("S", "oldest-high-id", "self", "2026-06-28T00:00:00.000Z"),
            ("S", "tie-high-id", "self", "2026-08-03T00:00:00.000Z"),
        ],
    );
    let got = lookup(&global, Some(&open), "S").expect("tra");
    assert_eq!(
        shape(&got),
        [
            ("tie-high-id", TmTier::Work),
            ("newest-low-id", TmTier::Work),
            ("oldest-high-id", TmTier::Work)
        ]
    );
    assert_eq!(got[2].created_at, "2026-06-28T00:00:00.000Z");
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn side_and_tier_beat_the_date() {
    let (root, open) = work("dual-date-side", "一。");
    let global = open_global_db(&root);
    seed_dated(
        &global,
        &[("S", "global-mine-old", "self", "2026-01-01T00:00:00.000Z")],
    );
    seed_dated(
        &open.store,
        &[("S", "work-other-new", "other", "2026-09-01T00:00:00.000Z")],
    );
    seed_dated(
        &open.store,
        &[("S", "work-mine-old", "self", "2026-02-01T00:00:00.000Z")],
    );
    let got = lookup(&global, Some(&open), "S").expect("tra");
    assert_eq!(
        shape(&got),
        [
            ("work-mine-old", TmTier::Work),
            ("global-mine-old", TmTier::Global),
            ("work-other-new", TmTier::Work)
        ]
    );
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn collapsing_keeps_the_first_row_per_distinct_target() {
    let (root, open) = work("dual-collapse", "一。");
    let global = open_global_db(&root);
    seed_dated(
        &open.store,
        &[
            ("S", "A", "self", "2026-01-01T00:00:00.000Z"),
            ("S", "A", "self", "2026-02-01T00:00:00.000Z"),
            ("S", "B", "self", "2026-03-01T00:00:00.000Z"),
            ("S", "A", "self", "2026-04-01T00:00:00.000Z"),
        ],
    );
    let all = lookup(&global, Some(&open), "S").expect("tra");
    assert_eq!(all.len(), 4);
    let distinct = thoixao_lib::core::tm::distinct_exact_targets(all);
    assert_eq!(shape(&distinct), [("A", TmTier::Work), ("B", TmTier::Work)]);
    assert_eq!(distinct[0].created_at, "2026-04-01T00:00:00.000Z");
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn with_no_work_open_only_global_pairs_come_back() {
    let root = temp_dir("dual-nowork");
    let global = open_global_db(&root);
    seed(&global, &[("S", "g", "self")]);
    let got = lookup(&global, None, "S").expect("tra");
    assert_eq!(shape(&got), [("g", TmTier::Global)]);
    drop(global);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_source_with_no_row_in_either_tier_returns_empty() {
    let (root, open) = work("dual-empty", "一。");
    let global = open_global_db(&root);
    seed(&open.store, &[("T", "w", "self")]);
    assert!(lookup(&global, Some(&open), "S").expect("tra").is_empty());
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn an_unknown_stored_origin_in_either_tier_is_an_error_naming_the_value() {
    let (root, open) = work("dual-unknown", "一。");
    let global = open_global_db(&root);
    seed(&global, &[("S", "g", "x")]);
    let err = lookup(&global, Some(&open), "S").expect_err("nguon goc la");
    assert_eq!(
        err,
        TmStoreError::UnknownPairOrigin {
            value: "x".to_owned()
        }
    );
    assert!(err.to_string().contains("\"x\""));

    let (root2, open2) = work("dual-unknown-work", "一。");
    let global2 = open_global_db(&root2);
    seed(&open2.store, &[("S", "w", "")]);
    let err = lookup(&global2, Some(&open2), "S").expect_err("nguon goc rong");
    assert_eq!(
        err,
        TmStoreError::UnknownPairOrigin {
            value: String::new()
        }
    );
    drop((open, global, open2, global2));
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(root2);
}

#[test]
fn the_wire_confirm_writes_only_the_work_tier_with_both_stores_managed() {
    let dir = temp_dir("dual-wire");
    let open = create_work_from_text(&dir, "dual-wire", "en", "", "A dragon roared.".to_owned())
        .expect("tao tac pham");
    let global = open_global_db(&dir);
    let app: tauri::App<MockRuntime> = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("dung app");
    app.manage(OpenWorkState::new(Some(open)));
    app.manage(global);
    let _guard = DirGuard(dir);

    let id = {
        let state = app.state::<OpenWorkState>();
        let guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let open = guard.as_ref().expect("dang mo");
        let (chapter_id, ids) = segment_ids(open);
        type_text(open, chapter_id, ids[0], "Rong gam.");
        ids[0]
    };
    wire::confirm_segment(app.handle().clone(), id).expect("xac nhan");

    let count = |store: &Store| -> i64 {
        store
            .read(|conn| conn.query_row("SELECT COUNT(*) FROM tm_unit", [], |r| r.get(0)))
            .expect("dem tm_unit")
    };
    let state = app.state::<OpenWorkState>();
    let guard = state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert_eq!(count(&guard.as_ref().expect("dang mo").store), 1);
    assert_eq!(count(&app.state::<Store>()), 0);
}

#[test]
fn a_fresh_and_an_upgraded_global_db_both_end_at_version_14_with_tm_unit_and_its_source_index() {
    let has_tm = |s: &Store| -> i64 {
        s.read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'tm_unit'",
                [],
                |r| r.get(0),
            )
        })
        .expect("doc master")
    };
    let has_index = |s: &Store| -> i64 {
        s.read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'tm_unit_source_text'",
                [],
                |r| r.get(0),
            )
        })
        .expect("doc master")
    };
    let fresh_dir = temp_dir("dual-fresh");
    let fresh = open_global_db(&fresh_dir);
    assert_eq!(
        (fresh.schema_version(), has_tm(&fresh), has_index(&fresh)),
        (19, 1, 1)
    );

    let old_dir = temp_dir("dual-upgrade");
    let old = Store::open(StoreSpec {
        migrations: &GLOBAL_MIGRATIONS[..11],
        ..StoreSpec::global(old_dir.join("global.db"))
    })
    .expect("mo o buoc 11");
    assert_eq!(
        (old.schema_version(), has_tm(&old), has_index(&old)),
        (11, 1, 0)
    );
    drop(old);
    let upgraded = open_global_db(&old_dir);
    assert_eq!(
        (
            upgraded.schema_version(),
            has_tm(&upgraded),
            has_index(&upgraded)
        ),
        (19, 1, 1)
    );
    drop((fresh, upgraded));
    let _ = fs::remove_dir_all(fresh_dir);
    let _ = fs::remove_dir_all(old_dir);
}

#[test]
fn a_project_db_at_step_28_gains_the_source_index_at_step_29() {
    let (root, open) = work("index-upgrade", "一。");
    open.store
        .write(|tx: &Transaction<'_>| {
            tx.execute_batch("DROP INDEX idx_glossary_candidate_import_scan; DROP INDEX idx_glossary_candidate_review_harvest; CREATE UNIQUE INDEX idx_glossary_candidate_source_term ON glossary_candidate (source_term); ALTER TABLE glossary_candidate DROP COLUMN seen_count; ALTER TABLE glossary_candidate DROP COLUMN changed_count; ALTER TABLE glossary_candidate DROP COLUMN proposed_translation; ALTER TABLE glossary_candidate DROP COLUMN replaced_translation; DROP INDEX idx_prompt_set_kind_name; CREATE UNIQUE INDEX idx_prompt_set_name ON prompt_set (name); ALTER TABLE prompt_set DROP COLUMN kind; ALTER TABLE work DROP COLUMN chosen_proofread_prompt_set_name; ALTER TABLE work DROP COLUMN proofread_instruction_off; ALTER TABLE proof_scan DROP COLUMN instruction_set_name; ALTER TABLE proof_scan DROP COLUMN instruction_set_tier; ALTER TABLE work DROP COLUMN chosen_prompt_set_name; ALTER TABLE work DROP COLUMN tm_only_mine; DROP TABLE segment_unlinked; DROP TABLE proof_decision; DROP TABLE proof_scan; DROP TABLE proof_ignore; DROP TABLE review_decision; DROP TABLE alignment_member; DROP TABLE alignment_group; DROP TABLE review_row; DROP TABLE review_chapter; DROP INDEX tm_unit_source_text; DROP TRIGGER segment_version_requires_translation_origin; ALTER TABLE segment_version DROP COLUMN translation_origin; DROP TRIGGER glossary_entry_edit_clears_unconfirm; DROP TRIGGER glossary_entry_lifecycle_is_one_way; ALTER TABLE glossary_entry DROP COLUMN pending_confirmed_at; CREATE TRIGGER glossary_entry_lifecycle_is_one_way BEFORE UPDATE OF translation ON glossary_entry WHEN OLD.translation IS NOT NULL AND NEW.translation IS NULL BEGIN SELECT RAISE(ABORT, 'glossary lifecycle is one-way'); END; DROP TABLE glossary_scan_pending; DROP TABLE chapter_deleted; DROP TABLE convention_ignore; DROP TABLE convention_rule; DELETE FROM schema_migration_log WHERE version IN (29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47); PRAGMA user_version = 28;")
        })
        .expect("ha ve buoc 28");
    let open = reopen(open);
    let has_index: i64 = open
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'tm_unit_source_text'",
                [],
                |r| r.get(0),
            )
        })
        .expect("doc master");
    assert_eq!((open.store.schema_version(), has_index), (47, 1));
    drop(open);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_work_row_from_step_36_gains_the_switch_off_and_keeps_its_other_columns() {
    let (root, open) = work("step-36", "一。");
    open.store
        .write(|tx: &Transaction<'_>| {
            tx.execute_batch(
                "DROP TABLE proof_decision; \
                 DROP INDEX idx_prompt_set_kind_name; CREATE UNIQUE INDEX idx_prompt_set_name ON prompt_set (name); ALTER TABLE prompt_set DROP COLUMN kind; ALTER TABLE work DROP COLUMN chosen_proofread_prompt_set_name; ALTER TABLE work DROP COLUMN proofread_instruction_off; ALTER TABLE proof_scan DROP COLUMN instruction_set_name; ALTER TABLE proof_scan DROP COLUMN instruction_set_tier; ALTER TABLE work DROP COLUMN chosen_prompt_set_name; ALTER TABLE work DROP COLUMN tm_only_mine; \
                 DROP TRIGGER segment_version_requires_translation_origin; \
                 ALTER TABLE segment_version DROP COLUMN translation_origin; \
                 DROP TRIGGER glossary_entry_edit_clears_unconfirm; DROP TRIGGER glossary_entry_lifecycle_is_one_way; ALTER TABLE glossary_entry DROP COLUMN pending_confirmed_at; CREATE TRIGGER glossary_entry_lifecycle_is_one_way BEFORE UPDATE OF translation ON glossary_entry WHEN OLD.translation IS NOT NULL AND NEW.translation IS NULL BEGIN SELECT RAISE(ABORT, 'glossary lifecycle is one-way'); END; DROP TABLE glossary_scan_pending; DROP TABLE chapter_deleted; DROP TABLE convention_ignore; DROP TABLE convention_rule; DELETE FROM schema_migration_log WHERE version IN (37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47); \
                 PRAGMA user_version = 36;",
            )
        })
        .expect("ha ve buoc 36");
    let name_before: String = open
        .store
        .read(|conn| conn.query_row("SELECT name FROM work", [], |r| r.get(0)))
        .expect("doc ten");
    let open = reopen(open);
    let (rows, switch, name): (i64, i64, String) = open
        .store
        .read(|conn| {
            conn.query_row(
                "SELECT (SELECT COUNT(*) FROM work), tm_only_mine, name FROM work",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
        })
        .expect("doc work");
    assert_eq!((open.store.schema_version(), rows, switch), (47, 1, 0));
    assert_eq!(name, name_before);
    drop(open);
    let _ = fs::remove_dir_all(root);
}

struct Wired {
    app: tauri::App<MockRuntime>,
    _guard: DirGuard,
}

fn wired(tag: &str, text: &str, manage_global: bool) -> Wired {
    let dir = temp_dir(tag);
    let open = create_work_from_text(&dir, tag, "en", "", text.to_owned()).expect("tao tac pham");
    let global = open_global_db(&dir);
    let app: tauri::App<MockRuntime> = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("dung app");
    app.manage(OpenWorkState::new(Some(open)));
    if manage_global {
        app.manage(global);
    }
    Wired {
        app,
        _guard: DirGuard(dir),
    }
}

impl Wired {
    fn with_open<R>(&self, f: impl FnOnce(&OpenWork) -> R) -> R {
        let state = self.app.state::<OpenWorkState>();
        let guard = state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(guard.as_ref().expect("dang mo"))
    }

    fn load(&self) -> thoixao_lib::commands::segment::ChapterSegments {
        wire::read_open_chapter_segments(self.app.handle().clone(), None).expect("nap chuong")
    }

    fn first_id(&self) -> i64 {
        self.with_open(|open| segment_ids(open).1[0])
    }

    fn source(&self, id: i64) -> String {
        self.with_open(|open| source_of(open, id))
    }

    fn seed_work(&self, source: &str, target: &'static str, pair_origin: &'static str) {
        let source: &'static str = Box::leak(source.to_owned().into_boxed_str());
        self.with_open(|open| seed(&open.store, &[(source, target, pair_origin)]));
    }

    fn seed_global(&self, source: &str, target: &'static str, pair_origin: &'static str) {
        let source: &'static str = Box::leak(source.to_owned().into_boxed_str());
        seed(&self.app.state::<Store>(), &[(source, target, pair_origin)]);
    }

    fn target_and_baseline(&self, id: i64) -> (String, String, String) {
        self.with_open(|open| {
            open.store
                .read(move |conn| {
                    conn.query_row(
                        "SELECT target_text, baseline_target_text, baseline_translation_origin FROM segment WHERE id = ?1",
                        [id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                })
                .expect("doc muc")
        })
    }
}

#[test]
fn an_exact_work_pair_prefills_an_empty_draft_with_its_origin_baseline_and_no_version() {
    let w = wired("fill-hit", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "self");

    let chapter = w.load();

    assert_eq!(chapter.tm_filled_segment_ids, [id]);
    assert_eq!(chapter.segments[0].target_text, "Rong gam.");
    assert_eq!(
        w.with_open(|o| state_of(o, id)),
        ("draft".to_owned(), "self".to_owned(), 0)
    );
    assert_eq!(
        w.target_and_baseline(id),
        (
            "Rong gam.".to_owned(),
            "Rong gam.".to_owned(),
            "self".to_owned()
        )
    );
}

#[test]
fn a_global_pair_of_mine_is_filled_ahead_of_a_work_pair_of_others() {
    let w = wired("fill-origin", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Cua Work.", "other");
    w.seed_global(&w.source(id), "Cua Global.", "self");

    let chapter = w.load();

    assert_eq!(chapter.segments[0].target_text, "Cua Global.");
    assert_eq!(w.with_open(|o| state_of(o, id)).1, "self");
}

#[test]
fn a_segment_with_no_pair_is_left_untouched() {
    let w = wired("fill-none", "A dragon roared.", true);
    w.seed_work("Mot cau khac.", "Khac.", "self");

    let chapter = w.load();

    assert!(chapter.tm_filled_segment_ids.is_empty());
    assert_eq!(chapter.segments[0].target_text, "");
    assert_eq!(
        w.with_open(|o| state_of(o, chapter.segments[0].id)).0,
        "draft"
    );
}

#[test]
fn typed_text_is_never_overwritten_by_a_pair() {
    let w = wired("fill-has-text", "A dragon roared.", true);
    let id = w.first_id();
    w.with_open(|open| {
        let (chapter_id, _) = segment_ids(open);
        type_text(open, chapter_id, id, "Toi tu go.");
    });
    w.seed_work(&w.source(id), "Cua TM.", "self");

    let chapter = w.load();

    assert!(chapter.tm_filled_segment_ids.is_empty());
    assert_eq!(chapter.segments[0].target_text, "Toi tu go.");
}

#[test]
fn confirmed_omitted_and_retired_segments_are_left_untouched() {
    let w = wired("fill-ineligible", "Mot. Hai. Ba.", true);
    let ids = w.with_open(|open| segment_ids(open).1);
    assert!(ids.len() >= 3, "can ba segment");
    for id in &ids {
        w.seed_work(&w.source(*id), "Cua TM.", "self");
    }
    w.with_open(|open| {
        let (chapter_id, _) = segment_ids(open);
        type_text(open, chapter_id, ids[0], "Da ky.");
        confirm_segment(Some(open), ids[0]).expect("xac nhan");
        thoixao_lib::commands::segment::set_segment_omitted(Some(open), ids[1], true)
            .expect("cat bo");
        let retire = ids[2];
        open.store
            .write(move |tx: &Transaction<'_>| {
                tx.execute(
                    "UPDATE segment SET retired_at = '2026-01-01T00:00:00.000Z' WHERE id = ?1",
                    [retire],
                )
            })
            .expect("ve huu");
    });

    let chapter = w.load();

    assert!(chapter.tm_filled_segment_ids.is_empty());
    let by_id = |id: i64| w.with_open(|o| w_target(o, id));
    assert_eq!(by_id(ids[0]), "Da ky.");
    assert_eq!(by_id(ids[1]), "");
    assert_eq!(by_id(ids[2]), "");
}

fn w_target(open: &OpenWork, id: i64) -> String {
    open.store
        .read(move |conn| {
            conn.query_row("SELECT target_text FROM segment WHERE id = ?1", [id], |r| {
                r.get(0)
            })
        })
        .expect("doc target")
}

#[test]
fn confirming_a_filled_segment_unedited_keeps_the_pair_origin_in_the_tm_and_on_the_segment() {
    let w = wired("fill-confirm", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "bilingual_import");
    w.load();

    wire::confirm_segment(w.app.handle().clone(), id).expect("xac nhan");

    w.with_open(|open| {
        assert_eq!(state_of(open, id).1, TRANSLATION_ORIGIN_BILINGUAL_IMPORT);
        let rows = tm_rows(open);
        let last = rows.last().expect("co cap moi");
        assert_eq!(
            (last.2.as_str(), last.3.as_str()),
            ("Rong gam.", TRANSLATION_ORIGIN_BILINGUAL_IMPORT)
        );
    });
}

#[test]
fn confirming_a_filled_segment_after_one_character_changed_is_mine() {
    let w = wired("fill-confirm-edited", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "other");
    w.load();
    w.with_open(|open| {
        let (chapter_id, _) = segment_ids(open);
        type_text(open, chapter_id, id, "Rong gam!");
    });

    wire::confirm_segment(w.app.handle().clone(), id).expect("xac nhan");

    w.with_open(|open| assert_eq!(state_of(open, id).1, TRANSLATION_ORIGIN_SELF));
}

#[test]
fn a_second_load_reports_no_filled_ids_and_keeps_the_filled_draft() {
    let w = wired("fill-reload", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "self");
    assert_eq!(w.load().tm_filled_segment_ids, [id]);

    let again = w.load();

    assert!(again.tm_filled_segment_ids.is_empty());
    assert_eq!(again.segments[0].target_text, "Rong gam.");
    assert_eq!(w.with_open(|o| state_of(o, id)).0, "draft");
}

#[test]
fn a_load_without_a_managed_global_store_returns_the_segments_and_skips_the_prefill() {
    let w = wired("fill-no-global", "A dragon roared.", false);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "self");

    let chapter = w.load();

    assert_eq!(
        chapter.tm_prefill,
        TmPrefillStatus::Skipped {
            code: "store.open_failed".to_owned()
        }
    );
    assert!(chapter.tm_filled_segment_ids.is_empty());
    assert_eq!(chapter.segments.len(), 1);
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn a_global_row_with_an_unknown_origin_skips_the_prefill_and_writes_nothing() {
    let w = wired("fill-bad-global", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_global(&w.source(id), "Rong gam.", "x");

    let chapter = w.load();

    assert_eq!(
        chapter.tm_prefill,
        TmPrefillStatus::Skipped {
            code: "tm.lookup_failed".to_owned()
        }
    );
    assert!(chapter.tm_filled_segment_ids.is_empty());
    assert_eq!(chapter.segments.len(), 1);
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn a_work_row_with_an_unknown_origin_skips_the_prefill_and_writes_nothing() {
    let w = wired("fill-bad-work", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "x");

    let chapter = w.load();

    assert_eq!(
        chapter.tm_prefill,
        TmPrefillStatus::Skipped {
            code: "tm.lookup_failed".to_owned()
        }
    );
    assert!(chapter.tm_filled_segment_ids.is_empty());
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn a_failing_fill_write_rolls_back_and_still_returns_the_segments() {
    let w = wired("fill-write-fails", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "self");
    w.with_open(|open| {
        open.store
            .write(|tx: &Transaction<'_>| {
                tx.execute_batch(
                    "CREATE TRIGGER block_fill BEFORE UPDATE OF target_text ON segment \
                     BEGIN SELECT RAISE(ABORT, 'blocked'); END;",
                )
            })
            .expect("tao trigger");
    });

    let chapter = w.load();

    assert!(matches!(
        chapter.tm_prefill,
        TmPrefillStatus::Skipped { .. }
    ));
    assert!(chapter.tm_filled_segment_ids.is_empty());
    assert_eq!(chapter.segments.len(), 1);
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn a_valid_load_reports_ran_and_an_unasked_load_reports_not_asked() {
    let w = wired("fill-status", "A dragon roared.", true);
    let id = w.first_id();
    w.seed_work(&w.source(id), "Rong gam.", "self");

    let unasked =
        wire::read_open_chapter_segments(w.app.handle().clone(), Some(false)).expect("nap chuong");
    assert_eq!(unasked.tm_prefill, TmPrefillStatus::NotAsked);
    assert!(unasked.tm_filled_segment_ids.is_empty());
    assert_eq!(w.with_open(|o| w_target(o, id)), "");

    let ran = w.load();
    assert_eq!(ran.tm_prefill, TmPrefillStatus::Ran { hidden_count: 0 });
    assert_eq!(ran.tm_filled_segment_ids, [id]);
}

#[test]
#[cfg(unix)]
fn a_failing_segment_read_still_fails_the_load_whether_the_prefill_ran_or_was_skipped() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use thoixao_lib::commands::segment::load_open_chapter_segments;

    let (root, mut open) = work("fill-read-fails", "一。二。");
    let global = open_global_db(&root);
    open.dir = std::env::temp_dir().join(OsString::from_vec(vec![b'x', 0xFF, b'y']));

    for g in [Some(&global), None] {
        let err = load_open_chapter_segments(g, Some(&open), true).expect_err("doc segment hong");
        assert_eq!(err.code(), "segment.assets_dir_not_utf8");
    }
}

#[test]
fn two_empty_drafts_with_the_same_source_are_both_filled_from_one_pair() {
    let w = wired("fill-dup", "Lap lai. Lap lai.", true);
    let ids = w.with_open(|open| segment_ids(open).1);
    assert_eq!(ids.len(), 2, "can hai segment");
    assert_eq!(w.source(ids[0]), w.source(ids[1]), "hai segment cung nguon");
    w.seed_work(&w.source(ids[0]), "Dich chung.", "self");

    let chapter = w.load();

    assert_eq!(chapter.tm_filled_segment_ids, ids);
    assert!(
        chapter
            .segments
            .iter()
            .all(|s| s.target_text == "Dich chung.")
    );
}

const DUP: &str = "Lap lai. Lap lai. Lap lai.";

impl Wired {
    fn type_and_wire_confirm(
        &self,
        id: i64,
        text: &str,
    ) -> thoixao_lib::commands::segment::ConfirmOutcome {
        self.with_open(|open| {
            let (chapter_id, _) = segment_ids(open);
            type_text(open, chapter_id, id, text);
        });
        wire::confirm_segment(self.app.handle().clone(), id).expect("xac nhan")
    }

    fn ids(&self) -> Vec<i64> {
        self.with_open(|open| segment_ids(open).1)
    }
}

#[test]
fn confirming_one_of_three_same_source_empty_segments_fills_the_other_two_as_drafts() {
    let w = wired("cf-fill-three", DUP, true);
    let ids = w.ids();
    assert_eq!(ids.len(), 3);

    let outcome = w.type_and_wire_confirm(ids[0], "Dich chung.");

    assert!(outcome.version_created);
    assert_eq!(outcome.tm_prefill, TmPrefillStatus::Ran { hidden_count: 0 });
    let got: Vec<(i64, String, String)> = outcome
        .tm_filled
        .iter()
        .map(|f| {
            (
                f.segment_id,
                f.target_text.clone(),
                f.translation_origin.clone(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (ids[1], "Dich chung.".to_owned(), "self".to_owned()),
            (ids[2], "Dich chung.".to_owned(), "self".to_owned())
        ]
    );
    for id in &ids[1..] {
        assert_eq!(
            w.with_open(|o| state_of(o, *id)),
            ("draft".to_owned(), "self".to_owned(), 0)
        );
        assert_eq!(
            w.target_and_baseline(*id),
            (
                "Dich chung.".to_owned(),
                "Dich chung.".to_owned(),
                "self".to_owned()
            )
        );
    }
    assert_eq!(w.with_open(|o| pairs(o).len()), 1);
}

#[test]
fn a_same_source_segment_that_already_has_text_is_not_touched_by_the_fill_after_confirm() {
    let w = wired("cf-fill-has-text", DUP, true);
    let ids = w.ids();
    w.with_open(|open| {
        let (chapter_id, _) = segment_ids(open);
        type_text(open, chapter_id, ids[1], "Ban nhap.");
    });

    let outcome = w.type_and_wire_confirm(ids[0], "Dich chung.");

    assert_eq!(
        outcome
            .tm_filled
            .iter()
            .map(|f| f.segment_id)
            .collect::<Vec<_>>(),
        [ids[2]]
    );
    assert_eq!(w.with_open(|o| w_target(o, ids[1])), "Ban nhap.");
}

#[test]
fn confirming_again_without_a_change_fills_nothing_and_asks_nothing() {
    let w = wired("cf-fill-reconfirm", DUP, true);
    let ids = w.ids();
    w.type_and_wire_confirm(ids[0], "Dich chung.");
    w.with_open(|open| {
        let (chapter_id, _) = segment_ids(open);
        type_text(open, chapter_id, ids[1], "");
    });

    let again = wire::confirm_segment(w.app.handle().clone(), ids[0]).expect("ky lai");

    assert!(!again.version_created);
    assert!(again.tm_filled.is_empty());
    assert_eq!(again.tm_prefill, TmPrefillStatus::NotAsked);
    assert_eq!(w.with_open(|o| w_target(o, ids[1])), "");
}

#[test]
fn a_pair_of_others_hidden_by_only_mine_fills_nothing_and_reports_the_hidden_count() {
    let w = wired("cf-fill-hidden", DUP, true);
    let ids = w.ids();
    w.with_open(|open| {
        promote_ai_translation(Some(open), ids[0], "B", false).expect("nang");
        thoixao_lib::core::tm::write_only_mine(&open.store, true).expect("bat chi cua toi");
    });

    let outcome = wire::confirm_segment(w.app.handle().clone(), ids[0]).expect("xac nhan");

    assert!(outcome.version_created);
    assert!(outcome.tm_filled.is_empty());
    assert_eq!(outcome.tm_prefill, TmPrefillStatus::Ran { hidden_count: 1 });
    assert_eq!(w.with_open(|o| w_target(o, ids[1])), "");
}

#[test]
fn an_unmanaged_global_store_leaves_the_confirm_ok_and_reports_skipped_without_writing() {
    let w = wired("cf-fill-no-global", DUP, false);
    let ids = w.ids();

    let outcome = w.type_and_wire_confirm(ids[0], "Dich chung.");

    assert!(outcome.version_created);
    assert_eq!(
        outcome.tm_prefill,
        TmPrefillStatus::Skipped {
            code: "store.open_failed".to_owned()
        }
    );
    assert!(outcome.tm_filled.is_empty());
    assert_eq!(w.with_open(|o| w_target(o, ids[1])), "");
}

#[test]
fn a_row_with_an_unknown_origin_skips_the_fill_after_confirm_and_writes_nothing() {
    let w = wired("cf-fill-bad-origin", DUP, true);
    let ids = w.ids();
    w.seed_global(&w.source(ids[0]), "Rong gam.", "x");

    let outcome = w.type_and_wire_confirm(ids[0], "Dich chung.");

    assert!(outcome.version_created);
    assert_eq!(
        outcome.tm_prefill,
        TmPrefillStatus::Skipped {
            code: "tm.lookup_failed".to_owned()
        }
    );
    assert_eq!(w.with_open(|o| w_target(o, ids[1])), "");
}

#[test]
fn the_fill_after_confirm_equals_what_a_reload_of_an_identical_work_fills() {
    let a = wired("cf-fill-same-a", DUP, true);
    let ids_a = a.ids();
    let outcome = a.type_and_wire_confirm(ids_a[0], "Dich chung.");
    assert_eq!(outcome.tm_filled.len(), 2);
    let reloaded = a.load();
    assert!(reloaded.tm_filled_segment_ids.is_empty());

    let b = wired("cf-fill-same-b", DUP, true);
    let ids_b = b.ids();
    b.seed_work(&b.source(ids_b[0]), "Dich chung.", "self");
    let loaded = b.load();

    assert_eq!(loaded.tm_filled_segment_ids, ids_b);
    for (ia, ib) in ids_a[1..].iter().zip(&ids_b[1..]) {
        assert_eq!(a.target_and_baseline(*ia), b.target_and_baseline(*ib));
        assert_eq!(
            a.with_open(|o| state_of(o, *ia)),
            b.with_open(|o| state_of(o, *ib))
        );
    }
}

#[test]
fn the_exact_lookup_uses_the_source_index_in_both_stores() {
    let plan = |store: &Store| -> String {
        store
            .read(|conn| {
                let mut stmt = conn.prepare(
                    "EXPLAIN QUERY PLAN SELECT source_text, target_text, translation_origin FROM tm_unit WHERE source_text = ?1",
                )?;
                let rows = stmt
                    .query_map(["S"], |r| r.get::<_, String>(3))?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(rows.join(" | "))
            })
            .expect("doc ke hoach")
    };
    let (root, open) = work("plan", "一。");
    let global = open_global_db(&root);
    for (name, store) in [("project", &open.store), ("global", &global)] {
        let p = plan(store);
        assert!(p.contains("tm_unit_source_text"), "{name}: {p}");
    }
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

const FUZZY_CURRENT: &str = "The quick brown fox jumps over the lazy dog.";
const FUZZY_NEAR: &str = "The quick brown fox jumps over the lazy cat.";

fn fuzzy(w: &Wired, id: i64) -> thoixao_lib::commands::segment::TmFuzzyMatches {
    wire::tm_fuzzy_matches(w.app.handle().clone(), id).expect("quet khop mo")
}

fn fuzzy_shape(m: &thoixao_lib::commands::segment::TmFuzzyMatches) -> Vec<(&str, &str, &str)> {
    m.matches
        .iter()
        .map(|x| (x.target_text.as_str(), x.tier, x.side))
        .collect()
}

fn set_threshold(w: &Wired, value: &str) {
    thoixao_lib::commands::config::put_config(
        Some(&w.app.state::<Store>()),
        "app_config",
        "tm_fuzzy_threshold",
        value,
    )
    .expect("ghi nguong");
}

#[test]
fn a_near_pair_comes_back_with_percent_tier_side_and_pair_identity() {
    let w = wired("fz-hit", FUZZY_CURRENT, true);
    w.seed_work_dated(FUZZY_NEAR, "near", "self", "2026-03-01T10:20:30.123Z");
    let id = w.first_id();
    let got = fuzzy(&w, id);
    assert_eq!(
        (got.segment_id, fuzzy_shape(&got)),
        (id, vec![("near", "work", "mine")])
    );
    assert!(
        (65..100).contains(&got.matches[0].percent),
        "percent {}",
        got.matches[0].percent
    );
    assert_eq!(got.matches[0].source_text, FUZZY_NEAR);
    assert!(got.matches[0].unit_id > 0);
    assert_eq!(got.matches[0].created_at, "2026-03-01T10:20:30.123Z");
    assert_eq!(
        serde_json::to_value(&got.matches[0]).expect("json")["created_at"],
        "2026-03-01T10:20:30.123Z"
    );
}

#[test]
fn a_pair_below_the_threshold_gives_no_match() {
    let w = wired("fz-low", FUZZY_CURRENT, true);
    w.seed_work(
        "Completely unrelated words appear in this other sentence.",
        "far",
        "self",
    );
    assert!(fuzzy(&w, w.first_id()).matches.is_empty());
}

#[test]
fn an_exact_pair_suppresses_the_fuzzy_list() {
    let w = wired("fz-exact", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    w.seed_global(FUZZY_CURRENT, "exact", "other");
    assert!(fuzzy(&w, w.first_id()).matches.is_empty());
}

#[test]
fn the_threshold_setting_decides_and_an_out_of_range_value_keeps_65() {
    let w = wired("fz-threshold", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let percent = fuzzy(&w, id).matches[0].percent;
    set_threshold(&w, &(u32::from(percent) + 1).to_string());
    assert!(
        fuzzy(&w, id).matches.is_empty(),
        "nguong cao hon diem phai loai cap"
    );
    set_threshold(&w, "30");
    assert_eq!(
        fuzzy(&w, id).matches.len(),
        1,
        "gia tri ngoai khoang phai ve 65"
    );
    set_threshold(&w, &percent.to_string());
    assert_eq!(fuzzy(&w, id).matches.len(), 1, "diem bang nguong van vao");
}

const KEPT_TOP3: [&str; 3] = ["w-b", "g-a", "w-a"];

#[test]
fn only_the_best_three_come_back_ordered_by_score_then_ad_18() {
    let w = wired("fz-top3", FUZZY_CURRENT, true);
    w.seed_work(
        "The quick brown fox jumps over the lazy dog today.",
        "w-a",
        "other",
    );
    w.seed_work(
        "The quick brown fox jumps over the lazy dogs.",
        "w-b",
        "other",
    );
    w.seed_work("The quick brown fox jumps over a lazy cat.", "w-c", "other");
    w.seed_global(
        "The quick brown fox jumps over the lazy dog today.",
        "g-a",
        "self",
    );
    w.seed_global(
        "The quick brown fox leaps over the lazy cat.",
        "g-d",
        "other",
    );
    let got = fuzzy(&w, w.first_id());
    assert_eq!(got.matches.len(), 3);
    let kept: Vec<&str> = got.matches.iter().map(|m| m.target_text.as_str()).collect();
    assert_eq!(kept, KEPT_TOP3, "{kept:?}");
    assert!(!kept.contains(&"w-c") && !kept.contains(&"g-d"));
    let percents: Vec<u8> = got.matches.iter().map(|m| m.percent).collect();
    assert!(percents.windows(2).all(|p| p[0] >= p[1]), "{percents:?}");
    let equal_pair: Vec<&str> = got
        .matches
        .iter()
        .filter(|m| m.source_text.ends_with("lazy dog today."))
        .map(|m| m.target_text.as_str())
        .collect();
    assert_eq!(
        equal_pair,
        ["g-a", "w-a"],
        "cung diem: cua toi truoc, roi Work truoc Global"
    );
}

#[test]
fn a_global_pair_is_scanned_alongside_the_work_tier() {
    let w = wired("fz-global", FUZZY_CURRENT, true);
    w.seed_global(FUZZY_NEAR, "g", "other");
    let got = fuzzy(&w, w.first_id());
    assert_eq!(fuzzy_shape(&got), vec![("g", "global", "others")]);
}

#[test]
fn an_unmanaged_global_store_or_an_unknown_segment_is_an_error_not_an_empty_list() {
    let w = wired("fz-errors", FUZZY_CURRENT, false);
    assert!(wire::tm_fuzzy_matches(w.app.handle().clone(), w.first_id()).is_err());
    let w = wired("fz-unknown", FUZZY_CURRENT, true);
    assert!(wire::tm_fuzzy_matches(w.app.handle().clone(), 9_999_999).is_err());
}

#[test]
fn a_hit_carries_the_source_diff_from_the_pair_source_to_the_caret_source() {
    use thoixao_lib::core::matching::DiffKind;
    let w = wired("fz-diff", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let got = fuzzy(&w, w.first_id());
    let diff = &got.matches[0].diff;
    let side = |keep: DiffKind| -> String {
        diff.iter()
            .filter(|s| s.kind == DiffKind::Equal || s.kind == keep)
            .map(|s| s.text.as_str())
            .collect()
    };
    assert_eq!(side(DiffKind::Delete), FUZZY_NEAR);
    assert_eq!(side(DiffKind::Insert), FUZZY_CURRENT);
    assert!(
        diff.iter()
            .any(|s| s.kind == DiffKind::Delete && s.text == "cat.")
    );
    assert!(
        diff.iter()
            .any(|s| s.kind == DiffKind::Insert && s.text == "dog.")
    );
}

fn accept(
    w: &Wired,
    id: i64,
    m: &thoixao_lib::commands::segment::TmFuzzyMatch,
    force: bool,
) -> Result<
    thoixao_lib::commands::segment::PromoteAiTranslationOutcome,
    thoixao_lib::core::i18n::IpcError,
> {
    wire::accept_tm_fuzzy(
        w.app.handle().clone(),
        id,
        m.tier.to_owned(),
        m.unit_id,
        m.target_text.clone(),
        force,
    )
}

#[test]
fn accepting_a_row_into_an_empty_draft_writes_its_target_as_an_unconfirmed_other_draft_with_no_version()
 {
    let w = wired("fz-accept", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let m = fuzzy(&w, id).matches.remove(0);

    let out = accept(&w, id, &m, false).expect("nhan");

    assert!(!out.needs_confirmation);
    assert_eq!(
        (
            out.target_text.as_str(),
            out.status.as_str(),
            out.translation_origin.as_str()
        ),
        ("near", "draft", "other")
    );
    assert_eq!(
        w.with_open(|o| state_of(o, id)),
        ("draft".to_owned(), "other".to_owned(), 0)
    );
    assert_eq!(
        w.target_and_baseline(id),
        ("near".to_owned(), "near".to_owned(), "other".to_owned())
    );
}

#[test]
fn accepting_over_an_unsigned_draft_writes_nothing_until_forced() {
    let w = wired("fz-over", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let m = fuzzy(&w, id).matches.remove(0);
    w.with_open(|open| {
        let chapter_id = segment_ids(open).0;
        type_text(open, chapter_id, id, "Ban nhap dang go.");
    });

    let held = accept(&w, id, &m, false).expect("giu");

    assert!(held.needs_confirmation);
    assert_eq!(held.unsigned_draft.as_deref(), Some("Ban nhap dang go."));
    assert_eq!(w.with_open(|o| w_target(o, id)), "Ban nhap dang go.");
    let forced = accept(&w, id, &m, true).expect("ghi de");
    assert!(!forced.needs_confirmation);
    assert_eq!(w.with_open(|o| w_target(o, id)), "near");
}

#[test]
fn accepting_over_a_draft_that_is_only_whitespace_writes_without_asking() {
    let w = wired("fz-blank", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let m = fuzzy(&w, id).matches.remove(0);
    w.with_open(|open| {
        let chapter_id = segment_ids(open).0;
        type_text(open, chapter_id, id, "\n");
    });

    let outcome = accept(&w, id, &m, false).expect("nhan");

    assert!(!outcome.needs_confirmation);
    assert_eq!(w.with_open(|o| w_target(o, id)), "near");
}

#[test]
fn accepting_a_pair_that_no_longer_exists_writes_nothing_and_errors() {
    let w = wired("fz-gone", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let mut m = fuzzy(&w, id).matches.remove(0);
    m.unit_id = 9_999_999;

    let err = accept(&w, id, &m, false).expect_err("cap da mat");

    assert_eq!(err.code(), "tm.pair_not_found");
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn accepting_a_global_row_reads_the_global_tier_and_declares_other_even_for_my_pair() {
    let w = wired("fz-global-accept", FUZZY_CURRENT, true);
    w.seed_global(FUZZY_NEAR, "g-mine", "self");
    let id = w.first_id();
    let m = fuzzy(&w, id).matches.remove(0);
    assert_eq!((m.tier, m.side), ("global", "mine"));

    accept(&w, id, &m, false).expect("nhan");

    assert_eq!(w.with_open(|o| state_of(o, id)).1, "other");
    assert_eq!(w.with_open(|o| w_target(o, id)), "g-mine");
}

#[test]
fn scoring_runs_on_rows_read_earlier_so_the_open_work_lock_is_not_needed() {
    let w = wired("fz-split", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let prepared = {
        let global = w.app.state::<Store>();
        w.with_open(|open| {
            thoixao_lib::commands::segment::prepare_tm_fuzzy(Some(&*global), Some(open), id)
        })
        .expect("chuan bi")
    };
    let state = w.app.state::<OpenWorkState>();
    let held = state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let got = thoixao_lib::commands::segment::score_tm_fuzzy(prepared).expect("cham diem");
    drop(held);
    assert_eq!(got.matches.len(), 1);
}

#[test]
fn a_pair_differing_only_by_letter_case_is_capped_below_a_hundred() {
    let w = wired("fz-case", FUZZY_CURRENT, true);
    w.seed_work(&FUZZY_CURRENT.to_uppercase(), "upper", "self");
    let got = fuzzy(&w, w.first_id());
    assert_eq!(got.matches.len(), 1);
    assert_eq!(got.matches[0].percent, 99);
}

#[test]
fn a_retired_segment_is_an_error_and_a_whitespace_only_source_gives_an_empty_list() {
    let w = wired("fz-edge", "Lap lai. Khac nua.", true);
    let ids = w.with_open(|open| segment_ids(open).1);
    w.with_open(|open| {
        let (retired, blank) = (ids[0], ids[1]);
        open.store
            .write(move |tx: &Transaction<'_>| {
                tx.execute(
                    "UPDATE segment SET retired_at = '2026-08-12T00:00:00.000Z' WHERE id = ?1",
                    [retired],
                )?;
                tx.execute(
                    "UPDATE segment SET source_text = '   ' WHERE id = ?1",
                    [blank],
                )
            })
            .expect("dat trang thai");
    });
    let err = wire::tm_fuzzy_matches(w.app.handle().clone(), ids[0]).expect_err("da ve huu");
    assert_eq!(err.message_key(), MessageKey::SegmentRetired);
    assert!(fuzzy(&w, ids[1]).matches.is_empty());
}

#[test]
fn the_same_unit_id_in_both_tiers_keeps_each_tiers_own_score() {
    let w = wired("fz-same-id", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "w-near", "other");
    w.seed_global(
        "The quick brown fox leaps over the lazy cat.",
        "g-far",
        "other",
    );
    let got = fuzzy(&w, w.first_id());
    assert_eq!(got.matches.len(), 2);
    assert_eq!(got.matches[0].unit_id, got.matches[1].unit_id);
    let by_tier: Vec<(&str, &str)> = got
        .matches
        .iter()
        .map(|m| (m.tier, m.target_text.as_str()))
        .collect();
    assert_eq!(by_tier, [("work", "w-near"), ("global", "g-far")]);
    assert!(
        got.matches[0].percent > got.matches[1].percent,
        "{:?}",
        got.matches.iter().map(|m| m.percent).collect::<Vec<_>>()
    );
}

#[test]
fn a_chinese_work_scores_by_character_ngrams() {
    let dir = temp_dir("fz-zh");
    let open = create_work_from_text(
        &dir,
        "fz-zh",
        "zh",
        "",
        "他今天去了很远的地方看望老朋友。".to_owned(),
    )
    .expect("tao");
    let global = open_global_db(&dir);
    let app: tauri::App<MockRuntime> = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("dung app");
    seed(
        &open.store,
        &[("他昨天去了很远的地方看望老朋友。", "zh-near", "self")],
    );
    let id = segment_ids(&open).1[0];
    app.manage(OpenWorkState::new(Some(open)));
    app.manage(global);
    let got = wire::tm_fuzzy_matches(app.handle().clone(), id).expect("quet");
    assert_eq!(got.matches.len(), 1);
    assert!(got.matches[0].percent >= 65);
    let _guard = DirGuard(dir);
}

#[test]
#[ignore = "latency measurement: cargo test --release --test tm_contract fuzzy_scan_latency -- --ignored --nocapture"]
fn fuzzy_scan_latency_over_100k_pairs_per_tier() {
    let w = wired("fz-perf", FUZZY_CURRENT, true);
    let words = [
        "alpha", "river", "stone", "quick", "garden", "silver", "window", "paper", "winter",
        "candle", "market", "bridge",
    ];
    let sentence = |i: usize| -> String {
        (0..9)
            .map(|k| words[(i / (k + 1) + k * 5) % words.len()])
            .collect::<Vec<_>>()
            .join(" ")
            + &format!(" {i}.")
    };
    let rows: Vec<(String, String)> = (0..100_000)
        .map(|i| (sentence(i), format!("t{i}")))
        .collect();
    let fill = |store: &Store| {
        let rows = rows.clone();
        store
            .write(move |tx: &Transaction<'_>| {
                for (s, t) in &rows {
                    tx.execute(
                        "INSERT INTO tm_unit (source_text, target_text, translation_origin, created_at) VALUES (?1, ?2, 'other', '2026-01-01T00:00:00.000Z')",
                        (s, t),
                    )?;
                }
                Ok(())
            })
            .expect("gieo");
    };
    w.with_open(|open| fill(&open.store));
    fill(&w.app.state::<Store>());
    let id = w.first_id();
    let started = std::time::Instant::now();
    let got = fuzzy(&w, id);
    eprintln!(
        "fuzzy scan 2 x 100000 pairs: {:?}, matches {}",
        started.elapsed(),
        got.matches.len()
    );
}

fn glossary_marks_term_in(term: &str, text: &str, other: &str, source_lang: &str) -> bool {
    use thoixao_lib::core::dict::DictLayers;
    use thoixao_lib::core::glossary::{
        Category, GlossaryTier, add_manual_term, marks_for_source_text, match_lang_for_source_lang,
    };
    let dir = temp_dir("parity-glossary");
    let _guard = DirGuard(dir.clone());
    let global = open_global_db(&dir);
    add_manual_term(
        &global,
        None,
        GlossaryTier::Global,
        term,
        None,
        "",
        Category::Place,
    )
    .expect("them muc");
    let marks = marks_for_source_text(
        &ScopeResolver::global_only(),
        &global,
        None,
        text,
        match_lang_for_source_lang(source_lang),
        &DictLayers::empty(),
        &Default::default(),
        &[],
    )
    .expect("danh dau");
    let [mark] = marks.as_slice() else {
        return false;
    };
    let byte_start = text.find(other).expect("form in sentence");
    let start = text[..byte_start].chars().count();
    let end = start + other.chars().count();
    // An ASCII-only token can stop before a trailing combining mark, so the mark may end inside the form.
    mark.start == start && mark.start < mark.end && mark.end <= end
}

fn tm_ranks_sentence_top(stored: &str, query: &str, source_lang: &str) -> bool {
    use thoixao_lib::core::glossary::match_lang_for_source_lang;
    use thoixao_lib::core::tm::{rank_fuzzy_candidates, read_tier_rows};
    let dir = temp_dir("parity-tm");
    let _guard = DirGuard(dir.clone());
    let global = open_global_db(&dir);
    seed(&global, &[(stored, "t", "self")]);
    if stored == query {
        let exact = pairs_for_source(
            &ScopeResolver::global_only(),
            &global,
            None,
            query,
            TmSidePolicy::browse(),
        );
        return exact.expect("tra chinh xac").kept().len() == 1;
    }
    let candidates = read_tier_rows(&global, None, TmSidePolicy::browse()).expect("nap ung vien");
    let ranked = rank_fuzzy_candidates(
        &ScopeResolver::global_only(),
        candidates,
        query,
        match_lang_for_source_lang(source_lang),
        99,
        None,
    )
    .expect("xep hang")
    .into_parts()
    .0;
    ranked.len() == 1
}

#[test]
fn a_source_differing_only_by_surrounding_whitespace_scores_99_and_no_other_pair_changes() {
    use thoixao_lib::core::matching::{DiffKind, MatchLang, diff_spans};
    use thoixao_lib::core::tm::{rank_fuzzy_candidates, read_tier_rows};
    let dir = temp_dir("same-text");
    let _guard = DirGuard(dir.clone());
    let global = open_global_db(&dir);
    seed(
        &global,
        &[
            (" \u{3000}\u{7b2c}\u{4e09}\u{7ae0}\n", "padded", "self"),
            ("\u{7b2c}\u{4e09}\u{7ae0}\u{3002}", "punct", "self"),
        ],
    );

    let ranked = rank_fuzzy_candidates(
        &ScopeResolver::global_only(),
        read_tier_rows(&global, None, TmSidePolicy::browse()).expect("nap"),
        "\u{7b2c}\u{4e09}\u{7ae0}",
        MatchLang::Zh,
        65,
        None,
    )
    .expect("xep hang")
    .into_parts()
    .0;

    let percent = |target: &str| {
        ranked
            .iter()
            .find(|f| f.pair.target_text == target)
            .map(|f| f.percent)
    };
    assert_eq!((percent("padded"), percent("punct")), (Some(99), Some(83)));
    let padded = ranked
        .iter()
        .find(|f| f.pair.target_text == "padded")
        .expect("hang padded");
    assert!(
        diff_spans(
            &padded.pair.source_text,
            "\u{7b2c}\u{4e09}\u{7ae0}",
            MatchLang::Zh
        )
        .iter()
        .all(|s| s.kind == DiffKind::Equal)
    );
}

#[test]
fn glossary_and_tm_catch_exactly_the_same_variants_in_both_directions() {
    let nfc = "caf\u{e9}";
    let nfd = "cafe\u{301}";
    let rows: [(&str, &str, &str, bool); 12] = [
        ("en", "translation", "translations", true),
        ("en", "translation", "TRANSLATION", true),
        ("en", "translation", "Translations", true),
        ("en", "went", "go", false),
        ("en", nfc, "cafe", false),
        ("en", nfd, nfc, false),
        ("en", nfd, "cafe", true),
        ("en", "translation", "translation", true),
        ("zh", "翻译", "翻译", true),
        ("en", "\u{ff21}\u{ff22}\u{ff23}", "ABC", false),
        ("zh", "翻译", "翻譯", true),
        ("zh", "\u{ff21}\u{ff22}", "AB", false),
    ];
    let sentence = |lang: &str, form: &str| match lang {
        "zh" => format!("他昨天在{form}里等了很久。"),
        _ => format!("We waited for the {form} all day."),
    };
    let mut mismatches = Vec::new();
    for (lang, a, b, caught) in rows {
        for (term, other) in [(a, b), (b, a)] {
            let glossary = glossary_marks_term_in(term, &sentence(lang, other), other, lang);
            let tm = tm_ranks_sentence_top(&sentence(lang, term), &sentence(lang, other), lang);
            if glossary != caught || tm != caught {
                mismatches.push(format!(
                    "{lang} {term:?} -> {other:?}: expected {caught}, glossary {glossary}, tm {tm}"
                ));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

fn concordance(w: &Wired, query: &str) -> thoixao_lib::commands::segment::TmConcordance {
    wire::tm_concordance(w.app.handle().clone(), query.to_owned()).expect("tra Concordance")
}

fn concordance_shape(c: &thoixao_lib::commands::segment::TmConcordance) -> Vec<(&str, &str, &str)> {
    c.hits
        .iter()
        .map(|h| (h.target_text.as_str(), h.tier, h.side))
        .collect()
}

#[test]
fn a_phrase_in_both_tiers_lists_global_mine_before_work_other_with_side_and_tier() {
    let w = wired("cc-both", "一。", true);
    w.seed_work("他叫师父来。", "work-other", "other");
    w.seed_global("师父在这里。", "global-mine", "self");
    let got = concordance(&w, "师父");
    assert_eq!(got.query, "师父");
    assert_eq!((got.tm_empty, got.total), (false, 2));
    assert_eq!(
        concordance_shape(&got),
        vec![
            ("global-mine", "global", "mine"),
            ("work-other", "work", "others")
        ]
    );
    assert!(got.hits.iter().all(|h| h.unit_id > 0));
}

#[test]
fn a_phrase_only_in_the_work_tier_leaves_the_global_hit_out() {
    let w = wired("cc-work-only", "一。", true);
    w.seed_work("他叫师父来。", "w", "other");
    w.seed_global("没有这个词。", "g", "self");
    assert_eq!(
        concordance_shape(&concordance(&w, "师父")),
        vec![("w", "work", "others")]
    );
}

#[test]
fn two_empty_tiers_report_tm_empty() {
    let w = wired("cc-empty", "一。", true);
    let got = concordance(&w, "师父");
    assert_eq!((got.tm_empty, got.total, got.hits.len()), (true, 0, 0));
}

#[test]
fn rows_without_the_phrase_report_no_hit_not_tm_empty() {
    let w = wired("cc-nohit", "一。", true);
    w.seed_global("Another sentence.", "x", "self");
    let got = concordance(&w, "师父");
    assert_eq!((got.tm_empty, got.total, got.hits.len()), (false, 0, 0));
}

#[test]
fn english_matches_case_insensitively_inside_words_and_chinese_matches_across_han_forms() {
    let w = wired("cc-lang", "一。", true);
    w.seed_work("The Dragon roared.", "en", "self");
    w.seed_work("龙吼了。", "zh", "self");
    assert_eq!(concordance(&w, "dragon").total, 1);
    assert_eq!(concordance(&w, "ragon ro").total, 1);
    assert_eq!(concordance(&w, "dragons").total, 0);
    assert_eq!(concordance(&w, "龙").total, 1);
    assert_eq!(concordance(&w, "龍").total, 1);
}

#[test]
fn nfd_text_and_nfc_query_hit_the_same_pair() {
    let w = wired("cc-nfc", "一。", true);
    w.seed_work("A cafe\u{301} nearby.", "n", "self");
    assert_eq!(concordance(&w, "caf\u{e9}").total, 1);
}

#[test]
fn more_than_fifty_matches_ship_fifty_rows_and_the_true_total() {
    let w = wired("cc-cap", "一。", true);
    for n in 0..120 {
        w.seed_work(&format!("师父 {n}。"), "t", "other");
    }
    let got = concordance(&w, "师父");
    assert_eq!((got.hits.len(), got.total), (50, 120));
}

#[test]
fn concordance_spans_are_code_point_ranges_of_every_match_under_the_same_fold_as_the_filter() {
    use thoixao_lib::core::tm::concordance_spans;
    assert_eq!(
        concordance_spans("他叫师父，师父来了。", "师父"),
        vec![[2, 4], [5, 7]]
    );
    assert_eq!(
        concordance_spans("中共對美國發起全面", "发起"),
        vec![[5, 7]]
    );
    assert_eq!(concordance_spans("𠧜龙吼", "龍"), vec![[1, 2]]);
    assert_eq!(
        concordance_spans("The Dragon roared.", "  dragon "),
        vec![[4, 10]]
    );
    assert_eq!(
        concordance_spans("A cafe\u{301} nearby.", "caf\u{e9}"),
        vec![[2, 7]]
    );
    assert_eq!(concordance_spans("aaaa", "aa"), vec![[0, 2], [2, 4]]);
    assert!(concordance_spans("师父。", "  ").is_empty());
    assert!(concordance_spans("师父。", "师兄").is_empty());
}

#[test]
fn a_concordance_hit_carries_the_source_spans_of_the_phrase() {
    let w = wired("cc-spans", "一。", true);
    w.seed_work("他叫師父，师父来了。", "t", "other");
    let got = concordance(&w, "师父");
    assert_eq!(got.hits.len(), 1);
    assert_eq!(got.hits[0].source_spans, vec![[2, 4], [5, 7]]);
}

#[test]
fn a_blank_query_hits_nothing() {
    let w = wired("cc-blank", "一。", true);
    w.seed_work("师父。", "t", "other");
    let got = concordance(&w, "  ");
    assert_eq!((got.total, got.hits.len(), got.tm_empty), (0, 0, false));
}

#[test]
fn with_no_work_open_the_global_tier_alone_answers() {
    let dir = temp_dir("cc-nowork");
    let global = open_global_db(&dir);
    seed(&global, &[("师父在这里。", "g", "self")]);
    let app: tauri::App<MockRuntime> = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("dung app");
    app.manage(OpenWorkState::new(None));
    app.manage(global);
    let got = wire::tm_concordance(app.handle().clone(), "师父".to_owned()).expect("tra");
    assert_eq!(
        got.hits
            .iter()
            .map(|h| (h.target_text.as_str(), h.tier))
            .collect::<Vec<_>>(),
        vec![("g", "global")]
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn an_unmanaged_global_store_is_an_error_not_a_tm_empty_answer() {
    let w = wired("cc-noglobal", "一。", false);
    assert!(wire::tm_concordance(w.app.handle().clone(), "师父".to_owned()).is_err());
}

impl Wired {
    fn seed_work_dated(&self, source: &str, target: &str, pair_origin: &str, created_at: &str) {
        self.with_open(|open| {
            seed_dated(&open.store, &[(source, target, pair_origin, created_at)])
        });
    }

    fn seed_global_dated(&self, source: &str, target: &str, pair_origin: &str, created_at: &str) {
        seed_dated(
            &self.app.state::<Store>(),
            &[(source, target, pair_origin, created_at)],
        );
    }

    fn set_target_state(&self, id: i64, target: &str, baseline: &str) {
        let (target, baseline) = (target.to_owned(), baseline.to_owned());
        self.with_open(|open| {
            open.store
                .write(move |tx: &Transaction<'_>| {
                    tx.execute(
                        "UPDATE segment SET target_text = ?1, baseline_target_text = ?2 WHERE id = ?3",
                        (&target, &baseline, id),
                    )?;
                    Ok(())
                })
                .expect("dat ban dich");
        });
    }
}

fn exact_shape(
    m: &thoixao_lib::commands::segment::TmFuzzyMatches,
) -> Vec<(&str, &str, &str, &str)> {
    m.exact
        .iter()
        .map(|x| {
            (
                x.target_text.as_str(),
                x.tier,
                x.side,
                x.created_at.as_str(),
            )
        })
        .collect()
}

fn pick(
    w: &Wired,
    id: i64,
    tier: &str,
    unit_id: i64,
    expected: &str,
    force: bool,
) -> Result<
    thoixao_lib::commands::segment::PromoteAiTranslationOutcome,
    thoixao_lib::core::i18n::IpcError,
> {
    wire::accept_tm_exact(
        w.app.handle().clone(),
        id,
        tier.to_owned(),
        unit_id,
        expected.to_owned(),
        force,
    )
}

#[test]
fn two_targets_in_one_tier_list_newest_first_with_dates_and_the_load_prefills_the_newest() {
    let w = wired("ex-two", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_work_dated(&source, "A", "self", "2026-06-28T00:00:00.000Z");
    w.seed_work_dated(&source, "B", "self", "2026-08-03T00:00:00.000Z");

    let got = fuzzy(&w, id);

    assert_eq!(
        exact_shape(&got),
        vec![
            ("B", "work", "mine", "2026-08-03T00:00:00.000Z"),
            ("A", "work", "mine", "2026-06-28T00:00:00.000Z"),
        ]
    );
    assert!(got.matches.is_empty());
    w.load();
    assert_eq!(w.with_open(|o| w_target(o, id)), "B");
}

#[test]
fn side_beats_date_across_tiers_in_the_exact_list() {
    let w = wired("ex-side", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_global_dated(&source, "A", "self", "2026-01-01T00:00:00.000Z");
    w.seed_work_dated(&source, "B", "other", "2026-09-01T00:00:00.000Z");

    let got = fuzzy(&w, id);

    assert_eq!(
        exact_shape(&got),
        vec![
            ("A", "global", "mine", "2026-01-01T00:00:00.000Z"),
            ("B", "work", "others", "2026-09-01T00:00:00.000Z"),
        ]
    );
}

#[test]
fn a_duplicate_target_collapses_to_one_row() {
    let w = wired("ex-dup", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    for day in ["01", "02", "03"] {
        w.seed_work_dated(
            &source,
            "A",
            "self",
            &format!("2026-05-{day}T00:00:00.000Z"),
        );
    }
    w.seed_work_dated(&source, "B", "self", "2026-04-01T00:00:00.000Z");

    let got = fuzzy(&w, id);

    assert_eq!(
        exact_shape(&got).iter().map(|r| r.0).collect::<Vec<_>>(),
        ["A", "B"]
    );
    assert_eq!(got.exact[0].created_at, "2026-05-03T00:00:00.000Z");
}

#[test]
fn one_distinct_target_gives_neither_list_nor_fuzzy_rows() {
    let w = wired("ex-one", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    w.seed_work(FUZZY_CURRENT, "A", "self");
    w.seed_global(FUZZY_CURRENT, "A", "other");
    let got = fuzzy(&w, w.first_id());
    assert!(got.exact.is_empty() && got.matches.is_empty());
}

#[test]
fn the_only_fuzzy_suggestion_already_in_use_leaves_the_strip_empty() {
    let w = wired("in-use-only", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    w.set_target_state(id, "near", "near");
    let got = fuzzy(&w, id);
    assert!(got.matches.is_empty() && got.exact.is_empty());
}

#[test]
fn a_fuzzy_suggestion_in_use_gives_its_slot_to_the_next_one() {
    let w = wired("in-use-slot", FUZZY_CURRENT, true);
    for (source, target) in [
        (FUZZY_NEAR, "cat"),
        ("The quick brown fox jumps over the lazy cow.", "cow"),
        ("The quick brown fox jumps over the lazy owl.", "owl"),
        ("The quick brown fox jumps over the lazy pig.", "pig"),
    ] {
        w.seed_work(source, target, "self");
    }
    let id = w.first_id();
    let before: Vec<String> = fuzzy(&w, id)
        .matches
        .iter()
        .map(|m| m.target_text.clone())
        .collect();
    assert_eq!(before.len(), 3);
    let in_use = before[0].clone();
    w.set_target_state(id, &in_use, &in_use);

    let after: Vec<String> = fuzzy(&w, id)
        .matches
        .iter()
        .map(|m| m.target_text.clone())
        .collect();

    assert_eq!(after.len(), 3, "{after:?}");
    assert!(!after.contains(&in_use), "{after:?}");
}

#[test]
fn an_exact_target_in_use_drops_out_of_the_exact_list() {
    let w = wired("in-use-exact", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_work_dated(&source, "A", "self", "2026-06-28T00:00:00.000Z");
    w.seed_work_dated(&source, "B", "self", "2026-08-03T00:00:00.000Z");
    w.set_target_state(id, "B", "B");

    let got = fuzzy(&w, id);

    assert_eq!(
        exact_shape(&got).iter().map(|r| r.0).collect::<Vec<_>>(),
        ["A"]
    );
}

#[test]
fn a_target_differing_only_by_surrounding_whitespace_counts_as_in_use() {
    let w = wired("in-use-trim", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    w.set_target_state(id, "  near \n", "  near \n");
    assert!(fuzzy(&w, id).matches.is_empty());
}

#[test]
fn an_untranslated_sentence_keeps_every_suggestion() {
    let w = wired("in-use-none", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_work(&source, "A", "self");
    w.seed_work(&source, "B", "self");
    w.set_target_state(id, "   ", "");
    assert_eq!(fuzzy(&w, id).exact.len(), 2);

    let w = wired("in-use-none-fz", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    w.set_target_state(id, "", "");
    assert_eq!(fuzzy_shape(&fuzzy(&w, id)), vec![("near", "work", "mine")]);
}

#[test]
fn an_exact_target_in_use_with_surrounding_whitespace_still_drops_out() {
    let w = wired("in-use-exact-trim", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_work_dated(&source, "A", "self", "2026-06-28T00:00:00.000Z");
    w.seed_work_dated(&source, "B", "self", "2026-08-03T00:00:00.000Z");
    w.set_target_state(id, "  B \n", "  B \n");

    let got = fuzzy(&w, id);

    assert_eq!(
        exact_shape(&got).iter().map(|r| r.0).collect::<Vec<_>>(),
        ["A"]
    );
}

#[test]
fn exact_targets_differing_only_by_surrounding_whitespace_are_one_translation() {
    let w = wired("ws-variant", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_work_dated(&source, "B", "self", "2026-08-03T00:00:00.000Z");
    w.seed_global_dated(&source, "B  ", "other", "2026-07-01T00:00:00.000Z");
    let got = fuzzy(&w, id);
    assert!(got.exact.is_empty() && got.matches.is_empty());

    w.seed_work_dated(&source, "A", "self", "2026-06-28T00:00:00.000Z");
    assert_eq!(
        exact_shape(&fuzzy(&w, id))
            .iter()
            .map(|r| r.0)
            .collect::<Vec<_>>(),
        ["B", "A"]
    );
    w.set_target_state(id, "B", "B");
    assert_eq!(
        exact_shape(&fuzzy(&w, id))
            .iter()
            .map(|r| r.0)
            .collect::<Vec<_>>(),
        ["A"]
    );
}

#[test]
fn no_exact_pair_leaves_the_exact_list_empty() {
    let w = wired("ex-none", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let got = fuzzy(&w, w.first_id());
    assert!(got.exact.is_empty());
    assert_eq!(got.matches.len(), 1);
}

fn two_targets(tag: &str) -> (Wired, i64, thoixao_lib::commands::segment::TmFuzzyMatches) {
    let w = wired(tag, "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_work_dated(&source, "A", "self", "2026-06-28T00:00:00.000Z");
    w.seed_global_dated(&source, "B", "other", "2026-08-03T00:00:00.000Z");
    let got = fuzzy(&w, id);
    (w, id, got)
}

#[test]
fn a_pick_writes_the_pairs_own_origin_with_baseline_and_no_version() {
    let (w, id, got) = two_targets("ex-pick");
    let b = got
        .exact
        .iter()
        .find(|x| x.target_text == "B")
        .expect("hang B");
    assert_eq!((b.tier, b.side), ("global", "others"));

    let out = pick(&w, id, b.tier, b.unit_id, &b.target_text, false).expect("chon");

    assert!(!out.needs_confirmation);
    assert_eq!(
        (
            out.target_text.as_str(),
            out.translation_origin.as_str(),
            out.status.as_str()
        ),
        ("B", "other", "draft")
    );
    assert_eq!(
        w.with_open(|o| state_of(o, id)),
        ("draft".to_owned(), "other".to_owned(), 0)
    );
    assert_eq!(
        w.target_and_baseline(id),
        ("B".to_owned(), "B".to_owned(), "other".to_owned())
    );

    let a = got
        .exact
        .iter()
        .find(|x| x.target_text == "A")
        .expect("hang A");
    pick(&w, id, a.tier, a.unit_id, &a.target_text, false).expect("chon lai");
    assert_eq!(w.with_open(|o| state_of(o, id)).1, "self");
    assert_eq!(
        w.target_and_baseline(id),
        ("A".to_owned(), "A".to_owned(), "self".to_owned())
    );
}

#[test]
fn a_pick_over_a_prefilled_text_never_asks() {
    let (w, id, got) = two_targets("ex-over-prefill");
    w.load();
    let prefilled = w.with_open(|o| w_target(o, id));
    assert_eq!(prefilled, "A");
    let b = got
        .exact
        .iter()
        .find(|x| x.target_text == "B")
        .expect("hang B");

    let out = pick(&w, id, b.tier, b.unit_id, &b.target_text, false).expect("chon");

    assert!(!out.needs_confirmation);
    assert_eq!(w.with_open(|o| w_target(o, id)), "B");
}

#[test]
fn a_pick_over_typed_text_writes_nothing_until_forced() {
    let (w, id, got) = two_targets("ex-over-typed");
    w.load();
    w.with_open(|open| {
        let chapter_id = segment_ids(open).0;
        type_text(open, chapter_id, id, "Ban nhap dang go.");
    });
    let b = got
        .exact
        .iter()
        .find(|x| x.target_text == "B")
        .expect("hang B");

    let held = pick(&w, id, b.tier, b.unit_id, &b.target_text, false).expect("giu");

    assert!(held.needs_confirmation);
    assert_eq!(held.unsigned_draft.as_deref(), Some("Ban nhap dang go."));
    assert_eq!(w.with_open(|o| w_target(o, id)), "Ban nhap dang go.");
    let forced = pick(&w, id, b.tier, b.unit_id, &b.target_text, true).expect("ghi de");
    assert!(!forced.needs_confirmation);
    assert_eq!(w.with_open(|o| w_target(o, id)), "B");
}

#[test]
fn a_pick_over_text_equal_to_the_baseline_never_asks_even_without_a_version() {
    let (w, id, got) = two_targets("ex-baseline");
    w.set_target_state(id, "Cu", "Cu");
    let b = got
        .exact
        .iter()
        .find(|x| x.target_text == "B")
        .expect("hang B");
    let out = pick(&w, id, b.tier, b.unit_id, &b.target_text, false).expect("chon");
    assert!(!out.needs_confirmation);
    assert_eq!(w.with_open(|o| w_target(o, id)), "B");
}

#[test]
fn a_pick_whose_pair_is_gone_or_whose_source_differs_writes_nothing() {
    let (w, id, got) = two_targets("ex-stale");
    let b = got
        .exact
        .iter()
        .find(|x| x.target_text == "B")
        .expect("hang B");
    let gone = pick(&w, id, b.tier, 9_999_999, &b.target_text, false).expect_err("cap da mat");
    assert_eq!(gone.code(), "tm.pair_not_found");

    w.seed_global_dated("Another source.", "Z", "self", "2026-09-09T00:00:00.000Z");
    let other_id = w
        .app
        .state::<Store>()
        .read(|conn| {
            conn.query_row("SELECT id FROM tm_unit WHERE target_text = 'Z'", [], |r| {
                r.get::<_, i64>(0)
            })
        })
        .expect("doc id");
    let differs = pick(&w, id, "global", other_id, "Z", false).expect_err("nguon khac");
    assert_eq!(differs.code(), "tm.pair_not_found");
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn accepting_a_row_whose_pair_was_edited_after_it_was_shown_writes_nothing_and_errors() {
    let w = wired("fz-edited", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let m = fuzzy(&w, id).matches.remove(0);
    w.with_open(|o| {
        o.store
            .write(|tx: &Transaction<'_>| {
                tx.execute("UPDATE tm_unit SET target_text = 'edited'", [])
            })
            .expect("sua cap")
    });

    let err = accept(&w, id, &m, false).expect_err("cap da doi");

    assert_eq!(err.code(), "tm.pair_not_found");
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn picking_a_target_edited_after_the_list_was_shown_writes_nothing_and_errors() {
    let (w, id, got) = two_targets("ex-edited");
    let b = got
        .exact
        .iter()
        .find(|x| x.target_text == "B")
        .expect("hang B");
    w.app
        .state::<Store>()
        .write(|tx: &Transaction<'_>| {
            tx.execute(
                "UPDATE tm_unit SET target_text = 'B2' WHERE target_text = 'B'",
                [],
            )
        })
        .expect("sua cap");

    let err = pick(&w, id, b.tier, b.unit_id, &b.target_text, false).expect_err("cap da doi");

    assert_eq!(err.code(), "tm.pair_not_found");
    assert_eq!(w.with_open(|o| w_target(o, id)), "");
}

#[test]
fn a_concordance_hit_carries_the_pair_date() {
    let w = wired("cc-date", "一。", true);
    w.seed_work_dated("他叫师父来。", "w", "other", "2026-03-04T05:06:07.000Z");
    let got = concordance(&w, "师父");
    assert_eq!(got.hits[0].created_at, "2026-03-04T05:06:07.000Z");
}

#[test]
fn concordance_lists_the_newest_pair_first_even_when_it_has_the_higher_id() {
    let w = wired("cc-date-order", "一。", true);
    w.seed_work_dated(
        "师父在这里。",
        "older-low-id",
        "self",
        "2026-06-28T00:00:00.000Z",
    );
    w.seed_work_dated(
        "他叫师父来。",
        "newer-high-id",
        "self",
        "2026-08-03T00:00:00.000Z",
    );
    let got = concordance(&w, "师父");
    assert_eq!(
        got.hits
            .iter()
            .map(|h| h.target_text.as_str())
            .collect::<Vec<_>>(),
        ["newer-high-id", "older-low-id"]
    );
}

#[test]
fn equal_percent_fuzzy_ties_list_the_newest_pair_first_even_when_it_has_the_higher_id() {
    let w = wired("fz-date-order", FUZZY_CURRENT, true);
    w.seed_work_dated(
        FUZZY_NEAR,
        "older-low-id",
        "self",
        "2026-06-28T00:00:00.000Z",
    );
    w.seed_work_dated(
        FUZZY_NEAR,
        "newer-high-id",
        "self",
        "2026-08-03T00:00:00.000Z",
    );
    let got = fuzzy(&w, w.first_id());
    assert_eq!(
        fuzzy_shape(&got).iter().map(|r| r.0).collect::<Vec<_>>(),
        ["newer-high-id", "older-low-id"]
    );
}

#[test]
fn a_pair_stored_three_times_takes_one_fuzzy_slot_shown_as_its_first_copy_in_ad18_order() {
    let w = wired("fz-dup", FUZZY_CURRENT, true);
    w.seed_work_dated(FUZZY_NEAR, "dup", "other", "2026-08-09T00:00:00.000Z");
    w.seed_global_dated(FUZZY_NEAR, "dup", "self", "2026-08-08T00:00:00.000Z");
    w.seed_global_dated(FUZZY_NEAR, "dup", "self", "2026-08-07T00:00:00.000Z");
    w.seed_global_dated(FUZZY_NEAR, "second", "self", "2026-08-02T00:00:00.000Z");
    w.seed_global_dated(FUZZY_NEAR, "third", "self", "2026-08-01T00:00:00.000Z");
    assert_eq!(
        fuzzy_shape(&fuzzy(&w, w.first_id())),
        [
            ("dup", "global", "mine"),
            ("second", "global", "mine"),
            ("third", "global", "mine")
        ]
    );
}

#[test]
fn a_pair_stored_twice_is_one_concordance_hit_and_counts_once_in_the_total() {
    let w = wired("cc-dup", "一。", true);
    w.seed_work_dated("他叫师父来。", "dup", "other", "2026-08-09T00:00:00.000Z");
    w.seed_global_dated("他叫师父来。", "dup", "self", "2026-08-08T00:00:00.000Z");
    w.seed_global_dated("师父在这里。", "single", "self", "2026-08-01T00:00:00.000Z");
    let got = concordance(&w, "师父");
    assert_eq!(got.total, 2);
    assert_eq!(
        concordance_shape(&got),
        [("dup", "global", "mine"), ("single", "global", "mine")]
    );
}

mod manage {
    use super::*;
    use thoixao_lib::commands::tm::{TmPairList, wire as tm_wire};

    fn list(w: &Wired, pair_origin: &str, tier: &str, search: &str) -> TmPairList {
        tm_wire::tm_list_pairs(
            w.app.handle().clone(),
            pair_origin.to_owned(),
            tier.to_owned(),
            search.to_owned(),
            None,
        )
        .expect("liet ke TM")
    }

    fn rows_of(l: &TmPairList) -> Vec<(String, String, &'static str, &'static str)> {
        l.groups
            .iter()
            .flat_map(|g| {
                g.rows.iter().map(|r| {
                    (
                        g.source_text.clone(),
                        r.target_text.clone(),
                        r.tier,
                        r.translation_origin,
                    )
                })
            })
            .collect()
    }

    fn health(l: &TmPairList) -> Vec<(&'static str, usize)> {
        l.health
            .iter()
            .map(|h| (h.translation_origin, h.count))
            .collect()
    }

    fn dated_work(w: &Wired, rows: &[(&str, &str, &str, &str)]) {
        w.with_open(|o| seed_dated(&o.store, rows));
    }

    fn dated_global(w: &Wired, rows: &[(&str, &str, &str, &str)]) {
        seed_dated(&w.app.state::<Store>(), rows);
    }

    fn work_ids(w: &Wired) -> Vec<(i64, String, String, String, String)> {
        w.with_open(tm_rows)
    }

    fn global_rows(w: &Wired) -> Vec<TmRow> {
        w.app
            .state::<Store>()
            .read(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT id, source_text, target_text, translation_origin, created_at FROM tm_unit ORDER BY id",
                )?;
                let rows = stmt
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(rows)
            })
            .expect("doc global tm_unit")
    }

    const D1: &str = "2026-03-01T00:00:00.000Z";
    const D2: &str = "2026-03-02T00:00:00.000Z";

    #[test]
    fn the_others_filter_keeps_both_tiers_and_the_health_strip_ignores_it() {
        let w = wired("mg-filter", "一。", true);
        dated_work(
            &w,
            &[
                ("s1", "a", "self", D1),
                ("s2", "b", "self", D1),
                ("s3", "c", "other", D1),
            ],
        );
        dated_global(&w, &[("s4", "d", "bilingual_import", D1)]);

        let got = list(&w, "others", "both", "");

        assert_eq!(rows_of(&got).len(), 2);
        assert_eq!((got.total_pairs, got.total_groups), (2, 2));
        assert_eq!(
            health(&got),
            vec![("self", 2), ("other", 1), ("bilingual_import", 1)]
        );
        assert!(rows_of(&got).iter().all(|r| r.3 != "self"));
    }

    #[test]
    fn the_count_wire_equals_the_unfiltered_listing_across_both_tiers() {
        let w = wired("mg-count", "一。", true);
        dated_work(&w, &[("s1", "a", "self", D1), ("s2", "b", "other", D1)]);
        dated_global(
            &w,
            &[("s3", "c", "bilingual_import", D1), ("s4", "a", "self", D2)],
        );

        let counted = tm_wire::tm_count_pairs(w.app.handle().clone())
            .expect("dem cap TM")
            .total;

        let listed = list(&w, "all", "both", "");
        assert_eq!(counted, listed.total_pairs as u64);
        assert_eq!(counted, 4);
    }

    #[test]
    fn the_same_pair_in_both_tiers_counts_twice_like_the_listing() {
        let w = wired("mg-count-dup", "一。", true);
        dated_work(&w, &[("s1", "a", "self", D1)]);
        dated_global(&w, &[("s1", "a", "self", D1)]);

        let counted = tm_wire::tm_count_pairs(w.app.handle().clone())
            .expect("dem cap TM")
            .total;

        assert_eq!(counted, list(&w, "all", "both", "").total_pairs as u64);
        assert_eq!(counted, 2);
    }

    #[test]
    fn a_stored_origin_filter_and_the_mine_side_filter_narrow_rows() {
        let w = wired("mg-origin", "一。", true);
        dated_work(&w, &[("s1", "a", "self", D1), ("s2", "b", "other", D1)]);
        dated_global(&w, &[("s3", "c", "bilingual_import", D1)]);

        assert_eq!(rows_of(&list(&w, "bilingual_import", "both", "")).len(), 1);
        assert_eq!(rows_of(&list(&w, "other", "both", "")).len(), 1);
        assert_eq!(rows_of(&list(&w, "mine", "both", "")).len(), 1);
        assert_eq!(rows_of(&list(&w, "all", "both", "")).len(), 3);
    }

    #[test]
    fn the_tier_filter_narrows_rows_and_the_health_strip() {
        let w = wired("mg-tier", "一。", true);
        dated_work(&w, &[("s1", "a", "self", D1)]);
        dated_global(&w, &[("s2", "b", "other", D1), ("s3", "c", "other", D1)]);

        let work_only = list(&w, "all", "work", "");
        assert_eq!(
            rows_of(&work_only).iter().map(|r| r.2).collect::<Vec<_>>(),
            vec!["work"]
        );
        assert_eq!(
            health(&work_only),
            vec![("self", 1), ("other", 0), ("bilingual_import", 0)]
        );
        let global_only = list(&w, "all", "global", "");
        assert_eq!(global_only.total_pairs, 2);
        assert_eq!(
            health(&global_only),
            vec![("self", 0), ("other", 2), ("bilingual_import", 0)]
        );
    }

    fn hidden_of(l: &TmPairList) -> Vec<(String, usize)> {
        l.groups
            .iter()
            .flat_map(|g| {
                g.rows
                    .iter()
                    .map(|r| (r.target_text.clone(), r.hidden_copies))
            })
            .collect()
    }

    #[test]
    fn a_tier_filter_reports_the_other_tiers_identical_copy_as_hidden_and_a_delete_leaves_it() {
        let w = wired("mg-hidden-tier", "一。", true);
        dated_work(&w, &[("S", "X", "other", D1)]);
        dated_global(&w, &[("S", "X", "other", D1)]);

        let narrowed = list(&w, "all", "work", "");
        assert_eq!(hidden_of(&narrowed), vec![("X".to_owned(), 1)]);
        let copies: Vec<(&str, i64)> = narrowed.groups[0].rows[0]
            .copies
            .iter()
            .map(|c| (c.tier, c.unit_id))
            .collect();
        assert_eq!(copies.len(), 1);

        delete_row(&w, &copies, "S", "X").expect("xoa ban Work");

        let after = list(&w, "all", "both", "");
        assert_eq!(
            rows_of(&after).iter().map(|r| r.2).collect::<Vec<_>>(),
            vec!["global"]
        );
        assert_eq!(hidden_of(&after), vec![("X".to_owned(), 0)]);
    }

    #[test]
    fn an_origin_filter_reports_the_copy_of_another_origin_as_hidden() {
        let w = wired("mg-hidden-origin", "一。", true);
        dated_work(&w, &[("S", "X", "self", D1), ("S", "X", "other", D2)]);

        assert_eq!(
            hidden_of(&list(&w, "mine", "both", "")),
            vec![("X".to_owned(), 1)]
        );
        assert_eq!(
            hidden_of(&list(&w, "other", "both", "")),
            vec![("X".to_owned(), 1)]
        );
    }

    #[test]
    fn a_search_filter_does_not_hide_copies_and_wide_filters_report_zero() {
        let w = wired("mg-hidden-none", "一。", true);
        dated_work(&w, &[("S", "X", "self", D1), ("S", "Y", "other", D2)]);
        dated_global(&w, &[("S", "X", "self", D1)]);

        assert_eq!(
            hidden_of(&list(&w, "all", "both", "")),
            vec![("X".to_owned(), 0), ("Y".to_owned(), 0)]
        );
        assert_eq!(
            hidden_of(&list(&w, "all", "both", "X")),
            vec![("X".to_owned(), 0)]
        );
    }

    #[test]
    fn two_hundred_and_fifty_sources_ship_two_hundred_groups_and_the_true_total() {
        let w = wired("mg-cap", "一。", true);
        let rows: Vec<(String, String)> = (0..250)
            .map(|i| (format!("source {i:03}"), format!("target {i}")))
            .collect();
        let refs: Vec<(&str, &str, &str)> = rows
            .iter()
            .map(|(s, t)| (s.as_str(), t.as_str(), "self"))
            .collect();
        w.with_open(|o| seed(&o.store, &refs));

        let got = list(&w, "all", "both", "");

        assert_eq!(
            (got.groups.len(), got.total_groups, got.total_pairs),
            (200, 250, 250)
        );
    }

    #[test]
    fn identical_pairs_in_one_source_collapse_into_one_row_and_stored_rows_stay() {
        let w = wired("mg-group", "一。", true);
        dated_work(
            &w,
            &[
                ("S", "A", "self", D1),
                ("S", "B", "self", D1),
                ("S", "A", "self", D1),
            ],
        );

        let got = list(&w, "all", "both", "");

        assert_eq!(got.groups.len(), 1);
        assert_eq!(
            (
                got.groups[0].rows.len(),
                got.groups[0].distinct_targets,
                got.total_pairs
            ),
            (2, 2, 3)
        );
        assert_eq!(got.groups[0].rows[0].copies.len(), 2);
        assert_eq!(work_ids(&w).len(), 3);
    }

    #[test]
    fn groups_come_newest_row_first_and_rows_inside_follow_ad_18() {
        let w = wired("mg-order", "一。", true);
        dated_work(
            &w,
            &[("old", "o", "self", D1), ("mix", "work-other", "other", D2)],
        );
        dated_global(&w, &[("mix", "global-mine", "self", D1)]);

        let got = list(&w, "all", "both", "");

        assert_eq!(
            got.groups
                .iter()
                .map(|g| g.source_text.as_str())
                .collect::<Vec<_>>(),
            vec!["mix", "old"]
        );
        assert_eq!(
            got.groups[0]
                .rows
                .iter()
                .map(|r| r.target_text.as_str())
                .collect::<Vec<_>>(),
            vec!["global-mine", "work-other"]
        );
    }

    #[test]
    fn search_matches_source_or_target_by_the_concordance_rule() {
        let w = wired("mg-search", "一。", true);
        dated_work(
            &w,
            &[
                ("He met Master Li.", "xx", "self", D1),
                ("other source", "Gặp SƯ PHỤ", "self", D1),
            ],
        );
        dated_global(&w, &[("师父来了", "zz", "other", D1)]);

        assert_eq!(rows_of(&list(&w, "all", "both", "master li")).len(), 1);
        assert_eq!(rows_of(&list(&w, "all", "both", "sư phụ")).len(), 1);
        assert_eq!(rows_of(&list(&w, "all", "both", "师父")).len(), 1);
        assert_eq!(rows_of(&list(&w, "all", "both", "師父")).len(), 1);
        let none = list(&w, "all", "both", "absent");
        assert_eq!((none.total_pairs, none.tm_empty), (0, false));
    }

    #[test]
    fn an_empty_tm_reports_tm_empty_and_an_unknown_filter_is_an_error() {
        let w = wired("mg-empty", "一。", true);
        assert!(list(&w, "all", "both", "").tm_empty);
        let err = tm_wire::tm_list_pairs(
            w.app.handle().clone(),
            "bogus".to_owned(),
            "both".to_owned(),
            String::new(),
            None,
        )
        .expect_err("origin la");
        assert_eq!(err.code(), "tm.invalid_filter");
        let err = tm_wire::tm_list_pairs(
            w.app.handle().clone(),
            "all".to_owned(),
            "bogus".to_owned(),
            String::new(),
            None,
        )
        .expect_err("tang la");
        assert_eq!(err.code(), "tm.invalid_filter");
    }

    #[test]
    fn with_no_work_open_the_list_shows_global_only_and_push_is_unavailable() {
        let w = wired("mg-nowork", "一。", true);
        dated_global(&w, &[("g", "t", "other", D1)]);
        {
            let state = w.app.state::<OpenWorkState>();
            *state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        }

        let got = list(&w, "all", "both", "");

        assert!(!got.work_open);
        assert_eq!(
            rows_of(&got).iter().map(|r| r.2).collect::<Vec<_>>(),
            vec!["global"]
        );
        let err = push_row(&w, &[("work", 1)], "S", "A").expect_err("khong co tac pham");
        assert_eq!(err.code(), "work.none_open");
    }

    type PairResult =
        Result<thoixao_lib::commands::tm::TmPairWire, thoixao_lib::core::i18n::IpcError>;

    fn arg(tier: &str, id: i64) -> thoixao_lib::commands::tm::TmCopyArg {
        thoixao_lib::commands::tm::TmCopyArg {
            tier: tier.to_owned(),
            unit_id: id,
        }
    }

    fn args(copies: &[(&str, i64)]) -> Vec<thoixao_lib::commands::tm::TmCopyArg> {
        copies.iter().map(|(t, i)| arg(t, *i)).collect()
    }

    fn stored_pair(w: &Wired, tier: &str, id: i64) -> (String, String) {
        let found = if tier == "work" {
            w.with_open(tm_rows).into_iter().find(|r| r.0 == id)
        } else {
            global_rows(w).into_iter().find(|r| r.0 == id)
        };
        found.map_or_else(|| (String::new(), String::new()), |r| (r.1, r.2))
    }

    fn update_row(
        w: &Wired,
        copies: &[(&str, i64)],
        source: &str,
        expected: &str,
        text: &str,
    ) -> PairResult {
        tm_wire::tm_update_pair_target(
            w.app.handle().clone(),
            args(copies),
            source.to_owned(),
            expected.to_owned(),
            text.to_owned(),
        )
    }

    fn delete_row(
        w: &Wired,
        copies: &[(&str, i64)],
        source: &str,
        expected: &str,
    ) -> Result<(), thoixao_lib::core::i18n::IpcError> {
        tm_wire::tm_delete_pair(
            w.app.handle().clone(),
            args(copies),
            source.to_owned(),
            expected.to_owned(),
        )
    }

    fn push_row(w: &Wired, copies: &[(&str, i64)], source: &str, expected: &str) -> PairResult {
        tm_wire::tm_push_pair_to_global(
            w.app.handle().clone(),
            args(copies),
            source.to_owned(),
            expected.to_owned(),
        )
    }

    fn update(w: &Wired, tier: &str, id: i64, text: &str) -> PairResult {
        let (source, target) = stored_pair(w, tier, id);
        update_row(w, &[(tier, id)], &source, &target, text)
    }

    fn delete_one(w: &Wired, tier: &str, id: i64) -> Result<(), thoixao_lib::core::i18n::IpcError> {
        let (source, target) = stored_pair(w, tier, id);
        delete_row(w, &[(tier, id)], &source, &target)
    }

    fn edited_others_pair(tag: &str) -> (Wired, TmRow, thoixao_lib::commands::tm::TmPairWire) {
        let w = wired(tag, FUZZY_CURRENT, true);
        dated_work(&w, &[(FUZZY_NEAR, "old text", "other", D1)]);
        let before = work_ids(&w).remove(0);
        let edited = update(&w, "work", before.0, "X").expect("sua");
        (w, before, edited)
    }

    #[test]
    fn editing_keeps_the_id_the_source_and_the_date_and_replaces_the_target() {
        let (w, before, edited) = edited_others_pair("mg-edit-keep");

        assert_eq!(
            (
                edited.unit_id,
                edited.target_text.as_str(),
                edited.created_at.as_str()
            ),
            (before.0, "X", D1)
        );
        let after = work_ids(&w);
        assert_eq!(after.len(), 1);
        assert_eq!(
            (
                after[0].0,
                after[0].1.as_str(),
                after[0].2.as_str(),
                after[0].4.as_str()
            ),
            (before.0, FUZZY_NEAR, "X", D1)
        );
    }

    #[test]
    fn editing_an_others_pair_makes_its_origin_self() {
        let (w, _, edited) = edited_others_pair("mg-edit-origin");

        assert_eq!(edited.translation_origin, "self");
        assert_eq!(work_ids(&w)[0].3, "self");
    }

    #[test]
    fn the_next_fuzzy_and_concordance_lookups_see_the_edited_target() {
        let (w, _, _) = edited_others_pair("mg-edit-lookup");

        let id = w.first_id();
        assert_eq!(
            fuzzy(&w, id)
                .matches
                .iter()
                .map(|m| m.target_text.as_str())
                .collect::<Vec<_>>(),
            vec!["X"]
        );
        let hits = concordance(&w, "quick brown");
        assert_eq!(
            hits.hits
                .iter()
                .map(|h| h.target_text.as_str())
                .collect::<Vec<_>>(),
            vec!["X"]
        );
    }

    #[test]
    fn editing_a_global_pair_works_in_place_too() {
        let w = wired("mg-edit-global", "一。", true);
        dated_global(&w, &[("s", "t", "bilingual_import", D1)]);
        let id = global_rows(&w)[0].0;

        update(&w, "global", id, "t2").expect("sua global");

        let rows = global_rows(&w);
        assert_eq!(
            (rows[0].0, rows[0].2.as_str(), rows[0].4.as_str()),
            (id, "t2", D1)
        );
    }

    #[test]
    fn a_blank_edit_is_refused_and_writes_nothing() {
        let w = wired("mg-edit-empty", "一。", true);
        dated_work(&w, &[("s", "keep", "other", D1)]);
        let id = work_ids(&w)[0].0;
        let before = work_ids(&w);

        for blank in ["", "  ", " \u{3000}\n"] {
            assert_eq!(
                update(&w, "work", id, blank).expect_err("trong").code(),
                "tm.target_empty"
            );
        }

        assert_eq!(work_ids(&w), before);
    }

    #[test]
    fn editing_or_deleting_or_pushing_a_gone_pair_answers_pair_not_found_and_writes_nothing() {
        let w = wired("mg-stale", "一。", true);
        dated_work(&w, &[("s", "keep", "other", D1)]);
        dated_global(&w, &[("g", "keep", "other", D1)]);
        let before = (work_ids(&w), global_rows(&w));

        assert_eq!(
            update(&w, "work", 9_999, "x").expect_err("da mat").code(),
            "tm.pair_not_found"
        );
        assert_eq!(
            update(&w, "global", 9_999, "x").expect_err("da mat").code(),
            "tm.pair_not_found"
        );
        assert_eq!(
            update(&w, "nowhere", 1, "x").expect_err("tang la").code(),
            "tm.pair_not_found"
        );
        assert_eq!(
            delete_one(&w, "work", 9_999).expect_err("da mat").code(),
            "tm.pair_not_found"
        );
        assert_eq!(
            push_row(&w, &[("work", 9_999)], "", "")
                .expect_err("da mat")
                .code(),
            "tm.pair_not_found"
        );
        assert_eq!(
            update_row(&w, &[], "s", "keep", "x")
                .expect_err("khong ban sao")
                .code(),
            "tm.pair_not_found"
        );

        assert_eq!((work_ids(&w), global_rows(&w)), before);
    }

    #[test]
    fn deleting_one_pair_removes_only_it_and_the_next_concordance_misses_it() {
        let w = wired("mg-delete", "一。", true);
        dated_work(
            &w,
            &[("师父甲", "a", "self", D1), ("师父乙", "b", "self", D1)],
        );
        let first = work_ids(&w)[0].0;
        assert_eq!(concordance(&w, "师父").total, 2);

        delete_one(&w, "work", first).expect("xoa");

        assert_eq!(work_ids(&w).len(), 1);
        assert_eq!(
            concordance_shape(&concordance(&w, "师父")),
            vec![("b", "work", "mine")]
        );
    }

    #[test]
    fn deleting_a_global_pair_leaves_the_work_pair_with_the_same_id() {
        let w = wired("mg-delete-global", "一。", true);
        dated_work(&w, &[("s", "w", "self", D1)]);
        dated_global(&w, &[("s", "g", "self", D1)]);
        let id = global_rows(&w)[0].0;

        delete_one(&w, "global", id).expect("xoa global");

        assert!(global_rows(&w).is_empty());
        assert_eq!(work_ids(&w).len(), 1);
    }

    fn delete_others(w: &Wired, tier: &str) -> thoixao_lib::commands::tm::TmDeleteOthersOutcome {
        tm_wire::tm_delete_others(w.app.handle().clone(), tier.to_owned()).expect("xoa nguoi khac")
    }

    #[test]
    fn bulk_delete_in_the_work_tier_removes_every_others_side_pair_there_and_nothing_else() {
        let w = wired("mg-bulk-work", "一。", true);
        dated_work(
            &w,
            &[
                ("a", "1", "other", D1),
                ("b", "2", "bilingual_import", D1),
                ("c", "3", "other", D2),
                ("d", "4", "self", D1),
            ],
        );
        dated_global(&w, &[("e", "5", "other", D1), ("f", "6", "self", D1)]);
        let global_before = global_rows(&w);

        let out = delete_others(&w, "work");

        assert_eq!((out.deleted_work, out.deleted_global), (3, 0));
        assert_eq!(
            work_ids(&w)
                .iter()
                .map(|r| r.3.as_str())
                .collect::<Vec<_>>(),
            vec!["self"]
        );
        assert_eq!(global_rows(&w), global_before);
    }

    #[test]
    fn bulk_delete_over_both_tiers_removes_the_others_side_from_each() {
        let w = wired("mg-bulk-both", "一。", true);
        dated_work(&w, &[("a", "1", "other", D1), ("d", "4", "self", D1)]);
        dated_global(
            &w,
            &[("e", "5", "bilingual_import", D1), ("f", "6", "self", D1)],
        );

        let out = delete_others(&w, "both");

        assert_eq!((out.deleted_work, out.deleted_global), (1, 1));
        assert_eq!(work_ids(&w).len() + global_rows(&w).len(), 2);
    }

    #[test]
    fn bulk_delete_in_the_global_tier_leaves_the_work_tier_alone() {
        let w = wired("mg-bulk-global", "一。", true);
        dated_work(&w, &[("a", "1", "other", D1)]);
        dated_global(&w, &[("e", "5", "other", D1)]);

        let out = delete_others(&w, "global");

        assert_eq!((out.deleted_work, out.deleted_global), (0, 1));
        assert_eq!(work_ids(&w).len(), 1);
    }

    #[test]
    fn bulk_delete_of_the_work_tier_without_a_work_is_an_error() {
        let w = wired("mg-bulk-nowork", "一。", true);
        dated_global(&w, &[("e", "5", "other", D1)]);
        {
            let state = w.app.state::<OpenWorkState>();
            *state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        }
        assert_eq!(
            tm_wire::tm_delete_others(w.app.handle().clone(), "work".to_owned())
                .expect_err("khong co tac pham")
                .code(),
            "work.none_open"
        );
        assert_eq!(global_rows(&w).len(), 1);
    }

    fn push(w: &Wired, id: i64) -> PairResult {
        let (source, target) = stored_pair(w, "work", id);
        push_row(w, &[("work", id)], &source, &target)
    }

    #[test]
    fn pushing_a_work_pair_moves_it_to_global_keeping_origin_and_date() {
        let w = wired("mg-push", "一。", true);
        dated_work(&w, &[("S", "A", "other", D1)]);
        let id = work_ids(&w)[0].0;

        let moved = push(&w, id).expect("day len");

        assert_eq!(
            (
                moved.tier,
                moved.translation_origin,
                moved.created_at.as_str()
            ),
            ("global", "other", D1)
        );
        let global = global_rows(&w);
        assert_eq!(
            global
                .iter()
                .map(|r| (r.1.as_str(), r.2.as_str(), r.3.as_str(), r.4.as_str()))
                .collect::<Vec<_>>(),
            vec![("S", "A", "other", D1)]
        );
        assert_eq!(moved.unit_id, global[0].0);
        assert!(work_ids(&w).is_empty());
    }

    #[test]
    fn pushing_a_pair_global_already_holds_is_refused_and_both_tiers_stay_as_they_were() {
        let w = wired("mg-push-dup", "一。", true);
        dated_work(&w, &[("S", "A", "other", D1)]);
        dated_global(&w, &[("S", "A", "self", D2)]);
        let id = work_ids(&w)[0].0;
        let before = (work_ids(&w), global_rows(&w));

        let err = push(&w, id).expect_err("trung");

        assert_eq!(err.code(), "tm.global_pair_exists");
        assert_eq!((work_ids(&w), global_rows(&w)), before);
    }

    #[test]
    fn a_pair_that_differs_only_in_target_is_not_a_duplicate() {
        let w = wired("mg-push-near", "一。", true);
        dated_work(&w, &[("S", "A", "self", D1)]);
        dated_global(&w, &[("S", "B", "self", D1)]);
        let id = work_ids(&w)[0].0;

        push(&w, id).expect("day len");

        assert_eq!(global_rows(&w).len(), 2);
    }

    #[test]
    fn the_list_wire_carries_exactly_the_documented_fields() {
        let w = wired("mg-wire", "一。", true);
        dated_work(&w, &[("S", "A", "other", D1)]);

        let json = serde_json::to_value(list(&w, "all", "both", "")).expect("tuan tu hoa");

        let keys = |v: &serde_json::Value| -> Vec<String> {
            let mut k: Vec<String> = v.as_object().expect("doi tuong").keys().cloned().collect();
            k.sort();
            k
        };
        assert_eq!(
            keys(&json),
            [
                "groups",
                "health",
                "tier_totals",
                "tm_empty",
                "total_groups",
                "total_pairs",
                "work_open"
            ]
        );
        assert_eq!(
            keys(&json["groups"][0]),
            ["distinct_targets", "rows", "source_text"]
        );
        assert_eq!(
            keys(&json["groups"][0]["rows"][0]),
            [
                "copies",
                "created_at",
                "hidden_copies",
                "side",
                "target_text",
                "tier",
                "translation_origin",
                "unit_id"
            ]
        );
        assert_eq!(
            keys(&json["groups"][0]["rows"][0]["copies"][0]),
            ["tier", "unit_id"]
        );
        assert_eq!(keys(&json["health"][0]), ["count", "translation_origin"]);
        let pair = serde_json::to_value(update(&w, "work", work_ids(&w)[0].0, "B").expect("sua"))
            .expect("tuan tu hoa");
        assert_eq!(
            keys(&pair),
            [
                "created_at",
                "side",
                "source_text",
                "target_text",
                "tier",
                "translation_origin",
                "unit_id"
            ]
        );
    }

    fn copies_of_first_row(l: &TmPairList) -> Vec<(&'static str, i64)> {
        l.groups[0].rows[0]
            .copies
            .iter()
            .map(|c| (c.tier, c.unit_id))
            .collect()
    }

    #[test]
    fn identical_pairs_collapse_across_tiers_and_origins_into_the_first_copy_in_ad_18_order() {
        let w = wired("mg-collapse", "一。", true);
        dated_work(&w, &[("S", "A", "other", D2)]);
        dated_global(&w, &[("S", "A", "self", D1)]);

        let got = list(&w, "all", "both", "");

        assert_eq!(
            (got.groups.len(), got.groups[0].rows.len(), got.total_pairs),
            (1, 1, 2)
        );
        let row = &got.groups[0].rows[0];
        assert_eq!(
            (row.tier, row.translation_origin, row.side),
            ("global", "self", "mine")
        );
        let copies = copies_of_first_row(&got);
        assert_eq!(
            copies.iter().map(|c| c.0).collect::<Vec<_>>(),
            vec!["global", "work"]
        );
        assert_eq!(
            health(&got),
            vec![("self", 1), ("other", 1), ("bilingual_import", 0)]
        );
    }

    #[test]
    fn editing_a_collapsed_row_rewrites_every_copy_and_labels_each_self() {
        let w = wired("mg-edit-copies", "一。", true);
        dated_work(
            &w,
            &[("S", "A", "other", D2), ("S", "A", "bilingual_import", D1)],
        );
        dated_global(&w, &[("S", "A", "other", D1)]);
        let copies = copies_of_first_row(&list(&w, "all", "both", ""));

        update_row(&w, &copies, "S", "A", "B").expect("sua ca hang");

        let work = work_ids(&w);
        assert!(work.iter().all(|r| r.2 == "B" && r.3 == "self"));
        let global = global_rows(&w);
        assert!(global.iter().all(|r| r.2 == "B" && r.3 == "self"));
        assert_eq!(work.len() + global.len(), 3);
    }

    #[test]
    fn a_row_action_skips_copies_whose_target_changed_and_a_fully_stale_row_is_not_found() {
        let w = wired("mg-live", "一。", true);
        dated_work(&w, &[("S", "A", "self", D1), ("S", "A", "self", D2)]);
        let ids: Vec<i64> = work_ids(&w).iter().map(|r| r.0).collect();
        update(&w, "work", ids[0], "changed").expect("doi mot ban sao");
        let copies = [("work", ids[0]), ("work", ids[1])];

        delete_row(&w, &copies, "S", "A").expect("xoa ban con nguyen");

        assert_eq!(
            work_ids(&w)
                .iter()
                .map(|r| r.2.as_str())
                .collect::<Vec<_>>(),
            vec!["changed"]
        );
        assert_eq!(
            delete_row(&w, &copies, "S", "A").expect_err("het").code(),
            "tm.pair_not_found"
        );
        assert_eq!(
            update_row(&w, &copies, "S", "A", "x")
                .expect_err("het")
                .code(),
            "tm.pair_not_found"
        );
    }

    #[test]
    fn deleting_a_collapsed_row_removes_every_copy_in_both_tiers() {
        let w = wired("mg-delete-copies", "一。", true);
        dated_work(
            &w,
            &[
                ("S", "A", "self", D1),
                ("S", "A", "other", D2),
                ("S", "B", "self", D1),
            ],
        );
        dated_global(&w, &[("S", "A", "self", D1)]);
        let copies = copies_of_first_row(&list(&w, "all", "both", "A"));
        assert_eq!(copies.len(), 3);

        delete_row(&w, &copies, "S", "A").expect("xoa ca hang");

        assert_eq!(
            work_ids(&w)
                .iter()
                .map(|r| r.2.as_str())
                .collect::<Vec<_>>(),
            vec!["B"]
        );
        assert!(global_rows(&w).is_empty());
    }

    #[test]
    fn pushing_a_collapsed_row_keeps_the_first_ad18_copys_origin_and_date() {
        let w = wired("mg-push-copies", "一。", true);
        const D3: &str = "2026-03-03T00:00:00.000Z";
        dated_work(
            &w,
            &[
                ("S", "A", "self", D1),
                ("S", "A", "self", D2),
                ("S", "A", "other", D3),
            ],
        );
        let copies = copies_of_first_row(&list(&w, "all", "both", ""));
        assert_eq!(copies.len(), 3);

        let moved = push_row(&w, &copies, "S", "A").expect("day ca hang");

        assert_eq!(
            (
                moved.tier,
                moved.translation_origin,
                moved.created_at.as_str()
            ),
            ("global", "self", D2)
        );
        let global = global_rows(&w);
        assert_eq!(
            global
                .iter()
                .map(|r| (r.3.as_str(), r.4.as_str()))
                .collect::<Vec<_>>(),
            vec![("self", D2)]
        );
        assert!(work_ids(&w).is_empty());
    }

    #[test]
    fn pushing_listed_copies_that_were_deleted_meanwhile_is_not_found_and_writes_nothing() {
        let w = wired("mg-push-gone", "一。", true);
        dated_work(&w, &[("S", "A", "self", D1), ("S", "A", "self", D2)]);
        let copies = copies_of_first_row(&list(&w, "all", "both", ""));
        delete_row(&w, &copies, "S", "A").expect("xoa o noi khac");
        let before = (work_ids(&w), global_rows(&w));

        let err = push_row(&w, &copies, "S", "A").expect_err("ban sao da mat");

        assert_eq!(err.code(), "tm.pair_not_found");
        assert_eq!((work_ids(&w), global_rows(&w)), before);
    }

    #[test]
    fn pushing_when_one_listed_copys_target_changed_moves_only_the_unchanged_copy() {
        let w = wired("mg-push-changed", "一。", true);
        dated_work(&w, &[("S", "A", "self", D1), ("S", "A", "self", D2)]);
        let ids: Vec<i64> = work_ids(&w).iter().map(|r| r.0).collect();
        let copies = copies_of_first_row(&list(&w, "all", "both", ""));
        update(&w, "work", ids[1], "changed").expect("doi mot ban sao");

        push_row(&w, &copies, "S", "A").expect("day ban con nguyen");

        assert_eq!(
            work_ids(&w)
                .iter()
                .map(|r| r.2.as_str())
                .collect::<Vec<_>>(),
            vec!["changed"]
        );
        assert_eq!(
            global_rows(&w)
                .iter()
                .map(|r| r.2.as_str())
                .collect::<Vec<_>>(),
            vec!["A"]
        );
    }

    #[test]
    fn pushing_a_row_that_already_has_a_global_copy_is_refused_and_writes_nothing() {
        let w = wired("mg-push-has-global", "一。", true);
        dated_work(&w, &[("S", "A", "self", D1)]);
        dated_global(&w, &[("S", "A", "self", D1)]);
        let copies = copies_of_first_row(&list(&w, "all", "both", ""));
        let before = (work_ids(&w), global_rows(&w));

        let err = push_row(&w, &copies, "S", "A").expect_err("co ban sao global");

        assert_eq!(err.code(), "tm.global_pair_exists");
        assert_eq!((work_ids(&w), global_rows(&w)), before);
    }

    #[test]
    fn saving_the_unchanged_target_writes_nothing_and_keeps_the_origin() {
        let w = wired("mg-edit-same", "一。", true);
        dated_work(&w, &[("S", "A", "other", D1)]);
        dated_global(&w, &[("S", "A", "bilingual_import", D2)]);
        let copies = copies_of_first_row(&list(&w, "all", "both", ""));
        let before = (work_ids(&w), global_rows(&w));

        update_row(&w, &copies, "S", "A", "A").expect("khong doi");

        assert_eq!((work_ids(&w), global_rows(&w)), before);
    }

    #[test]
    fn a_search_changes_the_rows_but_not_the_health_strip() {
        let w = wired("mg-health-search", "一。", true);
        dated_work(
            &w,
            &[("alpha", "x", "self", D1), ("beta", "y", "other", D1)],
        );
        dated_global(&w, &[("gamma", "z", "bilingual_import", D1)]);

        let all = list(&w, "all", "both", "");
        let searched = list(&w, "all", "both", "alpha");

        assert_eq!(searched.total_pairs, 1);
        assert_eq!(health(&searched), health(&all));
        assert_eq!(
            health(&searched),
            vec![("self", 1), ("other", 1), ("bilingual_import", 1)]
        );
    }

    #[test]
    fn group_order_follows_the_newest_row_even_when_alphabetical_order_disagrees() {
        let w = wired("mg-order-newest", "一。", true);
        dated_work(&w, &[("aaa", "1", "self", D1), ("zzz", "2", "self", D2)]);

        let got = list(&w, "all", "both", "");

        assert_eq!(
            got.groups
                .iter()
                .map(|g| g.source_text.as_str())
                .collect::<Vec<_>>(),
            vec!["zzz", "aaa"]
        );
    }

    #[test]
    fn bulk_delete_over_both_tiers_with_no_work_open_deletes_global_only() {
        let w = wired("mg-bulk-both-nowork", "一。", true);
        dated_work(&w, &[("a", "1", "other", D1)]);
        dated_global(&w, &[("e", "5", "other", D1), ("f", "6", "self", D1)]);
        {
            let state = w.app.state::<OpenWorkState>();
            *state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        }

        let out = delete_others(&w, "both");

        assert_eq!((out.deleted_work, out.deleted_global), (0, 1));
        assert_eq!(
            global_rows(&w)
                .iter()
                .map(|r| r.3.as_str())
                .collect::<Vec<_>>(),
            vec!["self"]
        );
    }

    #[test]
    fn editing_or_deleting_a_row_with_a_work_copy_and_no_work_open_is_an_error_and_leaves_global_alone()
     {
        let w = wired("mg-copies-nowork", "一。", true);
        dated_work(&w, &[("s", "t", "self", D1)]);
        dated_global(&w, &[("s", "t", "self", D1)]);
        let work_id = work_ids(&w)[0].0;
        let gid = global_rows(&w)[0].0;
        let before = global_rows(&w);
        {
            let state = w.app.state::<OpenWorkState>();
            *state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        }
        let copies = [("work", work_id), ("global", gid)];

        let edit = update_row(&w, &copies, "s", "t", "u").expect_err("khong co tac pham");
        let delete = delete_row(&w, &copies, "s", "t").expect_err("khong co tac pham");

        assert_eq!(
            (edit.code(), delete.code()),
            ("work.none_open", "work.none_open")
        );
        assert_eq!(global_rows(&w), before);
    }

    #[test]
    fn listing_the_work_tier_with_no_work_open_is_an_error() {
        let w = wired("mg-list-work-nowork", "一。", true);
        {
            let state = w.app.state::<OpenWorkState>();
            *state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        }

        let err = tm_wire::tm_list_pairs(
            w.app.handle().clone(),
            "all".to_owned(),
            "work".to_owned(),
            String::new(),
            None,
        )
        .expect_err("khong co tac pham");

        assert_eq!(err.code(), "work.none_open");
    }

    #[test]
    fn the_exact_lookup_sees_an_edit_and_then_a_delete() {
        let w = wired("mg-exact-lookup", "A dragon roared.", true);
        let id = w.first_id();
        let source = w.source(id);
        dated_work(&w, &[(source.as_str(), "old", "other", D1)]);
        dated_global(&w, &[(source.as_str(), "fixed", "self", D1)]);
        let pair_id = work_ids(&w)[0].0;

        update(&w, "work", pair_id, "X").expect("sua");
        assert_eq!(
            fuzzy(&w, id)
                .exact
                .iter()
                .map(|m| m.target_text.as_str())
                .collect::<Vec<_>>(),
            vec!["X", "fixed"]
        );

        delete_one(&w, "work", pair_id).expect("xoa");
        assert!(fuzzy(&w, id).exact.is_empty(), "one target left is no list");
    }
}

use thoixao_lib::commands::glossary::{GlossaryTmSuggestion, glossary_tm_suggestions};

fn suggestions(global: &Store, open: Option<&OpenWork>, term: &str) -> Vec<(String, u32)> {
    glossary_tm_suggestions(Some(global), open, term)
        .expect("de xuat")
        .suggestions
        .into_iter()
        .map(|GlossaryTmSuggestion { target_text, count }| (target_text, count))
        .collect()
}

#[test]
fn a_term_is_suggested_from_pairs_whose_source_equals_it_grouped_by_target() {
    let (root, open) = work("sug-group", "一。");
    let global = open_global_db(&root);
    seed(&open.store, &[("T", "y", "self"), ("T", "x", "self")]);
    seed(&global, &[("T", "x", "other"), ("T", "z", "other")]);

    let got = suggestions(&global, Some(&open), "T");

    assert_eq!(
        got,
        [
            ("x".to_owned(), 2),
            ("y".to_owned(), 1),
            ("z".to_owned(), 1)
        ]
    );
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_pair_whose_source_only_contains_the_term_is_not_a_suggestion() {
    let (root, open) = work("sug-substring", "一。");
    let global = open_global_db(&root);
    seed(
        &open.store,
        &[("a long sentence with T inside", "x", "self")],
    );
    seed(&global, &[("TT", "y", "self")]);

    assert!(suggestions(&global, Some(&open), "T").is_empty());
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn suggestions_come_from_the_global_tier_alone_when_no_work_is_open() {
    let (root, open) = work("sug-global-only", "一。");
    let global = open_global_db(&root);
    seed(&open.store, &[("T", "w", "self")]);
    seed(&global, &[("T", "g", "self")]);

    assert_eq!(suggestions(&global, None, "T"), [("g".to_owned(), 1)]);
    assert_eq!(
        glossary_tm_suggestions(None, None, "T")
            .expect_err("no global store")
            .code(),
        "store.open_failed"
    );
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_count_wire_splits_both_tiers_by_side() {
    let w = wired("mg-count-sides", "一。", true);
    w.seed_work_dated("s1", "a", "self", "2026-03-01T00:00:00.000Z");
    w.seed_work_dated("s2", "b", "other", "2026-03-01T00:00:00.000Z");
    w.seed_global_dated("s3", "c", "bilingual_import", "2026-03-01T00:00:00.000Z");
    w.seed_global_dated("s4", "a", "self", "2026-03-01T00:00:00.000Z");

    let counted = thoixao_lib::commands::tm::wire::tm_count_pairs(w.app.handle().clone())
        .expect("dem cap TM");

    assert_eq!((counted.total, counted.mine, counted.others), (4, 2, 2));
    assert_eq!(
        serde_json::to_value(counted).expect("json"),
        serde_json::json!({"total": 4, "mine": 2, "others": 2})
    );
}

fn chapter_status_of(w: &Wired) -> String {
    w.with_open(|open| {
        open.store
            .read(|conn| conn.query_row("SELECT status FROM chapter LIMIT 1", [], |r| r.get(0)))
            .expect("doc trang thai Chuong")
    })
}

#[test]
fn picking_an_exact_target_starts_the_chapter_and_reports_it() {
    let (w, id, got) = two_targets("ex-starts");
    let b = got
        .exact
        .iter()
        .find(|x| x.target_text == "B")
        .expect("hang B");
    assert_eq!(chapter_status_of(&w), "not_started");

    let out = pick(&w, id, b.tier, b.unit_id, &b.target_text, false).expect("chon");

    assert!(out.chapter_started);
    assert_eq!(chapter_status_of(&w), "in_progress");
}

#[test]
fn accepting_a_fuzzy_row_starts_the_chapter_and_reports_it() {
    let w = wired("fz-starts", FUZZY_CURRENT, true);
    w.seed_work(FUZZY_NEAR, "near", "self");
    let id = w.first_id();
    let m = fuzzy(&w, id).matches.remove(0);

    let out = accept(&w, id, &m, false).expect("nhan");

    assert!(out.chapter_started);
    assert_eq!(chapter_status_of(&w), "in_progress");
}

#[test]
fn the_exact_tm_prefill_on_load_leaves_the_chapter_not_started() {
    let w = wired("ex-prefill-keeps", "A dragon roared.", true);
    let id = w.first_id();
    let source = w.source(id);
    w.seed_work_dated(&source, "A", "self", "2026-06-28T00:00:00.000Z");

    w.load();

    assert_eq!(w.with_open(|o| w_target(o, id)), "A");
    assert_eq!(chapter_status_of(&w), "not_started");
}

#[test]
fn a_sentence_differing_only_by_han_form_is_a_99_percent_fuzzy_match_and_not_a_prefill() {
    use thoixao_lib::core::tm::{rank_fuzzy_candidates, read_tier_rows};
    let dir = temp_dir("fold-fuzzy");
    let _guard = DirGuard(dir.clone());
    let global = open_global_db(&dir);
    seed(&global, &[("大纪元报道了这件事。", "t", "self")]);
    let query = "大紀元報道了這件事。";

    let candidates = read_tier_rows(&global, None, TmSidePolicy::browse()).expect("nap ung vien");
    let ranked = rank_fuzzy_candidates(
        &ScopeResolver::global_only(),
        candidates,
        query,
        thoixao_lib::core::matching::MatchLang::Zh,
        65,
        None,
    )
    .expect("xep hang")
    .into_parts()
    .0;
    assert_eq!(
        ranked.iter().map(|f| f.percent).collect::<Vec<_>>(),
        vec![99]
    );

    let exact = pairs_for_source(
        &ScopeResolver::global_only(),
        &global,
        None,
        query,
        TmSidePolicy::browse(),
    )
    .expect("tra chinh xac");
    assert!(exact.kept().is_empty());
}

#[test]
fn term_suggestions_count_pairs_whose_source_differs_only_by_han_form() {
    let (root, open) = work("sug-fold", "一。");
    let global = open_global_db(&root);
    seed(&open.store, &[("大紀元", "x", "self")]);
    seed(
        &global,
        &[("大纪元", "x", "other"), ("大纪元报", "z", "self")],
    );

    assert_eq!(
        suggestions(&global, Some(&open), "大纪元"),
        [("x".to_owned(), 2)]
    );
    assert_eq!(
        suggestions(&global, Some(&open), "大紀元"),
        [("x".to_owned(), 2)]
    );
    drop((open, global));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn concordance_finds_a_source_written_in_the_other_han_form() {
    let w = wired("cc-fold", "一。", true);
    w.seed_global("大纪元报道。", "simplified-row", "self");
    let got = concordance(&w, "大紀元");
    assert_eq!(got.total, 1);
    assert_eq!(got.hits[0].target_text, "simplified-row");
    assert_eq!(got.hits[0].source_text, "大纪元报道。");
}
