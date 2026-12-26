//! The placeholders: the neighbours that no device holds, each found by the reports that stand for
//! it (API-devices-merge-by-identifier-strength §22).
//!
//! The reports are read in the order stored. Each finds its placeholder by its strongest
//! identifier that names exactly one placeholder, unless the two contradict, or else joins the
//! placeholder founded first of those its identifiers name and it does not contradict, or else
//! founds one. Once all reports are read, each placeholder takes its identifier, in the order the
//! placeholders were founded.

use std::collections::{BTreeSet, HashMap, HashSet};

use core_model::Identifier;
use core_model::kinds::identifier::{self, Strength};
use core_model::topology::Placeholder;

use crate::placeholder_id;

/// A placeholder as its reports build it.
struct Founded {
    /// What its reports name it by, without repeats.
    identifiers: Vec<Identifier>,
    /// Each name of its reports, with the protocol that reported it.
    names: Vec<(String, String)>,
}

impl Founded {
    fn holds(&self, id: &Identifier) -> bool {
        self.identifiers.contains(id)
    }

    /// Adds what a report names it by.
    fn take(&mut self, ids: Vec<Identifier>, protocol: &str) {
        for id in ids {
            if id.kind == identifier::NAME {
                let named = (protocol.to_owned(), id.value.clone());
                if !self.names.contains(&named) {
                    self.names.push(named);
                }
            }
            if !self.holds(&id) {
                self.identifiers.push(id);
            }
        }
    }

    /// Whether a report contradicts it. A strong or medium kind of which both hold values decides:
    /// they contradict where they share none of them. Where no such kind decides, they contradict
    /// where both hold names reported by one protocol and share none of the names it reported.
    fn contradicted_by(&self, ids: &[Identifier], protocol: &str) -> bool {
        let mut decided = false;
        for id in ids
            .iter()
            .filter(|id| identifier::strength(&id.kind) > Strength::Weak)
        {
            let held: Vec<&Identifier> = self
                .identifiers
                .iter()
                .filter(|h| h.kind == id.kind)
                .collect();
            if held.is_empty() {
                continue;
            }
            if !held.iter().any(|h| ids.contains(h)) {
                return true;
            }
            decided = true;
        }
        if decided {
            return false;
        }
        let held: Vec<&str> = self
            .names
            .iter()
            .filter(|(by, _)| by == protocol)
            .map(|(_, name)| name.as_str())
            .collect();
        let reported: Vec<&str> = ids
            .iter()
            .filter(|id| id.kind == identifier::NAME)
            .map(|id| id.value.as_str())
            .collect();
        !held.is_empty() && !reported.is_empty() && !reported.iter().any(|n| held.contains(n))
    }
}

/// The placeholders, in the order they were founded.
#[derive(Default)]
pub(crate) struct Placeholders {
    founded: Vec<Founded>,
    /// The placeholders that hold each identifier, by its kind and value, in the order founded.
    by_identifier: HashMap<(String, String), Vec<usize>>,
}

impl Placeholders {
    /// The placeholder a report of a neighbour that no device holds stands for, by its
    /// identifiers and its protocol. It joins or founds one, as §22 says.
    pub(crate) fn add(&mut self, ids: Vec<Identifier>, protocol: &str) -> usize {
        let index = self.find(&ids, protocol).unwrap_or_else(|| {
            self.founded.push(Founded {
                identifiers: Vec::new(),
                names: Vec::new(),
            });
            self.founded.len() - 1
        });
        let mut ids = ids;
        ids.sort_by_key(|id| std::cmp::Reverse(identifier::strength(&id.kind)));
        for id in &ids {
            let holding = self
                .by_identifier
                .entry((id.kind.clone(), id.value.clone()))
                .or_default();
            if !holding.contains(&index) {
                holding.push(index);
                holding.sort_unstable();
            }
        }
        self.founded[index].take(ids, protocol);
        index
    }

    /// The placeholder a report finds or joins: the one its strongest identifier names alone,
    /// where no other identifier of that strength names another alone and the two do not
    /// contradict; else the one founded first of those its identifiers name that it does not
    /// contradict. `None` where it is to found one.
    fn find(&self, ids: &[Identifier], protocol: &str) -> Option<usize> {
        let named: Vec<(&Identifier, &[usize])> = ids
            .iter()
            .map(|id| {
                let holding = self
                    .by_identifier
                    .get(&(id.kind.clone(), id.value.clone()))
                    .map_or(&[][..], Vec::as_slice);
                (id, holding)
            })
            .collect();
        let alone: Vec<(Strength, usize)> = named
            .iter()
            .filter_map(|(id, holding)| match holding {
                [one] => Some((identifier::strength(&id.kind), *one)),
                _ => None,
            })
            .collect();
        if let Some(strongest) = alone.iter().map(|(s, _)| *s).max() {
            let mut found = alone
                .iter()
                .filter(|(s, _)| *s == strongest)
                .map(|(_, p)| *p);
            let one = found.next().expect("the strongest names one placeholder");
            if found.all(|p| p == one) && !self.founded[one].contradicted_by(ids, protocol) {
                return Some(one);
            }
        }
        named
            .iter()
            .flat_map(|(_, holding)| holding.iter().copied())
            .collect::<BTreeSet<usize>>()
            .into_iter()
            .find(|&p| !self.founded[p].contradicted_by(ids, protocol))
    }

    /// The placeholders with their identifiers, and the identifier of each placeholder founded.
    ///
    /// In the order founded, each takes the first of its identifiers that no earlier one took: a
    /// chassis ID, then an address, then a name, and within one kind the value that sorts first
    /// as text. One each of whose identifiers an earlier one took is not listed: it is the one
    /// founded first that holds its first identifier of that order, and adds its identifiers to it.
    pub(crate) fn written(self) -> (Vec<Placeholder>, Vec<String>) {
        let mut taken: HashSet<String> = HashSet::new();
        let mut listed: Vec<Placeholder> = Vec::new();
        // Each placeholder founded, as its place in the list.
        let mut places: Vec<usize> = Vec::new();
        for founded in &self.founded {
            let mut order: Vec<&Identifier> = founded.identifiers.iter().collect();
            order.sort_by_key(|id| (rank(&id.kind), id.value.as_str()));
            let free = order
                .iter()
                .map(|id| placeholder_id(&id.kind, &id.value))
                .find(|id| !taken.contains(id));
            if let Some(id) = free {
                taken.insert(id.clone());
                places.push(listed.len());
                listed.push(Placeholder {
                    id,
                    identifiers: founded.identifiers.clone(),
                });
                continue;
            }
            let first = order[0];
            let holder = self
                .founded
                .iter()
                .position(|f| f.holds(first))
                .expect("a placeholder holds its own identifier");
            let place = places[holder];
            for id in &founded.identifiers {
                if !listed[place].identifiers.contains(id) {
                    listed[place].identifiers.push(id.clone());
                }
            }
            places.push(place);
        }
        let ids = places.iter().map(|&p| listed[p].id.clone()).collect();
        (listed, ids)
    }
}

/// The place of a kind in the order of a placeholder's identifier.
fn rank(kind: &str) -> u8 {
    match kind {
        identifier::CHASSIS_ID => 0,
        identifier::ADDRESS => 1,
        identifier::NAME => 2,
        _ => 3,
    }
}
