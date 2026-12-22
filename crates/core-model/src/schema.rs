//! The types generated from the Protobuf files under `schema/`, one module per package.

#![allow(clippy::all, clippy::pedantic, missing_docs)]

/// The envelope of every observation.
pub mod envelope {
    /// Version 1 of the envelope.
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/scout.envelope.v1.rs"));
    }
}

/// The payloads of the observation kinds of discovery.
pub mod discovery {
    /// `discovery.reachable`: an address answered.
    pub mod reachable {
        /// Version 1.
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/scout.discovery.reachable.v1.rs"));
        }
    }
}
