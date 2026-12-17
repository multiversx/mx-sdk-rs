use anyhow::{Result, anyhow};
use multiversx_sc_snippets::{imports::InteractorError, sdk::data::transaction::Transaction};

use super::tx_cli_common::{dispatch_loaded_tx, load_transaction_from_file};
use crate::cli::cli_args_sender::load_relayer_wallet;
use crate::cli::cli_args_tx::RelayArgs;

pub async fn tx_relay(args: &RelayArgs) -> Result<(), InteractorError> {
    let tx = relay_loaded_tx(args).map_err(InteractorError::Setup)?;
    dispatch_loaded_tx(tx, &args.gateway.proxy, args.dispatch_settings()).await
}

fn relay_loaded_tx(args: &RelayArgs) -> Result<Transaction> {
    let relayer_wallet = load_relayer_wallet(&args.relayer)?.ok_or_else(|| {
        anyhow!("a relayer wallet is required: use --relayer-pem or --relayer-keyfile")
    })?;

    let mut tx = load_transaction_from_file(&args.infile)?;

    // Validate that the transaction has a relayer field set.
    let tx_relayer = tx
        .relayer
        .clone()
        .ok_or_else(|| anyhow!("transaction does not have a relayer field; set it when building the transaction with --relayer <bech32>"))?;

    // Validate that the sender has already signed.
    if tx.signature.is_none() {
        return Err(anyhow!(
            "transaction is not signed by the sender; sign it first with `tx sign`"
        ));
    }

    // Validate that the relayer wallet matches the transaction's relayer field.
    let relayer_addr = relayer_wallet.to_address().to_bech32_default();
    if relayer_addr != tx_relayer {
        return Err(anyhow!(
            "relayer wallet address {} does not match transaction relayer {}",
            relayer_addr.to_bech32_str(),
            tx_relayer.to_bech32_str(),
        ));
    }

    if let Some(chain_id) = &args.gateway.chain {
        tx.chain_id = chain_id.clone();
    }

    let relayer_sig = relayer_wallet.sign_tx(&tx)?;
    tx.relayer_signature = Some(relayer_sig);

    Ok(tx)
}
