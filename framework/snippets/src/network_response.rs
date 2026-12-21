mod invalid_response;

pub use invalid_response::InvalidResponse;

use crate::sdk::{
    chain_core::std::base64_decode,
    data::transaction::{ApiLogs, ApiSmartContractResult, ApiTransactionResult, Events},
};
use multiversx_sc_scenario::{
    imports::{Address, ESDTSystemSCAddress, ReturnCode},
    multiversx_chain_vm::types::H256,
    multiversx_sc::chain_core::std::new_address::compute_new_address,
    scenario_model::{Log, TxResponse, TxResponseStatus},
};

const SC_DEPLOY_PROCESSING_TYPE: &str = "SCDeployment";
const LOG_IDENTIFIER_SIGNAL_ERROR: &str = "signalError";

fn decode_base64(item: &'static str, value: &str) -> Result<Vec<u8>, InvalidResponse> {
    base64_decode(value).map_err(|err| InvalidResponse::new(item, value, err))
}

fn decode_hex(item: &'static str, value: &str) -> Result<Vec<u8>, InvalidResponse> {
    hex::decode(value).map_err(|err| InvalidResponse::new(item, value, err))
}

/// Creates a [`TxResponse`] from an [`ApiTransactionResult`].
///
/// Fails if a value in the response cannot be decoded (base64, hex, SCR data format).
pub fn parse_tx_response(
    tx: ApiTransactionResult,
    return_code: ReturnCode,
) -> Result<TxResponse, InvalidResponse> {
    let tx_error = process_signal_error(&tx, return_code)?;
    if !tx_error.is_success() {
        return Ok(TxResponse {
            tx_error,
            logs: process_logs(&tx)?,
            tx_hash: process_tx_hash(&tx)?,
            ..Default::default()
        });
    }

    process_success(&tx)
}

/// The error message is decoded leniently: a message that is not valid UTF-8 should not hide the error.
fn process_signal_error(
    tx: &ApiTransactionResult,
    return_code: ReturnCode,
) -> Result<TxResponseStatus, InvalidResponse> {
    if let Some(event) = find_log(tx, LOG_IDENTIFIER_SIGNAL_ERROR) {
        if event.topics.len() >= 2 {
            let message_bytes = decode_base64("signalError message", &event.topics[1])?;
            let error_message = String::from_utf8_lossy(&message_bytes);
            return Ok(TxResponseStatus::new(return_code, &error_message));
        }
    }

    Ok(TxResponseStatus::default())
}

fn process_success(tx: &ApiTransactionResult) -> Result<TxResponse, InvalidResponse> {
    Ok(TxResponse {
        out: process_out(tx)?,
        new_deployed_address: process_new_deployed_address(tx),
        new_issued_token_identifier: process_new_issued_token_identifier(tx)?,
        logs: process_logs(tx)?,
        tx_hash: process_tx_hash(tx)?,
        gas_used: tx.gas_used,
        ..Default::default()
    })
}

fn process_tx_hash(tx: &ApiTransactionResult) -> Result<Option<H256>, InvalidResponse> {
    let Some(encoded_hash) = &tx.hash else {
        return Ok(None);
    };
    let decoded = decode_hex("tx hash", encoded_hash)?;
    if decoded.len() != 32 {
        return Err(InvalidResponse::new(
            "tx hash",
            encoded_hash,
            format!("expected 32 bytes, got {}", decoded.len()),
        ));
    }
    Ok(Some(H256::from_slice(&decoded)))
}

fn process_out(tx: &ApiTransactionResult) -> Result<Vec<Vec<u8>>, InvalidResponse> {
    let out_multi_transfer = tx.smart_contract_results.iter().find(is_multi_transfer);
    let out_scr = tx.smart_contract_results.iter().find(is_out_scr);

    if let Some(out_multi_transfer) = out_multi_transfer {
        log::trace!("Parsing result from multi transfer: {out_multi_transfer:?}");
        if let Some(data) = decode_multi_transfer_data(out_multi_transfer.logs.as_ref())? {
            return Ok(data);
        }
    }

    if let Some(out_scr) = out_scr {
        log::trace!("Parsing result from scr: {out_scr:?}");
        return decode_scr_data(&out_scr.data);
    }

    log::trace!("Parsing result from logs");
    Ok(process_out_from_log(tx)?.unwrap_or_default())
}

fn process_logs(tx: &ApiTransactionResult) -> Result<Vec<Log>, InvalidResponse> {
    let Some(api_logs) = &tx.logs else {
        return Ok(Vec::new());
    };
    api_logs
        .events
        .iter()
        .map(|event| {
            Ok(Log {
                address: event.address.address.clone(),
                endpoint: event.identifier.clone().into(),
                topics: extract_topics(event)?,
                data: extract_data(event)?,
            })
        })
        .collect()
}

/// The complete data list is in `additionalData`; `data` is only used for older responses, which lack it.
fn extract_data(event: &Events) -> Result<Vec<Vec<u8>>, InvalidResponse> {
    if let Some(additional_data) = &event.additional_data {
        return additional_data
            .iter()
            .map(|data_field| decode_base64("log data", data_field))
            .collect();
    }

    event
        .data
        .iter()
        .map(|data_field| decode_base64("log data", data_field))
        .collect()
}

/// The gateway sends log topics and data in base64; the logs in `TxResponse` hold the raw bytes,
/// as in the Rust VM.
fn extract_topics(event: &Events) -> Result<Vec<Vec<u8>>, InvalidResponse> {
    event
        .topics
        .iter()
        .map(|topic| decode_base64("log topic", topic))
        .collect()
}

fn process_out_from_log(
    tx: &ApiTransactionResult,
) -> Result<Option<Vec<Vec<u8>>>, InvalidResponse> {
    let Some(logs) = &tx.logs else {
        return Ok(None);
    };
    logs.events
        .iter()
        .rev()
        .find(|event| event.identifier == "writeLog")
        .map(extract_write_log_data)
        .transpose()
}

fn process_new_deployed_address(tx: &ApiTransactionResult) -> Option<Address> {
    if tx.processing_type_on_destination != SC_DEPLOY_PROCESSING_TYPE {
        return None;
    }

    Some(compute_new_address(&tx.sender.address, tx.nonce))
}

fn process_new_issued_token_identifier(
    tx: &ApiTransactionResult,
) -> Result<Option<String>, InvalidResponse> {
    let Some(data) = &tx.data else {
        return Ok(None);
    };
    let original_tx_data = String::from_utf8(decode_base64("tx data", data)?).unwrap_or_default();
    Ok(find_issued_token_identifier(tx, &original_tx_data))
}

fn find_issued_token_identifier(
    tx: &ApiTransactionResult,
    original_tx_data: &str,
) -> Option<String> {
    for scr in tx.smart_contract_results.iter() {
        if scr.sender.address != ESDTSystemSCAddress.to_address() {
            continue;
        }

        let prev_tx_data: &str = if let Some(prev_tx) = tx
            .smart_contract_results
            .iter()
            .find(|e| e.hash == scr.prev_tx_hash)
        {
            prev_tx.data.as_ref()
        } else if tx.hash.as_deref() == Some(scr.prev_tx_hash.as_str()) {
            original_tx_data
        } else {
            continue;
        };

        let is_issue_fungible = prev_tx_data.starts_with("issue@");
        let is_issue_semi_fungible = prev_tx_data.starts_with("issueSemiFungible@");
        let is_issue_non_fungible = prev_tx_data.starts_with("issueNonFungible@");
        let is_register_meta_esdt = prev_tx_data.starts_with("registerMetaESDT@");
        let is_register_and_set_all_roles_esdt =
            prev_tx_data.starts_with("registerAndSetAllRoles@");
        let is_register_dynamic_esdt = prev_tx_data.starts_with("registerDynamic");
        let is_register_and_set_all_roles_dynamic_esdt =
            prev_tx_data.starts_with("registerAndSetAllRolesDynamic@");

        if !is_issue_fungible
            && !is_issue_semi_fungible
            && !is_issue_non_fungible
            && !is_register_meta_esdt
            && !is_register_and_set_all_roles_esdt
            && !is_register_dynamic_esdt
            && !is_register_and_set_all_roles_dynamic_esdt
        {
            continue;
        }

        if scr.data.starts_with("ESDTTransfer@") {
            let encoded_tid = scr.data.split('@').nth(1)?;
            return String::from_utf8(hex::decode(encoded_tid).ok()?).ok();
        } else if scr.data.starts_with("@00@") || scr.data.starts_with("@6f6b@") {
            let encoded_tid = scr.data.split('@').nth(2)?;
            return String::from_utf8(hex::decode(encoded_tid).ok()?).ok();
        }
    }
    None
}

fn find_log<'a>(tx: &'a ApiTransactionResult, log_identifier: &str) -> Option<&'a Events> {
    if let Some(logs) = &tx.logs {
        logs.events
            .iter()
            .find(|event| event.identifier == log_identifier)
    } else {
        None
    }
}

/// Checks for invalid topics.
pub fn process_topics_error(topics: Option<&Vec<String>>) -> Option<String> {
    let Some(topics) = topics else {
        return Some("missing topics".to_string());
    };

    if topics.len() != 2 {
        Some(format!(
            "expected to have 2 topics, found {} instead",
            topics.len()
        ))
    } else {
        None
    }
}

/// Decodes the data of a smart contract result: `@6f6b@<hex arg>@<hex arg>...`.
///
/// Fails if the data is malformed, or if the result code is not `ok` (`6f6b`).
pub fn decode_scr_data(data: &str) -> Result<Vec<Vec<u8>>, InvalidResponse> {
    let mut split = data.split('@');
    if split.next() != Some("") {
        return Err(InvalidResponse::new(
            "SCR data",
            data,
            "should start with '@'",
        ));
    }
    let Some(result_code) = split.next() else {
        return Err(InvalidResponse::new(
            "SCR data",
            data,
            "missing result code",
        ));
    };
    if result_code != "6f6b" {
        return Err(InvalidResponse::new(
            "SCR data",
            data,
            "result code is not 'ok'",
        ));
    }

    split
        .map(|encoded_arg| decode_hex("SCR result", encoded_arg))
        .collect()
}

/// Decodes the data of a multi transfer result, from its `writeLog` event, if any.
pub fn decode_multi_transfer_data(
    logs: Option<&ApiLogs>,
) -> Result<Option<Vec<Vec<u8>>>, InvalidResponse> {
    let Some(logs) = logs else {
        return Ok(None);
    };

    logs.events
        .iter()
        .find(|event| event.identifier == "writeLog")
        .map(extract_write_log_data)
        .transpose()
}

/// Only the data fields that start with `@` hold results; the others are skipped.
fn extract_write_log_data(event: &Events) -> Result<Vec<Vec<u8>>, InvalidResponse> {
    let mut out = Vec::new();
    for data_member in event.data.iter() {
        let decoded = decode_base64("writeLog data", data_member)?;
        if decoded.first() != Some(&b'@') {
            continue;
        }
        let decoded = String::from_utf8(decoded)
            .map_err(|err| InvalidResponse::new("writeLog data", data_member, err))?;
        out.extend(decode_scr_data(&decoded)?);
    }

    Ok(out)
}
/// Checks if the given smart contract result is an out smart contract result.
pub fn is_out_scr(scr: &&ApiSmartContractResult) -> bool {
    scr.nonce != 0 && scr.data.starts_with('@')
}

/// Checks if the given smart contract result is a multi transfer smart contract result.
pub fn is_multi_transfer(scr: &&ApiSmartContractResult) -> bool {
    scr.data.starts_with("MultiESDTNFTTransfer@")
}
