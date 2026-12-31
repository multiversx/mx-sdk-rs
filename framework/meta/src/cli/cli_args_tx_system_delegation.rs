use std::path::PathBuf;

use clap::{ArgAction, ArgGroup, Args, Subcommand};

use super::cli_args_tx::GatewayArgs;
use super::cli_args_tx_system::{SystemCommandArgs, SystemTxCommonArgs};

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct DelegationManagerCliArgs {
    #[command(subcommand)]
    pub command: DelegationManagerCliAction,
}

/// `sc-meta tx system delegation-manager` commands.
// Parsed once, so the size of the query variant does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum DelegationManagerCliAction {
    #[command(name = "create", about = "Create new delegation contract")]
    Create(CreateArgs),
    #[command(
        name = "get-address",
        about = "Get all contract addresses (query, no wallet required)"
    )]
    GetAllContractAddresses(DelegationQueryArgs),
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct DelegationCliArgs {
    /// Bech32 address of the delegation contract.
    pub contract: String,

    #[command(subcommand)]
    pub command: DelegationCliAction,
}

/// `sc-meta tx system delegation <contract>` commands.
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum DelegationCliAction {
    #[command(
        name = "get-node-states",
        about = "Get all node states (query, no wallet required)"
    )]
    GetAllNodeStates(DelegationQueryArgs),
    #[command(
        name = "set-metadata",
        about = "Store information that identifies the staking provider"
    )]
    SetMetadata(MetadataArgs),
    #[command(name = "service-fee", about = "Change the service fee")]
    ChangeServiceFee(ServiceFeeArgs),
    #[command(
        name = "set-automatic-activation",
        about = "Enable or disable automatic activation"
    )]
    SetAutomaticActivation(SetAutomaticActivationArgs),
    #[command(
        name = "modify-total-delegation-cap",
        about = "Modify the total delegation cap of the delegation contract"
    )]
    ModifyTotalDelegationCap(ModifyTotalDelegationCapArgs),
    #[command(
        name = "add-node",
        about = "Add nodes to the delegation contract: one key and signature, or all keys of a validators PEM"
    )]
    AddNode(AddNodeArgs),
    #[command(name = "stake-node", about = "Stake a node in the delegation contract")]
    StakeNode(NodeArgs),
    #[command(
        name = "unstake-node",
        about = "Unstake a node in the delegation contract"
    )]
    UnstakeNode(NodeArgs),
    #[command(
        name = "restake-node",
        about = "Validator nodes that have been unstaked can be restaked"
    )]
    RestakeNode(NodeArgs),
    #[command(
        name = "unbond-node",
        about = "Nodes that have been unstaked can be completely deactivate"
    )]
    UnbondNode(NodeArgs),
    #[command(name = "remove-node", about = "Inactive nodes can be removed")]
    RemoveNode(NodeArgs),
    #[command(
        name = "unjail-node",
        about = "Unjail a node in the delegation contract (2.5 EGLD per node)"
    )]
    UnjailNode(NodeArgs),
    #[command(name = "delegate", about = "Delegate funds, from the sender")]
    Delegate(DelegateArgs),
    #[command(
        name = "claim-rewards",
        about = "Claim the rewards of the sender, as delegator"
    )]
    ClaimRewards(SenderTxArgs),
    #[command(
        name = "redelegate-rewards",
        about = "Redelegate the rewards of the sender, as delegator"
    )]
    RedelegateRewards(SenderTxArgs),
    #[command(
        name = "undelegate",
        about = "Undelegate funds of the sender from a delegation contract"
    )]
    UndelegateFunds(DelegateArgs),
    #[command(
        name = "withdraw",
        about = "Withdraw undelegated funds of the sender from a delegation contract"
    )]
    Withdraw(SenderTxArgs),
    #[command(
        name = "check-cap",
        about = "Set the check cap on redelegate rewards flag"
    )]
    SetCheckCapOnRedelegateRewards(SetCheckCapOnRedelegateRewardsArgs),
}

impl DelegationManagerCliAction {
    pub fn args(&self) -> SystemCommandArgs<'_> {
        match self {
            DelegationManagerCliAction::Create(args) => SystemCommandArgs::Tx(&args.common),
            DelegationManagerCliAction::GetAllContractAddresses(args) => {
                SystemCommandArgs::Query(&args.gateway)
            }
        }
    }
}

impl DelegationCliAction {
    pub fn args(&self) -> SystemCommandArgs<'_> {
        match self {
            DelegationCliAction::GetAllNodeStates(args) => SystemCommandArgs::Query(&args.gateway),
            DelegationCliAction::SetMetadata(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::ChangeServiceFee(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::SetAutomaticActivation(args) => {
                SystemCommandArgs::Tx(&args.common)
            }
            DelegationCliAction::ModifyTotalDelegationCap(args) => {
                SystemCommandArgs::Tx(&args.common)
            }
            DelegationCliAction::AddNode(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::StakeNode(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::UnstakeNode(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::RestakeNode(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::UnbondNode(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::RemoveNode(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::UnjailNode(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::Delegate(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::ClaimRewards(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::RedelegateRewards(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::UndelegateFunds(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::Withdraw(args) => SystemCommandArgs::Tx(&args.common),
            DelegationCliAction::SetCheckCapOnRedelegateRewards(args) => {
                SystemCommandArgs::Tx(&args.common)
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct DelegationQueryArgs {
    #[command(flatten)]
    pub gateway: GatewayArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct SenderTxArgs {
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct CreateArgs {
    /// Total delegation cap, in EGLD atto-units (0 for no cap)
    #[arg(long = "total")]
    pub total_delegation_cap: u128,

    /// Service fee, in hundredths of a percent (e.g. 1000 for 10%)
    #[arg(long = "fee")]
    pub service_fee: u64,

    /// Initial deposit, in EGLD atto-units (the minimum is 1250 EGLD on mainnet)
    #[arg(long = "amount", default_value = "1250000000000000000000")]
    pub amount: u128,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct MetadataArgs {
    /// Name of the staking provider
    #[arg(long = "name")]
    pub name: String,

    /// Website of the staking provider
    #[arg(long = "website")]
    pub website: String,

    /// Github identity of the staking provider
    #[arg(long = "identifier")]
    pub identifier: String,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct ServiceFeeArgs {
    /// Service fee, in hundredths of a percent (e.g. 1000 for 10%)
    #[arg(long = "fee")]
    pub fee: u64,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct SetAutomaticActivationArgs {
    /// Automatic activation flag (true or false)
    #[arg(long = "activation", action = ArgAction::Set)]
    pub automatic_activation: bool,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct ModifyTotalDelegationCapArgs {
    /// New total delegation cap, in EGLD atto-units (0 for no cap)
    #[arg(long = "cap")]
    pub total_delegation_cap: u128,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
#[command(group(ArgGroup::new("node_keys").required(true).args(["public_key", "validators_pem"])))]
pub struct AddNodeArgs {
    /// Public BLS key of the node in hex format
    #[arg(long = "public-key", requires = "verified_message")]
    pub public_key: Option<String>,

    /// Verified message: the delegation contract address, signed with the secret BLS key of the node (hex)
    #[arg(long = "verified-message", requires = "public_key")]
    pub verified_message: Option<String>,

    /// Validators PEM file: adds all its keys, each signing the delegation contract address.
    /// Needs sc-meta built with the `bls` feature.
    #[arg(long = "validators-pem")]
    pub validators_pem: Option<PathBuf>,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct NodeArgs {
    /// Public BLS key of the node in hex format
    #[arg(long = "public-key")]
    pub public_key: String,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct DelegateArgs {
    /// Amount, in EGLD atto-units (minimum 1 EGLD)
    #[arg(long = "egld-amount")]
    pub egld: u128,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct SetCheckCapOnRedelegateRewardsArgs {
    /// Check cap on redelegate rewards flag (true or false)
    #[arg(long = "check-cap", action = ArgAction::Set)]
    pub check_cap_redelegate_rewards: bool,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}
