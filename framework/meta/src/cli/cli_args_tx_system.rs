use clap::{Args, Subcommand};

use super::cli_args_tx::{GatewayArgs, RelayerArgs, SenderArgs, TxArgs};
use super::cli_args_tx_system_delegation::{DelegationCliArgs, DelegationManagerCliArgs};
use super::cli_args_tx_system_esdt::EsdtCliArgs;
use super::cli_args_tx_system_governance::GovernanceCliArgs;
use super::cli_args_tx_system_validator::ValidatorCliArgs;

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

    #[command(
        name = "delegation-manager",
        about = "Creates staking providers (delegation manager system smart contract)."
    )]
    DelegationManager(DelegationManagerCliArgs),

    #[command(about = "Interacts with a delegation contract (staking provider).")]
    Delegation(DelegationCliArgs),

    #[command(
        about = "Submits and votes on governance proposals (governance system smart contract)."
    )]
    Governance(GovernanceCliArgs),

    #[command(about = "Stakes validator nodes (validator system smart contract).")]
    Validator(ValidatorCliArgs),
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

/// What a system SC command needs to connect: a transaction needs a wallet, a query only the gateway.
pub enum SystemCommandArgs<'a> {
    Tx(&'a SystemTxCommonArgs),
    Query(&'a GatewayArgs),
}
