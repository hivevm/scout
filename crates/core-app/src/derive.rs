use core_model::topology::{Location, Topology};
use core_model::{Device, Observation};

/// A domain module: derives results from its input alone, without I/O, a clock, or randomness
/// (ARC-ports-and-adapters §9). It is internal, not a port.
pub trait Deriver: Send + Sync {
    /// The name of the module, which keeps its results apart from other modules'.
    fn name(&self) -> &'static str;

    /// Derives the results of one scope from its observations and its own earlier results there
    /// (API-subject-data-ends-after-absence §13), and from the devices in its input
    /// (ARC-topology-derives-after-the-inventory §2). The same input derives the same results (§5).
    fn derive(&self, input: &DeriveInput) -> Derived;
}

/// What a domain module derives from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeriveInput {
    /// The scope the observations belong to.
    pub scope: String,
    /// The stored observations of that scope.
    pub observations: Vec<Observation>,
    /// The results the same module last committed for the same derive scope, empty where it
    /// committed none (API-subject-data-ends-after-absence §10).
    pub earlier: Derived,
    /// The devices every module before this one derived for the same scope in the same unit of
    /// work, in the order of the modules (ARC-topology-derives-after-the-inventory §2).
    pub devices: Vec<Device>,
}

/// The results of one domain module for one scope, replaced as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeriveScope {
    /// The module that derived them.
    pub module: String,
    /// The scope they were derived for.
    pub scope: String,
}

/// What a domain module derived.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Derived {
    /// The devices.
    pub devices: Vec<Device>,
    /// The topology: links, placeholders, ports, and loop hints
    /// (ARC-topology-derives-after-the-inventory §1), and the latest locations and the moves of
    /// the endpoints (ARC-moves-kept-by-the-topology).
    pub topology: Topology,
}

/// Stamps the latest locations a derivation stores (ARC-moves-kept-by-the-topology §2), for each
/// adapter of the repository alike:
///
/// - a location left keeps the stamp of the latest location of the same device in `before`, the
///   results it replaces, where that was left with a stamp; else it takes `now_ms`;
/// - a location placed has no stamp.
///
/// It reads no stamp from `locations`.
pub fn stamp(locations: &mut [Location], before: &[Location], now_ms: i64) {
    for location in locations {
        location.left_ms = if location.placed {
            None
        } else {
            before
                .iter()
                .filter(|b| b.device == location.device && !b.placed)
                .find_map(|b| b.left_ms)
                .or(Some(now_ms))
        };
    }
}
