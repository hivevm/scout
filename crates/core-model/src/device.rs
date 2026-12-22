use crate::Identifier;
use crate::schema::inventory::component::v1::Component;
use crate::schema::inventory::interface::v1::Interface;

/// The identifier of a derived device. A device gets it when it is first seen and keeps it
/// (ARC-derivers-read-their-earlier-results): when it gains a stronger identifier, when a stack
/// gains a unit, and when another device is merged into it, whose identifier becomes an alias.
///
/// The inventory derives a new one from the observations that found the device: its scope and its
/// best identifier, an engine ID first, then a serial number, a chassis ID, and a MAC address; or,
/// known by weak identifiers alone, the first address it was asked at and its object identifier.
/// One already handed out is told apart by `~2`, `~3`, and so on.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub String);

/// A device as the domain modules derive it from observations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    /// Its identifier.
    pub id: DeviceId,
    /// The identifiers of the devices merged into it, by which it is found as well.
    pub aliases: Vec<Alias>,
    /// When it was first seen, in milliseconds since the Unix epoch: the earliest of the sightings
    /// it rests on and of the times first seen of the devices whose identifiers it holds. It
    /// outlasts the pruning of the observations it was founded on; 0 where a store of an earlier
    /// version did not keep it.
    pub first_seen_ms: i64,
    /// The scope it was observed in.
    pub scope: String,
    /// What it is recognized by: its strong and medium identifiers, its name, and the addresses it
    /// was asked at and holds.
    pub identifiers: Vec<Identifier>,
    /// The enterprise number of its vendor, from its object identifier; empty if unknown.
    pub vendor: String,
    /// Its model, as its first chassis names it; empty if unknown.
    pub model: String,
    /// What it does, from the layers it serves: `router`, `switch`, or empty if unknown.
    pub device_type: String,
    /// The serial numbers of its chassis, one per unit of a stack.
    pub serial_numbers: Vec<String>,
    /// The firmware its components report.
    pub firmware: Vec<String>,
    /// Its physical parts.
    pub components: Vec<Component>,
    /// Its interfaces, by index.
    pub interfaces: Vec<Interface>,
    /// The addresses it holds now: each address it was asked at that no other device was asked at
    /// later, and the addresses its latest answer lists of its own. A listed address recognizes
    /// no device, so several devices may list it.
    pub addresses: Vec<String>,
    /// Every address it was asked at.
    pub address_history: Vec<AddressSeen>,
    /// The observations it rests on.
    pub evidence: Vec<String>,
    /// How it came to be one device out of several sightings.
    pub merges: Vec<Merge>,
    /// The devices it shares an identifier with but was not merged with.
    pub conflicts: Vec<Conflict>,
}

/// The identifier of a device merged into another, by which the other is found as well. It keeps
/// the evidence it came with, so that a split by hand hands it back to that side.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Alias {
    /// The identifier.
    pub id: DeviceId,
    /// When the device merged was first seen, in milliseconds since the Unix epoch.
    pub first_seen_ms: i64,
    /// The observations of the side it came with, as the merged device holds them now.
    pub evidence: Vec<String>,
}

/// An address a device was seen at, and when.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddressSeen {
    /// The address.
    pub address: String,
    /// When it was first seen there, in milliseconds since the Unix epoch.
    pub first_seen_ms: i64,
    /// When it was last seen there.
    pub last_seen_ms: i64,
}

/// One merge: what the device held before, what joined it, and the identifier that decided it.
///
/// A split by hand of `held` against `joined` undoes it. It keeps apart what holds every identifier
/// of `held` and what holds every identifier of `joined`; what holds both counts for the side of
/// the stronger identifiers, then of more identifiers. Each side names what does not move with an
/// address: the strong and medium identifiers its side held at the merge. A side without any names
/// the addresses it held then, and so do both sides where they would be the same, such as one
/// serial number at two addresses; such an undo lasts while each device stays at its address. Each
/// side is thus contained in what its device held at the merge.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Merge {
    /// The identifier both sides shared; empty for a merge by hand.
    pub by: Option<Identifier>,
    /// What the device held before that does not move, or the addresses it held; for a merge by
    /// hand, the first side of the correction.
    pub held: Vec<Identifier>,
    /// What the joining side held that does not move, or the addresses it held; for a merge by
    /// hand, the second side of the correction, so that a split of the same two sides replaces it.
    pub joined: Vec<Identifier>,
    /// The observations the merge rests on.
    pub evidence: Vec<String>,
    /// Whether a correction by hand set it.
    pub by_hand: bool,
}

/// Two devices that share an identifier but that another strong identifier keeps apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conflict {
    /// The identifier they share.
    pub identifier: Identifier,
    /// The other device.
    pub other: DeviceId,
    /// The observations on both sides.
    pub evidence: Vec<String>,
}
