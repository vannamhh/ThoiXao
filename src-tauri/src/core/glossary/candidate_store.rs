//! SQL của `glossary_candidate` — bảng chờ ứng viên TÁCH RIÊNG khỏi `glossary_entry`
//! (AD-20, AD-36) — Story 3.2.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! 🔴 `approve_candidate`/`reject_candidate` ĐỌC `resolution` TRƯỚC KHI GHI — lớp Rust
//! CHO MỘT LỖI ĐỌC ĐƯỢC, lớp trigger cho BẢO ĐẢM
//! ─────────────────────────────────────────────────────────────────────────────
//! Cùng khuôn hai lớp mà `.trim()`/`CHECK` đã dùng ở Story 3.1: một `UPDATE … WHERE id =
//! ?1 AND resolution IS NULL` một mình sẽ khớp **0 hàng** cho CẢ HAI ca "id không tồn tại"
//! và "id đã quyết" — giống hệt ca `confirm_translation` "0 hàng vẫn `Ok`"
//! (`store.rs::confirm_translation`) mà doc-comment của nó cảnh báo đừng nhân bản. Ở đây
//! hậu quả nặng hơn: "id đã quyết" mà báo `Ok` như "id không tồn tại" là chỗ một lượt
//! duyệt hàng loạt (Story 3.8) hay một cú bấm đúp có thể im lặng bỏ qua một ứng viên đã
//! bỏ mà không ai biết đường ghi đó bị từ chối.
//!
//! ⇒ Cả hai hàm mở đầu bằng một `tx.query_row` đọc `resolution` (cùng cột khác mục đích ở
//! mỗi hàm). 0 hàng ⇒ lỗi tự nhiên của `rusqlite` (`QueryReturnedNoRows`) lan qua `?`,
//! phân biệt được với nhánh dưới đây bằng chính hình dạng lỗi. `resolution` đã có giá trị
//! ⇒ [`already_decided_error`] — một lỗi **đọc được**, không phải một chuỗi chẩn đoán của
//! SQLite. Trigger `glossary_candidate_resolution_is_one_way` (`schema.rs`) là lớp BẢO
//! ĐẢM đứng sau: nó vẫn nổ nếu lớp Rust này bị bỏ qua (một chỗ gọi tương lai viết `UPDATE`
//! thẳng), đúng khuôn "kỷ luật không đủ, cấu trúc mới đủ" mà toàn bộ Epic 3 dựa vào.
//!
//! ─────────────────────────────────────────────────────────────────────────────
//! `approve_candidate` LÀ MỘT GIAO DỊCH `store.write` — `resolution` VÀ `glossary_entry`
//! CÙNG SỐNG HOẶC CÙNG CHẾT
//! ─────────────────────────────────────────────────────────────────────────────
//! `UPDATE glossary_candidate` và `INSERT glossary_entry` chạy trong CÙNG một closure của
//! `Store::write`, tức cùng một `Transaction`. Một `CHECK` trắng ở `translation` (chuỗi
//! rỗng/khoảng trắng) làm `INSERT` thất bại ⇒ toàn bộ đóng gồm cả `UPDATE resolution` vừa
//! chạy trước đó bị ROLLBACK — không có trạng thái nửa vời nào "đã quyết mà chưa sinh mục
//! Glossary".
//!
//! ⚠️ Mọi chuỗi trong `src-tauri/src/**` viết KHÔNG DẤU; doc-comment có dấu là hợp lệ.

use std::collections::BTreeSet;

use crate::core::matching::{MatchLang, find_terms};
use crate::core::store::{
    BusinessRuleConflict, Row, SqlError, SqlResult, SqlType, Store, StoreError, Transaction,
    WriteTicket,
};

use super::candidate::{
    CandidateOrigin, GlossaryCandidate, Resolution, ReviewHarvestDetail, ReviewHarvestProposal,
};
use super::entry::Category;
use super::store::insert_entry_row;

/// Chèn một ứng viên mới — LUÔN vào bảng chờ, KHÔNG BAO GIỜ vào `glossary_entry` (AD-20).
///
/// # Lỗi
/// [`StoreError::WriteFailed`] nếu `source_term` (đã cắt khoảng trắng) đã tồn tại
/// (`UNIQUE INDEX idx_glossary_candidate_source_term`) — đúng cơ chế chặn "quét lại một
/// chuỗi đã bỏ/đã duyệt không quay lại bảng chờ": hàng cũ ở lại (không `DELETE`), nên
/// `UNIQUE` va vào chính nó. Cũng `WriteFailed` nếu `source_term` trắng hoàn toàn (`CHECK`).
///
/// A `ReviewHarvest` candidate carries four columns this cannot fill, so it is refused by `CHECK`;
/// those rows come only from [`enqueue_review_harvest`].
pub fn insert_candidate(
    store: &Store,
    source_term: &str,
    candidate_origin: CandidateOrigin,
) -> Result<i64, StoreError> {
    // Cùng lý do cắt khoảng trắng biên đã ghi ở `insert_manual_entry` (store.rs): `"
    // 慕容"` và `"慕容"` không được thành hai hàng dưới một chỉ mục tự xưng là "một
    // thuật ngữ, một mục".
    let source_term = source_term.trim().to_owned();
    let candidate_origin = candidate_origin.as_str();

    store.write(move |tx: &Transaction<'_>| {
        tx.execute(
            "INSERT INTO glossary_candidate (source_term, candidate_origin, created_at)
             VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            (&source_term, &candidate_origin),
        )?;
        Ok(tx.last_insert_rowid())
    })
}

/// Mọi ứng viên **chờ duyệt** — `resolution IS NULL`.
///
/// 🔵 **SỬA 2026-08-24 (Story 3.8) — `ORDER BY occurrence_count DESC, id ASC`, đóng món nợ
/// đã ghi ở đây.** Câu cũ (`ORDER BY source_term`, đối chiếu BYTE — vô nghĩa cho chữ Hán/
/// tiếng Việt) đứng chờ đúng "story dựng bề mặt duyệt hàng loạt" mà doc-comment trước ghi
/// tên (Story 3.8) — đây là story đó. `occurrence_count DESC` khớp §Approach của spec ("sắp
/// theo tần suất giảm dần"); `id ASC` là mốc phụ **TẤT ĐỊNH và DUY NHẤT** — thiếu nó, hai
/// ứng viên cùng `occurrence_count` không có thứ tự cố định giữa hai lượt `SELECT` (SQLite
/// không hứa giữ thứ tự chèn khi `ORDER BY` không phân biệt được hai hàng), nên "mở lại
/// đúng vị trí" (§I/O Matrix: "Đóng rồi mở lại ⇒ con trỏ ở ứng viên chưa quyết tần suất cao
/// nhất") sẽ ngẫu nhiên đổi chỗ hai ứng viên đồng hạng giữa hai lần mở — con trỏ tưởng đứng
/// yên nhưng thật ra đang đứng trên một hàng KHÁC. `id` là khoá chính `AUTOINCREMENT`, nên
/// nó vừa tất định vừa không bao giờ trùng.
///
/// `WHERE resolution IS NULL` vẫn chưa có chỉ mục riêng — phần đó của món nợ cũ CHƯA đóng
/// (bảng chờ hôm nay vẫn chưa đủ lớn để đo được chi phí thiếu chỉ mục); chủ vẫn ở
/// `deferred-work.md`.
pub fn pending_candidates(store: &Store) -> Result<Vec<GlossaryCandidate>, StoreError> {
    store.read(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, source_term, candidate_origin, resolution, created_at, \
                    occurrence_count, context_example,
                    replaced_translation, proposed_translation, changed_count, seen_count
             FROM glossary_candidate
             WHERE resolution IS NULL
             ORDER BY occurrence_count DESC, id ASC",
        )?;
        let mut rows = stmt.query([])?;

        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let candidate_origin_raw: String = row.get(2)?;
            let resolution_raw: Option<String> = row.get(3)?;

            out.push(GlossaryCandidate {
                id: row.get(0)?,
                source_term: row.get(1)?,
                candidate_origin: decode_candidate_origin(2, &candidate_origin_raw)?,
                resolution: resolution_raw
                    .as_deref()
                    .map(|raw| decode_resolution(3, raw))
                    .transpose()?,
                created_at: row.get(4)?,
                // 🔵 THÊM 2026-08-22 (Story 3.5) — hai cột bước di trú 14. Hàng CŨ (Story
                // 3.2, trước lượt quét đầu tiên) đọc `occurrence_count = 0`/
                // `context_example = NULL` đúng giá trị `DEFAULT`/nullable của cột.
                occurrence_count: row.get(5)?,
                context_example: row.get(6)?,
                review_harvest: decode_review_harvest(row)?,
            });
        }
        Ok(out)
    })
}

/// Count of distinct Chapters where each `source_term` of `terms` occurs, across the
/// whole Work. Returned in the same order as `terms`.
///
/// Goes through the shared Matcher ([`find_terms`], AD-17) rather than SQL `LIKE`, since a
/// `source_term` can carry `%`/`_`. Loads every Chapter's `segment.source_text` once
/// (`group_concat`, `char(10)`-joined) and calls `find_terms` once per Chapter with the
/// whole `terms` slice, rather than one query per term per Chapter.
pub fn candidate_chapter_span_counts(
    store: &Store,
    terms: &[&str],
    lang: MatchLang,
) -> Result<Vec<i64>, StoreError> {
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let chapters = chapter_source_texts(store)?;
    Ok(chapter_span_counts_in(&chapters, terms, lang))
}

/// Every Chapter's live `source_text`, `char(10)`-joined: the only part of the span count
/// that needs the [`Store`], so a caller can drop its lock before matching.
pub fn chapter_source_texts(store: &Store) -> Result<Vec<(i64, String)>, StoreError> {
    store.read(|conn| {
        let mut stmt = conn.prepare(
            "SELECT chapter_id, group_concat(source_text, char(10)) \
             FROM segment WHERE retired_at IS NULL GROUP BY chapter_id",
        )?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let chapter_id: i64 = row.get(0)?;
            let text: Option<String> = row.get(1)?;
            out.push((chapter_id, text.unwrap_or_default()));
        }
        Ok(out)
    })
}

/// The matching half of [`candidate_chapter_span_counts`], over texts already read.
pub fn chapter_span_counts_in(
    chapters: &[(i64, String)],
    terms: &[&str],
    lang: MatchLang,
) -> Vec<i64> {
    if terms.is_empty() {
        return Vec::new();
    }
    let mut seen: Vec<BTreeSet<i64>> = terms.iter().map(|_| BTreeSet::new()).collect();
    for (chapter_id, text) in chapters {
        for term_match in find_terms(text, terms, lang) {
            seen[term_match.term_index].insert(*chapter_id);
        }
    }
    seen.iter().map(|s| s.len() as i64).collect()
}

// ═════════════════════════════════════════════════════════════════════════════════
// Story 3.5 — hàm ghi LÔ, chỗ gọi sản phẩm đầu tiên NGOÀI `core/glossary/**`
// ═════════════════════════════════════════════════════════════════════════════════

/// Ghi lô ứng viên từ một lượt quét khi nhập — MỘT [`Store::write`], `prepare_cached` một
/// lần rồi lặp (khuôn `commands/segment.rs::insert_segments`), `ON CONFLICT (source_term)
/// DO NOTHING`.
///
/// ─────────────────────────────────────────────────────────────────────────────
/// 🔴 LỌC `glossary_entry` NGAY TRONG CÂU `INSERT` — không một lượt `SELECT` riêng trước đó
/// ─────────────────────────────────────────────────────────────────────────────
/// `WHERE NOT EXISTS (SELECT 1 FROM glossary_entry WHERE source_term = ?1)` chặn đúng ca
/// *"Đã có trong Glossary"* của I/O Matrix — một chuỗi đã là `glossary_entry` (nhập tay
/// trước khi lượt quét chạy tới, hoặc đã được duyệt ở một Chương khác trong cùng phiên)
/// không bao giờ được ghi vào bảng chờ, đóng đúng món nợ có chủ của story này
/// (`deferred-work.md §*Deferred from: lượt push + kiểm tra CI (2026-08-19)*`, "quét không được sinh ứng viên trùng `source_term` với
/// `glossary_entry`, nếu không `approve_candidate` hỏng vĩnh viễn").
///
/// `ON CONFLICT (source_term) DO NOTHING` chặn ca *"Đã từng bị bỏ"* — một `source_term` đã
/// có hàng `glossary_candidate` (bất kể `resolution` là gì) không được chèn hàng thứ hai;
/// `idx_glossary_candidate_source_term` là `UNIQUE`, và câu lệnh này **không bao giờ**
/// `UPDATE` cột nào của hàng cũ — `resolution` một chiều (`glossary_candidate_resolution_is_
/// one_way`) không bị chạm.
///
/// Trả `(đã chèn, đã bỏ qua)`, không `()`: một cặp `(0, 0)` (quét ra 0 ứng viên) và một cặp
/// `(0, N)` (quét ra N ứng viên, cả N đều trùng dữ liệu đã có) đều là *0 hàng mới*, nhưng
/// chúng là hai câu chuyện khác nhau — cặp số là thứ duy nhất phân biệt được *"quét chưa
/// chạy"* với *"quét đã chạy và không có gì mới"* (§Boundaries: *"Mọi số đếm báo ra, kể cả
/// 0 và kể cả số bị bỏ qua"*).
///
/// # Lỗi
/// [`StoreError::WriteFailed`] nếu đường ghi trượt (kho đóng giữa chừng, …) — toàn lô
/// rollback cùng nhau, đúng khuôn một giao dịch của `Store::write`.
pub fn insert_import_scan_candidates(
    store: &Store,
    candidates: &[crate::core::glossary::scan::ScanCandidate],
) -> Result<(i64, i64), StoreError> {
    enqueue_import_scan_candidates(store, None, candidates, 0)?.wait()
}

/// Deletes every undecided import-scan row whose `source_term` is not in `keep`, in one
/// transaction. Decided rows and rows of other origins are never touched. Returns the number
/// of rows removed.
///
/// # Errors
/// [`StoreError::WriteFailed`]; the whole delete rolls back.
pub fn delete_pending_import_scan_except(
    store: &Store,
    keep: &std::collections::HashSet<String>,
) -> Result<i64, StoreError> {
    let keep = keep.clone();
    store.write(move |tx: &Transaction<'_>| {
        let stale: Vec<i64> = {
            let mut stmt = tx.prepare(
                "SELECT id, source_term FROM glossary_candidate
                 WHERE candidate_origin = 'import_scan' AND resolution IS NULL",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            let mut stale = Vec::new();
            for row in rows {
                let (id, term) = row?;
                if !keep.contains(&term) {
                    stale.push(id);
                }
            }
            stale
        };
        let mut removed = 0i64;
        for id in stale {
            removed +=
                i64::try_from(tx.execute("DELETE FROM glossary_candidate WHERE id = ?1", [id])?)
                    .unwrap_or(i64::MAX);
        }
        Ok(removed)
    })
}

/// Vé ghi lô Glossary: số bị loại bởi phân giải hai tầng được cộng vào số SQL bỏ qua chỉ
/// SAU khi writer trả lời. Wrapper giữ chi tiết `WriteTicket` trong miền Glossary, nên
/// `commands::project` không biết transaction hay kênh phản hồi tồn tại.
///
/// 🔴 **THÊM 2026-08-25 (Cụm C, C5) — `#[must_use]` đặt trên KIỂU, cùng lý do
/// `core::store::writer::WriteTicket<T>`.** Vỏ bọc miền Glossary này bọc một `WriteTicket`
/// bên trong nên phải mang lại đúng ràng buộc: thả nó mà không `.wait()` cũng thả trọn kết
/// quả `(so_them, so_bo_qua)` và mọi `StoreError` đi cùng, không một cảnh báo nào khác bắt
/// được — xem doc-comment đầy đủ tại kiểu đó.
#[must_use]
pub(crate) struct ImportScanWriteTicket {
    ticket: WriteTicket<(i64, i64)>,
    skipped_before_enqueue: i64,
}

impl ImportScanWriteTicket {
    pub(crate) fn wait(self) -> Result<(i64, i64), StoreError> {
        let (inserted, skipped_in_writer) = self.ticket.wait()?;
        Ok((inserted, self.skipped_before_enqueue + skipped_in_writer))
    }
}

/// Xếp lô ứng viên vào writer nhưng KHÔNG chờ. Chỗ gọi dùng nó trong vùng khoá
/// `OpenWorkState`, nhả guard, rồi mới gọi [`ImportScanWriteTicket::wait`].
///
/// `scanned_chapter` is the Chapter these candidates came from; the same transaction stops it
/// from waiting for a scan, even when it has no candidate.
pub(crate) fn enqueue_import_scan_candidates(
    store: &Store,
    scanned_chapter: Option<i64>,
    candidates: &[crate::core::glossary::scan::ScanCandidate],
    skipped_before_enqueue: i64,
) -> Result<ImportScanWriteTicket, StoreError> {
    // Sở hữu tường minh: job ghi chạy trên luồng writer nên nó phải `Send + 'static` —
    // `candidates` không thoả (mượn), nên sao một bản trước khi `move` vào closure. Mọi
    // hàng của LÔ NÀY mang cùng `candidate_origin`: hàm này chỉ phục vụ một lượt quét khi
    // nhập (`ImportScan`), không nhận xuất xứ từ chỗ gọi.
    let rows: Vec<(String, i64, String)> = candidates
        .iter()
        .map(|c| {
            (
                c.source_term.clone(),
                c.occurrence_count,
                c.context_example.clone(),
            )
        })
        .collect();

    let ticket = store.write_ticket(move |tx: &Transaction<'_>| {
        let mut stmt = tx.prepare_cached(
            "INSERT INTO glossary_candidate
                (source_term, candidate_origin, occurrence_count, context_example, created_at)
             SELECT ?1, ?2, ?3, ?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE NOT EXISTS (SELECT 1 FROM glossary_entry WHERE source_term = ?1)
             ON CONFLICT (source_term) WHERE candidate_origin = 'import_scan' DO NOTHING",
        )?;

        let mut inserted = 0i64;
        let mut skipped = 0i64;
        let candidate_origin = CandidateOrigin::ImportScan.as_str();
        for (source_term, occurrence_count, context_example) in &rows {
            let changed = stmt.execute((
                source_term,
                candidate_origin,
                occurrence_count,
                context_example,
            ))?;
            if changed > 0 {
                inserted += 1;
            } else {
                skipped += 1;
            }
        }
        if let Some(chapter_id) = scanned_chapter {
            super::clear_scan_pending(tx, chapter_id)?;
        }
        Ok((inserted, skipped))
    })?;
    Ok(ImportScanWriteTicket {
        ticket,
        skipped_before_enqueue,
    })
}

/// Duyệt ứng viên `id`: đặt `resolution = 'approved'` **và** chèn `glossary_entry` mang
/// `term_origin` suy từ `candidate_origin` của chính hàng ứng viên — trong MỘT giao dịch.
///
/// `translation = None` ⇒ mục Glossary sinh ra ở trạng thái *chờ chốt* (Story 3.1, FR114)
/// — duyệt một ứng viên không bắt buộc phải chốt bản dịch ngay.
///
/// # Lỗi
/// [`StoreError::Conflict`] khi `id` ĐÃ quyết (đã duyệt hoặc đã bỏ — xem doc-comment đầu
/// module). [`StoreError::WriteFailed`] khi: `id` không khớp
/// hàng nào; `translation` là `Some("")`/khoảng trắng (`CHECK` của `GLOSSARY_ENTRY_DDL`,
/// qua `insert_entry_row`); hoặc `source_term` của ứng viên trùng một `glossary_entry` đã
/// có (`UNIQUE INDEX idx_glossary_entry_source_term`) — ca này để lại ứng viên vĩnh viễn ở
/// bảng chờ, món nợ có chủ cho Story 3.5 (`deferred-work.md`).
pub fn approve_candidate(
    store: &Store,
    id: i64,
    translation: Option<&str>,
    category: Category,
) -> Result<i64, StoreError> {
    // Cùng lý do cắt khoảng trắng biên đã ghi ở `insert_manual_entry` (store.rs).
    // `source_term` KHÔNG cần cắt lại ở đây — `insert_candidate` đã cắt nó lúc ứng viên
    // ra đời, và giá trị đọc lại từ đĩa đã là dạng đã cắt.
    let translation = translation.map(|t| t.trim().to_owned());
    let category = category.as_str();

    store.write(move |tx: &Transaction<'_>| {
        let (source_term, candidate_origin_raw, resolution_raw, occurrence_count, proposed): (
            String,
            String,
            Option<String>,
            i64,
            Option<String>,
        ) = tx.query_row(
            "SELECT source_term, candidate_origin, resolution, occurrence_count, proposed_translation
                 FROM glossary_candidate WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;

        if let Some(resolution_raw) = resolution_raw {
            let resolution = decode_resolution(2, &resolution_raw)?;
            return Err(already_decided_error(2, id, resolution));
        }

        let candidate_origin = decode_candidate_origin(1, &candidate_origin_raw)?;
        let term_origin = candidate_origin.to_term_origin();

        tx.execute(
            "UPDATE glossary_candidate SET resolution = 'approved' WHERE id = ?1",
            [id],
        )?;

        if candidate_origin == CandidateOrigin::ReviewHarvest {
            let translation = translation.as_deref().or(proposed.as_deref());
            let existing: Option<i64> = tx
                .query_row(
                    "SELECT id FROM glossary_entry WHERE source_term = ?1",
                    [&source_term],
                    |r| r.get(0),
                )
                .map(Some)
                .or_else(|e| match e {
                    SqlError::QueryReturnedNoRows => Ok(None),
                    other => Err(other),
                })?;
            if let Some(entry_id) = existing {
                tx.execute(
                    "UPDATE glossary_entry SET translation = ?1, term_origin = ?2 WHERE id = ?3",
                    (translation, term_origin.as_str(), entry_id),
                )?;
                return Ok(entry_id);
            }
            return insert_entry_row(tx, &source_term, translation, "", category, term_origin.as_str(), None, None);
        }

        insert_entry_row(
            tx,
            &source_term,
            translation.as_deref(),
            "",
            category,
            term_origin.as_str(),
            None,
            // Copied once from the candidate row being approved; a legacy 0 means unknown, not zero.
            (occurrence_count > 0).then_some(occurrence_count),
        )
    })
}

/// What [`enqueue_review_harvest`] did with a batch of proposals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewHarvestEnqueued {
    pub inserted: i64,
    /// A pending `(source_term, proposed_translation)` whose counts were refreshed.
    pub updated: i64,
    /// A pair the user already decided; it is never proposed again.
    pub skipped: i64,
    /// A pending pair the recount no longer finds; its row is deleted.
    pub removed: i64,
}

/// Queues the proposals of a harvest in one transaction. A pending pair has its counts replaced
/// (the harvest recounts every live reviewer copy), a decided pair is left alone, a new pair is
/// inserted, and a pending pair the recount no longer finds is deleted. Writes no `glossary_entry`.
///
/// # Errors
/// [`StoreError::WriteFailed`]; the whole batch rolls back.
pub fn enqueue_review_harvest(
    store: &Store,
    proposals: &[ReviewHarvestProposal],
) -> Result<ReviewHarvestEnqueued, StoreError> {
    let proposals = proposals.to_vec();
    store.write(move |tx: &Transaction<'_>| {
        let mut outcome = ReviewHarvestEnqueued {
            inserted: 0,
            updated: 0,
            skipped: 0,
            removed: 0,
        };
        let mut kept: Vec<i64> = Vec::new();
        for ReviewHarvestProposal {
            source_term,
            detail,
        } in &proposals
        {
            let existing: Option<(i64, Option<String>)> = tx
                .query_row(
                    "SELECT id, resolution FROM glossary_candidate
                     WHERE candidate_origin = 'review_harvest'
                       AND source_term = ?1 AND proposed_translation = ?2",
                    (source_term, &detail.proposed_translation),
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map(Some)
                .or_else(|e| match e {
                    SqlError::QueryReturnedNoRows => Ok(None),
                    other => Err(other),
                })?;
            match existing {
                None => {
                    tx.execute(
                        "INSERT INTO glossary_candidate
                            (source_term, candidate_origin, created_at, replaced_translation,
                             proposed_translation, changed_count, seen_count)
                         VALUES (?1, 'review_harvest', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                                 ?2, ?3, ?4, ?5)",
                        (
                            source_term,
                            &detail.replaced_translation,
                            &detail.proposed_translation,
                            detail.changed_count,
                            detail.seen_count,
                        ),
                    )?;
                    kept.push(tx.last_insert_rowid());
                    outcome.inserted += 1;
                }
                Some((id, None)) => {
                    tx.execute(
                        "UPDATE glossary_candidate
                         SET replaced_translation = ?1, changed_count = ?2, seen_count = ?3
                         WHERE id = ?4",
                        (
                            &detail.replaced_translation,
                            detail.changed_count,
                            detail.seen_count,
                            id,
                        ),
                    )?;
                    kept.push(id);
                    outcome.updated += 1;
                }
                Some((_, Some(_))) => outcome.skipped += 1,
            }
        }
        let pending: Vec<i64> = tx
            .prepare(
                "SELECT id FROM glossary_candidate
                 WHERE candidate_origin = 'review_harvest' AND resolution IS NULL",
            )?
            .query_map([], |r| r.get(0))?
            .collect::<SqlResult<Vec<i64>>>()?;
        for id in pending.into_iter().filter(|id| !kept.contains(id)) {
            tx.execute("DELETE FROM glossary_candidate WHERE id = ?1", [id])?;
            outcome.removed += 1;
        }
        Ok(outcome)
    })
}

fn decode_review_harvest(row: &Row<'_>) -> SqlResult<Option<ReviewHarvestDetail>> {
    let replaced: Option<String> = row.get(7)?;
    let proposed: Option<String> = row.get(8)?;
    let changed: Option<i64> = row.get(9)?;
    let seen: Option<i64> = row.get(10)?;
    Ok(match (replaced, proposed, changed, seen) {
        (
            Some(replaced_translation),
            Some(proposed_translation),
            Some(changed_count),
            Some(seen_count),
        ) => Some(ReviewHarvestDetail {
            replaced_translation,
            proposed_translation,
            changed_count,
            seen_count,
        }),
        _ => None,
    })
}

/// Bỏ ứng viên `id`: đặt `resolution = 'rejected'`. Hàng ứng viên KHÔNG bị xoá (xem
/// doc-comment `GLOSSARY_CANDIDATE_DDL`) — đó là thứ làm `UNIQUE (source_term)` chặn được
/// việc quét lại chèn cùng chuỗi.
///
/// # Lỗi
/// [`StoreError::Conflict`] khi ứng viên `id` ĐÃ quyết — gồm cả ca `id` đã ĐƯỢC DUYỆT: mục
/// Glossary đã sinh ra không bao giờ bị gỡ bởi một lượt `reject_candidate` muộn màng, hai
/// bảng không được phép nói ngược nhau. [`StoreError::WriteFailed`] khi `id` không khớp
/// hàng nào.
pub fn reject_candidate(store: &Store, id: i64) -> Result<(), StoreError> {
    store.write(move |tx: &Transaction<'_>| {
        let resolution_raw: Option<String> = tx.query_row(
            "SELECT resolution FROM glossary_candidate WHERE id = ?1",
            [id],
            |r| r.get(0),
        )?;

        if let Some(resolution_raw) = resolution_raw {
            let resolution = decode_resolution(0, &resolution_raw)?;
            return Err(already_decided_error(0, id, resolution));
        }

        tx.execute(
            "UPDATE glossary_candidate SET resolution = 'rejected' WHERE id = ?1",
            [id],
        )?;
        Ok(())
    })
}

/// Lỗi Rust-layer "đọc được" cho ca `resolution` đã có giá trị — phân biệt được với
/// `SqlError::QueryReturnedNoRows` ("id không tồn tại") bằng chính HÌNH DẠNG lỗi, không
/// chỉ bằng nội dung chuỗi. Dùng lại đúng cơ chế mà [`decode_candidate_origin`] đã dùng để
/// dựng một `SqlError` mang thông điệp tự chọn — không có biến thể `rusqlite::Error` nào
/// đặt tên cho "một quy tắc nghiệp vụ bị vi phạm", nên `FromSqlConversionFailure` (vốn
/// mang một `Box<dyn Error>` tự do) là chỗ mượn hợp lý nhất, cùng khuôn `store.rs::decode_category`.
///
/// ⚠️ Nhận `Resolution` ĐÃ GIẢI MÃ, không phải chuỗi thô — cả hai chỗ gọi phải đi qua
/// [`decode_resolution`] TRƯỚC khi tới đây. Không có bước đó, "mỗi biến thể `Resolution`
/// đi vòng qua giải mã" chỉ đúng cho `pending_candidates` (nơi `resolution` luôn `NULL` do
/// chính `WHERE` của nó) — tức nhánh `Some(_)` của `decode_resolution` không bao giờ chạy
/// trên đường sản phẩm, đúng lớp "khoảng trống nghiệm thu" mà Story 3.1 từng bắt cho
/// `decode_category`/`decode_term_origin`.
///
/// 🔵 **CẬP NHẬT 2026-08-20 (lượt rà soát ba lớp) — `col` là THAM SỐ, không hằng `2` viết
/// cứng.** Bản trước khoá cứng chỉ số cột `2` — đúng cho `approve_candidate` (`SELECT`
/// BA cột, `resolution` ở vị trí 2) nhưng SAI cho `reject_candidate` (`SELECT` MỘT cột
/// duy nhất, `resolution` ở vị trí 0). Lỗi không lộ ra ở test: `col` chỉ đi vào
/// `SqlError::FromSqlConversionFailure` như một con số chẩn đoán, không ảnh hưởng phán
/// quyết `Err`/`Ok`, nên hiệu ứng thật (chỉ số cột chẩn đoán sai) không cổng nào bắt được
/// bằng `matches!`. Đúng khuôn [`decode_candidate_origin`]/[`decode_resolution`]: mỗi chỗ
/// gọi tự truyền chỉ số THẬT của chính truy vấn nó.
fn already_decided_error(col: usize, id: i64, resolution: Resolution) -> SqlError {
    SqlError::FromSqlConversionFailure(
        col,
        SqlType::Text,
        Box::new(BusinessRuleConflict(format!(
            "glossary_candidate id={id} da co resolution={resolution} -- khong the quyet \
             lai (vong doi mot chieu, AD-36)"
        ))),
    )
}

/// `candidate_origin` trên đĩa đã đi qua `CHECK (candidate_origin IN (…))` của
/// `GLOSSARY_CANDIDATE_DDL` ở mọi lượt `INSERT` — một chuỗi lạ ở đây chỉ xảy ra nếu đĩa đã
/// trôi khỏi đường ghi của chính module này. Cùng nguyên tắc `store.rs::decode_term_origin`:
/// TRẢ LỖI, không rơi về một giá trị mặc định trông đáng tin.
fn decode_candidate_origin(col: usize, raw: &str) -> SqlResult<CandidateOrigin> {
    CandidateOrigin::from_wire(raw).ok_or_else(|| {
        SqlError::FromSqlConversionFailure(
            col,
            SqlType::Text,
            format!(
                "glossary_candidate.candidate_origin tren dia khong khop CHECK -- gia tri: {raw:?}"
            )
            .into(),
        )
    })
}

/// Cùng lý do [`decode_candidate_origin`], cho cột `resolution` khi nó KHÔNG `NULL`.
fn decode_resolution(col: usize, raw: &str) -> SqlResult<Resolution> {
    Resolution::from_wire(raw).ok_or_else(|| {
        SqlError::FromSqlConversionFailure(
            col,
            SqlType::Text,
            format!("glossary_candidate.resolution tren dia khong khop CHECK -- gia tri: {raw:?}")
                .into(),
        )
    })
}
