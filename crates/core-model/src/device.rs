use crate::Identifier;

/// The identifier of a derived device, stable for the same identifiers in the same scope.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub String);

/// A device as the domain modules derive it from observations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Its identifier.
    pub id: DeviceId,
    /// The scope it was observed in.
    pub scope: String,
    /// What it is recognized by.
    pub identifiers: Vec<Identifier>,
}
