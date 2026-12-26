use crate::data::transaction::TransactionStatus;

use super::{GatewayError, GatewayRequest, GatewayRequestType};

/// Retrieves a transaction's status from the network.
pub struct GetTxStatus<'a> {
    pub hash: &'a str,
}

impl<'a> GetTxStatus<'a> {
    pub fn new(hash: &'a str) -> Self {
        Self { hash }
    }
}

impl GatewayRequest for GetTxStatus<'_> {
    type Payload = ();
    type DecodedJson = TransactionStatus;
    type Result = String;

    fn request_type(&self) -> GatewayRequestType {
        GatewayRequestType::Get
    }

    fn get_endpoint(&self) -> String {
        format!("transaction/{}/status", self.hash)
    }

    fn process_json(&self, decoded: Self::DecodedJson) -> Result<Self::Result, GatewayError> {
        match decoded.data {
            None => Err(GatewayError::rejected(decoded.code, decoded.error)),
            Some(b) => Ok(b.status),
        }
    }
}
