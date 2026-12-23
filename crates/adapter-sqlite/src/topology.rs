//! The topology of a derive scope in the tables of schema version 4: each link, placeholder, port,
//! and loop hint one row by its position, encoded as one body, and each end of a link as a column
//! (ARC-topology-derives-after-the-inventory §5).

use core_app::{DeriveScope, LinkFilter, Page, Paged, StoreError};
use core_model::topology::{
    End, EndDevice, Link, Loop, Placeholder, Port, PortHint, PortRef, State, Topology,
};
use core_model::{DeviceId, Identifier};
use prost::Message;
use rusqlite::{Connection, Transaction, params};

use crate::failed;

/// The tables of the topology.
const TABLES: [&str; 4] = [
    "topology_links",
    "topology_placeholders",
    "topology_ports",
    "topology_loops",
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

/// Replaces the topology of one derive scope.
pub(crate) fn replace(
    tx: &Transaction<'_>,
    target: &DeriveScope,
    topology: &Topology,
) -> Result<(), StoreError> {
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
    Ok(())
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
            |p: StoredPort| Ok(p.into_port()),
        )?,
        loops: decode(
            bodies(connection, "topology_loops", target)?,
            StoredLoop::into_loop,
        )?,
    })
}

/// The links a filter matches: of scope `?1` and with the end `?2` at either end, each where set.
const MATCHES: &str =
    "(?1 IS NULL OR derive_scope = ?1) AND (?2 IS NULL OR first_end = ?2 OR second_end = ?2)";

/// The links that match the filter, ordered by their scope, their module, and their position.
pub(crate) fn links(
    connection: &Connection,
    filter: &LinkFilter,
    page: Page,
) -> Result<Paged<Link>, StoreError> {
    let end = filter.end.as_ref().map(end_column);
    let total: i64 = connection
        .query_row(
            &format!("SELECT COUNT(*) FROM topology_links WHERE {MATCHES}"),
            params![filter.scope, end],
            |row| row.get(0),
        )
        .map_err(failed)?;
    let mut statement = connection
        .prepare_cached(&format!(
            "SELECT body FROM topology_links WHERE {MATCHES}
             ORDER BY derive_scope, module, position LIMIT ?3 OFFSET ?4"
        ))
        .map_err(failed)?;
    let limit = i64::try_from(page.limit).unwrap_or(i64::MAX);
    let offset = i64::try_from(page.offset).unwrap_or(i64::MAX);
    let rows = statement
        .query_map(params![filter.scope, end, limit, offset], |row| row.get(0))
        .map_err(failed)?
        .collect::<rusqlite::Result<Vec<Vec<u8>>>>()
        .map_err(failed)?;
    Ok(Paged {
        items: decode(rows, StoredLink::into_link)?,
        total: usize::try_from(total).map_err(failed)?,
    })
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

/// The number of a [`State`] in a body; 0 is none.
fn state_number(state: State) -> u32 {
    match state {
        State::Confirmed => 1,
        State::OneSided => 2,
        State::Conflict => 3,
        State::Stale => 4,
    }
}

fn state_of(number: u32) -> Result<State, StoreError> {
    match number {
        1 => Ok(State::Confirmed),
        2 => Ok(State::OneSided),
        3 => Ok(State::Conflict),
        4 => Ok(State::Stale),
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

fn port_ref(port: Option<StoredPortRef>) -> PortRef {
    port.map(StoredPortRef::into_port_ref).unwrap_or_default()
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
    fn into_end(self) -> End {
        End {
            device: if self.placeholder {
                EndDevice::Placeholder(self.device)
            } else {
                EndDevice::Known(DeviceId(self.device))
            },
            port: port_ref(self.port),
        }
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
        let ends: [StoredEnd; 2] = self
            .ends
            .try_into()
            .map_err(|_| StoreError("a link without two ends".into()))?;
        Ok(Link {
            ends: ends.map(StoredEnd::into_end),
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
    fn into_port(self) -> Port {
        Port {
            device: DeviceId(self.device),
            port: port_ref(self.port),
            description: self.description,
            shared: self.shared,
        }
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
