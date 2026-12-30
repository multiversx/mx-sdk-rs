use crate::data::transaction::{ResponseTxCost, Transaction, TxCostResponseData};

use super::{COST_TRANSACTION_ENDPOINT, GatewayError, GatewayRequest, GatewayRequestType};

/// Verifies the cost of a transaction.
///
/// Note: it is a POST request.
pub struct GetTxCost<'a>(pub &'a Transaction);

impl GatewayRequest for GetTxCost<'_> {
    type Payload = Transaction;
    type DecodedJson = ResponseTxCost;
    type Result = TxCostResponseData;

    fn request_type(&self) -> GatewayRequestType {
        GatewayRequestType::Post
    }

    fn get_payload(&self) -> Option<&Self::Payload> {
        Some(self.0)
    }

    fn get_endpoint(&self) -> String {
        COST_TRANSACTION_ENDPOINT.to_owned()
    }

    fn process_json(&self, decoded: Self::DecodedJson) -> Result<Self::Result, GatewayError> {
        match decoded.data {
            None => Err(GatewayError::rejected(decoded.code, decoded.error)),
            Some(b) => Ok(b),
        }
    }
}
