use clap::{Args, Subcommand};
use multiversx_sc_snippets::imports::RustBigUint;

use super::cli_args_tx_system::SystemTxCommonArgs;

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct EsdtCliArgs {
    #[command(subcommand)]
    pub command: EsdtCliAction,
}

/// `sc-meta tx system esdt` commands.
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum EsdtCliAction {
    #[command(
        name = "issue-token",
        about = "Registers a token of any type and grants all roles to the sender"
    )]
    IssueToken(IssueTokenArgs),
    #[command(name = "mint", about = "Mints fungible tokens")]
    Mint(MintArgs),
    #[command(name = "set-roles", about = "Sets roles")]
    SetRoles(SetRolesArgs),
    #[command(name = "burn", about = "Burns fungible tokens")]
    Burn(BurnArgs),
    #[command(name = "pause-token", about = "Pauses a fungible token")]
    PauseToken(PauseTokenArgs),
    #[command(name = "unpause-token", about = "Unpauses a fungible token")]
    UnpauseToken(PauseTokenArgs),
    #[command(
        name = "freeze-token",
        about = "Freezes a fungible token for an address"
    )]
    FreezeToken(FreezeTokenArgs),
    #[command(
        name = "unfreeze-token",
        about = "Unfreezes a fungible token for an address"
    )]
    UnfreezeToken(FreezeTokenArgs),
    #[command(
        name = "freeze-nft",
        about = "Freezes a non-fungible token for an address"
    )]
    FreezeNFT(FreezeNFTArgs),
    #[command(
        name = "unfreeze-nft",
        about = "Unfreezes a non-fungible token for an address"
    )]
    UnfreezeNFT(FreezeNFTArgs),
    #[command(name = "wipe-token", about = "Wipes a fungible token for an address")]
    WipeToken(WipeTokenArgs),
    #[command(name = "wipe-nft", about = "Wipes a non-fungible token for an address")]
    WipeNFT(WipeNFTArgs),
    #[command(name = "issue-nft-collection", about = "Create a NFT Collection")]
    IssueNFTCollection(IssueNftCollectionArgs),
    #[command(name = "create-nft", about = "Issue a NFT")]
    CreateNFT(CreateNFTArgs),
    #[command(
        name = "issue-fungible",
        about = "Issues fungible tokens and sends them to your wallet"
    )]
    IssueFungible(IssueFungibleArgs),
    #[command(name = "issue-sft-collection", about = "Issues a SFT")]
    IssueSftCollection(IssueSftArgs),
    #[command(name = "mint-sft", about = "Mints a SFT")]
    MintSft(MintSFTArgs),
    #[command(name = "register-meta-esdt", about = "Registers a meta ESDT")]
    RegisterMetaEsdt(RegisterMetaEsdtArgs),
    #[command(name = "change-sft-meta-esdt", about = "Changes a SFT to a Meta ESDT")]
    ChangeSftMetaEsdt(ChangeSftMetaEsdtArgs),
    #[command(name = "unset-roles", about = "Unsets the roles of a token")]
    UnsetRoles(UnsetRolesArgs),
    #[command(name = "transfer-ownership", about = "Transfers ownership of a token")]
    TransferOwnership(TransferOwnershipArgs),
    #[command(name = "transfer-nft-create-role", about = "Transfers NFT create role")]
    TransferNftCreateRole(TransferNftCreateRoleArgs),
    #[command(name = "control-changes", about = "Controls changes")]
    ControlChanges(ControlChangesArgs),
}

impl EsdtCliAction {
    /// The connection, wallet and transaction arguments, which every command has.
    pub fn common(&self) -> &SystemTxCommonArgs {
        match self {
            EsdtCliAction::IssueToken(args) => &args.common,
            EsdtCliAction::Mint(args) => &args.common,
            EsdtCliAction::SetRoles(args) => &args.common,
            EsdtCliAction::Burn(args) => &args.common,
            EsdtCliAction::PauseToken(args) => &args.common,
            EsdtCliAction::UnpauseToken(args) => &args.common,
            EsdtCliAction::FreezeToken(args) => &args.common,
            EsdtCliAction::UnfreezeToken(args) => &args.common,
            EsdtCliAction::FreezeNFT(args) => &args.common,
            EsdtCliAction::UnfreezeNFT(args) => &args.common,
            EsdtCliAction::WipeToken(args) => &args.common,
            EsdtCliAction::WipeNFT(args) => &args.common,
            EsdtCliAction::IssueNFTCollection(args) => &args.common,
            EsdtCliAction::CreateNFT(args) => &args.common,
            EsdtCliAction::IssueFungible(args) => &args.common,
            EsdtCliAction::IssueSftCollection(args) => &args.common,
            EsdtCliAction::MintSft(args) => &args.common,
            EsdtCliAction::RegisterMetaEsdt(args) => &args.common,
            EsdtCliAction::ChangeSftMetaEsdt(args) => &args.common,
            EsdtCliAction::UnsetRoles(args) => &args.common,
            EsdtCliAction::TransferOwnership(args) => &args.common,
            EsdtCliAction::TransferNftCreateRole(args) => &args.common,
            EsdtCliAction::ControlChanges(args) => &args.common,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct IssueTokenArgs {
    /// Issue cost, in EGLD atto-units.
    #[arg(long = "cost", default_value = "50000000000000000")]
    pub cost: RustBigUint,
    #[arg(long = "display-name")]
    pub display_name: String,
    #[arg(long = "token-ticker")]
    pub ticker: String,
    /// Token type, as in `EsdtTokenType`: 0 fungible, 1 non-fungible, 2 non-fungible v2,
    /// 3 semi-fungible, 4 meta, 5 dynamic NFT, 6 dynamic SFT, 7 dynamic meta.
    #[arg(long = "token-type")]
    pub token_type: u8,
    #[arg(long = "num-decimals")]
    pub num_decimals: usize,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct MintArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    /// Token nonce, 0 for fungible tokens.
    #[arg(long = "token-nonce")]
    pub token_nonce: u64,
    #[arg(long = "amount")]
    pub amount: RustBigUint,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct SetRolesArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    /// Bech32 address receiving the roles. Defaults to the sender.
    #[arg(long = "address")]
    pub address: Option<String>,
    /// Comma-separated role numbers, as in `EsdtLocalRole`: 1 mint, 2 burn, 3 NFT create,
    /// 4 NFT add quantity, 5 NFT burn, 6 NFT update attributes, 7 NFT add URI, 8 NFT recreate,
    /// 9 modify creator, 10 modify royalties, 11 set new URI, 12 transfer, 13 NFT update.
    #[arg(long = "roles", value_delimiter = ',')]
    pub roles: Vec<u16>,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct BurnArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    /// Token nonce, 0 for fungible tokens.
    #[arg(long = "token-nonce")]
    pub token_nonce: u64,
    #[arg(long = "amount")]
    pub amount: RustBigUint,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct IssueFungibleArgs {
    /// Issue cost, in EGLD atto-units.
    #[arg(long = "cost", default_value = "50000000000000000")]
    pub cost: RustBigUint,
    #[arg(long = "display-name")]
    pub display_name: String,
    #[arg(long = "token-ticker")]
    pub ticker: String,
    #[arg(long = "num-decimals")]
    pub num_decimals: usize,
    #[arg(long = "supply")]
    pub supply: RustBigUint,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct IssueNftCollectionArgs {
    /// Issue cost, in EGLD atto-units.
    #[arg(long = "cost", default_value = "50000000000000000")]
    pub cost: RustBigUint,
    #[arg(long = "display-name")]
    pub display_name: String,
    #[arg(long = "token-ticker")]
    pub ticker: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct IssueSftArgs {
    /// Issue cost, in EGLD atto-units.
    #[arg(long = "cost", default_value = "50000000000000000")]
    pub cost: RustBigUint,
    #[arg(long = "display-name")]
    pub display_name: String,
    #[arg(long = "token-ticker")]
    pub ticker: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct MintSFTArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[arg(long = "amount")]
    pub amount: RustBigUint,
    #[arg(long = "name")]
    pub name: String,
    #[arg(long = "royalties")]
    pub royalties: u64,
    #[arg(long = "hash")]
    pub hash: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct RegisterMetaEsdtArgs {
    /// Issue cost, in EGLD atto-units.
    #[arg(long = "cost", default_value = "50000000000000000")]
    pub cost: RustBigUint,
    #[arg(long = "display-name")]
    pub display_name: String,
    #[arg(long = "token-ticker")]
    pub ticker: String,
    #[arg(long = "num-decimals")]
    pub num_decimals: usize,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct ChangeSftMetaEsdtArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[arg(long = "num-decimals")]
    pub num_decimals: usize,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct UnsetRolesArgs {
    #[arg(long = "address")]
    pub address: String,
    #[arg(long = "token-id")]
    pub token_id: String,
    /// Comma-separated role numbers, as in `EsdtLocalRole`: 1 mint, 2 burn, 3 NFT create,
    /// 4 NFT add quantity, 5 NFT burn, 6 NFT update attributes, 7 NFT add URI, 8 NFT recreate,
    /// 9 modify creator, 10 modify royalties, 11 set new URI, 12 transfer, 13 NFT update.
    #[arg(long = "roles", value_delimiter = ',')]
    pub roles: Vec<u16>,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct TransferOwnershipArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[arg(long = "new-owner")]
    pub new_owner: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct TransferNftCreateRoleArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[arg(long = "old-owner")]
    pub old_owner: String,
    #[arg(long = "new-owner")]
    pub new_owner: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct PauseTokenArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct FreezeTokenArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[arg(long = "address")]
    pub address: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct FreezeNFTArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    /// Nonce of the NFT/SFT/Meta-ESDT.
    #[arg(long = "token-nonce")]
    pub nft_nonce: u64,
    #[arg(long = "address")]
    pub address: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct WipeTokenArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[arg(long = "address")]
    pub address: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct WipeNFTArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    /// Nonce of the NFT/SFT/Meta-ESDT.
    #[arg(long = "token-nonce")]
    pub nft_nonce: u64,
    #[arg(long = "address")]
    pub address: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct CreateNFTArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[arg(long = "amount")]
    pub amount: RustBigUint,
    #[arg(long = "name")]
    pub name: String,
    #[arg(long = "hash")]
    pub hash: String,
    #[arg(long = "royalties")]
    pub royalties: u64,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}

#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct ControlChangesArgs {
    #[arg(long = "token-id")]
    pub token_id: String,
    #[command(flatten)]
    pub common: SystemTxCommonArgs,
}
