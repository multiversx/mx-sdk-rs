use crate::data::transaction::{ResponseTransaction, Transaction};

use super::{GatewayError, GatewayRequest, GatewayRequestType, SEND_TRANSACTION_ENDPOINT};

/// Sends a single transaction.
pub struct SendTxRequest<'a>(pub &'a Transaction);

impl GatewayRequest for SendTxRequest<'_> {
    type Payload = Transaction;
    type DecodedJson = ResponseTransaction;
    type Result = String;

    fn request_type(&self) -> GatewayRequestType {
        GatewayRequestType::Post
    }

    fn get_payload(&self) -> Option<&Self::Payload> {
        Some(self.0)
    }

    fn get_endpoint(&self) -> String {
        SEND_TRANSACTION_ENDPOINT.to_owned()
    }

    fn process_json(&self, decoded: Self::DecodedJson) -> Result<Self::Result, GatewayError> {
        match decoded.data {
            None => Err(GatewayError::rejected(decoded.code, decoded.error)),
            Some(b) => Ok(b.tx_hash),
        }
    }
}
