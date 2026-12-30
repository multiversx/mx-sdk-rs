//! Invalid keys are errors, not panics.

use multiversx_sdk::wallet::{PrivateKey, PublicKey};

#[test]
fn invalid_keys_fail_to_deserialize() {
    assert!(serde_json::from_str::<PrivateKey>("\"not hex\"").is_err());
    assert!(serde_json::from_str::<PublicKey>("\"abcd\"").is_err());
}
