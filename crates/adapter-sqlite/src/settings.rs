//! The scopes and the tokens, in the tables of schema version 5 (API-rest-on-axum-with-tokens §6,
//! the maintainer's answers 4a and 5a): a scope one row by its name, its ranges encoded as one
//! body; a token one row by the hash of its secret, with its name and its role. No table holds a
//! token's secret.

use std::net::IpAddr;

use core_app::{Role, StoreError, Token, TokenChange, TokenHash};
use core_model::{AddressRange, Name, Scope};
use prost::Message;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::failed;

/// The fields of a [`Scope`] but its name, the `body` of its row in `scopes`.
///
/// The conversions name each field of the model without `..`, so a field added to the model does
/// not compile here until it is stored.
#[derive(Clone, PartialEq, Message)]
struct StoredScope {
    #[prost(message, repeated, tag = "1")]
    ranges: Vec<StoredRange>,
    #[prost(message, repeated, tag = "2")]
    exclusions: Vec<StoredRange>,
    #[prost(uint32, tag = "3")]
    hop_limit: u32,
}

/// An [`AddressRange`] by its first and last address in their textual form.
#[derive(Clone, PartialEq, Message)]
struct StoredRange {
    #[prost(string, tag = "1")]
    first: String,
    #[prost(string, tag = "2")]
    last: String,
}

impl From<&AddressRange> for StoredRange {
    fn from(range: &AddressRange) -> Self {
        Self {
            first: range.first().to_string(),
            last: range.last().to_string(),
        }
    }
}

impl StoredRange {
    fn into_range(self) -> Result<AddressRange, StoreError> {
        let first: IpAddr = self.first.parse().map_err(failed)?;
        let last: IpAddr = self.last.parse().map_err(failed)?;
        AddressRange::new(first, last)
            .ok_or_else(|| StoreError(format!("a stored range {first} to {last} is invalid")))
    }
}

fn ranges(stored: Vec<StoredRange>) -> Result<Vec<AddressRange>, StoreError> {
    stored.into_iter().map(StoredRange::into_range).collect()
}

pub(crate) fn define_scope(connection: &Connection, scope: &Scope) -> Result<(), StoreError> {
    let Scope {
        name,
        ranges,
        exclusions,
        hop_limit,
    } = scope;
    let body = StoredScope {
        ranges: ranges.iter().map(StoredRange::from).collect(),
        exclusions: exclusions.iter().map(StoredRange::from).collect(),
        hop_limit: *hop_limit,
    }
    .encode_to_vec();
    connection
        .execute(
            "INSERT INTO scopes (name, body) VALUES (?1, ?2)
             ON CONFLICT (name) DO UPDATE SET body = excluded.body",
            params![name.as_str(), body],
        )
        .map_err(failed)?;
    Ok(())
}

pub(crate) fn scopes(connection: &Connection) -> Result<Vec<Scope>, StoreError> {
    let rows = connection
        .prepare_cached("SELECT name, body FROM scopes ORDER BY name")
        .map_err(failed)?
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
        })
        .map_err(failed)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(failed)?;
    rows.into_iter()
        .map(|(name, body)| {
            let stored = StoredScope::decode(body.as_slice()).map_err(failed)?;
            // Only an edit outside the program stores such a name; a scope that cannot be named is
            // refused like a range that cannot be read.
            let name = Name::new(&name)
                .map_err(|e| StoreError(format!("the stored name {name:?} of a scope {e}")))?;
            Ok(Scope {
                name,
                ranges: ranges(stored.ranges)?,
                exclusions: ranges(stored.exclusions)?,
                hop_limit: stored.hop_limit,
            })
        })
        .collect()
}

pub(crate) fn add_token(connection: &Connection, token: &Token) -> Result<bool, StoreError> {
    let Token {
        name,
        role,
        hash,
        revoked,
    } = token;
    let added = connection
        .execute(
            "INSERT INTO tokens (hash, name, role, revoked) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT DO NOTHING",
            params![hash.0.as_slice(), name.as_str(), role.name(), revoked],
        )
        .map_err(failed)?;
    Ok(added == 1)
}

fn read_token(row: &rusqlite::Row<'_>) -> rusqlite::Result<(Vec<u8>, String, String, bool)> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
}

fn into_token(
    (hash, name, role, revoked): (Vec<u8>, String, String, bool),
) -> Result<Token, StoreError> {
    let hash = <[u8; 32]>::try_from(hash.as_slice())
        .map_err(|_| StoreError(format!("the stored hash of token {name} is not 32 bytes")))?;
    let role = Role::named(&role)
        .ok_or_else(|| StoreError(format!("token {name} has the unknown role {role}")))?;
    // Only an edit outside the program stores such a name; a token that cannot be named is
    // refused like a hash that cannot be read.
    let name = Name::new(&name)
        .map_err(|e| StoreError(format!("the stored name {name:?} of a token {e}")))?;
    Ok(Token {
        name,
        role,
        hash: TokenHash(hash),
        revoked,
    })
}

pub(crate) fn token(
    connection: &Connection,
    hash: &TokenHash,
) -> Result<Option<Token>, StoreError> {
    connection
        .prepare_cached("SELECT hash, name, role, revoked FROM tokens WHERE hash = ?1")
        .map_err(failed)?
        .query_row(params![hash.0.as_slice()], read_token)
        .optional()
        .map_err(failed)?
        .map(into_token)
        .transpose()
}

pub(crate) fn tokens(connection: &Connection) -> Result<Vec<Token>, StoreError> {
    connection
        .prepare_cached("SELECT hash, name, role, revoked FROM tokens ORDER BY name")
        .map_err(failed)?
        .query_map([], read_token)
        .map_err(failed)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(failed)?
        .into_iter()
        .map(into_token)
        .collect()
}

pub(crate) fn revoke_token(connection: &Connection, name: &str) -> Result<TokenChange, StoreError> {
    change_token(
        connection,
        name,
        "UPDATE tokens SET revoked = 1 WHERE name = ?1",
    )
}

pub(crate) fn delete_token(connection: &Connection, name: &str) -> Result<TokenChange, StoreError> {
    change_token(connection, name, "DELETE FROM tokens WHERE name = ?1")
}

/// Runs `write` on the token of the name unless it is the last unrevoked administrator token.
/// The check and the write are one transaction, begun immediate, so that no other writer, also
/// of another process, comes between them (API-rest-on-axum-with-tokens §7).
fn change_token(
    connection: &Connection,
    name: &str,
    write: &str,
) -> Result<TokenChange, StoreError> {
    let tx =
        Transaction::new_unchecked(connection, TransactionBehavior::Immediate).map_err(failed)?;
    let found: Option<bool> = tx
        .prepare_cached("SELECT role = 'administer' AND NOT revoked FROM tokens WHERE name = ?1")
        .map_err(failed)?
        .query_row(params![name], |row| row.get(0))
        .optional()
        .map_err(failed)?;
    let change = match found {
        None => TokenChange::Unknown,
        Some(true) if unrevoked_administrators(&tx)? == 1 => TokenChange::LastAdministrator,
        Some(_) => {
            tx.execute(write, params![name]).map_err(failed)?;
            TokenChange::Done
        }
    };
    tx.commit().map_err(failed)?;
    Ok(change)
}

fn unrevoked_administrators(connection: &Connection) -> Result<i64, StoreError> {
    connection
        .prepare_cached("SELECT count(*) FROM tokens WHERE role = 'administer' AND NOT revoked")
        .map_err(failed)?
        .query_row([], |row| row.get(0))
        .map_err(failed)
}

#[cfg(test)]
mod tests {
    use crate::tests::database;

    // The convention "A name with a rule is a type that keeps it": the store reads no name
    // unchecked.
    #[test]
    fn a_stored_scope_whose_name_breaks_the_rule_fails_the_listing() {
        let (_dir, connection) = database();
        connection
            .execute("INSERT INTO scopes (name, body) VALUES ('a/b', x'')", [])
            .unwrap();
        let error = super::scopes(&connection).unwrap_err();
        assert!(error.0.contains("\"a/b\""), "{error:?}");
        assert!(error.0.contains("1 to 64 letters"), "{error:?}");
    }

    // Verifies: API-rest-on-axum-with-tokens
    // The convention "A name with a rule is a type that keeps it": a stored token whose name breaks
    // the rule is refused like a hash not 32 bytes, in the lookup by its hash and in the listing.
    #[test]
    fn a_stored_token_whose_name_breaks_the_rule_is_refused() {
        let (_dir, connection) = database();
        connection
            .execute(
                "INSERT INTO tokens (hash, name, role, revoked) VALUES (?1, 'a/b', 'read', 0)",
                [[7u8; 32].as_slice()],
            )
            .unwrap();
        let error = super::token(&connection, &core_app::TokenHash([7; 32])).unwrap_err();
        assert!(error.0.contains("\"a/b\""), "{error:?}");
        assert!(error.0.contains("1 to 64 letters"), "{error:?}");
        let error = super::tokens(&connection).unwrap_err();
        assert!(error.0.contains("\"a/b\""), "{error:?}");
    }
}
