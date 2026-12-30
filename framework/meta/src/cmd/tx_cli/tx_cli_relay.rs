use anyhow::{Result, anyhow};
use multiversx_sc_snippets::{
    InteractorResult, imports::InteractorError, sdk::data::transaction::Transaction,
    sign_transaction, wallet::Wallet,
};

use super::tx_cli_common::{dispatch_loaded_tx, load_relayer_wallet, load_transaction_from_file};
use crate::cli::cli_args_tx::RelayArgs;

pub async fn tx_relay(args: &RelayArgs) -> InteractorResult<()> {
    let relayer_wallet = load_relayer_wallet(&args.relayer)?.ok_or_else(|| {
        InteractorError::Setup(anyhow!(
            "a relayer wallet is required: use --relayer-pem or --relayer-keyfile"
        ))
    })?;
    let tx = relay_loaded_tx(args, &relayer_wallet).map_err(InteractorError::Setup)?;
    dispatch_loaded_tx(tx, &args.gateway.proxy, args.dispatch_settings()).await
}

fn relay_loaded_tx(args: &RelayArgs, relayer_wallet: &Wallet) -> Result<Transaction> {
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

    check_chain_id(&tx, args.gateway.chain.as_deref())?;

    let relayer_sig = sign_transaction(relayer_wallet, &tx)?;
    tx.relayer_signature = Some(relayer_sig);

    Ok(tx)
}

/// The sender already signed the chain ID, so it cannot change here: `--chain` can only confirm it.
fn check_chain_id(tx: &Transaction, chain_id: Option<&str>) -> Result<()> {
    match chain_id {
        Some(chain_id) if chain_id != tx.chain_id => Err(anyhow!(
            "--chain {chain_id} does not match the chain ID signed by the sender, {}; \
             sign the transaction again for chain {chain_id}",
            tx.chain_id
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx_for_chain(chain_id: &str) -> Transaction {
        let alice = "erd1qyu5wthldzr8wx5c9ucg8kjagg0jfs53s8nr3zpz3hypefsdd8ssycr6th";
        serde_json::from_value(serde_json::json!({
            "nonce": 0, "value": "0", "receiver": alice, "sender": alice,
            "gasPrice": 1000000000, "gasLimit": 50000, "chainID": chain_id, "version": 2
        }))
        .unwrap()
    }

    #[test]
    fn chain_id_not_given() {
        check_chain_id(&tx_for_chain("D"), None).unwrap();
    }

    #[test]
    fn chain_id_matches() {
        check_chain_id(&tx_for_chain("D"), Some("D")).unwrap();
    }

    #[test]
    fn chain_id_mismatch() {
        let err = check_chain_id(&tx_for_chain("D"), Some("T")).unwrap_err();
        assert!(
            err.to_string()
                .contains("does not match the chain ID signed by the sender, D")
        );
    }
}
