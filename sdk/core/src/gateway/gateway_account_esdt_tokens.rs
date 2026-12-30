use crate::data::esdt::{EsdtBalance, EsdtBalanceResponse};
use multiversx_chain_core::std::Bech32Address;
use std::collections::HashMap;

use super::{ACCOUNT_ENDPOINT, GatewayError, GatewayRequest, GatewayRequestType};

/// Retrieves an all esdt tokens of an account from the network.
pub struct GetAccountEsdtTokensRequest<'a> {
    pub address: &'a Bech32Address,
}

impl<'a> GetAccountEsdtTokensRequest<'a> {
    pub fn new(address: &'a Bech32Address) -> Self {
        Self { address }
    }
}

impl GatewayRequest for GetAccountEsdtTokensRequest<'_> {
    type Payload = ();
    type DecodedJson = EsdtBalanceResponse;
    type Result = HashMap<String, EsdtBalance>;

    fn request_type(&self) -> GatewayRequestType {
        GatewayRequestType::Get
    }

    fn get_endpoint(&self) -> String {
        format!("{ACCOUNT_ENDPOINT}/{}/esdt", self.address.bech32)
    }

    fn process_json(&self, decoded: Self::DecodedJson) -> Result<Self::Result, GatewayError> {
        match decoded.data {
            None => Err(GatewayError::rejected(decoded.code, decoded.error)),
            Some(b) => Ok(b.esdts),
        }
    }
}
