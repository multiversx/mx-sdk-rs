use anyhow::{Result, anyhow};
use multiversx_chain_core::std::Bech32Address;
use multiversx_sc_snippets::{
    InteractorResult, imports::InteractorError, sdk::data::transaction::Transaction,
};

use super::tx_cli_common::{dispatch_loaded_tx, load_transaction_from_file};
use crate::cli::cli_args_sender::{load_relayer_wallet, load_wallet};
use crate::cli::cli_args_tx::SignArgs;

pub async fn tx_sign(args: &SignArgs) -> InteractorResult<()> {
    let tx = sign_loaded_tx(args).map_err(InteractorError::Setup)?;
    dispatch_loaded_tx(tx, &args.gateway.proxy, args.dispatch_settings()).await
}

fn sign_loaded_tx(args: &SignArgs) -> Result<Transaction> {
    let wallet = load_wallet(&args.sender)?;
    let mut tx = load_transaction_from_file(&args.infile)?;

    // Validate that the wallet address matches the transaction sender.
    let wallet_address = wallet.to_address().to_bech32_default();
    if wallet_address != tx.sender {
        return Err(anyhow!(
            "wallet address {} does not match transaction sender {}",
            wallet_address.to_bech32_str(),
            tx.sender.to_bech32_str(),
        ));
    }

    if let Some(chain_id) = &args.gateway.chain {
        tx.chain_id = chain_id.clone();
    }

    if let Some(relayer_str) = &args.relayer.relayer {
        let relayer_addr = Bech32Address::try_from_bech32_string(relayer_str.clone())
            .map_err(|e| anyhow!("invalid --relayer address: {e}"))?;
        tx.relayer = Some(relayer_addr);
    }

    let sig = wallet.sign_tx(&tx)?;
    tx.signature = Some(sig);

    // Optionally sign as relayer.
    if let Some(relayer_w) = load_relayer_wallet(&args.relayer)? {
        let relayer_addr = relayer_w.to_address().to_bech32_default();
        if let Some(tx_relayer) = &tx.relayer {
            if relayer_addr != *tx_relayer {
                return Err(anyhow!(
                    "relayer wallet address {} does not match transaction relayer {}",
                    relayer_addr.to_bech32_str(),
                    tx_relayer.to_bech32_str(),
                ));
            }
        } else {
            // No relayer field in the tx yet — derive it from the wallet.
            tx.relayer = Some(relayer_addr);
        }
        let relayer_sig = relayer_w.sign_tx(&tx)?;
        tx.relayer_signature = Some(relayer_sig);
    }

    Ok(tx)
}
