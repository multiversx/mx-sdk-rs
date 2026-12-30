use crate::data::transaction::TransactionProcessStatus;

use super::{GatewayError, GatewayRequest, GatewayRequestType};

/// Retrieves a transaction's status from the network using process-status API.
pub struct GetTxProcessStatus<'a> {
    pub hash: &'a str,
}

impl<'a> GetTxProcessStatus<'a> {
    pub fn new(hash: &'a str) -> Self {
        Self { hash }
    }
}

impl GatewayRequest for GetTxProcessStatus<'_> {
    type Payload = ();
    type DecodedJson = TransactionProcessStatus;
    type Result = (String, String);

    fn request_type(&self) -> GatewayRequestType {
        GatewayRequestType::Get
    }

    fn get_endpoint(&self) -> String {
        format!("transaction/{}/process-status", self.hash)
    }

    fn process_json(&self, decoded: Self::DecodedJson) -> Result<Self::Result, GatewayError> {
        match decoded.data {
            None => Err(GatewayError::rejected(decoded.code, decoded.error)),
            Some(b) => Ok((b.status, b.reason)),
        }
    }
}
