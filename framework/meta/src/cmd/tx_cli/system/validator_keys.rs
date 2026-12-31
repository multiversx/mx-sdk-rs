use std::path::Path;

use multiversx_sc_snippets::imports::*;

/// The BLS keys of the nodes, each with its signature of `signed_address`: either given explicitly
/// (one key, hex), or loaded from a validators PEM file and signed here.
///
/// The validator system SC checks that each key signed the address of the staker: the sender of
/// `stake`, or the delegation contract for `addNodes`.
pub(super) fn bls_keys_signatures(
    bls_key: Option<&str>,
    bls_signature: Option<&str>,
    validators_pem: Option<&Path>,
    signed_address: &Address,
) -> InteractorResult<Vec<(BLSKey, BLSSignature)>> {
    if let Some(validators_pem) = validators_pem {
        return sign_validators_pem(validators_pem, signed_address);
    }

    // clap requires either the PEM, or both the key and the signature
    let (Some(bls_key), Some(bls_signature)) = (bls_key, bls_signature) else {
        return Err(InteractorError::setup(
            "either a validators PEM, or a BLS key and its signature are required",
        ));
    };
    let key = BLSKey::parse_hex(bls_key).ok_or_else(|| {
        InteractorError::setup(format!("invalid BLS key {bls_key}, expected hex"))
    })?;
    let signature = BLSSignature::parse_hex(bls_signature)
        .ok_or_else(|| InteractorError::setup("invalid BLS signature, expected hex"))?;
    Ok(vec![(key, signature)])
}

/// Loads all keys of a validators PEM file, and signs `signed_address` with each.
fn sign_validators_pem(
    validators_pem: &Path,
    signed_address: &Address,
) -> InteractorResult<Vec<(BLSKey, BLSSignature)>> {
    let path = validators_pem.to_string_lossy();
    let validators = Validator::from_pem_file_all(&path).map_err(|err| {
        InteractorError::setup(format!("cannot load validators PEM {path}: {err:#}"))
    })?;

    let mut keys_signatures = Vec::with_capacity(validators.len());
    for validator in &validators {
        let signature = sign_address(validator, signed_address)?;
        keys_signatures.push((validator.public_key, signature));
    }
    eprintln!(
        "Signed {} with {} BLS key(s) from {path}.",
        Bech32Address::from(signed_address).to_bech32_str(),
        keys_signatures.len()
    );
    Ok(keys_signatures)
}

#[cfg(feature = "bls")]
fn sign_address(validator: &Validator, signed_address: &Address) -> InteractorResult<BLSSignature> {
    validator
        .sign(signed_address.as_bytes())
        .map_err(|err| InteractorError::setup(format!("BLS signing failed: {err:#}")))
}

#[cfg(not(feature = "bls"))]
fn sign_address(
    _validator: &Validator,
    _signed_address: &Address,
) -> InteractorResult<BLSSignature> {
    Err(InteractorError::setup(
        "signing with a validators PEM needs sc-meta built with the `bls` feature \
         (cargo install multiversx-sc-meta --features bls); \
         otherwise pass the BLS key and its signature",
    ))
}
