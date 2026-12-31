use multiversx_sc_snippets::imports::*;

/// The delegation contract the interactor works with.
#[derive(Debug, Default)]
pub struct State {
    pub delegation_address: Option<Bech32Address>,
}

impl State {
    /// Sets the delegation address
    pub fn set_delegation_address(&mut self, address: Bech32Address) {
        self.delegation_address = Some(address);
    }

    /// Returns the delegation contract
    pub fn current_delegation_address(&self) -> InteractorResult<&Bech32Address> {
        self.delegation_address
            .as_ref()
            .ok_or_else(|| InteractorError::setup("no known delegation contract, create one first"))
    }
}
