//! Hand-run measurement of what opening a Chapter costs on the Rust side: reading its segments
//! and matching the Glossary, with the Hán Việt suggestions for pending terms. It prints numbers
//! with their population and asserts no budget. Run it in a few processes: the first match of a
//! process also loads Jieba.
//!
//!     AURA_DICT_BENCH_DIR=src-tauri/target/debug/dict cargo test --profile bench-release --locked \
//!       --manifest-path src-tauri/Cargo.toml --test glossary_measure_open_chapter -- --ignored --nocapture

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use thoixao_lib::commands::glossary::glossary_marks_for_chapter;
use thoixao_lib::commands::project::create_work_from_text;
use thoixao_lib::commands::segment::read_open_chapter_segments;
use thoixao_lib::core::dict::DictLayers;
use thoixao_lib::core::store::{Store, StoreSpec, Transaction};

const CHARS: usize = 48_640;
const ENTRIES: usize = 5_000;
const WORDS: usize = 8_000;
/// How many of the entries can occur in the text: a term-heavy Chapter, and an ordinary one.
const ENTRIES_IN_TEXT: [usize; 2] = [ENTRIES, 250];
const WORDS_PER_SENTENCE: usize = 12;
const RUNS: usize = 15;

fn two_character_words(dir: &Path) -> Vec<String> {
    let conn = rusqlite::Connection::open_with_flags(
        dir.join("dict-vietphrase.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .expect("open dict-vietphrase.db");
    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT headword FROM dict_entry \
             WHERE length(headword) = 2 AND unicode(headword) BETWEEN 0x4E00 AND 0x9FFF \
             ORDER BY (id * 2654435761) % 4294967296 LIMIT ?1",
        )
        .expect("prepare");
    stmt.query_map([(WORDS + ENTRIES) as i64], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

fn chapter_text(words: &[String]) -> String {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut text = String::new();
    let mut chars = 0;
    while chars < CHARS {
        for _ in 0..WORDS_PER_SENTENCE {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let word = &words[usize::try_from(state % words.len() as u64).expect("fits")];
            text.push_str(word);
            chars += word.chars().count();
        }
        text.push('。');
        chars += 1;
    }
    text
}

fn global_with(dir: &Path, terms: &[String], pending_percent: usize, tag: usize) -> Store {
    let store = Store::open(StoreSpec::global(
        dir.join(format!("global-{tag}-{pending_percent}.db")),
    ))
    .expect("global.db");
    let terms = terms.to_vec();
    store
        .write(move |tx: &Transaction<'_>| {
            for (i, term) in terms.iter().enumerate() {
                let translation = (i % 100 >= pending_percent).then_some("bản dịch");
                tx.execute(
                    "INSERT INTO glossary_entry (source_term, translation, category, term_origin, created_at) \
                     VALUES (?1, ?2, 'other', 'manual', '2026-01-01T00:00:00.000Z')",
                    (term, translation),
                )?;
            }
            Ok(())
        })
        .expect("seed the Glossary");
    store
}

fn ms(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1000.0
}

fn summary(mut samples: Vec<f64>) -> String {
    samples.sort_by(f64::total_cmp);
    format!(
        "median {:.1} ms, min {:.1}, max {:.1}",
        samples[samples.len() / 2],
        samples[0],
        samples[samples.len() - 1]
    )
}

#[test]
#[ignore = "hand-run measurement; use the bench-release profile"]
fn measure_opening_a_chapter_with_glossary_marks() {
    let dict_dir = PathBuf::from(
        std::env::var("AURA_DICT_BENCH_DIR").expect("AURA_DICT_BENCH_DIR names the dictionaries"),
    );
    let layers = DictLayers::open(&dict_dir);
    let words = two_character_words(&dict_dir);
    let dir = std::env::temp_dir().join(format!("thoixao-measure-open-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    let open = create_work_from_text(&dir, "measure", "zh", "", chapter_text(&words[..WORDS]))
        .expect("Work");
    let segments = read_open_chapter_segments(Some(&open)).expect("segments");
    let joined = segments
        .segments
        .iter()
        .map(|s| s.source_text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    println!(
        "build: {}; {} characters in {} sentences, {ENTRIES} entries, {} dictionary layers",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "bench-release"
        },
        joined.chars().count(),
        segments.segments.len(),
        layers.layers().len()
    );

    let nothing_disabled = BTreeSet::new();
    let marks = |global: &Store| {
        let started = Instant::now();
        let marks = glossary_marks_for_chapter(
            Some(global),
            Some(&open),
            &joined,
            "zh",
            &layers,
            &nothing_disabled,
            &[],
        )
        .expect("marks");
        (ms(started), marks)
    };

    let mut cold = true;
    for in_text in ENTRIES_IN_TEXT {
        let start = WORDS - in_text;
        for pending_percent in [50, 0, 100] {
            let global = global_with(
                &dir,
                &words[start..start + ENTRIES],
                pending_percent,
                in_text,
            );
            if cold {
                println!("first match of the process: {:.1} ms", marks(&global).0);
                cold = false;
            }
            let found = marks(&global).1;
            let pending = found.iter().filter(|m| !m.is_confirmed).count();
            println!(
                "{in_text} entries in the text, {pending_percent}% pending: {} marks, {pending} pending: {}",
                found.len(),
                summary((0..RUNS).map(|_| marks(&global).0).collect())
            );
        }
    }

    let reads = (0..RUNS)
        .map(|_| {
            let started = Instant::now();
            std::hint::black_box(read_open_chapter_segments(Some(&open)).expect("segments"));
            ms(started)
        })
        .collect();
    println!("reading the segments: {}", summary(reads));

    drop(open);
    let _ = fs::remove_dir_all(&dir);
}
