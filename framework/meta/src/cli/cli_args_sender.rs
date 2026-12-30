use anyhow::{Result, anyhow};
use clap::Args;
use multiversx_sc_snippets::{WalletConfig, WalletError, sdk::wallet::Wallet};
use std::{io::Write, path::PathBuf};

/// Wallet / sender arguments shared by commands that sign transactions.
#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct SenderArgs {
    /// Path to a PEM wallet file.
    #[arg(long, group = "wallet_source")]
    pub pem: Option<PathBuf>,

    /// Path to a JSON keystore wallet file.
    #[arg(long, group = "wallet_source")]
    pub keyfile: Option<PathBuf>,

    /// Keystore password (plain text). If omitted, will prompt interactively.
    #[arg(long = "keystore-password", verbatim_doc_comment)]
    pub keystore_password: Option<String>,

    /// Use a Ledger hardware wallet for signing.
    #[arg(long, group = "wallet_source")]
    pub ledger: bool,

    /// Address index to use on the Ledger device.
    #[arg(long, default_value = "0")]
    pub sender_wallet_index: u32,
}

/// Wallet arguments for the relayer. Mirrors [`SenderArgs`] with a `--relayer-*` prefix.
#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct RelayerArgs {
    /// Bech32 address of the relayer that will pay the gas fees (relayed v3).
    /// The gas limit must include the extra base cost for the relayed operation.
    /// Allows specifying a relayer address without a wallet,
    /// in which case the transaction will remain unsigned by the relayer.
    #[arg(long)]
    pub relayer: Option<String>,

    /// Path to a PEM wallet file for the relayer.
    #[arg(long = "relayer-pem", group = "relayer_source")]
    pub relayer_pem: Option<PathBuf>,

    /// Path to a JSON keystore wallet file for the relayer.
    #[arg(long = "relayer-keyfile", group = "relayer_source")]
    pub relayer_keyfile: Option<PathBuf>,

    /// Relayer keystore password (plain text). If omitted, will prompt interactively.
    #[arg(long = "relayer-keystore-password")]
    pub relayer_keystore_password: Option<String>,
}

/// The wallet given by the sender arguments, or `None` if none of `--pem`, `--keyfile`
/// or `--ledger` is set. Prompts for the keystore password if needed and not given.
pub fn sender_wallet_config(sender: &SenderArgs) -> Option<WalletConfig> {
    if let Some(pem) = &sender.pem {
        Some(WalletConfig::from_pem(pem))
    } else if let Some(keyfile) = &sender.keyfile {
        let password = sender
            .keystore_password
            .clone()
            .unwrap_or_else(get_keystore_password);
        Some(WalletConfig::from_keyfile(keyfile, Some(password)))
    } else if sender.ledger {
        Some(WalletConfig::from_ledger(sender.sender_wallet_index))
    } else {
        None
    }
}

/// The relayer wallet given by the relayer arguments, or `None` if neither
/// `--relayer-pem` nor `--relayer-keyfile` is set.
pub fn relayer_wallet_config(args: &RelayerArgs) -> Option<WalletConfig> {
    if let Some(pem) = &args.relayer_pem {
        Some(WalletConfig::from_pem(pem))
    } else if let Some(keyfile) = &args.relayer_keyfile {
        let password = args
            .relayer_keystore_password
            .clone()
            .unwrap_or_else(get_keystore_password);
        Some(WalletConfig::from_keyfile(keyfile, Some(password)))
    } else {
        None
    }
}

/// Loads the sender wallet from a PEM file, JSON keystore, or Ledger device.
pub fn load_wallet(sender: &SenderArgs) -> Result<Wallet> {
    let config = sender_wallet_config(sender).ok_or_else(|| anyhow!(NO_SENDER_WALLET))?;
    Ok(config.load()?.clone())
}

/// Message for commands that need a sender wallet and were given none.
pub const NO_SENDER_WALLET: &str = "a wallet is required: use --pem, --keyfile, or --ledger";

/// Loads the relayer wallet, returning `None` if no relayer wallet arguments are set.
pub fn load_relayer_wallet(args: &RelayerArgs) -> Result<Option<Wallet>, WalletError> {
    relayer_wallet_config(args)
        .map(|config| config.load().cloned())
        .transpose()
}

pub fn get_keystore_password() -> String {
    print!("Insert password: ");
    std::io::stdout().flush().unwrap();
    rpassword::read_password().unwrap()
}
