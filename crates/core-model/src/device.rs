use crate::Identifier;
use crate::schema::inventory::component::v1::Component;
use crate::schema::inventory::interface::v1::Interface;

/// The identifier of a derived device: its scope and its best identifier, an engine ID first, then
/// a serial number, a chassis ID, and a MAC address; or, known by weak identifiers alone, the first
/// address it was asked at and its object identifier.
///
/// It is not stable. It changes when the best identifier of the device changes:
/// - a device known by an address gains a stronger identifier;
/// - a device without an engine ID gains one, or gains a smaller identifier of its best kind, as a
///   stack does with a unit of a smaller serial number;
/// - a merge or a split, by the rules or by hand, joins or parts the identifiers.
///
/// Two devices with the same best identifier, kept apart by a contradiction or a split, are told
/// apart by `~2`, `~3`, and so on, in the order they were first seen.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub String);

/// A device as the domain modules derive it from observations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    /// Its identifier.
    pub id: DeviceId,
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
