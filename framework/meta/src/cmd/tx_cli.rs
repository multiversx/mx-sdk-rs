mod parse_code_metadata;
mod parse_payments;
mod tx_cli_call;
mod tx_cli_common;
mod tx_cli_deploy;
mod tx_cli_new;
mod tx_cli_query;
mod tx_cli_relay;
mod tx_cli_send;
mod tx_cli_sign;
pub mod tx_cli_system;
mod tx_cli_upgrade;

use crate::cli::cli_args_tx::{TxCliAction, TxCliArgs};
use multiversx_sc_snippets::{
    InvalidTx,
    imports::{DispatchError, InteractorError, InteractorResult},
};
use tx_cli_call::tx_call;
use tx_cli_deploy::tx_deploy;
use tx_cli_new::tx_new;
use tx_cli_query::tx_query;
use tx_cli_relay::tx_relay;
use tx_cli_send::tx_send;
use tx_cli_sign::tx_sign;
use tx_cli_system::tx_system;
use tx_cli_upgrade::tx_upgrade;

/// Runs the command and sets the process exit code. The only place that does.
///
/// - Success, or the transaction was only written / not awaited as requested: 0.
/// - The transaction was executed and failed: 2 (already reported).
/// - Anything else: the error is printed, 1.
pub async fn tx_cli(args: &TxCliArgs) {
    match tx_cli_dispatch(args).await {
        Ok(()) | Err(InteractorError::Dispatch(DispatchError::Interrupted(_))) => {}
        Err(InteractorError::Dispatch(DispatchError::TxFailed(_))) => std::process::exit(2),
        Err(err) => {
            eprintln!("Error: {err}");
            if let Some(hint) = hint(&err) {
                eprintln!("Hint: {hint}");
            }
            std::process::exit(1);
        }
    }
}

/// CLI-specific advice for errors coming from the library.
fn hint(err: &InteractorError) -> Option<&'static str> {
    match err {
        InteractorError::Dispatch(DispatchError::InvalidTx(InvalidTx::MissingSignature)) => {
            Some("sign it first, with `sc-meta tx sign`")
        }
        InteractorError::Dispatch(DispatchError::InvalidTx(InvalidTx::MissingRelayerSignature)) => {
            Some("add the relayer signature first, with `sc-meta tx relay`")
        }
        InteractorError::Dispatch(DispatchError::ResultTimeout { .. }) => {
            Some("the transaction may still execute; look it up by hash before sending it again")
        }
        _ => None,
    }
}

async fn tx_cli_dispatch(args: &TxCliArgs) -> InteractorResult<()> {
    match &args.command {
        TxCliAction::Deploy(deploy_args) => tx_deploy(deploy_args).await,
        TxCliAction::Call(call_args) => tx_call(call_args).await,
        TxCliAction::Upgrade(upgrade_args) => tx_upgrade(upgrade_args).await,
        TxCliAction::Query(query_args) => tx_query(query_args).await,
        TxCliAction::New(new_args) => tx_new(new_args).await,
        TxCliAction::Send(send_args) => tx_send(send_args).await,
        TxCliAction::Sign(sign_args) => tx_sign(sign_args).await,
        TxCliAction::Relay(relay_args) => tx_relay(relay_args).await,
        TxCliAction::System(system_args) => tx_system(system_args).await,
    }
}
