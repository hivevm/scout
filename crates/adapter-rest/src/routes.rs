//! The routes of the API, each behind the role it needs (API-rest-on-axum-with-tokens §7, §8).
//!
//! | Route                               | Role       |
//! |-------------------------------------|------------|
//! | `GET /api/v1/devices`               | read       |
//! | `GET /api/v1/links`                 | read       |
//! | `GET /api/v1/scopes`                | read       |
//! | `PUT /api/v1/scopes/{name}`         | operate    |
//! | `POST /api/v1/corrections`          | operate    |
//! | `GET /api/v1/tokens`                | administer |
//! | `POST /api/v1/tokens`               | administer |
//! | `POST /api/v1/tokens/{name}/revoke` | administer |
//! | `DELETE /api/v1/tokens/{name}`      | administer |

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use core_app::{
    DefineError, DeviceFilter, IntakeError, LinkFilter, Page, Paged, QueryError, Role, StoreError,
    Token,
};
use core_model::topology::EndDevice;
use core_model::{Batch, DeviceId};
use serde_json::{Value, json};

use crate::secret::{TokenError, create_token, hash};
use crate::{Services, correction, json};

/// The largest page a list returns.
const MAX_LIMIT: usize = 1000;

pub(crate) fn router(services: Services) -> Router {
    Router::new()
        .route("/api/v1/devices", get(devices))
        .route("/api/v1/links", get(links))
        .route("/api/v1/scopes", get(scopes))
        .route("/api/v1/scopes/{name}", put(define_scope))
        .route("/api/v1/corrections", post(correct))
        .route("/api/v1/tokens", get(tokens).post(create))
        .route("/api/v1/tokens/{name}/revoke", post(revoke))
        .route("/api/v1/tokens/{name}", axum::routing::delete(delete))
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

/// Runs a call of a port off the runtime's worker threads (§2, ARC-synchronous-core §4).
async fn blocking<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|_| failed())?
}

/// The token of the request, if it is known, not revoked, and its role allows `needed` (§8).
/// Neither the header nor the secret goes into a message.
async fn authorize(
    services: &Services,
    headers: &HeaderMap,
    needed: Role,
) -> Result<Token, Failure> {
    let unauthorized = || {
        Failure(
            StatusCode::UNAUTHORIZED,
            "a valid bearer token is required".into(),
        )
    };
    let secret = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or_else(unauthorized)?;
    let hash = hash(secret.trim());
    let tokens = services.tokens.clone();
    let token = blocking(move || Ok(tokens.token(&hash)?))
        .await?
        .filter(|token| !token.revoked)
        .ok_or_else(unauthorized)?;
    if token.role < needed {
        return Err(Failure(
            StatusCode::FORBIDDEN,
            format!(
                "the role {} does not allow this; it needs {needed}",
                token.role
            ),
        ));
    }
    Ok(token)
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
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Answer {
    authorize(&services, &headers, Role::Read).await?;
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
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Answer {
    authorize(&services, &headers, Role::Read).await?;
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

async fn scopes(State(services): State<Services>, headers: HeaderMap) -> Answer {
    authorize(&services, &headers, Role::Read).await?;
    let inquiry = services.inquiry.clone();
    let scopes = blocking(move || Ok(inquiry.scopes()?)).await?;
    let items: Vec<_> = scopes.iter().map(json::scope).collect();
    Ok(axum::Json(json!({ "items": items })).into_response())
}

async fn define_scope(
    State(services): State<Services>,
    headers: HeaderMap,
    Path(name): Path<String>,
    bytes: Bytes,
) -> Answer {
    authorize(&services, &headers, Role::Operate).await?;
    let scope = json::parse_scope(&name, &body(&bytes)?).map_err(bad)?;
    let definition = services.scopes.clone();
    let defined = scope.clone();
    blocking(move || {
        definition
            .define_scope(&defined)
            .map_err(|error| match error {
                DefineError::NoName => bad(error.to_string()),
                DefineError::TooLarge { size, limit } => Failure(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    format!("the scope holds {size} addresses, more than the limit of {limit}"),
                ),
                DefineError::Store(error) => error.into(),
            })
    })
    .await?;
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

async fn correct(State(services): State<Services>, headers: HeaderMap, bytes: Bytes) -> Answer {
    authorize(&services, &headers, Role::Operate).await?;
    let parsed = json::parse_correction(&body(&bytes)?).map_err(bad)?;
    let observation = correction::observation(parsed, observation_id()?, now_ms());
    let id = observation.id.clone();
    let intake = services.intake.clone();
    let batch = Batch {
        observations: vec![observation],
    };
    let receipt = blocking(move || {
        intake.submit(batch).map_err(|error| match error {
            IntakeError::Invalid { .. } => bad(error.to_string()),
            IntakeError::Store(error) => error.into(),
        })
    })
    .await?;
    let stored = receipt.stored.contains(&id);
    Ok((
        StatusCode::CREATED,
        axum::Json(json!({ "observation": id, "stored": stored })),
    )
        .into_response())
}

async fn tokens(State(services): State<Services>, headers: HeaderMap) -> Answer {
    authorize(&services, &headers, Role::Administer).await?;
    let store = services.tokens.clone();
    let tokens = blocking(move || Ok(store.tokens()?)).await?;
    let items: Vec<_> = tokens.iter().map(json::token).collect();
    Ok(axum::Json(json!({ "items": items })).into_response())
}

/// Creates a token from `{"name": n, "role": r}`. The response is the one that shows its secret,
/// once (§9).
async fn create(State(services): State<Services>, headers: HeaderMap, bytes: Bytes) -> Answer {
    authorize(&services, &headers, Role::Administer).await?;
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
    let secret = blocking(move || {
        create_token(&*store, &created, role).map_err(|error| match error {
            TokenError::InvalidName => bad(error.to_string()),
            TokenError::Taken => Failure(StatusCode::CONFLICT, error.to_string()),
            TokenError::Random(_) => failed(),
            TokenError::Store(error) => error.into(),
        })
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        axum::Json(json!({ "name": name, "role": role.name(), "secret": secret.expose() })),
    )
        .into_response())
}

fn not_found(name: &str) -> Failure {
    Failure(StatusCode::NOT_FOUND, format!("no token is named {name}"))
}

async fn revoke(
    State(services): State<Services>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Answer {
    authorize(&services, &headers, Role::Administer).await?;
    let store = services.tokens.clone();
    let revoked = name.clone();
    if blocking(move || Ok(store.revoke_token(&revoked)?)).await? {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(not_found(&name))
    }
}

async fn delete(
    State(services): State<Services>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Answer {
    authorize(&services, &headers, Role::Administer).await?;
    let store = services.tokens.clone();
    let deleted = name.clone();
    if blocking(move || Ok(store.delete_token(&deleted)?)).await? {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(not_found(&name))
    }
}
