use core_model::topology::Topology;
use core_model::{Device, Observation};

/// A domain module: derives results from its input alone, without I/O, a clock, or randomness
/// (ARC-ports-and-adapters §9). It is internal, not a port.
pub trait Deriver: Send + Sync {
    /// The name of the module, which keeps its results apart from other modules'.
    fn name(&self) -> &'static str;

    /// Derives the results of one scope from its observations and its own earlier results there
    /// (ARC-derivers-read-their-earlier-results §4), and from the devices in its input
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
    /// committed none (ARC-derivers-read-their-earlier-results §1).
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
    /// (ARC-topology-derives-after-the-inventory §1).
    pub topology: Topology,
}
