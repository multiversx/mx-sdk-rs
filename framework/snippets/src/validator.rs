use core::str;

use crate::sdk::chain_core::types::BLSKey;
use anyhow::{Context, Result, anyhow};

/// A validator (node) key, loaded from a validator PEM file:
/// the BLS public key (from the PEM label) and the secret key (the PEM content, hex).
///
/// Used by interactors, e.g. to add the key to the chain simulator, or to register the node.
#[derive(Clone, Debug)]
pub struct Validator {
    pub private_key: Vec<u8>,
    pub public_key: BLSKey,
}

impl Validator {
    pub fn from_pem_file(file_path: &str) -> Result<Self> {
        let contents = std::fs::read_to_string(file_path)?;
        Self::from_pem_file_contents(contents)
    }

    pub fn from_pem_file_contents(contents: String) -> Result<Self> {
        let pem = pem::parse(contents).context("invalid validator PEM")?;
        // `rsplit` always yields at least one item; an empty tag gives an empty key, rejected below
        let public_key_str = pem.tag().rsplit(' ').next().unwrap_or_default();

        let public_key = hex::decode(public_key_str)
            .with_context(|| format!("invalid validator public key {public_key_str:?}"))?;
        let public_key_len = public_key.len();
        let public_key = BLSKey::from_vec(public_key).ok_or_else(|| {
            anyhow!("invalid validator public key length: {public_key_len} bytes")
        })?;

        Ok(Validator {
            private_key: pem.contents().to_vec(),
            public_key,
        })
    }
}
