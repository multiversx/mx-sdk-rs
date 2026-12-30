use multiversx_sc_scenario::{
    imports::ReturnCode,
    scenario_model::{
        BytesValue, CheckLog, CheckLogList, CheckLogs, CheckValue, TxExpect, TxResponse,
    },
};
use multiversx_sc_snippets::network_response;
use multiversx_sdk::{
    chain_core::std::base64_encode,
    data::transaction::{ApiTransactionResult, Events, GetTransactionResponse, LogData},
};

/// A gateway response, with log topics and data in base64, as the gateway sends them.
fn multiple_logs_tx() -> ApiTransactionResult {
    let data = r#"
    {
  "data": {
    "transaction": {
      "type": "normal",
      "processingTypeOnSource": "SCInvoking",
      "processingTypeOnDestination": "SCInvoking",
      "hash": "4c554d060e1b489d403759e445c4a4d80b0daa5a8eceafc7b9093eb8a7dd4b7a",
      "nonce": 6768,
      "round": 5269269,
      "epoch": 2169,
      "value": "0",
      "receiver": "erd1qqqqqqqqqqqqqpgqqnw862rla67qnm7qwcxnkaw42kpg2t7ld8sssw0vgu",
      "sender": "erd1qyu5wthldzr8wx5c9ucg8kjagg0jfs53s8nr3zpz3hypefsdd8ssycr6th",
      "gasPrice": 1000000000,
      "gasLimit": 30000000,
      "gasUsed": 30000000,
      "data": "cG9uZw==",
      "signature": "dccb8bf68defef89e938e768fea872d34d6a1ba716813fe78c583233e418b6c800973bb353c61c1babf816bae2200c2ff24197e7c7748c007d72560e2ce16108",
      "sourceShard": 1,
      "destinationShard": 1,
      "blockNonce": 5200682,
      "blockHash": "b70f33fd98a8cd465cf1a679977d4c0c27f38db6a7634cab57d82e3fd8bd4841",
      "notarizedAtSourceInMetaNonce": 5204138,
      "NotarizedAtSourceInMetaHash": "1b908cfc413beb0e4d89812e2d4430d7cfbf67f7c65098aa476a2cdf2a892ac8",
      "notarizedAtDestinationInMetaNonce": 5204138,
      "notarizedAtDestinationInMetaHash": "1b908cfc413beb0e4d89812e2d4430d7cfbf67f7c65098aa476a2cdf2a892ac8",
      "miniblockType": "TxBlock",
      "miniblockHash": "3217265a72ce8cf40b900a8467b797610fb80eb92158143aac6e9f85e8177945",
      "hyperblockNonce": 5204138,
      "hyperblockHash": "1b908cfc413beb0e4d89812e2d4430d7cfbf67f7c65098aa476a2cdf2a892ac8",
      "timestamp": 1725615614,
      "smartContractResults": [
        {
          "hash": "66debb4f02a735f00bd7da565069f7d26412341d6fae56bbab9b98696c8701e9",
          "nonce": 0,
          "value": 1000000000000000,
          "receiver": "erd1qyu5wthldzr8wx5c9ucg8kjagg0jfs53s8nr3zpz3hypefsdd8ssycr6th",
          "sender": "erd1qqqqqqqqqqqqqpgqqnw862rla67qnm7qwcxnkaw42kpg2t7ld8sssw0vgu",
          "prevTxHash": "4c554d060e1b489d403759e445c4a4d80b0daa5a8eceafc7b9093eb8a7dd4b7a",
          "originalTxHash": "4c554d060e1b489d403759e445c4a4d80b0daa5a8eceafc7b9093eb8a7dd4b7a",
          "gasLimit": 0,
          "gasPrice": 1000000000,
          "callType": 0,
          "originalSender": "erd1qyu5wthldzr8wx5c9ucg8kjagg0jfs53s8nr3zpz3hypefsdd8ssycr6th",
          "operation": "transfer"
        }
      ],
      "logs": {
        "address": "erd1qqqqqqqqqqqqqpgqqnw862rla67qnm7qwcxnkaw42kpg2t7ld8sssw0vgu",
        "events": [
          {
            "address": "erd1qqqqqqqqqqqqqpgqqnw862rla67qnm7qwcxnkaw42kpg2t7ld8sssw0vgu",
            "identifier": "transferValueOnly",
            "topics": [
              "A41+pMaAAA==",
              "ATlHLv9ohncamC8wg9pdQh8kwpGB5jiIIo3IHKYNaeE="
            ],
            "data": "RGlyZWN0Q2FsbA==",
            "additionalData": [
              "RGlyZWN0Q2FsbA==",
              ""
            ]
          },
          {
            "address": "erd1qqqqqqqqqqqqqpgqqnw862rla67qnm7qwcxnkaw42kpg2t7ld8sssw0vgu",
            "identifier": "writeLog",
            "topics": [
              "ATlHLv9ohncamC8wg9pdQh8kwpGB5jiIIo3IHKYNaeE=",
              "QHRvbyBtdWNoIGdhcyBwcm92aWRlZCBmb3IgcHJvY2Vzc2luZzogZ2FzIHByb3ZpZGVkID0gMjk5NDQwMDAsIGdhcyB1c2VkID0gMjE3MTk0OA=="
            ],
            "data": "QDZmNmI=",
            "additionalData": [
              "QDZmNmI="
            ]
          },
          {
            "address": "erd1qqqqqqqqqqqqqpgqqnw862rla67qnm7qwcxnkaw42kpg2t7ld8sssw0vgu",
            "identifier": "completedTxEvent",
            "topics": [
              "TFVNBg4bSJ1AN1nkRcSk2AsNqlqOzq/HuQk+uKfdS3o="
            ],
            "data": null,
            "additionalData": null
          }
        ]
      },
      "status": "success",
      "operation": "transfer",
      "function": "pong",
      "initiallyPaidFee": "355440000000000",
      "fee": "355440000000000",
      "chainID": "D",
      "version": 1,
      "options": 0
    }
  },
  "error": "",
  "code": "successful"
}"#;

    let tx_on_network: ApiTransactionResult = serde_json::from_str::<GetTransactionResponse>(data)
        .unwrap()
        .data
        .unwrap()
        .transaction;
    tx_on_network
}

fn multiple_logs_response() -> TxResponse {
    network_response::parse_tx_response(multiple_logs_tx(), ReturnCode::Success).unwrap()
}

#[test]
fn test_tx_multiple_logs() {
    let tx_response = multiple_logs_response();

    assert!(tx_response.logs.len() == 3);
    assert_eq!(tx_response.logs[0].endpoint, "transferValueOnly");
    assert_eq!(tx_response.logs[1].endpoint, "writeLog");
    assert_eq!(tx_response.logs[2].endpoint, "completedTxEvent");
}

#[test]
fn test_tx_logs_base64_decoded() {
    let tx_response = multiple_logs_response();

    let transfer_log = &tx_response.logs[0];
    assert_eq!(
        transfer_log.topics,
        vec![
            hex::decode("038d7ea4c68000").unwrap(), // 1000000000000000
            tx_response.logs[1].topics[0].clone(),  // the receiver address, also in writeLog
        ]
    );
    assert_eq!(transfer_log.topics[1].len(), 32);
    // from `additionalData`, the complete list, as in the Rust VM: call type, function name
    assert_eq!(transfer_log.data, vec![b"DirectCall".to_vec(), Vec::new()]);

    let write_log = &tx_response.logs[1];
    assert_eq!(write_log.data, vec![b"@6f6b".to_vec()]);

    let completed_log = &tx_response.logs[2];
    assert!(completed_log.data.is_empty());
}

#[test]
fn test_tx_logs_expectation() {
    let tx_response = multiple_logs_response();

    let expect_transfer_data = |call_type: &str| TxExpect {
        logs: CheckLogs::List(CheckLogList {
            list: vec![CheckLog {
                address: CheckValue::Star,
                endpoint: CheckValue::Equal(BytesValue::from("str:transferValueOnly")),
                topics: CheckValue::Equal(vec![
                    CheckValue::Equal(BytesValue::from("1000000000000000")),
                    CheckValue::Star,
                ]),
                data: CheckValue::Equal(vec![
                    CheckValue::Equal(BytesValue::from(call_type)),
                    CheckValue::Equal(BytesValue::from("")),
                ]),
            }],
            more_allowed_at_end: true,
        }),
        ..TxExpect::ok()
    };

    expect_transfer_data("str:DirectCall")
        .check_response(&tx_response)
        .unwrap();
    expect_transfer_data("str:RGlyZWN0Q2FsbA==")
        .check_response(&tx_response)
        .unwrap_err();
}

/// Old gateway responses have no `additionalData`: the log data comes from `data`.
#[test]
fn test_tx_logs_without_additional_data() {
    let mut tx = multiple_logs_tx();
    let events = &mut tx.logs.as_mut().unwrap().events;
    for event in events.iter_mut() {
        event.additional_data = None;
    }

    let tx_response = network_response::parse_tx_response(tx, ReturnCode::Success).unwrap();
    assert_eq!(tx_response.logs[0].data, vec![b"DirectCall".to_vec()]);
    assert!(tx_response.logs[2].data.is_empty());
}

/// The logs of a failed transaction are kept, so that they can be checked.
#[test]
fn test_tx_logs_on_failure() {
    let mut tx = multiple_logs_tx();
    let address = tx.logs.as_ref().unwrap().events[0].address.clone();
    tx.logs.as_mut().unwrap().events.push(Events {
        address,
        identifier: "signalError".to_string(),
        topics: vec![String::new(), base64_encode("some error")],
        data: LogData::default(),
        additional_data: None,
    });

    let tx_response = network_response::parse_tx_response(tx, ReturnCode::UserError).unwrap();
    assert_eq!(tx_response.tx_error.status, ReturnCode::UserError);
    assert_eq!(tx_response.tx_error.message, "some error");
    assert_eq!(tx_response.logs.len(), 4);
    assert_eq!(tx_response.logs[3].endpoint, "signalError");
    assert_eq!(tx_response.logs[3].topics[1], b"some error".to_vec());
}

/// Values the gateway sends that cannot be decoded are errors, not panics.
#[test]
fn test_tx_invalid_log_topic() {
    let mut tx = multiple_logs_tx();
    tx.logs.as_mut().unwrap().events[0].topics[0] = "not base64!".to_string();

    let err = network_response::parse_tx_response(tx, ReturnCode::Success).unwrap_err();
    assert_eq!(err.item, "log topic");
    assert_eq!(err.value, "not base64!");
}

#[test]
fn test_tx_invalid_hash() {
    let mut tx = multiple_logs_tx();
    tx.hash = Some("abcd".to_string());

    let err = network_response::parse_tx_response(tx, ReturnCode::Success).unwrap_err();
    assert_eq!(err.item, "tx hash");
    assert_eq!(err.reason, "expected 32 bytes, got 2");
}

/// A `writeLog` result with an error code cannot be read as the transaction output.
#[test]
fn test_tx_write_log_not_ok() {
    let mut tx = multiple_logs_tx();
    let write_log = &mut tx.logs.as_mut().unwrap().events[1];
    assert_eq!(write_log.identifier, "writeLog");
    write_log.data = LogData::String(base64_encode("@04@abcd"));

    let err = network_response::parse_tx_response(tx, ReturnCode::Success).unwrap_err();
    assert_eq!(err.item, "SCR data");
    assert_eq!(err.reason, "result code is not 'ok'");
}

/// An error message that is not valid UTF-8 is decoded leniently, so the error is still reported.
#[test]
fn test_tx_signal_error_not_utf8() {
    let mut tx = multiple_logs_tx();
    let address = tx.logs.as_ref().unwrap().events[0].address.clone();
    tx.logs.as_mut().unwrap().events.push(Events {
        address,
        identifier: "signalError".to_string(),
        topics: vec![String::new(), base64_encode([b'e', b'r', 0xff])],
        data: LogData::default(),
        additional_data: None,
    });

    let tx_response = network_response::parse_tx_response(tx, ReturnCode::UserError).unwrap();
    assert_eq!(tx_response.tx_error.message, "er\u{FFFD}");
}
