use crate::scenario::model::{TxExpect, TxExpectMismatch};

use multiversx_chain_vm::host::context::TxResult;

/// Checks a VM transaction result against the expectation, panics on mismatch.
///
/// Uses the same comparison as the interactors ([`TxExpect::check_response`]).
pub fn check_tx_output(tx_id: &str, tx_expect: &TxExpect, tx_result: &TxResult) {
    if let Err(mismatch) = check(tx_expect, tx_result) {
        panic!(
            "{}{mismatch}. Tx id: '{tx_id}'",
            tx_expect.additional_error_message
        );
    }
}

fn check(tx_expect: &TxExpect, tx_result: &TxResult) -> Result<(), TxExpectMismatch> {
    tx_expect.check_status_out_message(
        tx_result.result_status,
        &tx_result.result_message,
        &tx_result.result_values,
    )?;
    if tx_expect.logs.is_star() {
        return Ok(());
    }
    tx_expect.check_logs(&tx_result.all_logs())
}
