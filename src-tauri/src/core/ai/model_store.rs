//! `ai_model_list` in `global.db` (AD-75): the last successful model list per
//! `(provider, endpoint)`. Derived data; a failed load never reaches `save`.

use super::models::StoredModelListRow;
use crate::core::store::{ReadHandle, SqlError, Store, StoreError, Transaction};

pub fn save(store: &Store, row: StoredModelListRow) -> Result<(), StoreError> {
    store.write(move |tx: &Transaction<'_>| {
        tx.execute(
            "INSERT INTO ai_model_list
               (provider, endpoint, listed_at_ms, price_status, price_host, price_read_at_ms, models_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (provider, endpoint) DO UPDATE SET
               listed_at_ms     = excluded.listed_at_ms,
               price_status     = excluded.price_status,
               price_host       = excluded.price_host,
               price_read_at_ms = excluded.price_read_at_ms,
               models_json      = excluded.models_json",
            (
                &row.provider,
                &row.endpoint,
                row.listed_at_ms,
                &row.price_status,
                &row.price_host,
                row.price_read_at_ms,
                &row.models_json,
            ),
        )?;
        Ok(())
    })?;
    Ok(())
}

pub fn load(
    store: &Store,
    provider: &str,
    endpoint: &str,
) -> Result<Option<StoredModelListRow>, StoreError> {
    store.read(|conn: ReadHandle<'_>| {
        conn.query_row(
            "SELECT listed_at_ms, price_status, price_host, price_read_at_ms, models_json
             FROM ai_model_list WHERE provider = ?1 AND endpoint = ?2",
            (provider, endpoint),
            |r| {
                Ok(StoredModelListRow {
                    provider: provider.to_owned(),
                    endpoint: endpoint.to_owned(),
                    listed_at_ms: r.get(0)?,
                    price_status: r.get(1)?,
                    price_host: r.get(2)?,
                    price_read_at_ms: r.get(3)?,
                    models_json: r.get(4)?,
                })
            },
        )
        .map(Some)
        .or_else(|err| match err {
            SqlError::QueryReturnedNoRows => Ok(None),
            other => Err(other),
        })
    })
}
