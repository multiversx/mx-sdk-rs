use multiversx_sc_scenario::imports::Bech32Address;
use serde::Deserialize;
use std::{path::PathBuf, sync::OnceLock};

use crate::sdk::{
    test_wallets,
    wallet::{Keystore, Wallet},
};

use super::ConfigPath;
use crate::WalletError;

/// Raw helper used only for serde deserialization.
#[derive(Deserialize)]
struct WalletConfigRaw {
    test_wallet: Option<String>,
    pem: Option<ConfigPath>,
    keyfile: Option<ConfigPath>,
    keystore_password: Option<String>,
    #[serde(default)]
    ledger: bool,
    #[serde(default)]
    ledger_address_index: u32,
    no_sig: Option<String>,
}

/// Wallet configuration embeddable in a TOML/JSON config file.
/// Mirrors `SenderArgs` from the CLI but uses `serde` instead of `clap`.
#[derive(Debug, Deserialize)]
#[serde(from = "WalletConfigRaw")]
pub struct WalletConfig {
    /// Name of a built-in test wallet (e.g. "alice", "bob", "mike").
    /// See `multiversx_sdk::test_wallets::valid_names()` for the full list.
    pub test_wallet: Option<String>,

    /// Path to a PEM wallet file.
    pub pem: Option<PathBuf>,

    /// Path to a JSON keystore wallet file.
    pub keyfile: Option<PathBuf>,

    /// Keystore password (plain text). Required when `keyfile` is set.
    pub keystore_password: Option<String>,

    /// Use the Ledger hardware device for signing.
    pub ledger: bool,

    /// Address index to use on the Ledger device (default: 0).
    pub ledger_address_index: u32,

    /// Bech32 address of a wallet with no signing capability.
    ///
    /// Transactions sent from it carry an all-zero signature, so this is only
    /// usable against networks that accept any signature: shadow forks, and
    /// chain simulators configured to skip signature verification.
    pub no_sig: Option<String>,

    cache: OnceLock<Wallet>,
}

impl From<WalletConfigRaw> for WalletConfig {
    fn from(raw: WalletConfigRaw) -> Self {
        WalletConfig {
            test_wallet: raw.test_wallet,
            pem: raw.pem.map(Into::into),
            keyfile: raw.keyfile.map(Into::into),
            keystore_password: raw.keystore_password,
            ledger: raw.ledger,
            ledger_address_index: raw.ledger_address_index,
            no_sig: raw.no_sig,
            cache: OnceLock::new(),
        }
    }
}

impl WalletConfig {
    /// A config with no wallet source set. Callers fill in exactly one.
    fn blank() -> Self {
        WalletConfig {
            test_wallet: None,
            pem: None,
            keyfile: None,
            keystore_password: None,
            ledger: false,
            ledger_address_index: 0,
            no_sig: None,
            cache: OnceLock::new(),
        }
    }

    /// Creates a `WalletConfig` from a built-in test wallet name.
    pub fn from_test_wallet(name: impl Into<String>) -> Self {
        WalletConfig {
            test_wallet: Some(name.into()),
            ..Self::blank()
        }
    }

    /// Creates a `WalletConfig` from a PEM file path.
    pub fn from_pem(path: impl Into<PathBuf>) -> Self {
        WalletConfig {
            pem: Some(path.into()),
            ..Self::blank()
        }
    }

    /// Creates a `WalletConfig` from a JSON keystore file and its password.
    ///
    /// Loading fails with [`WalletError::MissingPassword`] if the password is `None`.
    pub fn from_keyfile(path: impl Into<PathBuf>, password: Option<String>) -> Self {
        WalletConfig {
            keyfile: Some(path.into()),
            keystore_password: password,
            ..Self::blank()
        }
    }

    /// Creates a `WalletConfig` that signs with a Ledger device, at the given address index.
    pub fn from_ledger(address_index: u32) -> Self {
        WalletConfig {
            ledger: true,
            ledger_address_index: address_index,
            ..Self::blank()
        }
    }

    /// Creates a `WalletConfig` from a bech32 address, with no signing capability.
    ///
    /// Only usable on networks that accept any signature, see
    /// [`WalletConfig::no_sig`].
    pub fn from_no_sig(address: impl Into<String>) -> Self {
        WalletConfig {
            no_sig: Some(address.into()),
            ..Self::blank()
        }
    }

    /// Loads the wallet and caches it; later calls return the cached wallet.
    ///
    /// Priority: `test_wallet` > `pem` > `keyfile` > `ledger` > `no_sig`.
    /// A failed load is not cached: the next call tries again.
    pub fn load(&self) -> Result<&Wallet, WalletError> {
        if let Some(wallet) = self.cache.get() {
            return Ok(wallet);
        }
        let wallet = self.load_wallet()?;
        Ok(self.cache.get_or_init(|| wallet))
    }

    /// Returns the wallet, loading it on first use.
    ///
    /// Wallets listed in [`InteractorConfig::register_wallets`](crate::InteractorConfig::register_wallets)
    /// are loaded when the config is, so this only loads, and can only fail, for the others.
    ///
    /// # Panics
    ///
    /// Panics if loading fails. See [`WalletConfig::load`].
    pub fn wallet(&self) -> &Wallet {
        self.load().unwrap_or_else(|err| panic!("{err}"))
    }

    /// Returns the on-chain address derived from this wallet config.
    ///
    /// # Panics
    ///
    /// Panics if loading fails, like [`WalletConfig::wallet`].
    pub fn address(&self) -> Bech32Address {
        self.wallet().to_bech32()
    }

    fn load_wallet(&self) -> Result<Wallet, WalletError> {
        if let Some(name) = &self.test_wallet {
            test_wallets::by_name(name.as_str())
                .ok_or_else(|| WalletError::UnknownTestWallet { name: name.clone() })
        } else if let Some(pem) = &self.pem {
            Wallet::from_pem_file(pem).map_err(|source| WalletError::Pem {
                path: pem.clone(),
                source,
            })
        } else if let Some(keyfile) = &self.keyfile {
            let password =
                self.keystore_password
                    .as_deref()
                    .ok_or_else(|| WalletError::MissingPassword {
                        path: keyfile.clone(),
                    })?;
            let keystore =
                Keystore::from_file(keyfile).map_err(|source| WalletError::Keystore {
                    path: keyfile.clone(),
                    source,
                })?;
            keystore
                .decrypt_wallet(password)
                .map_err(|source| WalletError::Decrypt {
                    path: keyfile.clone(),
                    source,
                })
        } else if self.ledger {
            self.load_ledger_wallet()
        } else if let Some(address) = &self.no_sig {
            Bech32Address::try_from_bech32_string(address.clone())
                .map(Wallet::from)
                .map_err(|source| WalletError::InvalidAddress {
                    address: address.clone(),
                    source,
                })
        } else {
            Err(WalletError::NoSource)
        }
    }

    #[cfg(feature = "ledger")]
    fn load_ledger_wallet(&self) -> Result<Wallet, WalletError> {
        use crate::sdk::wallet::ledger::LedgerApp;

        let ledger_error = |err| WalletError::Ledger(Box::new(err));
        let mut app = LedgerApp::new().map_err(ledger_error)?;
        let bech32_str = app
            .get_address(self.ledger_address_index)
            .map_err(ledger_error)?;
        let bech32_addr = Bech32Address::try_from_bech32_string(bech32_str).map_err(|err| {
            WalletError::Ledger(format!("the device returned an invalid address: {err}").into())
        })?;
        Ok(Wallet::new_ledger(
            bech32_addr.address,
            bech32_addr.hrp,
            self.ledger_address_index,
        ))
    }

    #[cfg(not(feature = "ledger"))]
    fn load_ledger_wallet(&self) -> Result<Wallet, WalletError> {
        Err(WalletError::LedgerUnsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALICE: &str = "erd1qyu5wthldzr8wx5c9ucg8kjagg0jfs53s8nr3zpz3hypefsdd8ssycr6th";

    #[test]
    fn from_no_sig_yields_an_unsigned_wallet() {
        let config = WalletConfig::from_no_sig(ALICE);

        assert_eq!(config.address(), Bech32Address::from_bech32_str(ALICE));
        assert!(!config.wallet().can_sign());
    }

    #[test]
    fn no_sig_can_be_deserialized_from_toml() {
        let config: WalletConfig = toml::from_str(&format!("no_sig = '{ALICE}'")).unwrap();

        assert_eq!(config.no_sig.as_deref(), Some(ALICE));
        assert_eq!(config.address(), Bech32Address::from_bech32_str(ALICE));
        assert!(!config.wallet().can_sign());
    }

    #[test]
    fn test_wallet_takes_priority_over_no_sig() {
        let config: WalletConfig =
            toml::from_str(&format!("test_wallet = 'alice'\nno_sig = '{ALICE}'")).unwrap();

        assert_eq!(config.address(), Bech32Address::from_bech32_str(ALICE));
        assert!(config.wallet().can_sign());
    }
}
