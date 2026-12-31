use multiversx_sc::chain_core::std::new_address::compute_new_address_bech32;
use multiversx_sc_snippets::{
    TxKind,
    imports::{InteractorIntoSdkTransaction, InteractorResult},
};

use super::parse_code_metadata::parse_code_metadata;
use super::tx_cli_common::{
    build_arg_buffer, create_interactor, load_relayer_for_interactor, load_wallet, read_bytecode,
};
use crate::cli::cli_args_tx::DeployArgs;

pub async fn tx_deploy(args: &DeployArgs) -> InteractorResult<()> {
    let sender_wallet = load_wallet(&args.sender)?;

    // Create the interactor – this fetches the network config in the process.
    let mut interactor = create_interactor(&args.gateway, &args.tx).await?;
    let sender_address = interactor
        .register_wallet_bech32(sender_wallet.clone())
        .await;
    let relayer_address_opt = load_relayer_for_interactor(&mut interactor, &args.relayer).await?;

    // Read bytecode file and wrap in BytesValue so it implements TxCodeValue.
    let code = read_bytecode(&args.bytecode)?;

    // Build CodeMetadata from flags.
    let code_metadata = parse_code_metadata(&args.metadata);

    // Build deploy transaction.
    let arg_buffer = build_arg_buffer(&args.arguments)?;
    let tx_builder = interactor
        .tx()
        .from(&sender_address)
        .gas(args.tx.gas_limit.unwrap_or_default())
        .egld(args.payment.value)
        .raw_deploy()
        .code(code)
        .code_metadata(code_metadata)
        .arguments_raw(arg_buffer)
        .opt_relayer(relayer_address_opt);

    let mut tx = tx_builder.into_sdk_transaction();
    interactor.set_tx_nonce(&mut tx).await?;
    if args.tx.gas_limit.is_none() {
        interactor
            .sign_with_simulated_gas(&mut tx, TxKind::ScDeploy)
            .await?;
    }

    let contract_address = compute_new_address_bech32(&tx.sender, tx.nonce);

    if let Some(ex) = &interactor.explorer_url {
        eprintln!("new contract: {}", ex.address_url(&contract_address));
    } else {
        eprintln!("new contract address: {contract_address}");
    }

    interactor.sign_and_dispatch(tx).await?;
    Ok(())
}
