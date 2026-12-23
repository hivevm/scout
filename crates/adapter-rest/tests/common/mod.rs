//! The ports of the adapter's tests: they list nothing and keep tokens in memory.

use std::sync::{Arc, Mutex};

use adapter_rest::{Services, create_token};
use core_app::{
    DefineError, DeviceFilter, Inquiry, IntakeError, LinkFilter, ObservationIntake, Page, Paged,
    QueryError, Receipt, Role, ScopeDefinition, ScopedLink, StoreError, Token, TokenChange,
    TokenHash, Tokens,
};
use core_model::{Batch, Device, Scope};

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

    fn revoke_token(&self, _: &str) -> Result<TokenChange, StoreError> {
        Ok(TokenChange::Unknown)
    }

    fn delete_token(&self, _: &str) -> Result<TokenChange, StoreError> {
        Ok(TokenChange::Unknown)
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
        tokens: stub,
    };
    (services, secret.expose().to_owned())
}
