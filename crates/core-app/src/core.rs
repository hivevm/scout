use std::sync::Arc;

use core_model::{Batch, Device};

use crate::derive::{DeriveInput, DeriveScope, Derived, Deriver};
use crate::error::{IntakeError, QueryError, StoreError};
use crate::ports::{
    Changes, DeviceFilter, Inquiry, ObservationIntake, ObservationQuery, Page, Paged, Receipt,
    Repository, Stored,
};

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
}
