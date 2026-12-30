//! System smart contract interactors (ESDT, delegation, governance), moved from `tools/interactor-*`.

pub mod delegation_sc_interact;
pub mod governance_sc_interact;
pub mod system_sc_interact;

use multiversx_sc_snippets::imports::InteractorResult;

use crate::cli::cli_args_tx_system::{SystemCliAction, SystemCliArgs};

pub async fn tx_system(args: &SystemCliArgs) -> InteractorResult<()> {
    match &args.command {
        SystemCliAction::Esdt(esdt_args) => system_sc_interact::tx_system_esdt(esdt_args).await,
        SystemCliAction::DelegationManager(manager_args) => {
            delegation_sc_interact::tx_system_delegation_manager(manager_args).await
        }
        SystemCliAction::Delegation(delegation_args) => {
            delegation_sc_interact::tx_system_delegation(delegation_args).await
        }
        SystemCliAction::Governance(governance_args) => {
            governance_sc_interact::tx_system_governance(governance_args).await
        }
        SystemCliAction::Validator(validator_args) => {
            governance_sc_interact::tx_system_validator(validator_args).await
        }
    }
}
