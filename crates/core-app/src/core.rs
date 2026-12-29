use std::sync::Arc;

use core_model::topology::{EndDevice, placeholder_id};
use core_model::{AddressRange, Batch, Device, Name, Scope};

use crate::derive::{DeriveInput, DeriveScope, Derived, Deriver};
use crate::error::{DefineError, IntakeError, QueryError, StoreError};
use crate::ports::{
    DeviceFilter, Inquiry, LinkFilter, LocationFilter, ObservationIntake, ObservationQuery, Page,
    Paged, Receipt, Repository, RunIntake, SCOPE_LIMIT, ScopeDefinition, ScopedLink,
    ScopedLocation, ScopedMove, Stored,
};
use crate::run::HOP_LIMIT_BOUND;

/// The core behind the inbound ports: it stores observations and has the domain modules derive.
pub struct Core {
    repository: Arc<dyn Repository>,
    derivers: Vec<Box<dyn Deriver>>,
}

impl Core {
    /// A core on the given repository, deriving with the given domain modules.
    #[must_use]
    pub fn new(repository: Arc<dyn Repository>, derivers: Vec<Box<dyn Deriver>>) -> Self {
        Self {
            repository,
            derivers,
        }
    }

    /// Derives each marked scope, in the order of their names, also after one that fails, and
    /// returns each derivation that failed, by its scope; each such scope stays marked
    /// (API-subject-data-ends-after-absence §21, §35). The core keeps no log: the caller logs or
    /// reports what it returns. `scout serve` calls it once it opened the repository, before it
    /// serves a request or starts a run, and after each prune.
    ///
    /// # Errors
    ///
    /// Fails where the marked scopes are not read; it then derives none.
    pub fn derive_every_marked(&self) -> Result<Vec<(String, StoreError)>, StoreError> {
        Ok(self
            .repository
            .marked()?
            .into_iter()
            .filter_map(|scope| self.derive_marked(&scope).err().map(|error| (scope, error)))
            .collect())
    }

    /// The results of every domain module for the scope, derived from its observations and each
    /// module's own earlier results there, both read from the unit of work of the derivation
    /// (API-subject-data-ends-after-absence §10, §11). The modules derive in the order given, each
    /// with the
    /// devices the modules before it derived for the scope
    /// (ARC-topology-derives-after-the-inventory §2).
    fn derive(
        &self,
        scope: &str,
        stored: &dyn Stored,
    ) -> Result<Vec<(DeriveScope, Derived)>, StoreError> {
        let query = ObservationQuery {
            scope: Some(scope.to_owned()),
        };
        let mut input = DeriveInput {
            scope: scope.to_owned(),
            observations: stored.observations(&query)?,
            ..DeriveInput::default()
        };
        let mut results = Vec::new();
        for deriver in &self.derivers {
            let target = DeriveScope {
                module: deriver.name().to_owned(),
                scope: scope.to_owned(),
            };
            input.earlier = stored.derived(&target)?;
            let derived = deriver.derive(&input);
            input.devices.extend(derived.devices.iter().cloned());
            results.push((target, derived));
        }
        Ok(results)
    }
}

fn validate(batch: &Batch) -> Result<(), IntakeError> {
    for (index, observation) in batch.observations.iter().enumerate() {
        let reason = if observation.id.is_empty() {
            "no identifier"
        } else if observation.scope.is_empty() {
            "no scope"
        } else if Name::new(&observation.scope).is_err() {
            "a scope that is no name"
        } else if observation.subject.is_empty() {
            "no subject"
        } else if observation
            .kind
            .as_ref()
            .is_none_or(|kind| kind.name.is_empty() || kind.version == 0)
        {
            "no kind"
        } else {
            continue;
        };
        return Err(IntakeError::Invalid { index, reason });
    }
    Ok(())
}

impl ObservationIntake for Core {
    /// Stores the batch, then derives each scope of it that is marked, so that what it stored is
    /// listed when it returns (API-subject-data-ends-after-absence §19). A scope of the batch is
    /// derived though the
    /// batch stored nothing of it, where an earlier derivation of it failed.
    fn submit(&self, batch: Batch) -> Result<Receipt, IntakeError> {
        let mut scopes: Vec<String> = batch.observations.iter().map(|o| o.scope.clone()).collect();
        scopes.sort_unstable();
        scopes.dedup();
        let receipt = self.take_in(batch)?;
        for scope in &scopes {
            self.derive_marked(scope)?;
        }
        Ok(receipt)
    }
}

impl RunIntake for Core {
    fn take_in(&self, batch: Batch) -> Result<Receipt, IntakeError> {
        validate(&batch)?;
        let defined = self.repository.scopes()?;
        let undefined = batch.observations.iter().position(|observation| {
            !defined
                .iter()
                .any(|scope| scope.name == observation.scope.as_str())
        });
        if let Some(index) = undefined {
            return Err(IntakeError::Invalid {
                index,
                reason: "a scope not defined",
            });
        }
        let changes = self.repository.append(&batch)?;
        Ok(Receipt {
            stored: changes.stored,
        })
    }

    fn derive_marked(&self, scope: &str) -> Result<bool, StoreError> {
        self.repository
            .derive(scope, &|scope, stored| self.derive(scope, stored))
    }
}

impl Inquiry for Core {
    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, QueryError> {
        Ok(self.repository.devices(filter, page)?)
    }

    /// Reads a placeholder at the filter's end as the topology writes it
    /// ([`placeholder_id`]): split once at its first `:`, a value of the kind address in
    /// canonical form. A placeholder without `:` stays as written.
    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, QueryError> {
        let end = match &filter.end {
            Some(EndDevice::Placeholder(id)) => Some(EndDevice::Placeholder(
                id.split_once(':')
                    .map_or_else(|| id.clone(), |(kind, value)| placeholder_id(kind, value)),
            )),
            end => end.clone(),
        };
        let filter = LinkFilter {
            scope: filter.scope.clone(),
            end,
        };
        Ok(self.repository.links(&filter, page)?)
    }

    fn locations(
        &self,
        filter: &LocationFilter,
        page: Page,
    ) -> Result<Paged<ScopedLocation>, QueryError> {
        Ok(self.repository.locations(filter, page)?)
    }

    fn moves(&self, filter: &LocationFilter, page: Page) -> Result<Paged<ScopedMove>, QueryError> {
        Ok(self.repository.moves(filter, page)?)
    }

    fn scopes(&self) -> Result<Vec<Scope>, QueryError> {
        Ok(self.repository.scopes()?)
    }
}

impl ScopeDefinition for Core {
    fn define_scope(&self, scope: &Scope) -> Result<(), DefineError> {
        let size = size(&scope.ranges);
        if size > SCOPE_LIMIT {
            return Err(DefineError::TooLarge {
                size,
                limit: SCOPE_LIMIT,
            });
        }
        if scope.hop_limit > HOP_LIMIT_BOUND {
            return Err(DefineError::HopLimitOver {
                hop_limit: scope.hop_limit,
                bound: HOP_LIMIT_BOUND,
            });
        }
        Ok(self.repository.define_scope(scope)?)
    }
}

/// How many addresses the ranges hold together, each address once where ranges overlap; saturated
/// at `u128::MAX`.
pub(crate) fn size(ranges: &[AddressRange]) -> u128 {
    let mut sorted = ranges.to_vec();
    sorted.sort_by_key(|range| (range.first().is_ipv6(), range.first()));
    let mut total: u128 = 0;
    let mut reach: Option<AddressRange> = None;
    for range in sorted {
        let overlap = reach.filter(|last| {
            last.first().is_ipv6() == range.first().is_ipv6() && range.first() <= last.last()
        });
        let counted = match overlap {
            Some(last) if range.last() <= last.last() => continue,
            Some(last) => AddressRange::new(last.last(), range.last()).map_or(0, |r| r.size() - 1),
            None => range.size(),
        };
        total = total.saturating_add(counted);
        reach = Some(range);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(first: &str, last: &str) -> AddressRange {
        AddressRange::new(first.parse().unwrap(), last.parse().unwrap()).unwrap()
    }

    // Verifies: API-rest-on-axum-with-tokens
    #[test]
    fn ranges_count_each_address_once() {
        let slash16 = range("10.0.0.0", "10.0.255.255");
        assert_eq!(size(&[slash16]), 65_536);
        assert_eq!(size(&[slash16, slash16]), 65_536);
        assert_eq!(
            size(&[
                range("10.0.0.0", "10.0.0.9"),
                range("10.0.0.5", "10.0.0.14")
            ]),
            15
        );
        assert_eq!(
            size(&[
                range("10.0.0.0", "10.0.0.9"),
                range("10.0.0.10", "10.0.0.10")
            ]),
            11
        );
        // The two share one address, 10.0.0.9, and count it once.
        assert_eq!(
            size(&[
                range("10.0.0.0", "10.0.0.9"),
                range("10.0.0.9", "10.0.0.18")
            ]),
            19
        );
        // A chain of three: the third overlaps the second alone, so the reach must advance.
        assert_eq!(
            size(&[
                range("10.0.0.0", "10.0.0.9"),
                range("10.0.0.5", "10.0.0.14"),
                range("10.0.0.12", "10.0.0.20")
            ]),
            21
        );
        // The second lies inside the first and the third inside the first alone: the reach must
        // stay the first, or the third counts again.
        assert_eq!(
            size(&[
                range("10.0.0.0", "10.0.0.20"),
                range("10.0.0.2", "10.0.0.5"),
                range("10.0.0.10", "10.0.0.15")
            ]),
            21
        );
        // Two of one family with a gap between them neither overlap nor touch, so both count.
        assert_eq!(
            size(&[
                range("10.0.0.0", "10.0.0.9"),
                range("10.0.0.20", "10.0.0.29")
            ]),
            20
        );
        assert_eq!(
            size(&[range("10.0.0.0", "10.0.0.3"), range("::", "::3")]),
            8
        );
        assert_eq!(size(&[range("10.0.0.0", "10.1.255.255")]), 131_072);
        assert_eq!(size(&[]), 0);
        // Across the IPv4-mapped block `::ffff:0:0/96`, which no range holds: the last address
        // below it is `::fffe:ffff:ffff`, the first above it `::1:0:0:0`.
        // Both span the block: 16 below it (fff0 to ffff) and 16 above it (0 to f).
        assert_eq!(
            size(&[
                range("::fffe:ffff:fff0", "::1:0:0:7"),
                range("::fffe:ffff:fff8", "::1:0:0:f")
            ]),
            32
        );
        // One ends below the block: 256 below it (ff00 to ffff) and 16 above it (0 to f).
        assert_eq!(
            size(&[
                range("::fffe:ffff:ff00", "::fffe:ffff:fff7"),
                range("::fffe:ffff:fff0", "::1:0:0:f")
            ]),
            272
        );
        // One starts above the block: 4 below it (fffc to ffff) and 256 above it (0 to ff).
        assert_eq!(
            size(&[
                range("::fffe:ffff:fffc", "::1:0:0:f"),
                range("::1:0:0:8", "::1:0:0:ff")
            ]),
            260
        );
        // The second holds the first, both span the block: 256 below it (ff00 to ffff) and 256
        // above it (0 to ff).
        assert_eq!(
            size(&[
                range("::fffe:ffff:fff0", "::1:0:0:f"),
                range("::fffe:ffff:ff00", "::1:0:0:ff")
            ]),
            512
        );
    }
}
