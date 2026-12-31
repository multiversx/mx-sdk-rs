use core::str;

use anyhow::{Context, Result, anyhow};
use multiversx_chain_core::types::BLSKey;
use zeroize::Zeroizing;

/// A validator (node) key, loaded from a validator PEM file:
/// the BLS public key (from the PEM label) and the secret key (the PEM content, hex).
///
/// Used by interactors, e.g. to add the key to the chain simulator, or to register the node.
/// With the `bls` feature, it also signs (see `Validator::sign`).
#[derive(Clone, Debug)]
pub struct Validator {
    /// The PEM content: the BLS secret key, as a hex string (ASCII bytes).
    pub private_key: Vec<u8>,
    pub public_key: BLSKey,
}

impl Validator {
    /// Loads the first validator key from a PEM file.
    pub fn from_pem_file(file_path: &str) -> Result<Self> {
        let contents = std::fs::read_to_string(file_path)?;
        Self::from_pem_file_contents(contents)
    }

    /// Loads the first validator key from PEM contents.
    pub fn from_pem_file_contents(contents: String) -> Result<Self> {
        let pem = pem::parse(contents).context("invalid validator PEM")?;
        Self::from_pem(&pem)
    }

    /// Loads all validator keys from a PEM file: a validators PEM file may hold several keys.
    pub fn from_pem_file_all(file_path: &str) -> Result<Vec<Self>> {
        let contents = std::fs::read_to_string(file_path)?;
        Self::from_pem_file_contents_all(&contents)
    }

    /// Loads all validator keys from PEM contents. Fails if there are none.
    pub fn from_pem_file_contents_all(contents: &str) -> Result<Vec<Self>> {
        let pems = pem::parse_many(contents).context("invalid validator PEM")?;
        if pems.is_empty() {
            return Err(anyhow!("no validator keys found in PEM"));
        }
        pems.iter().map(Self::from_pem).collect()
    }

    fn from_pem(pem: &pem::Pem) -> Result<Self> {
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

    /// The BLS secret key bytes, decoded from the hex PEM content. Zeroed on drop.
    pub fn secret_key_bytes(&self) -> Result<Zeroizing<Vec<u8>>> {
        let hex_str = str::from_utf8(&self.private_key).context("invalid validator secret key")?;
        let bytes = hex::decode(hex_str.trim()).context("invalid validator secret key hex")?;
        Ok(Zeroizing::new(bytes))
    }
}

#[cfg(feature = "bls")]
mod bls_sign {
    use anyhow::{Result, anyhow};
    use multiversx_bls::SecretKey;
    use multiversx_chain_core::types::BLSSignature;

    use super::Validator;

    impl Validator {
        /// Signs `message` with the BLS secret key, with the same checks as the node's signer
        /// (non-empty message, valid non-zero key).
        ///
        /// The validator system SC expects each BLS key to sign the address of the staker:
        /// the sender of `stake`, or the delegation contract for `addNodes`.
        ///
        /// Fails if the secret key does not correspond to the public key in the PEM label.
        pub fn sign(&self, message: &[u8]) -> Result<BLSSignature> {
            let secret_key_bytes = self.secret_key_bytes()?;
            let secret_key = SecretKey::from_serialized(&secret_key_bytes)
                .map_err(|err| anyhow!("invalid BLS secret key: {err}"))?;

            let public_key = secret_key
                .get_public_key()
                .serialize()
                .map_err(|err| anyhow!("cannot serialize BLS public key: {err}"))?;
            if public_key != self.public_key.to_vec() {
                return Err(anyhow!(
                    "BLS secret key does not correspond to public key {}",
                    hex::encode(self.public_key.to_vec())
                ));
            }

            let signature = secret_key
                .sign_checked(message)
                .map_err(|err| anyhow!("cannot sign with BLS key: {err}"))?
                .serialize()
                .map_err(|err| anyhow!("cannot serialize BLS signature: {err}"))?;
            let signature_len = signature.len();
            BLSSignature::from_vec(signature)
                .ok_or_else(|| anyhow!("invalid BLS signature length: {signature_len} bytes"))
        }
    }
}
