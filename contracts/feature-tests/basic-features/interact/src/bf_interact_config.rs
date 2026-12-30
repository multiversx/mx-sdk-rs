use multiversx_sc_snippets::imports::*;
use serde::Deserialize;

/// Basic Features Interact configuration
#[derive(Debug, Deserialize)]
pub struct Config {
    pub connection: ConnectionConfig,
    pub wallet: WalletConfig,
}

impl InteractorConfig for Config {
    fn connection(&self) -> &ConnectionConfig {
        &self.connection
    }

    fn register_wallets(&self) -> Result<Vec<Wallet>, WalletError> {
        Ok(vec![self.wallet.load()?.clone()])
    }
}
