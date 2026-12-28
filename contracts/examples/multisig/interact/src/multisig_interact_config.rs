use multiversx_sc_snippets::imports::*;
use serde::Deserialize;

/// General settings for the multisig interact.
#[derive(Debug, Deserialize)]
pub struct GeneralConfig {
    pub contract_path: ConfigPath,
    pub quorum: usize,
    pub wegld_address: Bech32Address,
}

/// Multisig Interact configuration
#[derive(Debug, Deserialize)]
pub struct Config {
    pub connection: ConnectionConfig,
    pub general: GeneralConfig,
    pub wallet: WalletConfig,
    pub board: Vec<WalletConfig>,
}

impl InteractorConfig for Config {
    fn connection(&self) -> &ConnectionConfig {
        &self.connection
    }

    fn register_wallets(&self) -> Result<Vec<Wallet>, WalletError> {
        self.board.iter().map(|w| w.load().cloned()).collect()
    }
}
