use multiversx_sc_snippets::imports::*;
use serde::{Deserialize, Serialize};

/// Interactor state, saved in `state.toml` (see `Interactor::load_state`)
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    pub governance_address: Option<Bech32Address>,
}

impl State {
    /// Sets the governance address
    pub fn set_governance_address(&mut self, address: Bech32Address) {
        self.governance_address = Some(address);
    }

    /// Returns the governance contract
    pub fn current_governance_address(&self) -> InteractorResult<&Bech32Address> {
        self.governance_address
            .as_ref()
            .ok_or_else(|| InteractorError::setup("no known governance contract, create one first"))
    }
}
