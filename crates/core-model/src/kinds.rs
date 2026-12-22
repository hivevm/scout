//! The observation kinds the core knows by name. A kind not listed here is stored unchanged and
//! derives nothing.

/// An address answered.
pub const REACHABLE: (&str, u32) = ("discovery.reachable", 1);

/// The kinds of identifier the core names.
pub mod identifier {
    /// An address in its textual form, a weak identifier.
    pub const ADDRESS: &str = "address";
}
