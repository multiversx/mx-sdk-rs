use clap::{Args, Subcommand};

use super::cli_args_tx::GatewayArgs;
use super::cli_args_tx_system::{SystemCommandArgs, SystemTxCommonArgs};

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct GovernanceCliArgs {
    #[command(subcommand)]
    pub command: GovernanceCliAction,
}

/// `sc-meta tx system governance` commands.
// Parsed once, so the size of the query variants does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum GovernanceCliAction {
    #[command(
        name = "view-config",
        about = "View the governance config (query, no wallet required)"
    )]
    ViewConfig(GovernanceQueryArgs),

    #[command(
        name = "view-proposal",
        about = "View a proposal (query, no wallet required)"
    )]
    ViewProposal(ViewProposalArgs),

    #[command(
        name = "propose",
        about = "Submit a proposal, paying the proposal fee from the governance config"
    )]
    Propose(ProposeArgs),

    #[command(name = "vote", about = "Vote on a proposal")]
    Vote(VoteArgs),

    #[command(
        name = "delegate-vote",
        about = "Vote on behalf of a delegator (only allowed for delegation and liquid staking contracts)"
    )]
    DelegateVote(DelegateVoteArgs),
}

impl GovernanceCliAction {
    pub fn args(&self) -> SystemCommandArgs<'_> {
        match self {
            GovernanceCliAction::ViewConfig(args) => SystemCommandArgs::Query(&args.gateway),
            GovernanceCliAction::ViewProposal(args) => SystemCommandArgs::Query(&args.gateway),
            GovernanceCliAction::Propose(args) => SystemCommandArgs::Tx(&args.common),
            GovernanceCliAction::Vote(args) => SystemCommandArgs::Tx(&args.common),
            GovernanceCliAction::DelegateVote(args) => SystemCommandArgs::Tx(&args.common),
        }
    }
}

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
pub struct GovernanceQueryArgs {
    #[command(flatten)]
    pub gateway: GatewayArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct ViewProposalArgs {
    /// Proposal nonce
    #[arg(long = "proposal")]
    pub proposal_nonce: u64,

    #[command(flatten)]
    pub gateway: GatewayArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct ProposeArgs {
    /// Git commit hash, 40 hex characters
    #[arg(long = "commit-hash")]
    pub commit_hash: String,

    /// First epoch of the vote
    #[arg(long = "start-epoch")]
    pub start_vote_epoch: u64,

    /// Last epoch of the vote
    #[arg(long = "end-epoch")]
    pub end_vote_epoch: u64,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct VoteArgs {
    /// Proposal nonce
    #[arg(long = "proposal")]
    pub proposal_nonce: u64,

    /// The vote
    #[arg(long = "vote", value_parser = ["yes", "no", "abstain", "veto"])]
    pub vote: String,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct DelegateVoteArgs {
    /// Proposal nonce
    #[arg(long = "proposal")]
    pub proposal_nonce: u64,

    /// The vote
    #[arg(long = "vote", value_parser = ["yes", "no", "abstain", "veto"])]
    pub vote: String,

    /// Bech32 address of the delegator voting
    #[arg(long = "voter")]
    pub voter: String,

    /// Voting power of the delegator, in EGLD atto-units
    #[arg(long = "stake")]
    pub stake: u128,

    #[command(flatten)]
    pub common: SystemTxCommonArgs,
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
