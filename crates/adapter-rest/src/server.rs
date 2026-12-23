//! Where the API listens: over rustls TLS with the provider ring on any address, or without a
//! certificate on a loopback address alone (API-rest-on-axum-with-tokens §3, §4).

use std::fmt;
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum_server::tls_rustls::RustlsConfig;
use rustls::ServerConfig;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

use crate::Services;
use crate::routes;

/// The time a client has to send the head of a request, after the TLS handshake where there is
/// one. axum-server switches hyper's timeout off; without it, a client that never finishes its
/// head holds its connection for ever.
const HEADER_TIMEOUT: Duration = Duration::from_secs(30);

/// A certificate chain and its private key, each a PEM file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tls {
    /// The certificate chain, the server's certificate first.
    pub certificate: PathBuf,
    /// The private key of the server's certificate.
    pub key: PathBuf,
}

/// Where the API listens, and with which certificate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listen {
    /// The address and port.
    pub address: SocketAddr,
    /// The certificate; without one, the address must be a loopback address.
    pub tls: Option<Tls>,
}

impl Listen {
    /// Refuses an address other than loopback without a certificate (§4), before anything opens.
    ///
    /// # Errors
    ///
    /// [`ListenError::NotLoopback`] for such an address.
    pub fn check(&self) -> Result<(), ListenError> {
        if self.tls.is_none() && !self.address.ip().is_loopback() {
            return Err(ListenError::NotLoopback(self.address));
        }
        Ok(())
    }
}

/// Why the API does not listen.
#[derive(Debug)]
pub enum ListenError {
    /// The address is no loopback address, and no certificate is configured: a token would cross
    /// the network in clear text.
    NotLoopback(SocketAddr),
    /// The certificate or its key does not load.
    Tls(String),
    /// The address does not bind.
    Io(io::Error),
}

impl fmt::Display for ListenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLoopback(address) => write!(
                f,
                "{address} is no loopback address and no certificate is configured; \
                 a token would cross the network in clear text"
            ),
            Self::Tls(error) => write!(f, "the certificate does not load: {error}"),
            Self::Io(error) => write!(f, "the address does not bind: {error}"),
        }
    }
}

impl std::error::Error for ListenError {}

/// The API bound to its address, ready to serve.
pub struct Server {
    listener: TcpListener,
    tls: Option<Arc<ServerConfig>>,
    services: Services,
}

#[expect(
    deprecated,
    reason = "rustls 0.23.48 deprecates ring for its lack of post-quantum key exchange, which \
              API-rest-on-axum-with-tokens §3 accepts; a move to aws-lc-rs supersedes the ADR"
)]
fn tls_config(tls: &Tls) -> Result<Arc<ServerConfig>, ListenError> {
    let failed = |path: &Path, error: &dyn fmt::Display| {
        ListenError::Tls(format!("{}: {error}", path.display()))
    };
    let chain = CertificateDer::pem_file_iter(&tls.certificate)
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(|e| failed(&tls.certificate, &e))?;
    let key = PrivateKeyDer::from_pem_file(&tls.key).map_err(|e| failed(&tls.key, &e))?;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| ListenError::Tls(e.to_string()))?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(|e| ListenError::Tls(e.to_string()))?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(config))
}

impl Server {
    /// Binds the API to the address of `listen`. It refuses what [`Listen::check`] refuses.
    ///
    /// # Errors
    ///
    /// Refuses the address, or fails to load the certificate or to bind.
    pub fn bind(listen: &Listen, services: Services) -> Result<Self, ListenError> {
        listen.check()?;
        let tls = listen.tls.as_ref().map(tls_config).transpose()?;
        let listener = TcpListener::bind(listen.address).map_err(ListenError::Io)?;
        listener.set_nonblocking(true).map_err(ListenError::Io)?;
        Ok(Self {
            listener,
            tls,
            services,
        })
    }

    /// The address it listens on, its port resolved where `listen` asked for port 0.
    ///
    /// # Errors
    ///
    /// Fails where the system does not tell.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Serves the API until the runtime stops it. It must run on a tokio runtime.
    ///
    /// # Errors
    ///
    /// Fails where the listener does.
    pub async fn serve(self) -> io::Result<()> {
        let service = routes::router(self.services).into_make_service();
        match self.tls {
            None => {
                limited(axum_server::from_tcp(self.listener)?)
                    .serve(service)
                    .await
            }
            Some(config) => {
                limited(axum_server::tls_rustls::from_tcp_rustls(
                    self.listener,
                    RustlsConfig::from_config(config),
                )?)
                .serve(service)
                .await
            }
        }
    }
}

/// Holds every connection, with a certificate or without, to HTTP/1.1 alone and to the timeout of
/// its head. Without HTTP/1.1 alone, a client escapes that timeout by the preface of HTTP/2.
fn limited<A>(server: axum_server::Server<SocketAddr, A>) -> axum_server::Server<SocketAddr, A> {
    let mut server = server.http1_only();
    server
        .http_builder()
        .http1()
        .header_read_timeout(HEADER_TIMEOUT);
    server
}
