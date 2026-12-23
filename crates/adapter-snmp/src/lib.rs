//! The SNMP adapter: the reader of the collector that queries a device by SNMP v2c or v3 and
//! observes its system, components, interfaces, addresses, and the neighbours it reports by LLDP
//! and CDP.
//!
//! It queries through `proto-snmp` of IMEdge (API-snmp-through-proto-snmp), and only reads: Get
//! and GetBulk, never Set. Its public items name no type of `proto-snmp` or async-snmp.

#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub mod fuzzing;
mod mib;
mod neighbours;
mod read;
mod session;

use std::io;
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::Duration;

use collector::{Pace, Reader};
use core_model::{Credential, Observation};

/// How the adapter queries.
#[derive(Clone, Debug)]
pub struct Settings {
    /// The UDP port the agents answer on.
    pub port: u16,
    /// How long one request waits for its answer.
    pub timeout: Duration,
    /// How often an unanswered request is sent again; each send waits for the pace.
    pub retries: u32,
    /// How many rows of a column one GetBulk request asks for.
    pub repetitions: u32,
    /// Where the boots epoch of DES and 3DES is kept, a directory only the service writes.
    pub state_dir: PathBuf,
}

impl Settings {
    /// The defaults, with the caller's state directory: port 161, a timeout of 5 seconds, one
    /// retry, and 20 rows per request.
    #[must_use]
    pub fn new(state_dir: PathBuf) -> Self {
        Self {
            port: 161,
            timeout: Duration::from_secs(5),
            retries: 1,
            repetitions: 20,
            state_dir,
        }
    }
}

/// The SNMP reader of a collector.
pub struct Snmp {
    client: proto_snmp::Client,
    settings: Settings,
    engines: session::Engines,
}

impl Snmp {
    /// Opens the client: binds its sockets and starts the next DES boots epoch in the state
    /// directory.
    ///
    /// # Errors
    ///
    /// Fails when a socket cannot be bound or the state directory cannot be written.
    pub fn open(settings: Settings) -> io::Result<Self> {
        let mut client = proto_snmp::Settings::new(settings.state_dir.clone());
        client.timeout = settings.timeout;
        // Each retry is sent by the adapter itself, so that it waits for the pace.
        client.retries = 0;
        Ok(Self {
            client: proto_snmp::Client::open(client)?,
            settings,
            engines: session::Engines::default(),
        })
    }
}

impl Drop for Snmp {
    fn drop(&mut self) {
        self.client.stop();
    }
}

impl Reader for Snmp {
    fn adapter(&self) -> &str {
        "snmp"
    }

    fn read(
        &self,
        target: IpAddr,
        credentials: &[Credential],
        pace: &Pace<'_>,
    ) -> Vec<Observation> {
        read::read(
            &self.client,
            &self.settings,
            &self.engines,
            target,
            credentials,
            pace,
        )
    }
}
