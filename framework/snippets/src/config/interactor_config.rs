use std::path::Path;

use crate::{FileError, WalletError, sdk::wallet::Wallet};

use super::ConnectionConfig;

/// Trait implemented by a contract-specific `Config` struct to provide initialization
/// details to the interactor.
///
/// The `InteractorBase` calls `connection()` to configure the gateway and calls
/// `register_wallets()` to register every wallet that will sign transactions.
pub trait InteractorConfig {
    /// Returns the connection settings (gateway URI, chain type).
    fn connection(&self) -> &ConnectionConfig;

    /// Returns the wallets to be registered with the interactor during setup.
    ///
    /// Load them with [`WalletConfig::load`](crate::WalletConfig::load), so that a wallet
    /// that cannot be loaded makes loading the config fail, with [`WalletError`].
    ///
    /// Optional — defaults to no wallets. Additional wallets can always be
    /// registered manually on the interactor after construction.
    fn register_wallets(&self) -> Result<Vec<Wallet>, WalletError> {
        Ok(Vec::new())
    }
}

/// A bare [`ConnectionConfig`] can be used directly as an [`InteractorConfig`]
/// when no wallets or custom directory are needed.
impl InteractorConfig for ConnectionConfig {
    fn connection(&self) -> &ConnectionConfig {
        self
    }
}

/// Deserializes a TOML config file into a value of type `C`.
///
/// While parsing, relative wallet paths (PEM files, keystores) are resolved
/// against the config file's directory.
pub fn load_toml_config<C>(config_path: &Path) -> Result<C, FileError>
where
    C: InteractorConfig + serde::de::DeserializeOwned,
{
    use super::config_path::ConfigPath;

    let content = std::fs::read_to_string(config_path).map_err(|source| FileError::Read {
        path: config_path.to_path_buf(),
        source,
    })?;

    let base_dir = config_path.parent().map(|p| p.to_path_buf());
    ConfigPath::set_config_base_dir(base_dir);
    let result = toml::from_str(&content);
    ConfigPath::set_config_base_dir(None);

    result.map_err(|source| FileError::Parse {
        path: config_path.to_path_buf(),
        source: Box::new(source),
    })
}
