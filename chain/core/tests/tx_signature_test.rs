#![cfg(feature = "std")]

use multiversx_chain_core::types::tx_model::{TxSignature, TxSignatureParseError};

#[test]
fn tx_signature_hex_roundtrip() {
    let mut raw = [0u8; 64];
    raw[0] = 0xab;
    raw[63] = 0x01;
    let sig = TxSignature::from(raw);

    let hex = sig.to_hex();
    assert_eq!(hex.len(), 128);
    assert!(hex.starts_with("ab"));
    assert!(hex.ends_with("01"));
    assert_eq!(TxSignature::from_hex_str(&hex).unwrap(), sig);
    assert_eq!(sig.to_string(), hex);
}

#[test]
fn tx_signature_parse_errors() {
    assert!(matches!(
        TxSignature::from_hex_str("not-hex"),
        Err(TxSignatureParseError::InvalidHex(_))
    ));
    assert!(matches!(
        TxSignature::from_hex_str(&"ab".repeat(63)),
        Err(TxSignatureParseError::InvalidLength(63))
    ));
    assert!(matches!(
        TxSignature::from_hex_str(&"ab".repeat(65)),
        Err(TxSignatureParseError::InvalidLength(65))
    ));
}

#[test]
fn tx_signature_serde_as_hex_string() {
    let sig = TxSignature::from([7u8; 64]);
    let json = serde_json::to_string(&sig).unwrap();
    assert_eq!(json, format!("\"{}\"", "07".repeat(64)));
    let back: TxSignature = serde_json::from_str(&json).unwrap();
    assert_eq!(back, sig);
    assert!(serde_json::from_str::<TxSignature>("\"abcd\"").is_err());
}

#[test]
fn tx_signature_zero() {
    assert!(TxSignature::zero().is_zero());
    assert!(!TxSignature::from([1u8; 64]).is_zero());
}
