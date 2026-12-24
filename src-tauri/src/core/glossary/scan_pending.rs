//! Which Chapters still wait for their import scan (`glossary_scan_pending` in `project.db`).
//!
//! The import writes the row in its own transaction and the scan clears it together with the
//! candidates it writes, so a scan cut short by quitting is still known after the next launch.

use crate::core::store::{SqlResult, Store, StoreError, Transaction};

pub(crate) fn mark_scan_pending(tx: &Transaction<'_>, chapter_id: i64) -> SqlResult<()> {
    tx.execute(
        "INSERT OR IGNORE INTO glossary_scan_pending (chapter_id) VALUES (?1)",
        [chapter_id],
    )?;
    Ok(())
}

pub(crate) fn clear_scan_pending(tx: &Transaction<'_>, chapter_id: i64) -> SqlResult<()> {
    tx.execute(
        "DELETE FROM glossary_scan_pending WHERE chapter_id = ?1",
        [chapter_id],
    )?;
    Ok(())
}

/// For text moving from one Chapter to another: `to` waits for a scan if `from` does.
pub(crate) fn copy_scan_pending(tx: &Transaction<'_>, from: i64, to: i64) -> SqlResult<()> {
    tx.execute(
        "INSERT OR IGNORE INTO glossary_scan_pending (chapter_id) \
         SELECT ?2 FROM glossary_scan_pending WHERE chapter_id = ?1",
        (from, to),
    )?;
    Ok(())
}

/// Whether any Chapter of this Work still waits for its import scan.
///
/// # Errors
/// The read of `project.db` failed.
pub fn has_scan_pending(store: &Store) -> Result<bool, StoreError> {
    store.read(|conn| {
        conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM glossary_scan_pending)",
            [],
            |row| row.get(0),
        )
    })
}
