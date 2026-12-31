use std::path::PathBuf;

use clap::{ArgGroup, Args, Subcommand};

use super::cli_args_tx_system::{SystemCommandArgs, SystemTxCommonArgs};

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct ValidatorCliArgs {
    #[command(subcommand)]
    pub command: ValidatorCliAction,
}

/// `sc-meta tx system validator` commands.
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum ValidatorCliAction {
    #[command(
        name = "stake",
        about = "Stake nodes, with the sender as owner: one key and signature, or all keys of a validators PEM"
    )]
    Stake(StakeArgs),
}

impl ValidatorCliAction {
    pub fn args(&self) -> SystemCommandArgs<'_> {
        match self {
            ValidatorCliAction::Stake(args) => SystemCommandArgs::Tx(&args.common),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
#[command(group(ArgGroup::new("node_keys").required(true).args(["bls_key", "validators_pem"])))]
pub struct StakeArgs {
    /// BLS key of the node to stake, hex-encoded
    #[arg(long = "bls-key", requires = "bls_signature")]
    pub bls_key: Option<String>,

    /// BLS signature of the sender address, by the node key, hex-encoded
    #[arg(long = "bls-signature", requires = "bls_key")]
    pub bls_signature: Option<String>,

    /// Validators PEM file: stakes all its keys, each signing the sender address.
    /// Needs sc-meta built with the `bls` feature.
    #[arg(long = "validators-pem")]
    pub validators_pem: Option<PathBuf>,

    /// Amount to stake per node, in EGLD atto-units (2500 EGLD on mainnet)
    #[arg(long = "amount")]
    pub amount: u128,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}
