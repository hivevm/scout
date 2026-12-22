use std::sync::Arc;

use core_model::{Batch, Device};

use crate::derive::{DeriveInput, DeriveScope, Deriver};
use crate::error::{IntakeError, QueryError};
use crate::ports::{
    DeviceFilter, Inquiry, ObservationIntake, ObservationQuery, Page, Paged, Receipt, Repository,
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

    fn derive(&self, scope: &str) -> Result<(), IntakeError> {
        let query = ObservationQuery {
            scope: Some(scope.to_owned()),
        };
        let input = DeriveInput {
            scope: scope.to_owned(),
            observations: self.repository.observations(&query)?,
        };
        for deriver in &self.derivers {
            let target = DeriveScope {
                module: deriver.name().to_owned(),
                scope: scope.to_owned(),
            };
            self.repository
                .replace_derived(&target, deriver.derive(&input))?;
        }
        Ok(())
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
        let changes = self.repository.append(&batch)?;
        for scope in &changes.scopes {
            self.derive(scope)?;
        }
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
