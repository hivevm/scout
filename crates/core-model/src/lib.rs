//! The model the core shares: the envelope of an observation, the kinds the core knows, the
//! devices derived from observations and the lookups of one among them by its identifiers and by
//! a MAC address it holds as its own, the names that keep their rule, the scopes discovery is
//! bound to, the jobs of a run, the credentials the scan dispatch takes beside a job, the topology
//! derived from the neighbours devices report, the lists in force of the observations, and the
//! enterprise number of an object identifier.
//!
//! The envelope and the payloads are generated from `schema/` (ARC-protobuf-schemas). A payload
//! stays the bytes its source sent; only a domain module decodes it, to derive.

pub mod bridge;
pub mod kinds;
pub mod lists;
pub mod object_id;
pub mod schema;
pub mod topology;

mod credential;
mod device;
mod name;
mod scope;

pub use credential::{Auth, Cipher, Credential, Digest, Privacy, Secret, Security};
pub use device::{
    AddressSeen, Aggregate, Alias, Conflict, Device, DeviceId, Lookup, MacLookup, Merge, Resolved,
};
pub use name::{InvalidName, Name};
pub use schema::envelope::v1::{Batch, Identifier, Kind, Observation, Source};
pub use schema::job::v1::Job;
pub use scope::{AddressRange, Scope};

impl Kind {
    /// The kind of the given name and version.
    #[must_use]
    pub fn of(name: &str, version: u32) -> Self {
        Self {
            name: name.to_owned(),
            version,
        }
    }
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.name, self.version)
    }
}

impl Identifier {
    /// An identifier of the given kind and value.
    #[must_use]
    pub fn of(kind: &str, value: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            value: value.to_owned(),
        }
    }
}
