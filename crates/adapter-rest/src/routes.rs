//! The routes of the API, each behind the role it needs (API-rest-on-axum-with-tokens §7, §8;
//! ARC-hand-set-links-are-corrections §7; SEC-credentials-sealed-in-sqlite §10;
//! ARC-moves-kept-by-the-topology §9).
//!
//! A layer over the whole router checks the token before routing, so every request without a
//! valid token gets 401, an unknown path and a wrong method too, and before any extractor reads
//! the path or the body. `ROUTES` names each route with the least role that may take it, and
//! this doc repeats none of them. A route can only be added there with its role, and a layer of
//! its role's sub-router answers 403 for a lesser token.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, MethodRouter, on};
use core_app::{
    CredentialError, DefineError, DeviceFilter, IntakeError, LinkFilter, LocationFilter, Page,
    Paged, QueryError, Role, RunError, StoreError, Token, TokenChange,
};
use core_model::topology::EndDevice;
use core_model::{Batch, DeviceId, Name};
use serde_json::{Value, json};

use crate::secret::{TokenError, create_token, hash};
use crate::{Services, correction, credential, json, link};

/// The largest page a list returns.
const MAX_LIMIT: usize = 1000;

/// The largest body a request may carry. A scope or a correction fits in far less.
const BODY_LIMIT: usize = 64 * 1024;

/// The handler of a route, bound to its method.
type Handler = fn(MethodFilter) -> MethodRouter<Services>;

/// Each route: the least role that may take it, its method, its path, and its handler.
const ROUTES: [(Role, &str, &str, Handler); 18] = [
    (Role::Read, "GET", "/api/v1/devices", |m| on(m, devices)),
    (Role::Read, "GET", "/api/v1/links", |m| on(m, links)),
    (Role::Read, "GET", "/api/v1/locations", |m| on(m, locations)),
    (Role::Read, "GET", "/api/v1/moves", |m| on(m, moves)),
    (Role::Read, "GET", "/api/v1/scopes", |m| on(m, scopes)),
    (Role::Read, "GET", "/api/v1/runs/{id}", |m| {
        on(m, run_status)
    }),
    (Role::Operate, "PUT", "/api/v1/scopes/{name}", |m| {
        on(m, define_scope)
    }),
    (Role::Operate, "POST", "/api/v1/corrections", |m| {
        on(m, correct)
    }),
    (Role::Operate, "POST", "/api/v1/links", |m| on(m, set_link)),
    (Role::Operate, "POST", "/api/v1/runs", |m| on(m, start_run)),
    (Role::Operate, "GET", "/api/v1/credentials", |m| {
        on(m, credentials)
    }),
    (Role::Administer, "POST", "/api/v1/credentials", |m| {
        on(m, add_credential)
    }),
    (Role::Administer, "PUT", "/api/v1/credentials/{name}", |m| {
        on(m, replace_credential)
    }),
    (
        Role::Administer,
        "DELETE",
        "/api/v1/credentials/{name}",
        |m| on(m, delete_credential),
    ),
    (Role::Administer, "GET", "/api/v1/tokens", |m| on(m, tokens)),
    (Role::Administer, "POST", "/api/v1/tokens", |m| {
        on(m, create)
    }),
    (
        Role::Administer,
        "POST",
        "/api/v1/tokens/{name}/revoke",
        |m| on(m, revoke),
    ),
    (Role::Administer, "DELETE", "/api/v1/tokens/{name}", |m| {
        on(m, delete)
    }),
];

/// Each route of the API: the least role that may take it, its method, and its path, as the
/// router is built from them. The tests drive their matrix of roles from it.
#[must_use]
pub fn routes() -> Vec<(Role, &'static str, &'static str)> {
    ROUTES
        .iter()
        .map(|(role, method, path, _)| (*role, *method, *path))
        .collect()
}

pub(crate) fn router(services: Services) -> Router {
    let mut api = Router::new();
    for role in [Role::Read, Role::Operate, Role::Administer] {
        let mut routes = Router::new();
        for (_, method, path, handler) in ROUTES.iter().filter(|route| route.0 == role) {
            let method = Method::from_bytes(method.as_bytes()).expect("a method of ROUTES");
            let filter = MethodFilter::try_from(method).expect("a method of ROUTES");
            routes = routes.route(path, handler(filter));
        }
        api = api.merge(routes.route_layer(middleware::from_fn_with_state(role, allow)));
    }
    api.layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(middleware::from_fn_with_state(
            services.clone(),
            authenticate,
        ))
        .with_state(services)
}

/// A refusal or a failure: its status and its message, as `{"error": message}`.
struct Failure(StatusCode, String);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let mut response = (self.0, axum::Json(json!({ "error": self.1 }))).into_response();
        if self.0 == StatusCode::UNAUTHORIZED {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        response
    }
}

type Answer = Result<Response, Failure>;

fn bad(message: impl Into<String>) -> Failure {
    Failure(StatusCode::BAD_REQUEST, message.into())
}

/// A failure of the server: 500, and nothing of its cause, which may name a table or a token
/// (§9). The cause is dropped until the logging framework gives it a place.
fn failed() -> Failure {
    Failure(
        StatusCode::INTERNAL_SERVER_ERROR,
        "the server failed".into(),
    )
}

impl From<StoreError> for Failure {
    fn from(_: StoreError) -> Self {
        failed()
    }
}

impl From<QueryError> for Failure {
    fn from(_: QueryError) -> Self {
        failed()
    }
}

/// A hop limit over its bound is malformed, 400; a scope over the limit of addresses is 422 with
/// its size and the limit (§13).
impl From<DefineError> for Failure {
    fn from(error: DefineError) -> Self {
        match error {
            DefineError::HopLimitOver { .. } => bad(error.to_string()),
            DefineError::TooLarge { size, limit } => unprocessable(format!(
                "the scope holds {size} addresses, more than the limit of {limit}"
            )),
            DefineError::Store(error) => error.into(),
        }
    }
}

impl From<IntakeError> for Failure {
    fn from(error: IntakeError) -> Self {
        match error {
            IntakeError::Invalid { .. } => bad(error.to_string()),
            IntakeError::Store(error) => error.into(),
        }
    }
}

impl From<TokenError> for Failure {
    fn from(error: TokenError) -> Self {
        match error {
            TokenError::InvalidName => bad(error.to_string()),
            TokenError::Taken => Failure(StatusCode::CONFLICT, error.to_string()),
            TokenError::Random(_) => failed(),
            TokenError::Store(error) => error.into(),
        }
    }
}

/// A scope not defined, start ranges over the limit, and a start range not within the allowed
/// ranges are 422.
impl From<RunError> for Failure {
    fn from(error: RunError) -> Self {
        match error {
            RunError::UnknownScope(_) | RunError::TooLarge { .. } | RunError::Outside { .. } => {
                unprocessable(error.to_string())
            }
            RunError::Store(error) => error.into(),
        }
    }
}

/// Runs a call of a port off the runtime's worker threads (§2, ARC-synchronous-core §4).
async fn blocking<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|_| failed())?
}

fn unauthorized() -> Failure {
    Failure(
        StatusCode::UNAUTHORIZED,
        "a valid bearer token is required".into(),
    )
}

/// The token of the request, if it is known and not revoked (§8). Neither the header nor the
/// secret goes into a message.
async fn token(services: &Services, headers: &HeaderMap) -> Result<Token, Failure> {
    let secret = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        // RFC 9110 §11.1: the scheme is case-insensitive.
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
        .map(|(_, secret)| secret)
        .ok_or_else(unauthorized)?;
    let hash = hash(secret.trim());
    let tokens = services.tokens.clone();
    blocking(move || Ok(tokens.token(&hash)?))
        .await?
        .filter(|token| !token.revoked)
        .ok_or_else(unauthorized)
}

/// The layer over the whole router: a request without a valid token gets 401 before it is
/// routed. The token goes on with the request.
async fn authenticate(
    State(services): State<Services>,
    mut request: Request,
    next: Next,
) -> Response {
    match token(&services, request.headers()).await {
        Ok(token) => {
            request.extensions_mut().insert(token);
            next.run(request).await
        }
        Err(failure) => failure.into_response(),
    }
}

/// The layer of a role's sub-router: a token whose role is below `needed` gets 403.
async fn allow(State(needed): State<Role>, request: Request, next: Next) -> Response {
    match request.extensions().get::<Token>().map(|token| token.role) {
        Some(role) if role >= needed => next.run(request).await,
        Some(role) => Failure(
            StatusCode::FORBIDDEN,
            format!("the role {role} does not allow this; it needs {needed}"),
        )
        .into_response(),
        None => unauthorized().into_response(),
    }
}

fn page(query: &HashMap<String, String>) -> Result<Page, Failure> {
    let number = |name: &str, default: usize| {
        query.get(name).map_or(Ok(default), |text| {
            text.parse::<usize>()
                .map_err(|_| bad(format!("{name} must be a whole number")))
        })
    };
    let limit = number("limit", Page::default().limit)?;
    if limit == 0 || limit > MAX_LIMIT {
        return Err(bad(format!("limit must lie from 1 to {MAX_LIMIT}")));
    }
    Ok(Page {
        offset: number("offset", 0)?,
        limit,
    })
}

fn listed<T>(paged: &Paged<T>, page: Page, item: impl Fn(&T) -> Value) -> Response {
    axum::Json(json!({
        "items": paged.items.iter().map(item).collect::<Vec<_>>(),
        "total": paged.total,
        "offset": page.offset,
        "limit": page.limit,
    }))
    .into_response()
}

fn body(bytes: &Bytes) -> Result<Value, Failure> {
    serde_json::from_slice(bytes).map_err(|_| bad("the body must be JSON"))
}

async fn devices(
    State(services): State<Services>,
    Query(query): Query<HashMap<String, String>>,
) -> Answer {
    let page = page(&query)?;
    let filter = DeviceFilter {
        scope: query.get("scope").cloned(),
        id: query.get("id").cloned().map(DeviceId),
    };
    let inquiry = services.inquiry.clone();
    let paged = blocking(move || Ok(inquiry.devices(&filter, page)?)).await?;
    Ok(listed(&paged, page, json::device))
}

async fn links(
    State(services): State<Services>,
    Query(query): Query<HashMap<String, String>>,
) -> Answer {
    let page = page(&query)?;
    let end = match (query.get("device"), query.get("placeholder")) {
        (Some(_), Some(_)) => return Err(bad("name a device or a placeholder, not both")),
        (Some(id), None) => Some(EndDevice::Known(DeviceId(id.clone()))),
        (None, Some(id)) => Some(EndDevice::Placeholder(id.clone())),
        (None, None) => None,
    };
    let filter = LinkFilter {
        scope: query.get("scope").cloned(),
        end,
    };
    let inquiry = services.inquiry.clone();
    let paged = blocking(move || Ok(inquiry.links(&filter, page)?)).await?;
    Ok(listed(&paged, page, json::link))
}

/// The filter of locations and moves: the query parameters `scope` and `device`.
fn location_filter(query: &HashMap<String, String>) -> LocationFilter {
    LocationFilter {
        scope: query.get("scope").cloned(),
        device: query.get("device").cloned().map(DeviceId),
    }
}

async fn locations(
    State(services): State<Services>,
    Query(query): Query<HashMap<String, String>>,
) -> Answer {
    let page = page(&query)?;
    let filter = location_filter(&query);
    let inquiry = services.inquiry.clone();
    let paged = blocking(move || Ok(inquiry.locations(&filter, page)?)).await?;
    Ok(listed(&paged, page, json::location))
}

async fn moves(
    State(services): State<Services>,
    Query(query): Query<HashMap<String, String>>,
) -> Answer {
    let page = page(&query)?;
    let filter = location_filter(&query);
    let inquiry = services.inquiry.clone();
    let paged = blocking(move || Ok(inquiry.moves(&filter, page)?)).await?;
    Ok(listed(&paged, page, json::moved))
}

async fn scopes(State(services): State<Services>) -> Answer {
    let inquiry = services.inquiry.clone();
    let scopes = blocking(move || Ok(inquiry.scopes()?)).await?;
    let items: Vec<_> = scopes.iter().map(json::scope).collect();
    Ok(axum::Json(json!({ "items": items })).into_response())
}

async fn define_scope(
    State(services): State<Services>,
    Path(name): Path<String>,
    bytes: Bytes,
) -> Answer {
    let scope = json::parse_scope(&name, &body(&bytes)?).map_err(bad)?;
    let definition = services.scopes.clone();
    let defined = scope.clone();
    blocking(move || Ok(definition.define_scope(&defined)?)).await?;
    Ok(axum::Json(json::scope(&scope)).into_response())
}

/// A new identifier of an observation: `rest/` and 128 random bits in hexadecimal.
fn observation_id() -> Result<String, Failure> {
    let mut bits = [0u8; 16];
    getrandom::fill(&mut bits).map_err(|_| failed())?;
    Ok(bits.iter().fold("rest/".to_owned(), |mut id, b| {
        id.push_str(&format!("{b:02x}"));
        id
    }))
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn unprocessable(message: impl Into<String>) -> Failure {
    Failure(StatusCode::UNPROCESSABLE_ENTITY, message.into())
}

/// Refuses with 422 a correction of a scope not defined (§12). Scopes are defined or replaced,
/// never removed, so the scope is still defined when the intake takes the correction.
async fn defined(services: &Services, scope: &str) -> Result<(), Failure> {
    let inquiry = services.inquiry.clone();
    let scopes = blocking(move || Ok(inquiry.scopes()?)).await?;
    if scopes.iter().any(|defined| defined.name == scope) {
        Ok(())
    } else {
        Err(unprocessable(format!("the scope {scope} is not defined")))
    }
}

async fn correct(State(services): State<Services>, bytes: Bytes) -> Answer {
    let parsed = json::parse_correction(&body(&bytes)?).map_err(bad)?;
    defined(&services, parsed.scope.as_str()).await?;
    take_in(
        &services,
        correction::observation(parsed, observation_id()?, now_ms()),
    )
    .await
}

/// Sets a link by hand as one `topology.correction/1` (ARC-hand-set-links-are-corrections §7). Two
/// ends of the same device and port are refused with 422. Two ends that name one port in different
/// words are stored and derive no link.
async fn set_link(State(services): State<Services>, bytes: Bytes) -> Answer {
    let parsed = json::parse_link(&body(&bytes)?).map_err(bad)?;
    defined(&services, parsed.scope.as_str()).await?;
    if link::items(&parsed.ends[0]) == link::items(&parsed.ends[1]) {
        return Err(unprocessable("the two ends are the same device and port"));
    }
    take_in(
        &services,
        link::observation(parsed, observation_id()?, now_ms()),
    )
    .await
}

/// Hands one observation written by hand to the intake: 201, with its identifier and whether it
/// was stored.
async fn take_in(services: &Services, observation: core_model::Observation) -> Answer {
    let id = observation.id.clone();
    let intake = services.intake.clone();
    let batch = Batch {
        observations: vec![observation],
    };
    let receipt = blocking(move || Ok(intake.submit(batch)?)).await?;
    let stored = receipt.stored.contains(&id);
    Ok((
        StatusCode::CREATED,
        axum::Json(json!({ "observation": id, "stored": stored })),
    )
        .into_response())
}

async fn tokens(State(services): State<Services>) -> Answer {
    let store = services.tokens.clone();
    let tokens = blocking(move || Ok(store.tokens()?)).await?;
    let items: Vec<_> = tokens.iter().map(json::token).collect();
    Ok(axum::Json(json!({ "items": items })).into_response())
}

/// Creates a token from `{"name": n, "role": r}`. The response is the one that shows its secret,
/// once (§9).
async fn create(State(services): State<Services>, bytes: Bytes) -> Answer {
    let request = body(&bytes)?;
    let name = request
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| bad("name must be a string"))?
        .to_owned();
    let role = request
        .get("role")
        .and_then(Value::as_str)
        .and_then(Role::named)
        .ok_or_else(|| bad("role must be read, operate, or administer"))?;
    let store = services.tokens.clone();
    let created = name.clone();
    let secret = blocking(move || Ok(create_token(&*store, &created, role)?)).await?;
    Ok((
        StatusCode::CREATED,
        axum::Json(json!({ "name": name, "role": role.name(), "secret": secret.expose() })),
    )
        .into_response())
}

fn not_found(name: &str) -> Failure {
    Failure(StatusCode::NOT_FOUND, format!("no token is named {name}"))
}

/// Answers a revocation or a deletion. The store refuses the last unrevoked administrator token
/// in the transaction of its write, so two administrators who revoke each other at once cannot
/// both succeed; the way back is the command on the server.
fn changed(change: TokenChange, name: &str) -> Answer {
    match change {
        TokenChange::Done => Ok(StatusCode::NO_CONTENT.into_response()),
        TokenChange::Unknown => Err(not_found(name)),
        TokenChange::LastAdministrator => Err(Failure(
            StatusCode::CONFLICT,
            "the last unrevoked administrator token may be neither revoked nor deleted".into(),
        )),
    }
}

/// The name of the path, or 404 where it breaks the rule of a name: no token can have it.
fn token_name(name: &str) -> Result<Name, Failure> {
    Name::new(name).map_err(|_| not_found(name))
}

async fn revoke(State(services): State<Services>, Path(name): Path<String>) -> Answer {
    let store = services.tokens.clone();
    let revoked = token_name(&name)?;
    let change = blocking(move || Ok(store.revoke_token(&revoked)?)).await?;
    changed(change, &name)
}

async fn delete(State(services): State<Services>, Path(name): Path<String>) -> Answer {
    let store = services.tokens.clone();
    let deleted = token_name(&name)?;
    let change = blocking(move || Ok(store.delete_token(&deleted)?)).await?;
    changed(change, &name)
}

/// Lists the credentials, each by its name, scope, kind, and user name, never a secret
/// (SEC-credentials-sealed-in-sqlite §10, §11).
async fn credentials(State(services): State<Services>) -> Answer {
    let keyring = services.credentials.clone();
    let entries = blocking(move || Ok(keyring.credentials()?)).await?;
    let items: Vec<_> = entries.iter().map(credential::entry).collect();
    Ok(axum::Json(json!({ "items": items })).into_response())
}

/// Refuses with 422 a credential of a scope not defined (§10), without quoting the body (§11).
/// Scopes are defined or replaced, never removed, so the scope is still defined when the keyring
/// stores the credential.
async fn defined_for_credential(services: &Services, scope: String) -> Result<(), Failure> {
    let inquiry = services.inquiry.clone();
    let scopes = blocking(move || Ok(inquiry.scopes()?)).await?;
    if scopes.iter().any(|defined| defined.name == scope.as_str()) {
        Ok(())
    } else {
        Err(unprocessable("the scope of the credential is not defined"))
    }
}

/// The one mapping of a `CredentialError`. It is not a `From`, because its 404 names the
/// credential of the path.
fn credential_failure(error: CredentialError, name: &str) -> Failure {
    match error {
        CredentialError::InvalidName => bad(error.to_string()),
        CredentialError::Taken => Failure(StatusCode::CONFLICT, error.to_string()),
        CredentialError::Unknown => Failure(
            StatusCode::NOT_FOUND,
            format!("no credential is named {name}"),
        ),
        CredentialError::Seal(_) => failed(),
        CredentialError::Store(error) => error.into(),
    }
}

/// Creates a credential: 201 with its entry, no secret (§10, §11).
async fn add_credential(State(services): State<Services>, bytes: Bytes) -> Answer {
    let written = credential::parse(body(&bytes)?).map_err(bad)?;
    let name = written
        .name
        .clone()
        .ok_or_else(|| bad("name must be a string"))?;
    defined_for_credential(&services, written.scope.clone()).await?;
    let keyring = services.credentials.clone();
    let added = name.clone();
    let entry = blocking(move || {
        keyring
            .add_credential(&added, &written.scope, &written.credential)
            .map_err(|error| credential_failure(error, &added))
    })
    .await?;
    Ok((StatusCode::CREATED, axum::Json(credential::entry(&entry))).into_response())
}

/// Replaces the credential of the path: a rotation. A body that names another credential is
/// refused.
async fn replace_credential(
    State(services): State<Services>,
    Path(name): Path<String>,
    bytes: Bytes,
) -> Answer {
    let written = credential::parse(body(&bytes)?).map_err(bad)?;
    if written.name.as_ref().is_some_and(|named| *named != name) {
        return Err(bad("the body names another credential than the path"));
    }
    defined_for_credential(&services, written.scope.clone()).await?;
    let keyring = services.credentials.clone();
    let replaced = name.clone();
    let entry = blocking(move || {
        keyring
            .replace_credential(&replaced, &written.scope, &written.credential)
            .map_err(|error| credential_failure(error, &replaced))
    })
    .await?;
    Ok(axum::Json(credential::entry(&entry)).into_response())
}

async fn delete_credential(State(services): State<Services>, Path(name): Path<String>) -> Answer {
    let keyring = services.credentials.clone();
    let deleted = name.clone();
    blocking(move || {
        keyring
            .delete_credential(&deleted)
            .map_err(|error| credential_failure(error, &deleted))
    })
    .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// Starts a run over a scope from `{"scope": s, "start": [..]}`: 202 with its status as it begins.
/// A scope not defined, start ranges over the limit, and a start range not within the allowed
/// ranges get 422, the second with their size and the limit, the third with the range.
async fn start_run(State(services): State<Services>, bytes: Bytes) -> Answer {
    let (scope, start) = json::parse_run(&body(&bytes)?).map_err(bad)?;
    let runs = services.runs.clone();
    let status = blocking(move || Ok(runs.start(&scope, start)?)).await?;
    Ok((StatusCode::ACCEPTED, axum::Json(json::run(&status))).into_response())
}

/// The status of a run: its targets done, open, and failed, and the credentials of its scope
/// that did not open.
async fn run_status(State(services): State<Services>, Path(id): Path<String>) -> Answer {
    let runs = services.runs.clone();
    let wanted = id.clone();
    let status = blocking(move || Ok(runs.status(&wanted))).await?;
    let status =
        status.ok_or_else(|| Failure(StatusCode::NOT_FOUND, format!("no run is named {id}")))?;
    Ok(axum::Json(json::run(&status)).into_response())
}

#[cfg(test)]
mod tests {
    use core_app::SealError;

    use super::*;

    /// What a failing port says: the kind of text SQLite gives, naming a table and a token.
    const CAUSE: &str = "no such table: tokens; the stored hash of token admin is not 32 bytes";

    fn store() -> StoreError {
        StoreError(CAUSE.into())
    }

    // Verifies: API-rest-on-axum-with-tokens
    // Each error of a port that ends in 500 goes through the one mapping into the failure
    // response, which holds nothing of the cause (§9).
    #[test]
    fn every_failure_of_a_port_answers_500_with_nothing_of_its_cause() {
        let failures: Vec<Failure> = vec![
            store().into(),
            QueryError::Store(store()).into(),
            DefineError::Store(store()).into(),
            IntakeError::Store(store()).into(),
            TokenError::Random(CAUSE.into()).into(),
            TokenError::Store(store()).into(),
            RunError::Store(store()).into(),
            credential_failure(CredentialError::Seal(SealError::Random), "c"),
            credential_failure(CredentialError::Seal(SealError::Refused), "c"),
            credential_failure(CredentialError::Store(store()), "c"),
        ];
        for Failure(status, message) in failures {
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(message, "the server failed");
        }
    }
}
