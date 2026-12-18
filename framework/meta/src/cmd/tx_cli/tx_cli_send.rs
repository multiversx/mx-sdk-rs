use multiversx_sc_snippets::imports::InteractorError;

use super::tx_cli_common::{dispatch_loaded_tx, load_transaction_from_file};
use crate::cli::cli_args_tx::SendArgs;

pub async fn tx_send(args: &SendArgs) -> Result<(), InteractorError> {
    let tx = load_transaction_from_file(&args.infile)?;
    dispatch_loaded_tx(tx, &args.proxy, args.dispatch_settings()).await
}
