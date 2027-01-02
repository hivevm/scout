//! The SNMP adapter: the reader of the collector that queries a device by SNMP v2c or v3 and
//! observes its system, components, interfaces, addresses, the neighbours it reports by LLDP
//! and CDP, and the entries of its forwarding and resolution tables.
//!
//! It queries through `proto-snmp` of IMEdge (API-proto-snmp-on-the-release), and only reads: Get
//! and GetBulk, never Set. Its public items name no type of `proto-snmp` or async-snmp.

mod aggregates;
mod bridge;
mod bridge_ports;
mod forwarding;
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub mod fuzzing;
mod mib;
mod neighbours;
mod read;
mod resolution;
mod session;
#[cfg(feature = "simulator")]
pub mod simulator;
mod spanning_tree;
mod vendors;
mod vlans;

use std::io;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use collector::{Pace, Reader};
use core_model::{Credential, Observation};

/// The steps a failure of the reader names, for `simulator record`, which refuses a failure of a
/// step it does not know.
#[cfg(feature = "simulator")]
pub const STEPS: &[&str] = &[
    core_model::kinds::step::CLIENT,
    read::STEP_SYSTEM,
    read::STEP_COMPONENTS,
    read::STEP_INTERFACES,
    read::STEP_ADDRESSES,
    neighbours::LLDP,
    neighbours::CDP,
    forwarding::STEP,
    resolution::STEP,
    vlans::STEP,
    bridge_ports::STEP,
    aggregates::STEP,
    spanning_tree::STEP,
];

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
///
/// Its `proto-snmp` client keeps a client per target and credential, and the keys it derived,
/// until the reader discards it (SEC-credentials-sealed-in-sqlite §13). The next query then opens
/// a new client, which derives its keys again. A query in flight ends on the client it began with.
pub struct Snmp {
    settings: Settings,
    open: Mutex<Option<Arc<Open>>>,
}

/// An open `proto-snmp` client and the engines it has met. It stops the client when the last
/// query that holds it ends.
struct Open {
    client: proto_snmp::Client,
    engines: session::Engines,
}

impl Open {
    /// Binds the sockets of a new client and starts the next DES boots epoch in the state
    /// directory.
    fn new(settings: &Settings) -> io::Result<Self> {
        let mut client = proto_snmp::Settings::new(settings.state_dir.clone());
        client.timeout = settings.timeout;
        // Each retry is sent by the adapter itself, so that it waits for the pace.
        client.retries = 0;
        Ok(Self {
            client: proto_snmp::Client::open(client)?,
            engines: session::Engines::default(),
        })
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.client.stop();
    }
}

impl Snmp {
    /// Opens the client: binds its sockets and starts the next DES boots epoch in the state
    /// directory.
    ///
    /// # Errors
    ///
    /// Fails when a socket cannot be bound or the state directory cannot be written.
    pub fn open(settings: Settings) -> io::Result<Self> {
        let open = Open::new(&settings)?;
        Ok(Self {
            settings,
            open: Mutex::new(Some(Arc::new(open))),
        })
    }

    /// The open client, or a new one where it was discarded.
    fn client(&self) -> io::Result<Arc<Open>> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = &*open {
            return Ok(open.clone());
        }
        let opened = Arc::new(Open::new(&self.settings)?);
        *open = Some(opened.clone());
        Ok(opened)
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
        match self.client() {
            Ok(open) => read::read(
                &open.client,
                &self.settings,
                &open.engines,
                target,
                credentials,
                pace,
            ),
            Err(error) => read::unopened(target, &error),
        }
    }

    /// Drops the client with its caches of clients and keys, and the engines it met.
    fn discard(&self) {
        discard(&self.open);
    }
}

/// Takes what the slot holds under its lock, and drops it after the lock is released, so that the
/// stop of a client and of its runtime blocks no query that opens the next one.
fn discard<T>(slot: &Mutex<Option<T>>) {
    let discarded = slot.lock().unwrap_or_else(PoisonError::into_inner).take();
    drop(discarded);
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    static SLOT: Mutex<Option<Probe>> = Mutex::new(None);
    static UNLOCKED: AtomicBool = AtomicBool::new(false);

    /// On drop, it records whether the slot it was taken from is unlocked.
    struct Probe;

    impl Drop for Probe {
        fn drop(&mut self) {
            UNLOCKED.store(SLOT.try_lock().is_ok(), Ordering::SeqCst);
        }
    }

    // Verifies: SEC-credentials-sealed-in-sqlite
    #[test]
    fn a_discarded_client_is_dropped_after_the_lock_is_released() {
        *SLOT.lock().unwrap() = Some(Probe);
        discard(&SLOT);
        assert!(SLOT.lock().unwrap().is_none());
        assert!(UNLOCKED.load(Ordering::SeqCst), "dropped under the lock");
    }
}
