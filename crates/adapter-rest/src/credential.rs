//! The JSON of a credential: the body that writes one, and the entry that lists one
//! (SEC-credentials-sealed-in-sqlite §10, §11). The shapes are the adapter's own (the ADR's
//! *Latitude*); its tests pin them.
//!
//! A body is `{"name": n, "scope": s, "community": c}` or `{"name": n, "scope": s, "user": {"name":
//! u, "auth": {"digest": d, "password": p}, "privacy": {"cipher": c, "password": p}}}`, where
//! `auth` and `privacy` may be left out, `privacy` only with `auth`. A replacement names the
//! credential by its path, and its body may leave out the name. No message about a body quotes a
//! part of it (§11).

use core_app::CredentialEntry;
use core_model::{Auth, Cipher, Credential, Digest, Privacy, Secret, Security};
use serde_json::{Map, Value, json};

/// A credential as it is listed: its name, scope, kind, and user name; never a secret (§11).
pub(crate) fn entry(entry: &CredentialEntry) -> Value {
    json!({
        "name": entry.name,
        "scope": entry.scope,
        "kind": entry.kind.name(),
        "user": entry.user,
    })
}

/// A credential as it is sent: its name where the body names one, its scope, and the credential.
pub(crate) struct Written {
    pub(crate) name: Option<String>,
    pub(crate) scope: String,
    pub(crate) credential: Credential,
}

const DIGESTS: [(&str, Digest); 6] = [
    ("md5", Digest::Md5),
    ("sha1", Digest::Sha1),
    ("sha224", Digest::Sha224),
    ("sha256", Digest::Sha256),
    ("sha384", Digest::Sha384),
    ("sha512", Digest::Sha512),
];

const CIPHERS: [(&str, Cipher); 5] = [
    ("des", Cipher::Des),
    ("3des", Cipher::TripleDes),
    ("aes128", Cipher::Aes128),
    ("aes192", Cipher::Aes192),
    ("aes256", Cipher::Aes256),
];

/// A string of the object that is not empty, or the fixed message.
fn text<'a>(object: &'a Map<String, Value>, key: &str, message: &str) -> Result<&'a str, String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| message.to_owned())
}

/// An object of the object, if it holds one under the key and it is not null.
fn object<'a>(
    body: &'a Map<String, Value>,
    key: &str,
    message: &str,
) -> Result<Option<&'a Map<String, Value>>, String> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_object()
            .map(Some)
            .ok_or_else(|| message.to_owned()),
    }
}

fn named<T: Copy>(table: &[(&str, T)], name: &str) -> Option<T> {
    table
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, value)| *value)
}

fn auth(auth: &Map<String, Value>) -> Result<Auth, String> {
    let message = "user.auth.digest must be md5, sha1, sha224, sha256, sha384, or sha512";
    let digest = auth
        .get("digest")
        .and_then(Value::as_str)
        .and_then(|name| named(&DIGESTS, name))
        .ok_or(message)?;
    let password = text(
        auth,
        "password",
        "user.auth.password must be a string, not empty",
    )?;
    Ok(Auth {
        digest,
        password: Secret::new(password),
    })
}

fn privacy(privacy: &Map<String, Value>) -> Result<Privacy, String> {
    let message = "user.privacy.cipher must be des, 3des, aes128, aes192, or aes256";
    let cipher = privacy
        .get("cipher")
        .and_then(Value::as_str)
        .and_then(|name| named(&CIPHERS, name))
        .ok_or(message)?;
    let password = text(
        privacy,
        "password",
        "user.privacy.password must be a string, not empty",
    )?;
    Ok(Privacy {
        cipher,
        password: Secret::new(password),
    })
}

fn user(user: &Map<String, Value>) -> Result<Credential, String> {
    let name = text(user, "name", "user.name must be a string, not empty")?;
    let auth = object(user, "auth", "user.auth must be an object")?;
    let privacy = object(user, "privacy", "user.privacy must be an object")?;
    let security = match (auth, privacy) {
        (None, None) => Security::None,
        (Some(a), None) => Security::Auth(self::auth(a)?),
        (Some(a), Some(p)) => Security::AuthPriv(self::auth(a)?, self::privacy(p)?),
        (None, Some(_)) => return Err("user.privacy needs user.auth".into()),
    };
    Ok(Credential::User {
        name: name.to_owned(),
        security,
    })
}

/// The credential a body writes.
///
/// # Errors
///
/// A fixed message that names the field at fault and quotes no part of the body.
pub(crate) fn parse(body: &Value) -> Result<Written, String> {
    let body = body.as_object().ok_or("the body must be an object")?;
    let name = match body.get("name") {
        None | Some(Value::Null) => None,
        Some(value) => Some(value.as_str().ok_or("name must be a string")?.to_owned()),
    };
    let scope = text(body, "scope", "scope must be a string, not empty")?.to_owned();
    let community = body.get("community").filter(|v| !v.is_null());
    let user_body = object(body, "user", "user must be an object")?;
    let credential = match (community, user_body) {
        (Some(community), None) => Credential::Community(Secret::new(
            community
                .as_str()
                .filter(|c| !c.is_empty())
                .ok_or("community must be a string, not empty")?,
        )),
        (None, Some(user_body)) => user(user_body)?,
        _ => return Err("the body must name a community or a user, not both".into()),
    };
    Ok(Written {
        name,
        scope,
        credential,
    })
}
