use multiversx_sc::chain_core::types::ReturnCode;
use multiversx_sc::types::Address;
use multiversx_sc_scenario::scenario_model::{
    BytesValue, CheckLog, CheckLogList, CheckLogs, CheckValue, Log, TxExpect, TxResponse,
    TxResponseStatus,
};

fn response(status: ReturnCode, message: &str, out: Vec<Vec<u8>>) -> TxResponse {
    TxResponse {
        out,
        tx_error: TxResponseStatus::new(status, message),
        ..Default::default()
    }
}

#[test]
fn tx_expect_check_ok() {
    let success = response(ReturnCode::Success, "", vec![b"abc".to_vec()]);
    assert!(TxExpect::ok().check_response(&success).is_ok());
    assert!(
        TxExpect::ok()
            .result("str:abc")
            .check_response(&success)
            .is_ok()
    );

    let failed = response(ReturnCode::UserError, "boom", vec![]);
    assert!(
        TxExpect::user_error("str:boom")
            .check_response(&failed)
            .is_ok()
    );
}

#[test]
fn tx_expect_check_status_mismatch() {
    let failed = response(ReturnCode::UserError, "boom", vec![]);
    let mismatch = TxExpect::ok().check_response(&failed).unwrap_err();
    assert_eq!(mismatch.field, "status");
    assert!(mismatch.expected.contains('0'));
    assert!(mismatch.actual.contains("boom"));

    // expecting an error, but the tx succeeded
    let success = response(ReturnCode::Success, "", vec![]);
    let mismatch = TxExpect::user_error("str:boom")
        .check_response(&success)
        .unwrap_err();
    assert_eq!(mismatch.field, "status");
}

#[test]
fn tx_expect_check_message_mismatch() {
    let failed = response(ReturnCode::UserError, "boom", vec![]);
    let mismatch = TxExpect::user_error("str:other")
        .check_response(&failed)
        .unwrap_err();
    assert_eq!(mismatch.field, "message");
    assert_eq!(mismatch.actual, "boom");
}

#[test]
fn tx_expect_check_out_mismatch() {
    let success = response(ReturnCode::Success, "", vec![b"abc".to_vec()]);
    let mismatch = TxExpect::ok()
        .result("str:xyz")
        .check_response(&success)
        .unwrap_err();
    assert_eq!(mismatch.field, "out");
}

fn log(endpoint: &str) -> Log {
    Log {
        address: Address::zero(),
        endpoint: endpoint.into(),
        topics: vec![],
        data: vec![],
    }
}

fn expect_logs(endpoints: &[&str], more_allowed_at_end: bool) -> TxExpect {
    let list = endpoints
        .iter()
        .map(|endpoint| CheckLog {
            address: CheckValue::Star,
            endpoint: CheckValue::Equal(BytesValue::from(endpoint.as_bytes().to_vec())),
            topics: CheckValue::Star,
            data: CheckValue::Star,
        })
        .collect();
    let mut expect = TxExpect::ok();
    expect.logs = CheckLogs::List(CheckLogList {
        list,
        more_allowed_at_end,
    });
    expect
}

fn response_with_logs(endpoints: &[&str]) -> TxResponse {
    TxResponse {
        logs: endpoints.iter().map(|endpoint| log(endpoint)).collect(),
        ..Default::default()
    }
}

#[test]
fn tx_expect_check_logs_ok() {
    let response = response_with_logs(&["a", "b"]);
    assert!(
        expect_logs(&["a", "b"], false)
            .check_response(&response)
            .is_ok()
    );
    // more logs than expected, but allowed
    assert!(expect_logs(&["a"], true).check_response(&response).is_ok());
    // logs not checked
    assert!(TxExpect::ok().check_response(&response).is_ok());
}

#[test]
fn tx_expect_check_logs_too_few() {
    let mismatch = expect_logs(&["a", "b"], false)
        .check_response(&response_with_logs(&["a"]))
        .unwrap_err();
    assert_eq!(mismatch.field, "logs");
    assert_eq!(mismatch.reason.as_deref(), Some("too few logs"));
    assert_eq!(mismatch.expected, "2");
    assert_eq!(mismatch.actual, "1");
}

#[test]
fn tx_expect_check_logs_unexpected() {
    let mismatch = expect_logs(&["a"], false)
        .check_response(&response_with_logs(&["a", "b"]))
        .unwrap_err();
    assert_eq!(mismatch.field, "logs");
    assert_eq!(
        mismatch.reason.as_deref(),
        Some("unexpected log, log index 1")
    );
}

#[test]
fn tx_expect_check_logs_endpoint_mismatch() {
    let mismatch = expect_logs(&["a", "x"], false)
        .check_response(&response_with_logs(&["a", "b"]))
        .unwrap_err();
    assert_eq!(mismatch.field, "logs");
    assert_eq!(
        mismatch.reason.as_deref(),
        Some("log endpoint does not match, log index 1")
    );
}
