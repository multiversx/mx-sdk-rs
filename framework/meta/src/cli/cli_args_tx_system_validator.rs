use clap::{Args, Subcommand};

use super::cli_args_tx_system::{SystemCommandArgs, SystemTxCommonArgs};

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct ValidatorCliArgs {
    #[command(subcommand)]
    pub command: ValidatorCliAction,
}

/// `sc-meta tx system validator` commands.
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum ValidatorCliAction {
    #[command(name = "stake", about = "Stake a node, with the sender as owner")]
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
pub struct StakeArgs {
    /// BLS key of the node to stake, hex-encoded
    #[arg(long = "bls-key")]
    pub bls_key: String,

    /// BLS signature of the sender address, by the node key, hex-encoded
    #[arg(long = "bls-signature")]
    pub bls_signature: String,

    /// Amount to stake, in EGLD atto-units (2500 EGLD per node on mainnet)
    #[arg(long = "amount")]
    pub amount: u128,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}
