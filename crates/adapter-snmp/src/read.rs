//! One query of a target: its system group first, with each credential in turn until one is
//! answered, then its components, interfaces, addresses, neighbours, the tables of its bridge and
//! its spanning tree, its aggregates, and its resolution table with that credential.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use collector::Pace;
use core_model::schema::collect::failure::v1::Failure;
use core_model::schema::discovery::reachable::v1::Reachable;
use core_model::schema::inventory::component::v1::Component;
use core_model::schema::inventory::interface::v1::Interface;
use core_model::schema::inventory::system::v1::System;
use core_model::schema::net::address::v1::Address;
use core_model::{Credential, Identifier, Kind, Observation, kinds};
use prost::Message;
use proto_snmp::{Client, Value, VarBind};

use crate::Settings;
use crate::mib::{self, addresses, entity, interfaces, stack, system};
use crate::session::{Agent, Engines, Session};
use crate::vendors;

/// The objects of the first request, in this order.
const FIRST: [&[u32]; 6] = [
    system::DESCR,
    system::OBJECT_ID,
    system::UP_TIME,
    system::NAME,
    system::SERVICES,
    mib::ENGINE_ID,
];

/// The steps of a query, as a failure names them.
pub(crate) const STEP_SYSTEM: &str = "system";
pub(crate) const STEP_COMPONENTS: &str = "components";
pub(crate) const STEP_INTERFACES: &str = "interfaces";
pub(crate) const STEP_ADDRESSES: &str = "addresses";

pub(crate) fn read(
    client: &Client,
    settings: &Settings,
    engines: &Engines,
    target: IpAddr,
    credentials: &[Credential],
    pace: &Pace<'_>,
) -> Vec<Observation> {
    let address = target.to_string();
    let mut reasons = Vec::new();
    for credential in credentials {
        let session = Session::new(client, settings, pace, engines, target, credential);
        match observe(&session, &address) {
            Ok(observations) => return observations,
            Err(reason) => reasons.push(reason),
        }
    }
    let reason = match reasons.as_slice() {
        [] => "the scope holds no credentials".to_owned(),
        [reason] => reason.clone(),
        _ => reasons
            .iter()
            .enumerate()
            .map(|(n, reason)| format!("credential {}: {reason}", n + 1))
            .collect::<Vec<_>>()
            .join("; "),
    };
    vec![failure(&address, STEP_SYSTEM, &reason, false)]
}

/// The observations of one agent: its system group first, then the rest, if it answers that.
///
/// # Errors
///
/// Why the agent did not answer the first request.
pub(crate) fn observe(agent: &dyn Agent, address: &str) -> Result<Vec<Observation>, String> {
    let first = agent.get(&FIRST)?;
    Ok(Query::new(agent, address, &first).observe(&first))
}

/// The query of one target with the credential it answered.
pub(crate) struct Query<'a> {
    agent: &'a dyn Agent,
    address: &'a str,
    subject: Vec<Identifier>,
    out: Vec<Observation>,
}

impl<'a> Query<'a> {
    fn new(agent: &'a dyn Agent, address: &'a str, first: &[VarBind]) -> Self {
        let mut subject = vec![Identifier::of(kinds::identifier::ADDRESS, address)];
        let engine = first
            .get(5)
            .map(|b| hex(&octets(&b.value)))
            .unwrap_or_default();
        if !engine.is_empty() {
            subject.push(Identifier::of(kinds::identifier::ENGINE_ID, &engine));
        }
        Self {
            agent,
            address,
            subject,
            out: Vec::new(),
        }
    }

    fn observe(mut self, first: &[VarBind]) -> Vec<Observation> {
        let value = |n: usize| first.get(n).map_or(&Value::Null, |b| &b.value);
        let reachable = Reachable {
            address: self.address.to_owned(),
        };
        self.push(kinds::REACHABLE, true, &reachable);
        let description = text(value(0));
        let object_id = dotted(value(1));
        let system = System {
            vendor: vendors::name(&object_id),
            model: vendors::model(&object_id, &description),
            description,
            object_id,
            uptime_centiseconds: u64::from(unsigned(value(2))),
            name: text_or_hex(&octets(value(3))),
            services: u32::try_from(integer(value(4))).unwrap_or(0),
        };
        self.push(kinds::SYSTEM, true, &system);
        self.components();
        let lags = self.interfaces();
        self.addresses();
        self.neighbours();
        self.bridge();
        self.aggregates(&lags);
        self.resolution();
        self.out
    }

    fn components(&mut self) {
        let columns = [
            entity::CLASS,
            entity::NAME,
            entity::FIRMWARE_REV,
            entity::SERIAL_NUM,
            entity::MODEL_NAME,
        ];
        let table = self.table(&columns);
        let mut found = Vec::new();
        for row in table.rows.values() {
            found.push(Component {
                class: row[0]
                    .as_ref()
                    .map_or("", |v| entity::class(integer(v)))
                    .into(),
                name: row_text(row, 1),
                firmware: row_text(row, 2),
                serial_number: row_identifier(row, 3),
                model: row_text(row, 4),
            });
        }
        // The empty component encodes to the empty payload.
        let empty = Some(Component::default());
        self.close(kinds::COMPONENT, STEP_COMPONENTS, &found, empty, table.cut);
    }

    /// The interfaces of the interface table; it gives the rows of type `ieee8023adLag(161)`
    /// with the table's cut, for the aggregate ports.
    fn interfaces(&mut self) -> Table {
        let columns = [
            interfaces::DESCR,
            interfaces::TYPE,
            interfaces::SPEED,
            interfaces::PHYS_ADDRESS,
            interfaces::ADMIN_STATUS,
            interfaces::OPER_STATUS,
            interfaces::NAME,
            interfaces::HIGH_SPEED,
            interfaces::ALIAS,
        ];
        let table = self.table(&columns);
        let mut lags = Table {
            rows: BTreeMap::new(),
            cut: table.cut.clone(),
        };
        let mut found = Vec::new();
        for (index, row) in &table.rows {
            let [index] = index.as_slice() else { continue };
            let speed = row[2].as_ref().map_or(0, unsigned);
            let speed_bps = match (speed, &row[7]) {
                (interfaces::SPEED_OVERFLOW, Some(high)) => u64::from(unsigned(high)) * 1_000_000,
                _ => u64::from(speed),
            };
            let name = row_identifier(row, 6);
            let r#type = row[1]
                .as_ref()
                .map_or(0, |v| u32::try_from(integer(v)).unwrap_or(0));
            if r#type == stack::IEEE8023AD_LAG {
                lags.rows.insert(vec![*index], row.clone());
            }
            found.push(Interface {
                index: *index,
                name: if name.is_empty() {
                    row_identifier(row, 0)
                } else {
                    name
                },
                r#type,
                mac: row[3].as_ref().map(|v| mac(&octets(v))).unwrap_or_default(),
                speed_bps,
                admin_state: row_status(row, 4),
                oper_state: row_status(row, 5),
                description: row_text(row, 8),
            });
        }
        self.close(kinds::INTERFACE, STEP_INTERFACES, &found, None, table.cut);
        lags
    }

    fn addresses(&mut self) {
        let mut table = self.table(&[addresses::IF_INDEX, addresses::PREFIX]);
        let mut found: Vec<Address> = table
            .rows
            .iter()
            .filter_map(|(index, row)| {
                Some(Address {
                    address: of_device(inet_address(index)?)?,
                    interface_index: row[0]
                        .as_ref()
                        .map_or(0, |v| u32::try_from(integer(v)).unwrap_or(0)),
                    prefix_length: row[1].as_ref().map_or(0, prefix_of_pointer),
                })
            })
            .collect();
        // An agent of IP-MIB before RFC 4293 serves only the deprecated ipAddrTable; without it,
        // such a device would list no address.
        if found.is_empty() && table.cut.is_none() {
            table = self.table(&[addresses::LEGACY_IF_INDEX, addresses::LEGACY_NET_MASK]);
            found = table
                .rows
                .iter()
                .filter_map(|(index, row)| {
                    let [a, b, c, d] = index.as_slice() else {
                        return None;
                    };
                    let octet = |n: &u32| u8::try_from(*n).ok();
                    let ip = Ipv4Addr::new(octet(a)?, octet(b)?, octet(c)?, octet(d)?);
                    Some(Address {
                        address: of_device(IpAddr::V4(ip))?,
                        interface_index: row[0]
                            .as_ref()
                            .map_or(0, |v| u32::try_from(integer(v)).unwrap_or(0)),
                        prefix_length: row[1].as_ref().map_or(0, |v| match v {
                            Value::IpAddress(mask) => u32::from_be_bytes(*mask).count_ones(),
                            _ => 0,
                        }),
                    })
                })
                .collect();
        }
        self.close(kinds::NET_ADDRESS, STEP_ADDRESSES, &found, None, table.cut);
    }

    /// The values of the scalars, each in the place of its object; none where the agent gives
    /// none of it.
    ///
    /// # Errors
    ///
    /// Why the agent did not answer the request.
    pub(crate) fn scalars(&self, objects: &[&[u32]]) -> Result<Vec<Option<Value>>, String> {
        let bindings = self.agent.get(objects)?;
        Ok(objects
            .iter()
            .map(|object| {
                bindings
                    .iter()
                    .find(|binding| binding.oid.arcs() == *object)
                    .map(|binding| binding.value.clone())
                    .filter(|value| {
                        !matches!(
                            value,
                            Value::Null
                                | Value::NoSuchObject
                                | Value::NoSuchInstance
                                | Value::EndOfMibView
                        )
                    })
            })
            .collect())
    }

    /// The columns of one table, joined by their index. It stops at the first column cut off,
    /// and keeps the rows read before.
    pub(crate) fn table(&self, columns: &[&[u32]]) -> Table {
        let mut rows: BTreeMap<Vec<u32>, Vec<Option<Value>>> = BTreeMap::new();
        for (n, column) in columns.iter().enumerate() {
            let read = self.agent.column(column);
            for (index, value) in read.rows {
                rows.entry(index)
                    .or_insert_with(|| vec![None; columns.len()])[n] = Some(value);
            }
            if read.cut.is_some() {
                return Table {
                    rows,
                    cut: read.cut,
                };
            }
        }
        Table { rows, cut: None }
    }

    fn push(&mut self, kind: (&str, u32), complete: bool, payload: &impl Message) {
        self.out.push(Observation {
            subject: self.subject.clone(),
            kind: Some(Kind::of(kind.0, kind.1)),
            complete,
            payload: payload.encode_to_vec(),
            ..Observation::default()
        });
    }

    /// Closes the list of one table: its entries, read from its rows, and why it was cut off, if it
    /// was.
    ///
    /// - Each entry is complete where the table was read to its end, and incomplete where it was
    ///   cut off.
    /// - A table read to its end with no entry sends `empty` as the one complete entry of its
    ///   list, where the table sends one, so that the list replaces the device's earlier list.
    /// - A table cut off is a failure of its step, of a target that answered
    ///   (API-subject-data-ends-after-absence §23).
    pub(crate) fn close<M: Message>(
        &mut self,
        kind: (&str, u32),
        step: &str,
        entries: &[M],
        empty: Option<M>,
        cut: Option<String>,
    ) {
        for entry in entries {
            self.push(kind, cut.is_none(), entry);
        }
        match (cut, empty) {
            (Some(reason), _) => {
                let failure = failure(self.address, step, &reason, true);
                self.out.push(failure);
            }
            (None, Some(empty)) if entries.is_empty() => self.push(kind, true, &empty),
            (None, _) => {}
        }
    }
}

/// The rows of a table by their index, each with one value per column, and why it was cut off,
/// if it was. A table left unread is the default: read to its end with no row
/// (API-bridge-and-resolution-entries §21).
#[derive(Default)]
pub(crate) struct Table {
    pub(crate) rows: BTreeMap<Vec<u32>, Vec<Option<Value>>>,
    pub(crate) cut: Option<String>,
}

impl Table {
    /// Whether the row of the index was read: every row of a table read to its end, and of one
    /// cut off, a row with a value in its last column. The columns are read in order, and a cut
    /// stops them, so a row without that value may lie beyond the cut.
    pub(crate) fn read(&self, index: &[u32]) -> bool {
        self.cut.is_none()
            || self
                .rows
                .get(index)
                .and_then(|row| row.last())
                .is_some_and(Option::is_some)
    }
}

/// Why the first of the tables of a list was cut off, if one was: a list is complete only where
/// each of its tables was read to its end (API-bridge-and-resolution-entries §21).
pub(crate) fn cut<'t>(tables: impl IntoIterator<Item = &'t Table>) -> Option<String> {
    tables.into_iter().find_map(|table| table.cut.clone())
}

/// One failure of the query's failure list, with whether the target answered. It names no subject:
/// the collector sets it to the asked address (API-subject-data-ends-after-absence §25).
fn failure(target: &str, step: &str, reason: &str, answered: bool) -> Observation {
    let failure = Failure {
        target: target.to_owned(),
        step: step.to_owned(),
        reason: reason.to_owned(),
        answered,
    };
    Observation {
        kind: Some(Kind::of(kinds::FAILURE.0, kinds::FAILURE.1)),
        complete: true,
        payload: failure.encode_to_vec(),
        ..Observation::default()
    }
}

pub(crate) fn row_text(row: &[Option<Value>], n: usize) -> String {
    row[n].as_ref().map(text).unwrap_or_default()
}

fn row_status(row: &[Option<Value>], n: usize) -> String {
    row[n]
        .as_ref()
        .map(|v| interfaces::status(integer(v)).to_owned())
        .unwrap_or_default()
}

pub(crate) fn octets(value: &Value) -> Vec<u8> {
    match value {
        Value::OctetString(bytes) | Value::Opaque(bytes) => bytes.clone(),
        _ => Vec::new(),
    }
}

/// The identifier of one column of a row, by [`text_or_hex`].
pub(crate) fn row_identifier(row: &[Option<Value>], n: usize) -> String {
    row[n]
        .as_ref()
        .map(|v| text_or_hex(&octets(v)))
        .unwrap_or_default()
}

/// Free text, such as a description: octets that are no UTF-8 are replaced. An identifier goes
/// through [`text_or_hex`] instead.
fn text(value: &Value) -> String {
    String::from_utf8_lossy(&octets(value))
        .trim_end_matches('\0')
        .to_owned()
}

/// An identifier of octets as text, as `SnmpAdminString` and the display strings of the MIBs hold
/// it; in hexadecimal if the octets are no UTF-8, so that two binary identifiers stay two. It is
/// the one function that decides between text and hexadecimal for each identifier the adapter
/// sends.
pub(crate) fn text_or_hex(bytes: &[u8]) -> String {
    std::str::from_utf8(bytes).map_or_else(
        |_| hex(bytes),
        |text| text.trim_end_matches('\0').to_owned(),
    )
}

pub(crate) fn integer(value: &Value) -> i32 {
    match value {
        Value::Integer(n) => *n,
        _ => 0,
    }
}

pub(crate) fn unsigned(value: &Value) -> u32 {
    match value {
        Value::Counter32(n) | Value::Gauge32(n) | Value::TimeTicks(n) => *n,
        Value::Integer(n) => u32::try_from(*n).unwrap_or(0),
        _ => 0,
    }
}

fn dotted(value: &Value) -> String {
    match value {
        Value::ObjectIdentifier(oid) => oid
            .arcs()
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join("."),
        _ => String::new(),
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A MAC address as six lowercase hexadecimal pairs separated by colons; empty unless it has six
/// octets.
pub(crate) fn mac(bytes: &[u8]) -> String {
    if bytes.len() != 6 {
        return String::new();
    }
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// The address of an index of `ipAddressTable`: its type, its length, and its octets.
fn inet_address(index: &[u32]) -> Option<IpAddr> {
    let (kind, rest) = index.split_first()?;
    let (length, octets) = rest.split_first()?;
    let octets: Vec<u8> = octets
        .iter()
        .map(|n| u8::try_from(*n).ok())
        .collect::<Option<_>>()?;
    if usize::try_from(*length).ok()? != octets.len() {
        return None;
    }
    match (*kind, octets.as_slice()) {
        (addresses::IPV4, &[a, b, c, d]) => Some(IpAddr::V4(Ipv4Addr::new(a, b, c, d))),
        (addresses::IPV6, bytes) => Some(IpAddr::V6(Ipv6Addr::from(
            <[u8; 16]>::try_from(bytes).ok()?,
        ))),
        _ => None,
    }
}

/// An address of a table in its textual form, unless it is unspecified or loopback: no other
/// host reaches a device at such an address, so it is no address of the device.
fn of_device(ip: IpAddr) -> Option<String> {
    (!ip.is_unspecified() && !ip.is_loopback()).then(|| ip.to_string())
}

/// The prefix length of `ipAddressPrefix`: the last arc of the row of `ipAddressPrefixTable` it
/// points to; 0 for `zeroDotZero`, which says it is unknown.
fn prefix_of_pointer(value: &Value) -> u32 {
    match value {
        Value::ObjectIdentifier(oid) if oid.arcs().len() > 2 => {
            oid.arcs().last().copied().unwrap_or(0)
        }
        _ => 0,
    }
}

/// The failure list of a query whose client did not open anew after a discard: the target was not
/// asked, a fault of the server (`kinds::step::CLIENT`). The reason is the error of the socket or
/// of the state directory, which names no credential.
pub(crate) fn unopened(target: IpAddr, error: &std::io::Error) -> Vec<Observation> {
    let address = target.to_string();
    let reason = format!("the SNMP client did not open: {error}");
    vec![failure(&address, kinds::step::CLIENT, &reason, false)]
}
