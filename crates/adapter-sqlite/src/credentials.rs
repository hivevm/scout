//! The sealed credentials and the check value of the key, in the tables of schema version 7
//! (SEC-credentials-sealed-in-sqlite §7, §9): a credential one row by its unique name, with its
//! scope, its kind, its user name, and the credential as the core sealed it. No row holds a secret
//! in clear.

use core_app::{CredentialEntry, CredentialKind, SealedCredential, StoreError};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::failed;

pub(crate) fn add(
    connection: &Connection,
    credential: &SealedCredential,
) -> Result<bool, StoreError> {
    let (entry, sealed) = (&credential.entry, &credential.sealed);
    let added = connection
        .execute(
            "INSERT INTO credentials (name, scope, kind, user, sealed) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT DO NOTHING",
            params![
                entry.name,
                entry.scope,
                entry.kind.name(),
                entry.user,
                sealed
            ],
        )
        .map_err(failed)?;
    Ok(added == 1)
}

pub(crate) fn replace(
    connection: &Connection,
    credential: &SealedCredential,
) -> Result<bool, StoreError> {
    let (entry, sealed) = (&credential.entry, &credential.sealed);
    let replaced = connection
        .execute(
            "UPDATE credentials SET scope = ?2, kind = ?3, user = ?4, sealed = ?5 WHERE name = ?1",
            params![
                entry.name,
                entry.scope,
                entry.kind.name(),
                entry.user,
                sealed
            ],
        )
        .map_err(failed)?;
    Ok(replaced == 1)
}

pub(crate) fn delete(connection: &Connection, name: &str) -> Result<bool, StoreError> {
    let deleted = connection
        .execute("DELETE FROM credentials WHERE name = ?1", params![name])
        .map_err(failed)?;
    Ok(deleted == 1)
}

type Row = (String, String, String, Option<String>, Vec<u8>);

fn into_sealed((name, scope, kind, user, sealed): Row) -> Result<SealedCredential, StoreError> {
    let kind = CredentialKind::named(&kind)
        .ok_or_else(|| StoreError(format!("credential {name} has the unknown kind {kind}")))?;
    Ok(SealedCredential {
        entry: CredentialEntry {
            name,
            scope,
            kind,
            user,
        },
        sealed,
    })
}

pub(crate) fn sealed(
    connection: &Connection,
    scope: Option<&str>,
) -> Result<Vec<SealedCredential>, StoreError> {
    connection
        .prepare_cached(
            "SELECT name, scope, kind, user, sealed FROM credentials
             WHERE ?1 IS NULL OR scope = ?1 ORDER BY name",
        )
        .map_err(failed)?
        .query_map(params![scope], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .map_err(failed)?
        .collect::<rusqlite::Result<Vec<Row>>>()
        .map_err(failed)?
        .into_iter()
        .map(into_sealed)
        .collect()
}

/// The check value stored, or `fresh` stored where none is. The read and the write are one
/// transaction, begun immediate, so that two processes that first open the database at once keep
/// one check value.
pub(crate) fn check_value(connection: &Connection, fresh: &[u8]) -> Result<Vec<u8>, StoreError> {
    let tx =
        Transaction::new_unchecked(connection, TransactionBehavior::Immediate).map_err(failed)?;
    let stored: Option<Vec<u8>> = tx
        .query_row(
            "SELECT sealed FROM credential_check WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(failed)?;
    let kept = match stored {
        Some(stored) => stored,
        None => {
            tx.execute(
                "INSERT INTO credential_check (id, sealed) VALUES (1, ?1)",
                params![fresh],
            )
            .map_err(failed)?;
            fresh.to_vec()
        }
    };
    tx.commit().map_err(failed)?;
    Ok(kept)
}
