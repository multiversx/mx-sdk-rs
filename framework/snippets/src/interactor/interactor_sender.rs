use std::collections::HashMap;

use crate::sdk::{data::transaction::Transaction, wallet::Wallet};
use multiversx_sc_scenario::{imports::Bech32Address, multiversx_sc::types::Address};
use multiversx_sdk::chain_core::std::Bech32Hrp;
use multiversx_sdk::data::account::Account;
use multiversx_sdk::data::esdt::EsdtBalance;
use multiversx_sdk::gateway::{
    GatewayAsyncService, GatewayError, GetAccountEsdtTokensRequest, GetAccountRequest,
    GetAccountStorageRequest,
};

use crate::{DispatchError, InteractorBase, InteractorError, SigningError};

fn account_request_error(
    err: GatewayError,
    what: &str,
    address: &Bech32Address,
) -> InteractorError {
    InteractorError::gateway(format!("retrieve the {what} of {address}"), err)
}

/// A user account registered as a transaction sender.
///
/// Normally its wallet signs the transactions; a wallet with no signer
/// (see [`Wallet::new_unsigned`]) produces all-zero signatures instead.
pub struct Sender {
    pub address: Address,
    pub hrp: Bech32Hrp,
    pub wallet: Wallet,

    /// The highest nonce broadcast by this interactor, possibly of a transaction that is still pending.
    ///
    /// Only recorded after a successful broadcast. The next nonce is the one after it,
    /// if that is ahead of the network nonce.
    pub last_sent_nonce: Option<u64>,
}

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Fetches the account nonce from the network.
    pub async fn recall_nonce(&self, address: &Address) -> Result<u64, DispatchError> {
        let address = address.to_bech32(self.get_hrp());
        let account = self
            .proxy()
            .request(GetAccountRequest::new(&address))
            .await
            .map_err(|err| {
                DispatchError::gateway(format!("retrieve the nonce of {address}"), err)
            })?;

        Ok(account.nonce)
    }

    /// Fetches an account from the network.
    pub async fn try_get_account(&self, address: &Address) -> Result<Account, InteractorError> {
        let address = address.to_bech32(self.get_hrp());
        self.proxy()
            .request(GetAccountRequest::new(&address))
            .await
            .map_err(|err| account_request_error(err, "account", &address))
    }

    /// Fetches an account from the network.
    ///
    /// # Panics
    ///
    /// Panics if the request fails. See [`Self::try_get_account`].
    pub async fn get_account(&self, address: &Address) -> Account {
        self.try_get_account(address)
            .await
            .unwrap_or_else(|err| panic!("{err}"))
    }

    /// Fetches the storage of an account, as hex-encoded key-value pairs.
    pub async fn try_get_account_storage(
        &self,
        address: &Address,
    ) -> Result<HashMap<String, String>, InteractorError> {
        let address = address.to_bech32(self.get_hrp());
        self.proxy()
            .request(GetAccountStorageRequest::new(&address))
            .await
            .map_err(|err| account_request_error(err, "storage", &address))
    }

    /// Fetches the storage of an account, as hex-encoded key-value pairs.
    ///
    /// # Panics
    ///
    /// Panics if the request fails. See [`Self::try_get_account_storage`].
    pub async fn get_account_storage(&self, address: &Address) -> HashMap<String, String> {
        self.try_get_account_storage(address)
            .await
            .unwrap_or_else(|err| panic!("{err}"))
    }

    /// Fetches the on-chain owner of `contract` and returns it as a [`Bech32Address`]
    /// if that owner is a registered wallet, or `None` otherwise
    /// (also when the gateway returns an owner address that is not valid bech32).
    pub async fn try_get_registered_owner(
        &self,
        contract: &Address,
    ) -> Result<Option<Bech32Address>, InteractorError> {
        let account = self.try_get_account(contract).await?;
        let Some(owner_str) = account.owner_address.filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        let Ok(owner) = Bech32Address::try_from_bech32_string(owner_str.clone()) else {
            log::warn!(
                "the gateway returned an invalid owner address {owner_str:?} for contract {}",
                contract.to_bech32(self.get_hrp())
            );
            return Ok(None);
        };
        if self.is_registered_wallet(owner.as_address()) {
            Ok(Some(owner))
        } else {
            Ok(None)
        }
    }

    /// Fetches the on-chain owner of `contract` and returns it as a [`Bech32Address`]
    /// if that owner is a registered wallet, or `None` otherwise.
    ///
    /// # Panics
    ///
    /// Panics if the request fails. See [`Self::try_get_registered_owner`].
    pub async fn get_registered_owner(&self, contract: &Address) -> Option<Bech32Address> {
        self.try_get_registered_owner(contract)
            .await
            .unwrap_or_else(|err| panic!("{err}"))
    }

    /// Fetches the ESDT balances of an account, by token identifier.
    pub async fn try_get_account_esdt(
        &self,
        address: &Address,
    ) -> Result<HashMap<String, EsdtBalance>, InteractorError> {
        let address = address.to_bech32(self.get_hrp());
        self.proxy()
            .request(GetAccountEsdtTokensRequest::new(&address))
            .await
            .map_err(|err| account_request_error(err, "ESDT tokens", &address))
    }

    /// Fetches the ESDT balances of an account, by token identifier.
    ///
    /// # Panics
    ///
    /// Panics if the request fails. See [`Self::try_get_account_esdt`].
    pub async fn get_account_esdt(&self, address: &Address) -> HashMap<String, EsdtBalance> {
        self.try_get_account_esdt(address)
            .await
            .unwrap_or_else(|err| panic!("{err}"))
    }

    /// Sets the transaction nonce: the overridden one, if any,
    /// otherwise the network nonce, or the one after `last_sent_nonce`, if higher.
    ///
    /// Assumes that the transaction sender has already been set.
    pub async fn set_tx_nonce(
        &mut self,
        transaction: &mut Transaction,
    ) -> Result<(), DispatchError> {
        let sender_address = transaction.sender.as_address();

        let nonce = self.resolve_tx_nonce(sender_address).await?;

        transaction.nonce = nonce;
        eprintln!("-- tx nonce: {}", transaction.nonce);
        Ok(())
    }

    pub(crate) async fn resolve_tx_nonce(
        &mut self,
        sender_address: &Address,
    ) -> Result<u64, DispatchError> {
        if let Some(nonce) = self.override_next_tx_nonce.take() {
            eprintln!("sender's overridden nonce: {nonce}");
            Ok(nonce)
        } else {
            let recalled = self.recall_nonce(sender_address).await?;
            let after_last_sent = self
                .sender_map
                .get(sender_address)
                .and_then(|sender| sender.last_sent_nonce)
                .map(|last_sent| last_sent + 1);
            match after_last_sent {
                Some(next) if next > recalled => {
                    eprintln!(
                        "sender's nonce: {next} (recalled {recalled}, previous transactions still pending)"
                    );
                    Ok(next)
                }
                _ => {
                    eprintln!("sender's recalled nonce: {recalled}");
                    Ok(recalled)
                }
            }
        }
    }

    /// Records the nonce of a broadcast transaction, so that the next transaction from the same sender
    /// does not reuse it while this one is still pending.
    ///
    /// Only call after a successful broadcast: a transaction that was signed but not sent
    /// (write only, failed broadcast, failed simulation) must leave the network nonce authoritative.
    pub(crate) fn record_sent_nonce(&mut self, transaction: &Transaction) {
        if let Some(sender) = self.sender_map.get_mut(transaction.sender.as_address()) {
            let nonce = transaction.nonce;
            sender.last_sent_nonce = Some(sender.last_sent_nonce.map_or(nonce, |n| n.max(nonce)));
        }
    }

    /// Signs the transaction with the sender's wallet and, if present, the relayer's wallet.
    ///
    /// Updates the transaction's `signature` field with the sender's signature and the
    /// `relayer_signature` field if its wallet is registered. If only a relayer
    /// address is present, the transaction is left without a relayer signature.
    ///
    /// Fails if the sender's wallet is not registered, or if a wallet cannot sign.
    pub fn sign_tx(&self, transaction: &mut Transaction) -> Result<(), SigningError> {
        self.sign_tx_for_sender(transaction)?;
        self.sign_tx_for_relayer(transaction)
    }

    fn sign_tx_for_sender(&self, transaction: &mut Transaction) -> Result<(), SigningError> {
        let sender = self
            .sender_map
            .get(transaction.sender.as_address())
            .ok_or_else(|| SigningError::NotRegistered(Box::new(transaction.sender.clone())))?;

        let signature =
            sender
                .wallet
                .sign_tx(transaction)
                .map_err(|source| SigningError::Failed {
                    address: Box::new(transaction.sender.clone()),
                    source,
                })?;
        transaction.signature = Some(signature);
        Ok(())
    }

    /// Signs the transaction as the relayer (adds `relayer_signature`).
    fn sign_tx_for_relayer(&self, transaction: &mut Transaction) -> Result<(), SigningError> {
        let Some(relayer_address) = &transaction.relayer else {
            return Ok(());
        };
        let Some(relayer) = self.sender_map.get(relayer_address.as_address()) else {
            return Ok(());
        };
        let sig = relayer
            .wallet
            .sign_tx(transaction)
            .map_err(|source| SigningError::Failed {
                address: Box::new(relayer_address.clone()),
                source,
            })?;
        transaction.relayer_signature = Some(sig);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use multiversx_sc_scenario::{imports::Bech32Address, multiversx_sc::types::Address};
    use multiversx_sdk::data::transaction::{Transaction, TransactionVersion};

    use crate::Interactor;

    #[tokio::test]
    async fn nonce_override_does_not_require_a_gateway_connection() {
        let mut interactor = Interactor::empty();
        interactor.override_next_tx_nonce = Some(42);

        assert_eq!(
            interactor.resolve_tx_nonce(&Address::zero()).await.unwrap(),
            42
        );
        assert_eq!(interactor.override_next_tx_nonce, None);
    }

    #[test]
    fn leaves_relayer_signature_empty_when_wallet_is_not_registered() {
        let interactor = Interactor::empty();
        let address = Bech32Address::zero_default_hrp();
        let mut transaction = Transaction {
            nonce: 0,
            value: "0".to_owned(),
            receiver: address.clone(),
            sender: address.clone(),
            gas_price: 1_000_000_000,
            gas_limit: 100_000,
            data: None,
            signature: None,
            chain_id: "D".to_owned(),
            version: TransactionVersion::V2,
            options: None,
            relayer: Some(address),
            relayer_signature: None,
        };

        interactor.sign_tx_for_relayer(&mut transaction).unwrap();

        assert!(transaction.relayer_signature.is_none());
    }
}
