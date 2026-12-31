use multiversx_sc_scenario::imports::NotPayable;
use multiversx_sc_snippets::imports::{
    GasLimitOrSimulate, InteractorResult, InteractorRunAsync, ReturnsRawResult,
};

use super::parse_code_metadata::parse_code_metadata;
use super::tx_cli_common::{
    build_arg_buffer, create_interactor, load_relayer_for_interactor, load_wallet,
    parse_bech32_address, read_bytecode,
};
use crate::cli::cli_args_tx::UpgradeArgs;

pub async fn tx_upgrade(args: &UpgradeArgs) -> InteractorResult<()> {
    let wallet = load_wallet(&args.sender)?;

    // Create the interactor – this fetches the network config.
    let mut interactor = create_interactor(&args.gateway, &args.tx).await?;
    let sender_address = interactor.register_wallet(wallet).await;
    let sender_bech32 = sender_address.to_bech32(interactor.get_hrp());
    let relayer_address_opt = load_relayer_for_interactor(&mut interactor, &args.relayer).await?;

    let contract = parse_bech32_address(&args.contract)?;

    // Read bytecode.
    let code = read_bytecode(&args.bytecode)?;

    let code_metadata = parse_code_metadata(&args.metadata);

    // Build upgrade transaction — same layout as deploy but sent to the existing contract address.
    let arg_buffer = build_arg_buffer(&args.arguments)?;
    let result = interactor
        .tx()
        .from(&sender_bech32)
        .to(&contract)
        .gas(GasLimitOrSimulate::from(args.tx.gas_limit))
        .payment(NotPayable)
        .raw_upgrade()
        .code(code)
        .code_metadata(code_metadata)
        .arguments_raw(arg_buffer)
        .opt_relayer(relayer_address_opt)
        .returns(ReturnsRawResult)
        .try_run()
        .await;

    result?;
    Ok(())
}
