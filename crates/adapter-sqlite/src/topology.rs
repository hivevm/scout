//! The topology of a derive scope in the tables of schema version 4: each link, placeholder, port,
//! and loop hint one row by its position, encoded as one body, and each end of a link as a column
//! (ARC-topology-derives-after-the-inventory §5). The latest locations and the moves stand in the
//! tables of schema version 9, each one row by its position with its device as a column
//! (ARC-moves-kept-by-the-topology §8).

use core_app::{
    DeriveScope, LinkFilter, LocationFilter, Page, Paged, ScopedLink, ScopedLocation, ScopedMove,
    StoreError, stamp,
};
use core_model::topology::{
    End, EndDevice, Link, Location, Loop, Move, Place, Placeholder, Port, PortHint, PortRef, State,
    Topology,
};
use core_model::{DeviceId, Identifier};
use prost::Message;
use rusqlite::types::Value;
use rusqlite::{Connection, Transaction, params};

use crate::failed;
use crate::listing::{self, Listing};

/// The tables of the topology.
const TABLES: [&str; 6] = [
    "topology_links",
    "topology_placeholders",
    "topology_ports",
    "topology_loops",
    "locations",
    "moves",
];

/// The column of an end: `d:` and a device's identifier, or `p:` and a placeholder's.
fn end_column(device: &EndDevice) -> String {
    match device {
        EndDevice::Known(id) => format!("d:{}", id.0),
        EndDevice::Placeholder(id) => format!("p:{id}"),
    }
}

fn position(index: usize) -> Result<i64, StoreError> {
    i64::try_from(index).map_err(failed)
}

/// Replaces the topology of one derive scope, and stamps its latest locations at `now_ms` by
/// [`stamp`], against those it replaces.
pub(crate) fn replace(
    tx: &Transaction<'_>,
    target: &DeriveScope,
    topology: &Topology,
    now_ms: i64,
) -> Result<(), StoreError> {
    let mut locations = topology.locations.clone();
    stamp(&mut locations, &read_locations(tx, target)?, now_ms);
    for table in TABLES {
        tx.prepare_cached(&format!(
            "DELETE FROM {table} WHERE module = ?1 AND derive_scope = ?2"
        ))
        .and_then(|mut delete| delete.execute(params![target.module, target.scope]))
        .map_err(failed)?;
    }
    let mut insert_link = tx
        .prepare_cached(
            "INSERT INTO topology_links
                 (module, derive_scope, position, first_end, second_end, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(failed)?;
    for (index, link) in topology.links.iter().enumerate() {
        insert_link
            .execute(params![
                target.module,
                target.scope,
                position(index)?,
                end_column(&link.ends[0].device),
                end_column(&link.ends[1].device),
                StoredLink::from(link.clone()).encode_to_vec()
            ])
            .map_err(failed)?;
    }
    let bodies: [(&str, Vec<Vec<u8>>); 3] = [
        (
            "topology_placeholders",
            topology
                .placeholders
                .iter()
                .map(|p| StoredPlaceholder::from(p.clone()).encode_to_vec())
                .collect(),
        ),
        (
            "topology_ports",
            topology
                .ports
                .iter()
                .map(|p| StoredPort::from(p.clone()).encode_to_vec())
                .collect(),
        ),
        (
            "topology_loops",
            topology
                .loops
                .iter()
                .map(|l| StoredLoop::from(l.clone()).encode_to_vec())
                .collect(),
        ),
    ];
    for (table, rows) in bodies {
        let mut insert = tx
            .prepare_cached(&format!(
                "INSERT INTO {table} (module, derive_scope, position, body)
                 VALUES (?1, ?2, ?3, ?4)"
            ))
            .map_err(failed)?;
        for (index, body) in rows.iter().enumerate() {
            insert
                .execute(params![target.module, target.scope, position(index)?, body])
                .map_err(failed)?;
        }
    }
    insert_locations_and_moves(tx, target, &locations, &topology.moves)
}

/// Inserts the latest locations, each with its stamp, and the moves of one derive scope.
fn insert_locations_and_moves(
    tx: &Transaction<'_>,
    target: &DeriveScope,
    locations: &[Location],
    moves: &[Move],
) -> Result<(), StoreError> {
    let mut insert_location = tx
        .prepare_cached(
            "INSERT INTO locations (module, derive_scope, position, device, left_ms, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(failed)?;
    for (index, location) in locations.iter().enumerate() {
        insert_location
            .execute(params![
                target.module,
                target.scope,
                position(index)?,
                location.device.0,
                location.left_ms,
                StoredLocation::from(location.clone()).encode_to_vec()
            ])
            .map_err(failed)?;
    }
    let mut insert_move = tx
        .prepare_cached(
            "INSERT INTO moves (module, derive_scope, position, device, at_ms, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(failed)?;
    for (index, moved) in moves.iter().enumerate() {
        insert_move
            .execute(params![
                target.module,
                target.scope,
                position(index)?,
                moved.device.0,
                moved.at_ms,
                StoredMove::from(moved.clone()).encode_to_vec()
            ])
            .map_err(failed)?;
    }
    Ok(())
}

/// The latest locations of one derive scope as they were last committed, in their position.
fn read_locations(
    connection: &Connection,
    target: &DeriveScope,
) -> Result<Vec<Location>, StoreError> {
    let mut statement = connection
        .prepare_cached(
            "SELECT left_ms, body FROM locations
             WHERE module = ?1 AND derive_scope = ?2 ORDER BY position",
        )
        .map_err(failed)?;
    statement
        .query_map(params![target.module, target.scope], location_row)
        .map_err(failed)?
        .map(|row| row.map_err(failed)?.into_location())
        .collect()
}

/// A row of `locations`: its stamp and its body.
fn location_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<LocationRow> {
    Ok(LocationRow {
        left_ms: row.get(0)?,
        body: row.get(1)?,
    })
}

/// A row of `locations`, before its body is read.
struct LocationRow {
    left_ms: Option<i64>,
    body: Vec<u8>,
}

impl LocationRow {
    fn into_location(self) -> Result<Location, StoreError> {
        let stored = StoredLocation::decode(self.body.as_slice()).map_err(failed)?;
        stored.into_location(self.left_ms)
    }
}

/// The bodies of one table of a derive scope, in their position.
fn bodies(
    connection: &Connection,
    table: &str,
    target: &DeriveScope,
) -> Result<Vec<Vec<u8>>, StoreError> {
    let mut statement = connection
        .prepare_cached(&format!(
            "SELECT body FROM {table} WHERE module = ?1 AND derive_scope = ?2 ORDER BY position"
        ))
        .map_err(failed)?;
    statement
        .query_map(params![target.module, target.scope], |row| row.get(0))
        .map_err(failed)?
        .collect::<rusqlite::Result<_>>()
        .map_err(failed)
}

fn decode<M: Message + Default, T>(
    bodies: Vec<Vec<u8>>,
    into: impl Fn(M) -> Result<T, StoreError>,
) -> Result<Vec<T>, StoreError> {
    bodies
        .into_iter()
        .map(|body| into(M::decode(body.as_slice()).map_err(failed)?))
        .collect()
}

/// The topology of one derive scope as it was last committed.
pub(crate) fn read(connection: &Connection, target: &DeriveScope) -> Result<Topology, StoreError> {
    Ok(Topology {
        links: decode(
            bodies(connection, "topology_links", target)?,
            StoredLink::into_link,
        )?,
        placeholders: decode(
            bodies(connection, "topology_placeholders", target)?,
            |p: StoredPlaceholder| Ok(p.into_placeholder()),
        )?,
        ports: decode(
            bodies(connection, "topology_ports", target)?,
            StoredPort::into_port,
        )?,
        loops: decode(
            bodies(connection, "topology_loops", target)?,
            StoredLoop::into_loop,
        )?,
        locations: read_locations(connection, target)?,
        moves: decode(bodies(connection, "moves", target)?, StoredMove::into_move)?,
    })
}

/// The condition of the links a filter matches, and its parameters: of the scope, and with the end
/// at either end, each where set. SQLite reads `topology_links_by_scope` for a scope and both end
/// indexes for an end (ARC-topology-derives-after-the-inventory §5).
fn link_matches(filter: &LinkFilter) -> (String, Vec<Value>) {
    let end = filter.end.as_ref().map(end_column);
    listing::matches(&[
        (filter.scope.as_deref(), "derive_scope = ?n"),
        (end.as_deref(), "(first_end = ?n OR second_end = ?n)"),
    ])
}

/// The two statements of [`links`] and their parameters, as [`listing::paged`] gives them.
fn statements(filter: &LinkFilter, page: Page) -> Listing {
    listing::paged(
        "topology_links",
        "derive_scope, body",
        "derive_scope, module, position",
        link_matches(filter),
        page,
    )
}

/// The links that match the filter, ordered by their scope, their module, and their position.
pub(crate) fn links(
    connection: &Connection,
    filter: &LinkFilter,
    page: Page,
) -> Result<Paged<ScopedLink>, StoreError> {
    let Paged { items: rows, total } = statements(filter, page).run(connection, |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
    })?;
    let items = rows
        .into_iter()
        .map(|(scope, body)| {
            let link = StoredLink::decode(body.as_slice()).map_err(failed)?;
            Ok(ScopedLink {
                scope,
                link: link.into_link()?,
            })
        })
        .collect::<Result<_, StoreError>>()?;
    Ok(Paged { items, total })
}

/// The condition of the latest locations or the moves a filter matches, and its parameters: of
/// the scope, and of the device, each where set. SQLite reads the scope index for a scope and the
/// device index for a device.
fn device_matches(filter: &LocationFilter) -> (String, Vec<Value>) {
    let device = filter.device.as_ref().map(|d| d.0.as_str());
    listing::matches(&[
        (filter.scope.as_deref(), "derive_scope = ?n"),
        (device, "device = ?n"),
    ])
}

/// The two statements of [`locations`] or [`moves`] on `table`, as [`listing::paged`] gives them.
fn device_statements(table: &str, columns: &str, filter: &LocationFilter, page: Page) -> Listing {
    listing::paged(
        table,
        columns,
        "derive_scope, module, position",
        device_matches(filter),
        page,
    )
}

/// The latest locations that match the filter, ordered by their scope, their module, and their
/// position.
pub(crate) fn locations(
    connection: &Connection,
    filter: &LocationFilter,
    page: Page,
) -> Result<Paged<ScopedLocation>, StoreError> {
    let listing = device_statements("locations", "derive_scope, left_ms, body", filter, page);
    let Paged { items: rows, total } = listing.run(connection, |row| {
        Ok((
            row.get::<_, String>(0)?,
            LocationRow {
                left_ms: row.get(1)?,
                body: row.get(2)?,
            },
        ))
    })?;
    let items = rows
        .into_iter()
        .map(|(scope, row)| {
            Ok(ScopedLocation {
                scope,
                location: row.into_location()?,
            })
        })
        .collect::<Result<_, StoreError>>()?;
    Ok(Paged { items, total })
}

/// The moves that match the filter, ordered by their scope, their module, and their position.
pub(crate) fn moves(
    connection: &Connection,
    filter: &LocationFilter,
    page: Page,
) -> Result<Paged<ScopedMove>, StoreError> {
    let listing = device_statements("moves", "derive_scope, body", filter, page);
    let Paged { items: rows, total } = listing.run(connection, |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
    })?;
    let items = rows
        .into_iter()
        .map(|(scope, body)| {
            let moved = StoredMove::decode(body.as_slice()).map_err(failed)?;
            Ok(ScopedMove {
                scope,
                moved: moved.into_move()?,
            })
        })
        .collect::<Result<_, StoreError>>()?;
    Ok(Paged { items, total })
}

/// A [`Link`], the `body` of its row in `topology_links`.
///
/// The conversions from the model name each field without `..`, so a field added to the model
/// does not compile here until it is stored.
#[derive(Clone, PartialEq, Message)]
struct StoredLink {
    #[prost(message, repeated, tag = "1")]
    ends: Vec<StoredEnd>,
    #[prost(uint32, tag = "2")]
    state: u32,
    #[prost(string, repeated, tag = "3")]
    evidence: Vec<String>,
    #[prost(message, repeated, tag = "4")]
    port_hints: Vec<StoredPortHint>,
}

/// An [`End`] in a [`StoredLink`].
#[derive(Clone, PartialEq, Message)]
struct StoredEnd {
    #[prost(string, tag = "1")]
    device: String,
    #[prost(bool, tag = "2")]
    placeholder: bool,
    #[prost(message, optional, tag = "3")]
    port: Option<StoredPortRef>,
}

/// A [`PortRef`].
#[derive(Clone, PartialEq, Message)]
struct StoredPortRef {
    #[prost(uint32, optional, tag = "1")]
    interface: Option<u32>,
    #[prost(string, tag = "2")]
    name: String,
}

/// A [`PortHint`] in a [`StoredLink`].
#[derive(Clone, PartialEq, Message)]
struct StoredPortHint {
    #[prost(string, tag = "1")]
    device: String,
    #[prost(string, tag = "2")]
    name: String,
}

/// A [`Placeholder`], the `body` of its row in `topology_placeholders`.
#[derive(Clone, PartialEq, Message)]
struct StoredPlaceholder {
    #[prost(string, tag = "1")]
    id: String,
    #[prost(message, repeated, tag = "2")]
    identifiers: Vec<Identifier>,
}

/// A [`Port`], the `body` of its row in `topology_ports`.
#[derive(Clone, PartialEq, Message)]
struct StoredPort {
    #[prost(string, tag = "1")]
    device: String,
    #[prost(message, optional, tag = "2")]
    port: Option<StoredPortRef>,
    #[prost(string, tag = "3")]
    description: String,
    #[prost(bool, tag = "4")]
    shared: bool,
}

/// A [`Loop`], the `body` of its row in `topology_loops`.
#[derive(Clone, PartialEq, Message)]
struct StoredLoop {
    #[prost(string, tag = "1")]
    device: String,
    #[prost(message, repeated, tag = "2")]
    ports: Vec<StoredPortRef>,
    #[prost(string, repeated, tag = "3")]
    evidence: Vec<String>,
}

/// A [`Place`] in a [`StoredLocation`] or a [`StoredMove`].
#[derive(Clone, PartialEq, Message)]
struct StoredPlace {
    #[prost(string, tag = "1")]
    switch: String,
    #[prost(message, optional, tag = "2")]
    port: Option<StoredPortRef>,
    #[prost(uint32, optional, tag = "3")]
    vlan: Option<u32>,
    #[prost(string, repeated, tag = "4")]
    addresses: Vec<String>,
}

/// A [`Location`], the `body` of its row in `locations`, without its stamp, which its row holds
/// as a column.
#[derive(Clone, PartialEq, Message)]
struct StoredLocation {
    #[prost(string, tag = "1")]
    device: String,
    #[prost(message, optional, tag = "2")]
    place: Option<StoredPlace>,
    #[prost(int64, tag = "3")]
    first_seen_ms: i64,
    #[prost(string, repeated, tag = "4")]
    evidence: Vec<String>,
    #[prost(bool, tag = "5")]
    placed: bool,
}

/// A [`Move`], the `body` of its row in `moves`.
#[derive(Clone, PartialEq, Message)]
struct StoredMove {
    #[prost(string, tag = "1")]
    device: String,
    #[prost(message, optional, tag = "2")]
    before: Option<StoredPlace>,
    #[prost(message, optional, tag = "3")]
    after: Option<StoredPlace>,
    #[prost(int64, tag = "4")]
    at_ms: i64,
    #[prost(string, repeated, tag = "5")]
    evidence: Vec<String>,
}

impl From<Place> for StoredPlace {
    fn from(place: Place) -> Self {
        let Place {
            switch,
            port,
            vlan,
            addresses,
        } = place;
        Self {
            switch: switch.0,
            port: Some(port.into()),
            vlan,
            addresses,
        }
    }
}

/// The place a body must hold: a body without it fails to read, not as an empty place.
fn place_of(place: Option<StoredPlace>, of: &str) -> Result<Place, StoreError> {
    let place = place.ok_or_else(|| StoreError(format!("{of} without its place")))?;
    Ok(Place {
        switch: DeviceId(place.switch),
        port: port_ref(place.port, of)?,
        vlan: place.vlan,
        addresses: place.addresses,
    })
}

impl From<Location> for StoredLocation {
    fn from(location: Location) -> Self {
        let Location {
            device,
            place,
            first_seen_ms,
            evidence,
            placed,
            left_ms: _,
        } = location;
        Self {
            device: device.0,
            place: Some(place.into()),
            first_seen_ms,
            evidence,
            placed,
        }
    }
}

impl StoredLocation {
    fn into_location(self, left_ms: Option<i64>) -> Result<Location, StoreError> {
        Ok(Location {
            device: DeviceId(self.device),
            place: place_of(self.place, "a location")?,
            first_seen_ms: self.first_seen_ms,
            evidence: self.evidence,
            placed: self.placed,
            left_ms,
        })
    }
}

impl From<Move> for StoredMove {
    fn from(moved: Move) -> Self {
        let Move {
            device,
            before,
            after,
            at_ms,
            evidence,
        } = moved;
        Self {
            device: device.0,
            before: Some(before.into()),
            after: Some(after.into()),
            at_ms,
            evidence,
        }
    }
}

impl StoredMove {
    fn into_move(self) -> Result<Move, StoreError> {
        Ok(Move {
            device: DeviceId(self.device),
            before: place_of(self.before, "a move")?,
            after: place_of(self.after, "a move")?,
            at_ms: self.at_ms,
            evidence: self.evidence,
        })
    }
}

/// The number of a [`State`] in a body; 0 is none.
fn state_number(state: State) -> u32 {
    match state {
        State::Confirmed => 1,
        State::OneSided => 2,
        State::Conflict => 3,
        State::Stale => 4,
        State::ByHand => 5,
        State::Derived => 6,
    }
}

fn state_of(number: u32) -> Result<State, StoreError> {
    match number {
        1 => Ok(State::Confirmed),
        2 => Ok(State::OneSided),
        3 => Ok(State::Conflict),
        4 => Ok(State::Stale),
        5 => Ok(State::ByHand),
        6 => Ok(State::Derived),
        _ => Err(StoreError(format!("unknown state of a link {number}"))),
    }
}

impl From<PortRef> for StoredPortRef {
    fn from(port: PortRef) -> Self {
        let PortRef { interface, name } = port;
        Self { interface, name }
    }
}

impl StoredPortRef {
    fn into_port_ref(self) -> PortRef {
        PortRef {
            interface: self.interface,
            name: self.name,
        }
    }
}

/// The port a body must hold: a body without it fails to read, not as an empty port.
fn port_ref(port: Option<StoredPortRef>, of: &str) -> Result<PortRef, StoreError> {
    port.map(StoredPortRef::into_port_ref)
        .ok_or_else(|| StoreError(format!("{of} without its port")))
}

impl From<End> for StoredEnd {
    fn from(end: End) -> Self {
        let End { device, port } = end;
        let (device, placeholder) = match device {
            EndDevice::Known(id) => (id.0, false),
            EndDevice::Placeholder(id) => (id, true),
        };
        Self {
            device,
            placeholder,
            port: Some(port.into()),
        }
    }
}

impl StoredEnd {
    fn into_end(self) -> Result<End, StoreError> {
        Ok(End {
            device: if self.placeholder {
                EndDevice::Placeholder(self.device)
            } else {
                EndDevice::Known(DeviceId(self.device))
            },
            port: port_ref(self.port, "an end of a link")?,
        })
    }
}

impl From<Link> for StoredLink {
    fn from(link: Link) -> Self {
        let Link {
            ends,
            state,
            evidence,
            port_hints,
        } = link;
        Self {
            ends: ends.into_iter().map(Into::into).collect(),
            state: state_number(state),
            evidence,
            port_hints: port_hints
                .into_iter()
                .map(|PortHint { device, name }| StoredPortHint {
                    device: device.0,
                    name,
                })
                .collect(),
        }
    }
}

impl StoredLink {
    fn into_link(self) -> Result<Link, StoreError> {
        let [first, second]: [StoredEnd; 2] = self
            .ends
            .try_into()
            .map_err(|_| StoreError("a link without two ends".into()))?;
        Ok(Link {
            ends: [first.into_end()?, second.into_end()?],
            state: state_of(self.state)?,
            evidence: self.evidence,
            port_hints: self
                .port_hints
                .into_iter()
                .map(|hint| PortHint {
                    device: DeviceId(hint.device),
                    name: hint.name,
                })
                .collect(),
        })
    }
}

impl From<Placeholder> for StoredPlaceholder {
    fn from(placeholder: Placeholder) -> Self {
        let Placeholder { id, identifiers } = placeholder;
        Self { id, identifiers }
    }
}

impl StoredPlaceholder {
    fn into_placeholder(self) -> Placeholder {
        Placeholder {
            id: self.id,
            identifiers: self.identifiers,
        }
    }
}

impl From<Port> for StoredPort {
    fn from(port: Port) -> Self {
        let Port {
            device,
            port,
            description,
            shared,
        } = port;
        Self {
            device: device.0,
            port: Some(port.into()),
            description,
            shared,
        }
    }
}

impl StoredPort {
    fn into_port(self) -> Result<Port, StoreError> {
        Ok(Port {
            device: DeviceId(self.device),
            port: port_ref(self.port, "a port")?,
            description: self.description,
            shared: self.shared,
        })
    }
}

impl From<Loop> for StoredLoop {
    fn from(hint: Loop) -> Self {
        let Loop {
            device,
            ports,
            evidence,
        } = hint;
        Self {
            device: device.0,
            ports: ports.into_iter().map(Into::into).collect(),
            evidence,
        }
    }
}

impl StoredLoop {
    fn into_loop(self) -> Result<Loop, StoreError> {
        let ports: [StoredPortRef; 2] = self
            .ports
            .try_into()
            .map_err(|_| StoreError("a loop hint without two ports".into()))?;
        Ok(Loop {
            device: DeviceId(self.device),
            ports: ports.map(StoredPortRef::into_port_ref),
            evidence: self.evidence,
        })
    }
}

#[cfg(test)]
mod tests {
    use core_app::{LinkFilter, Page};
    use core_model::DeviceId;
    use core_model::topology::EndDevice;

    use super::statements;
    use crate::tests::{database, plan};

    /// The plans SQLite takes for the two statements of `links` with `filter`, each one line per
    /// step.
    fn plans(filter: &LinkFilter) -> [String; 2] {
        let (_dir, connection) = database();
        let listing = statements(filter, Page::default());
        [
            plan(&connection, &listing.count, listing.filter_values()),
            plan(&connection, &listing.select, &listing.values),
        ]
    }

    fn end() -> Option<EndDevice> {
        Some(EndDevice::Known(DeviceId("d1".into())))
    }

    // Verifies: ARC-topology-derives-after-the-inventory
    /// The links of one end are found by both end indexes, not by reading every link.
    #[test]
    fn a_filter_by_an_end_reads_the_end_indexes() {
        let filter = LinkFilter {
            scope: None,
            end: end(),
        };
        for plan in plans(&filter) {
            assert!(plan.contains("topology_links_by_first_end"), "{plan}");
            assert!(plan.contains("topology_links_by_second_end"), "{plan}");
        }
    }

    // Verifies: ARC-topology-derives-after-the-inventory
    /// The links of one scope are found by the scope index, with an end set or without one.
    #[test]
    fn a_filter_by_a_scope_reads_the_scope_index() {
        for end in [None, end()] {
            let filter = LinkFilter {
                scope: Some("lab".into()),
                end,
            };
            for plan in plans(&filter) {
                assert!(
                    plan.contains("topology_links_by_scope (derive_scope=?)"),
                    "{plan}"
                );
            }
        }
    }
}
