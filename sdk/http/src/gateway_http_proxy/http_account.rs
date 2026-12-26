use multiversx_sdk::gateway::GatewayError;
use multiversx_sdk::{
    chain_core::std::Bech32Address,
    data::{account::Account, esdt::EsdtBalance},
    gateway::{
        GetAccountEsdtRolesRequest, GetAccountEsdtTokensRequest, GetAccountRequest,
        GetAccountStorageRequest,
    },
};
use std::collections::HashMap;

use super::GatewayHttpProxy;

impl GatewayHttpProxy {
    // get_account retrieves an account info from the network (nonce, balance)
    pub async fn get_account(&self, address: &Bech32Address) -> Result<Account, GatewayError> {
        self.http_request(GetAccountRequest::new(address)).await
    }

    // get_account_esdt_roles retrieves an all esdt roles of an account from the network
    pub async fn get_account_esdt_roles(
        &self,
        address: &Bech32Address,
    ) -> Result<HashMap<String, Vec<String>>, GatewayError> {
        self.http_request(GetAccountEsdtRolesRequest::new(address))
            .await
    }

    // get_account_esdt_tokens retrieves an all esdt token of an account from the network
    pub async fn get_account_esdt_tokens(
        &self,
        address: &Bech32Address,
    ) -> Result<HashMap<String, EsdtBalance>, GatewayError> {
        self.http_request(GetAccountEsdtTokensRequest::new(address))
            .await
    }

    // get_account_esdt_tokens retrieves an all esdt token of an account from the network
    pub async fn get_account_storage_keys(
        &self,
        address: &Bech32Address,
    ) -> Result<HashMap<String, String>, GatewayError> {
        self.http_request(GetAccountStorageRequest::new(address))
            .await
    }
}
