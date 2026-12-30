/// Transaction signatures (Ed25519) have 64 bytes.
pub const TX_SIGNATURE_BYTE_LENGTH: usize = 64;

/// The signature of a transaction, as carried in the transaction itself: plain bytes.
///
/// Holds no cryptography. Signing and verifying happen in the wallet, which
/// converts its own signature type into this one.
///
/// Serialized as a lowercase hex string.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TxSignature([u8; TX_SIGNATURE_BYTE_LENGTH]);

impl TxSignature {
    pub const fn new(bytes: [u8; TX_SIGNATURE_BYTE_LENGTH]) -> Self {
        TxSignature(bytes)
    }

    /// An all-zero signature.
    ///
    /// Not a valid signature for any key; it is what an unsigned wallet
    /// produces, for networks that accept any signature.
    pub const fn zero() -> Self {
        TxSignature([0u8; TX_SIGNATURE_BYTE_LENGTH])
    }

    /// Returns `true` if all bytes are zero, i.e. this is the placeholder
    /// signature produced by an unsigned wallet.
    pub fn is_zero(&self) -> bool {
        self.0 == [0u8; TX_SIGNATURE_BYTE_LENGTH]
    }

    pub fn as_bytes(&self) -> &[u8; TX_SIGNATURE_BYTE_LENGTH] {
        &self.0
    }

    pub fn to_bytes(&self) -> [u8; TX_SIGNATURE_BYTE_LENGTH] {
        self.0
    }
}

impl From<[u8; TX_SIGNATURE_BYTE_LENGTH]> for TxSignature {
    #[inline]
    fn from(bytes: [u8; TX_SIGNATURE_BYTE_LENGTH]) -> Self {
        TxSignature(bytes)
    }
}

impl From<TxSignature> for [u8; TX_SIGNATURE_BYTE_LENGTH] {
    #[inline]
    fn from(signature: TxSignature) -> Self {
        signature.0
    }
}

#[cfg(feature = "std")]
mod tx_signature_std {
    use super::{TX_SIGNATURE_BYTE_LENGTH, TxSignature};
    use std::{fmt, str::FromStr};

    /// Error returned when parsing a [`TxSignature`] from a hex string fails.
    #[derive(Debug)]
    pub enum TxSignatureParseError {
        /// The string is not valid hex.
        InvalidHex(hex::FromHexError),
        /// The decoded bytes are not exactly 64.
        InvalidLength(usize),
    }

    impl fmt::Display for TxSignatureParseError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                TxSignatureParseError::InvalidHex(e) => write!(f, "invalid signature hex: {e}"),
                TxSignatureParseError::InvalidLength(n) => write!(
                    f,
                    "invalid signature length: expected {TX_SIGNATURE_BYTE_LENGTH} bytes, got {n}"
                ),
            }
        }
    }

    impl std::error::Error for TxSignatureParseError {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            match self {
                TxSignatureParseError::InvalidHex(e) => Some(e),
                TxSignatureParseError::InvalidLength(_) => None,
            }
        }
    }

    impl TxSignature {
        pub fn to_hex(&self) -> String {
            hex::encode(self.0)
        }

        pub fn from_hex_str(s: &str) -> Result<Self, TxSignatureParseError> {
            let bytes = hex::decode(s).map_err(TxSignatureParseError::InvalidHex)?;
            let len = bytes.len();
            let bytes: [u8; TX_SIGNATURE_BYTE_LENGTH] = bytes
                .try_into()
                .map_err(|_| TxSignatureParseError::InvalidLength(len))?;
            Ok(TxSignature(bytes))
        }
    }

    impl FromStr for TxSignature {
        type Err = TxSignatureParseError;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            Self::from_hex_str(s)
        }
    }

    impl fmt::Display for TxSignature {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.to_hex())
        }
    }

    impl fmt::Debug for TxSignature {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "TxSignature({self})")
        }
    }

    impl serde::Serialize for TxSignature {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.serialize_str(&self.to_hex())
        }
    }

    impl<'de> serde::Deserialize<'de> for TxSignature {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let s = <String as serde::Deserialize>::deserialize(deserializer)?;
            Self::from_hex_str(&s).map_err(serde::de::Error::custom)
        }
    }
}

#[cfg(feature = "std")]
pub use tx_signature_std::TxSignatureParseError;

#[cfg(not(feature = "std"))]
impl core::fmt::Debug for TxSignature {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("TxSignature").field(&self.0).finish()
    }
}
