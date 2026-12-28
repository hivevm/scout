//! The ports of the adapter's tests: they list nothing and keep tokens in memory.

use std::sync::{Arc, Mutex};

use adapter_rest::{Services, create_token};
use core_app::{
    CredentialEntry, CredentialError, Credentials, DefineError, DeviceFilter, Inquiry, IntakeError,
    LinkFilter, ObservationIntake, Page, Paged, QueryError, Receipt, Role, RunError, RunStatus,
    Runs, ScopeDefinition, ScopedLink, StoreError, Token, TokenChange, TokenHash, Tokens,
};
use core_model::{AddressRange, Batch, Credential, Device, Scope};

/// Ports that list nothing and keep tokens in memory.
#[derive(Default)]
pub struct Stub {
    tokens: Mutex<Vec<Token>>,
}

impl Inquiry for Stub {
    fn devices(&self, _: &DeviceFilter, _: Page) -> Result<Paged<Device>, QueryError> {
        Ok(Paged {
            items: Vec::new(),
            total: 0,
        })
    }

    fn links(&self, _: &LinkFilter, _: Page) -> Result<Paged<ScopedLink>, QueryError> {
        Ok(Paged {
            items: Vec::new(),
            total: 0,
        })
    }

    fn locations(
        &self,
        _: &core_app::LocationFilter,
        _: Page,
    ) -> Result<Paged<core_app::ScopedLocation>, QueryError> {
        Ok(Paged {
            items: Vec::new(),
            total: 0,
        })
    }

    fn moves(
        &self,
        _: &core_app::LocationFilter,
        _: Page,
    ) -> Result<Paged<core_app::ScopedMove>, QueryError> {
        Ok(Paged {
            items: Vec::new(),
            total: 0,
        })
    }

    fn scopes(&self) -> Result<Vec<Scope>, QueryError> {
        Ok(Vec::new())
    }
}

impl ScopeDefinition for Stub {
    fn define_scope(&self, _: &Scope) -> Result<(), DefineError> {
        Ok(())
    }
}

impl ObservationIntake for Stub {
    fn submit(&self, _: Batch) -> Result<Receipt, IntakeError> {
        Ok(Receipt::default())
    }
}

impl Tokens for Stub {
    fn add_token(&self, token: &Token) -> Result<bool, StoreError> {
        self.tokens.lock().unwrap().push(token.clone());
        Ok(true)
    }

    fn token(&self, hash: &TokenHash) -> Result<Option<Token>, StoreError> {
        let tokens = self.tokens.lock().unwrap();
        Ok(tokens.iter().find(|t| &t.hash == hash).cloned())
    }

    fn tokens(&self) -> Result<Vec<Token>, StoreError> {
        Ok(self.tokens.lock().unwrap().clone())
    }

    fn revoke_token(&self, _: &core_model::Name) -> Result<TokenChange, StoreError> {
        Ok(TokenChange::Unknown)
    }

    fn delete_token(&self, _: &core_model::Name) -> Result<TokenChange, StoreError> {
        Ok(TokenChange::Unknown)
    }
}

impl Runs for Stub {
    fn start(&self, scope: &str, _: Option<Vec<AddressRange>>) -> Result<RunStatus, RunError> {
        Err(RunError::UnknownScope(scope.to_owned()))
    }

    fn status(&self, _: &str) -> Option<RunStatus> {
        None
    }
}

impl Credentials for Stub {
    fn add_credential(
        &self,
        _: &str,
        _: &str,
        _: &Credential,
    ) -> Result<CredentialEntry, CredentialError> {
        Err(CredentialError::Unknown)
    }

    fn replace_credential(
        &self,
        _: &str,
        _: &str,
        _: &Credential,
    ) -> Result<CredentialEntry, CredentialError> {
        Err(CredentialError::Unknown)
    }

    fn delete_credential(&self, _: &str) -> Result<(), CredentialError> {
        Err(CredentialError::Unknown)
    }

    fn credentials(&self) -> Result<Vec<CredentialEntry>, StoreError> {
        Ok(Vec::new())
    }
}

/// The ports on a stub, and the secret of a reader's token it keeps.
pub fn services() -> (Services, String) {
    let stub = Arc::new(Stub::default());
    let secret = create_token(&*stub, "reader", Role::Read).unwrap();
    let services = Services {
        inquiry: stub.clone(),
        scopes: stub.clone(),
        intake: stub.clone(),
        tokens: stub.clone(),
        credentials: stub.clone(),
        runs: stub,
    };
    (services, secret.expose().to_owned())
}
