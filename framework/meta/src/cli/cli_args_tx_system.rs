use clap::{Args, Subcommand};

use super::cli_args_tx::{GatewayArgs, RelayerArgs, SenderArgs, TxArgs};
use super::cli_args_tx_system_esdt::EsdtCliArgs;

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct SystemCliArgs {
    #[command(subcommand)]
    pub command: SystemCliAction,
}

/// `sc-meta tx system` commands, one per system smart contract.
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum SystemCliAction {
    #[command(about = "Issues and manages ESDT tokens (ESDT system smart contract).")]
    Esdt(EsdtCliArgs),
}

/// Arguments shared by all system SC transactions: connection, sender, relayer, transaction settings.
#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct SystemTxCommonArgs {
    #[command(flatten)]
    pub gateway: GatewayArgs,

    #[command(flatten)]
    pub sender: SenderArgs,

    #[command(flatten)]
    pub relayer: RelayerArgs,

    #[command(flatten)]
    pub tx: TxArgs,
}
