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

/// Takes the string of the object under the key if it is not empty, or gives the fixed message.
/// The string moves out of the body, which keeps an empty string in its place.
fn text(object: &mut Map<String, Value>, key: &str, message: &str) -> Result<String, String> {
    match object.get_mut(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(std::mem::take(text)),
        _ => Err(message.to_owned()),
    }
}

/// A secret moved out of the object, so the body keeps no clear copy of it (§12).
fn secret(object: &mut Map<String, Value>, key: &str, message: &str) -> Result<Secret, String> {
    text(object, key, message).map(Secret::new)
}

/// An object of the object, if it holds one under the key and it is not null.
fn object<'a>(
    body: &'a mut Map<String, Value>,
    key: &str,
    message: &str,
) -> Result<Option<&'a mut Map<String, Value>>, String> {
    match body.get_mut(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(object)) => Ok(Some(object)),
        Some(_) => Err(message.to_owned()),
    }
}

fn named<T: Copy>(table: &[(&str, T)], name: &str) -> Option<T> {
    table
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, value)| *value)
}

fn auth(auth: &mut Map<String, Value>) -> Result<Auth, String> {
    let message = "user.auth.digest must be md5, sha1, sha224, sha256, sha384, or sha512";
    let digest = auth
        .get("digest")
        .and_then(Value::as_str)
        .and_then(|name| named(&DIGESTS, name))
        .ok_or(message)?;
    let password = secret(
        auth,
        "password",
        "user.auth.password must be a string, not empty",
    )?;
    Ok(Auth { digest, password })
}

fn privacy(privacy: &mut Map<String, Value>) -> Result<Privacy, String> {
    let message = "user.privacy.cipher must be des, 3des, aes128, aes192, or aes256";
    let cipher = privacy
        .get("cipher")
        .and_then(Value::as_str)
        .and_then(|name| named(&CIPHERS, name))
        .ok_or(message)?;
    let password = secret(
        privacy,
        "password",
        "user.privacy.password must be a string, not empty",
    )?;
    Ok(Privacy { cipher, password })
}

fn user(user: &mut Map<String, Value>) -> Result<Credential, String> {
    let name = text(user, "name", "user.name must be a string, not empty")?;
    // Both are checked to be objects or absent before either is taken.
    object(user, "auth", "user.auth must be an object")?;
    object(user, "privacy", "user.privacy must be an object")?;
    let mut auth = user.remove("auth").filter(|v| !v.is_null());
    let mut privacy = user.remove("privacy").filter(|v| !v.is_null());
    let security = match (
        auth.as_mut().and_then(Value::as_object_mut),
        privacy.as_mut().and_then(Value::as_object_mut),
    ) {
        (None, None) => Security::None,
        (Some(a), None) => Security::Auth(self::auth(a)?),
        (Some(a), Some(p)) => Security::AuthPriv(self::auth(a)?, self::privacy(p)?),
        (None, Some(_)) => return Err("user.privacy needs user.auth".into()),
    };
    Ok(Credential::User { name, security })
}

/// The credential a body writes. Each secret moves out of the body into its `Secret`, so the body
/// keeps no clear copy of it (SEC-credentials-sealed-in-sqlite §12).
///
/// # Errors
///
/// A fixed message that names the field at fault and quotes no part of the body.
pub(crate) fn parse(body: Value) -> Result<Written, String> {
    let Value::Object(mut body) = body else {
        return Err("the body must be an object".into());
    };
    let name = match body.get_mut("name") {
        None | Some(Value::Null) => None,
        Some(Value::String(name)) => Some(std::mem::take(name)),
        Some(_) => return Err("name must be a string".into()),
    };
    let scope = text(&mut body, "scope", "scope must be a string, not empty")?;
    let community = body.contains_key("community") && !body["community"].is_null();
    let user_body = object(&mut body, "user", "user must be an object")?;
    let credential = match (community, user_body) {
        (true, None) => Credential::Community(secret(
            &mut body,
            "community",
            "community must be a string, not empty",
        )?),
        (false, Some(user_body)) => user(user_body)?,
        _ => return Err("the body must name a community or a user, not both".into()),
    };
    Ok(Written {
        name,
        scope,
        credential,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The heap address of the string under the path of the body.
    fn address(body: &Value, path: &str) -> *const u8 {
        body.pointer(path).and_then(Value::as_str).unwrap().as_ptr()
    }

    // Verifies: SEC-credentials-sealed-in-sqlite
    #[test]
    fn each_secret_moves_out_of_the_body_and_leaves_no_clear_copy() {
        // §12: a secret held where the body held it is not copied, so the only clear copy is the
        // one `Secret` zeroes on drop.
        let body = json!({"name": "n", "scope": "s", "community": "x1"});
        let community = address(&body, "/community");
        let Written { credential, .. } = parse(body).unwrap();
        let Credential::Community(secret) = credential else {
            panic!("a community");
        };
        assert_eq!(secret.expose().as_ptr(), community);

        let body = json!({"scope": "s", "user": {
            "name": "u",
            "auth": {"digest": "sha256", "password": "x2"},
            "privacy": {"cipher": "aes128", "password": "x3"},
        }});
        let auth = address(&body, "/user/auth/password");
        let privacy = address(&body, "/user/privacy/password");
        let Written { credential, .. } = parse(body).unwrap();
        let Credential::User {
            security: Security::AuthPriv(a, p),
            ..
        } = credential
        else {
            panic!("a user with auth and privacy");
        };
        assert_eq!(a.password.expose().as_ptr(), auth);
        assert_eq!(p.password.expose().as_ptr(), privacy);
    }
}
