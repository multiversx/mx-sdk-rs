use std::collections::HashMap;

use multiversx_chain_core::std::Bech32Address;

use super::{
    GatewayError, GatewayRequest, GatewayRequestType, SEND_USER_FUNDS_ENDPOINT,
    gateway_chain_simulator_blocks::GenerateBlocksResponse,
};

/// Generates blocks using the chain simulator API.
pub struct ChainSimulatorSendFundsRequest {
    payload: HashMap<&'static str, String>,
}

impl ChainSimulatorSendFundsRequest {
    pub fn to_address(receiver: &Bech32Address) -> Self {
        let mut payload = HashMap::new();
        payload.insert("receiver", receiver.bech32.clone());
        Self { payload }
    }
}

impl GatewayRequest for ChainSimulatorSendFundsRequest {
    type Payload = HashMap<&'static str, String>;
    type DecodedJson = GenerateBlocksResponse;
    type Result = String;

    fn request_type(&self) -> GatewayRequestType {
        GatewayRequestType::Post
    }

    fn get_endpoint(&self) -> String {
        SEND_USER_FUNDS_ENDPOINT.to_owned()
    }

    fn get_payload(&self) -> Option<&Self::Payload> {
        Some(&self.payload)
    }

    fn process_json(&self, decoded: Self::DecodedJson) -> Result<Self::Result, GatewayError> {
        match decoded.code.as_str() {
            "successful" => Ok(decoded.code),
            _ => Err(GatewayError::rejected(decoded.code, decoded.error)),
        }
    }
}
