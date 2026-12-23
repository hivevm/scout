use std::sync::Arc;

use core_model::{AddressRange, Batch, Device, Scope};

use crate::derive::{DeriveInput, DeriveScope, Derived, Deriver};
use crate::error::{DefineError, IntakeError, QueryError, StoreError};
use crate::ports::{
    Changes, DeviceFilter, Inquiry, LinkFilter, ObservationIntake, ObservationQuery, Page, Paged,
    Receipt, Repository, SCOPE_LIMIT, ScopeDefinition, ScopedLink, Stored, is_valid_name,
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

    /// The results of every domain module for each scope that changed, derived from the
    /// observations and the module's own earlier results there, both read from the unit of work
    /// that stored the changes (ARC-derivers-read-their-earlier-results §1, §2). The modules derive
    /// in the order given, each with the devices the modules before it derived for the scope
    /// (ARC-topology-derives-after-the-inventory §2).
    fn derive(
        &self,
        changes: &Changes,
        stored: &dyn Stored,
    ) -> Result<Vec<(DeriveScope, Derived)>, StoreError> {
        let mut results = Vec::new();
        for scope in &changes.scopes {
            let query = ObservationQuery {
                scope: Some(scope.clone()),
            };
            let mut input = DeriveInput {
                scope: scope.clone(),
                observations: stored.observations(&query)?,
                ..DeriveInput::default()
            };
            for deriver in &self.derivers {
                let target = DeriveScope {
                    module: deriver.name().to_owned(),
                    scope: scope.clone(),
                };
                input.earlier = stored.derived(&target)?;
                let derived = deriver.derive(&input);
                input.devices.extend(derived.devices.iter().cloned());
                results.push((target, derived));
            }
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
    fn submit(&self, batch: Batch) -> Result<Receipt, IntakeError> {
        validate(&batch)?;
        let changes = self
            .repository
            .append(&batch, &|changes, stored| self.derive(changes, stored))?;
        Ok(Receipt {
            stored: changes.stored,
        })
    }
}

impl Inquiry for Core {
    fn devices(&self, filter: &DeviceFilter, page: Page) -> Result<Paged<Device>, QueryError> {
        Ok(self.repository.devices(filter, page)?)
    }

    fn links(&self, filter: &LinkFilter, page: Page) -> Result<Paged<ScopedLink>, QueryError> {
        Ok(self.repository.links(filter, page)?)
    }

    fn scopes(&self) -> Result<Vec<Scope>, QueryError> {
        Ok(self.repository.scopes()?)
    }
}

impl ScopeDefinition for Core {
    fn define_scope(&self, scope: &Scope) -> Result<(), DefineError> {
        if !is_valid_name(&scope.name) {
            return Err(DefineError::InvalidName);
        }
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
        assert_eq!(
            size(&[range("10.0.0.0", "10.0.0.3"), range("::", "::3")]),
            8
        );
        assert_eq!(size(&[range("10.0.0.0", "10.1.255.255")]), 131_072);
        assert_eq!(size(&[]), 0);
    }
}
