//! Invalid keys and validator PEMs are errors, not panics.

use multiversx_sdk::{
    validator::Validator,
    wallet::{PrivateKey, PublicKey},
};

#[test]
fn invalid_keys_fail_to_deserialize() {
    assert!(serde_json::from_str::<PrivateKey>("\"not hex\"").is_err());
    assert!(serde_json::from_str::<PublicKey>("\"abcd\"").is_err());
}

#[test]
fn invalid_validator_pem() {
    let err = Validator::from_pem_file_contents("not a pem".to_owned()).unwrap_err();
    assert!(err.to_string().contains("invalid validator PEM"), "{err}");

    let short_key =
        "-----BEGIN PRIVATE KEY for abcd-----\nAAAA\n-----END PRIVATE KEY for abcd-----\n";
    let err = Validator::from_pem_file_contents(short_key.to_owned()).unwrap_err();
    assert!(err.to_string().contains("length: 2 bytes"), "{err}");

    let bad_hex = "-----BEGIN PRIVATE KEY for xyz-----\nAAAA\n-----END PRIVATE KEY for xyz-----\n";
    let err = Validator::from_pem_file_contents(bad_hex.to_owned()).unwrap_err();
    assert!(err.to_string().contains("\"xyz\""), "{err}");
}
