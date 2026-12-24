//! What the tests of `app` open an application with where they run nothing.

use std::net::IpAddr;
use std::sync::Arc;

use app::Parts;
use collector::{Collector, Pace, Rates, Reader};
use core_app::ScanDispatch;
use core_model::{Credential, Observation};

/// A reader that answers nothing and keeps nothing.
struct Silent;

impl Reader for Silent {
    fn adapter(&self) -> &str {
        "silent"
    }

    fn read(&self, _: IpAddr, _: &[Credential], _: &Pace<'_>) -> Vec<Observation> {
        Vec::new()
    }

    fn discard(&self) {}
}

/// The parts of an application whose runs dispatch to a collector that answers nothing, on the
/// clock of the system: what a test passes where it replaces nothing.
pub fn idle() -> Parts {
    let collector: Arc<dyn ScanDispatch> =
        Arc::new(Collector::new("idle", Silent, Rates::default()));
    Parts::new(collector)
}
