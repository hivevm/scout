//! The configuration file of the server, and the start that serves the API from it with the
//! collector of SNMP wired in.
//!
//! The file holds one setting per line, `name = value`; a blank line and a line that begins with
//! `#` are skipped:
//!
//! ```text
//! database = /var/lib/scout/scout.db
//! key = /etc/scout/scout.key
//! listen = 127.0.0.1:8443
//! # certificate = /etc/scout/server.pem
//! # certificate_key = /etc/scout/server.key
//! state = /var/lib/scout/snmp
//! # snmp_port = 161
//! # snmp_timeout_ms = 5000
//! # snmp_retries = 1
//! # rate_per_collector = 200
//! # rate_per_target = 10
//! # retention_days = 90
//! # move_retention_days = 90
//! ```
//!
//! `retention_days` is how long a change is kept, and a latest location after its device left
//! it; `move_retention_days` is how long a move is kept (ARC-moves-kept-by-the-topology §2, §7).
//! Each lies from 1 to the most days whose seconds fit in 64 bits.
//!
//! `database`, `key`, `listen`, and `state` must be set. Without a certificate, `listen` must be a
//! loopback address (API-rest-on-axum-with-tokens §4).

use std::fmt;
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::time::Duration;

use adapter_rest::{Listen, ListenError, Tls};
use collector::Rates;

use crate::{App, Config, OpenError, Parts};

/// What the server is started with.
#[derive(Debug, Clone)]
pub struct ServeConfig {
    /// The database, the key file, the retention, and the move retention.
    pub app: Config,
    /// Where the API listens, and with which certificate.
    pub listen: Listen,
    /// How the collector queries by SNMP.
    pub snmp: adapter_snmp::Settings,
    /// The rates of the collector.
    pub rates: Rates,
}

/// Why the server did not start. Each says why, and none names a secret.
#[derive(Debug)]
pub enum ServeError {
    /// The configuration file does not read or holds a wrong setting.
    Config(String),
    /// The application did not open.
    Open(OpenError),
    /// The collector's client did not open.
    Collector(std::io::Error),
    /// The API does not listen where the configuration says.
    Listen(ListenError),
    /// The runtime did not start or the server stopped.
    Io(std::io::Error),
}

impl fmt::Display for ServeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => write!(f, "the configuration: {error}"),
            Self::Open(error) => error.fmt(f),
            Self::Collector(error) => write!(f, "the collector did not open: {error}"),
            Self::Listen(error) => write!(f, "the API does not listen: {error}"),
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ServeError {}

impl ServeConfig {
    /// The configuration of the file's text.
    ///
    /// # Errors
    ///
    /// Names the line or the setting that is wrong, missing, set twice, or zero where zero cannot
    /// be used.
    pub fn parse(text: &str) -> Result<Self, ServeError> {
        let mut settings = std::collections::BTreeMap::new();
        for (number, line) in (1..).zip(text.lines()) {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (name, value) = line
                .split_once('=')
                .ok_or_else(|| config(format!("line {number} is no `name = value`")))?;
            let name = name.trim();
            if !KNOWN.contains(&name) {
                return Err(config(format!("line {number} names no setting: {name}")));
            }
            if settings
                .insert(name.to_owned(), value.trim().to_owned())
                .is_some()
            {
                return Err(config(format!("line {number}: {name} is set twice")));
            }
        }
        let get = |name: &str| settings.get(name).cloned();
        let required = |name: &str| get(name).ok_or_else(|| config(format!("{name} is not set")));
        let number = |name: &str| -> Result<Option<u64>, ServeError> {
            get(name)
                .map(|v| {
                    v.parse()
                        .map_err(|_| config(format!("{name} must be a whole number")))
                })
                .transpose()
        };
        let nonzero = |name: &str| -> Result<Option<u64>, ServeError> {
            match number(name)? {
                Some(0) => Err(config(format!("{name} must not be zero"))),
                n => Ok(n),
            }
        };
        let rate = |name: &str| -> Result<Option<NonZeroU32>, ServeError> {
            number(name)?
                .map(|n| {
                    u32::try_from(n)
                        .ok()
                        .and_then(NonZeroU32::new)
                        .ok_or_else(|| config(format!("{name} must lie from 1 to {}", u32::MAX)))
                })
                .transpose()
        };
        // Days that are not zero and whose seconds fit, or a refusal that names the bounds.
        let days = |name: &str, days: u64| {
            Some(days)
                .filter(|days| *days > 0)
                .and_then(|days| days.checked_mul(DAY_SECS))
                .map(Duration::from_secs)
                .ok_or_else(|| config(format!("{name} must lie from 1 to {}", u64::MAX / DAY_SECS)))
        };
        let mut app = Config::new(required("database")?.into(), required("key")?.into());
        if let Some(n) = nonzero("retention_days")? {
            app.retention = days("retention_days", n)?;
        }
        if let Some(n) = number("move_retention_days")? {
            app.move_retention = days("move_retention_days", n)?;
        }
        let address: SocketAddr = required("listen")?
            .parse()
            .map_err(|_| config("listen must be an address and a port".into()))?;
        let tls = match (get("certificate"), get("certificate_key")) {
            (Some(certificate), Some(key)) => Some(Tls {
                certificate: certificate.into(),
                key: key.into(),
            }),
            (None, None) => None,
            _ => {
                return Err(config(
                    "certificate and certificate_key must be set together".into(),
                ));
            }
        };
        let mut snmp = adapter_snmp::Settings::new(PathBuf::from(required("state")?));
        if let Some(port) = nonzero("snmp_port")? {
            snmp.port =
                u16::try_from(port).map_err(|_| config("snmp_port must be a port".into()))?;
        }
        if let Some(ms) = nonzero("snmp_timeout_ms")? {
            snmp.timeout = Duration::from_millis(ms);
        }
        if let Some(retries) = number("snmp_retries")? {
            snmp.retries = u32::try_from(retries)
                .map_err(|_| config("snmp_retries must be a whole number".into()))?;
        }
        Ok(Self {
            app,
            listen: Listen { address, tls },
            snmp,
            rates: Rates {
                per_collector: rate("rate_per_collector")?,
                per_target: rate("rate_per_target")?,
            },
        })
    }
}

const DAY_SECS: u64 = 86_400;

/// The settings a configuration file may name.
const KNOWN: [&str; 13] = [
    "database",
    "key",
    "listen",
    "certificate",
    "certificate_key",
    "state",
    "snmp_port",
    "snmp_timeout_ms",
    "snmp_retries",
    "rate_per_collector",
    "rate_per_target",
    "retention_days",
    "move_retention_days",
];

fn config(message: String) -> ServeError {
    ServeError::Config(message)
}

/// Opens the application with the collector of SNMP, binds the API, tells `ready` where it
/// listens, and serves until the server stops. It refuses an address other than loopback without
/// a certificate, and says why, before the collector or the database opens
/// (API-rest-on-axum-with-tokens §4).
///
/// # Errors
///
/// As [`ServeError`].
pub fn serve(config: &ServeConfig, ready: impl FnOnce(SocketAddr)) -> Result<(), ServeError> {
    config.listen.check().map_err(ServeError::Listen)?;
    let collector = crate::snmp_collector("scout", config.snmp.clone(), config.rates)
        .map_err(ServeError::Collector)?;
    let app = App::open(&config.app, Parts::new(collector)).map_err(ServeError::Open)?;
    let server = app.server(&config.listen).map_err(ServeError::Listen)?;
    ready(server.local_addr().map_err(ServeError::Io)?);
    let runtime = tokio::runtime::Runtime::new().map_err(ServeError::Io)?;
    runtime.block_on(server.serve()).map_err(ServeError::Io)
}
