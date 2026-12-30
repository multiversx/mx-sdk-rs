use std::collections::HashMap;

use multiversx_sc_scenario::imports::{Bech32Address, RustBigUint};
use multiversx_sdk::gateway::{
    ChainSimulatorAddKeysRequest, ChainSimulatorGenerateBlocksRequest,
    ChainSimulatorSendFundsRequest, ChainSimulatorSetStateOverwriteRequest,
    ChainSimulatorSetStateRequest, GatewayAsyncService, SetStateAccount,
};

use crate::{InteractorBase, InteractorError, InteractorResult, InvalidResponse};

pub const ALL_ACTIVATIONS_EPOCH: u64 = 2;

/// What a chain simulator operation did, when it did not fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainSimulatorOutcome {
    /// The chain simulator performed the operation.
    Done,

    /// The interactor is not connected to a chain simulator, so nothing was done.
    NoSimulator,
}

/// Storage key under which the protocol accumulates the validator rewards an account has
/// received. `core.ProtectedKeyPrefix + "reward"` on the protocol side.
///
/// It is a protected key: no contract can write it, and a contract reads its own through
/// the `getCumulatedValidatorRewards` VM hook. The chain simulator's `set-state` endpoint
/// writes account storage directly, which is what makes
/// [`InteractorBase::inject_validator_reward`] possible.
pub const VALIDATOR_REWARD_KEY: &str = "ELRONDreward";

impl<GatewayProxy> InteractorBase<GatewayProxy>
where
    GatewayProxy: GatewayAsyncService,
{
    /// Send funds to a user account on the chain simulator. The amount is fixed to 100 EGLD.
    pub async fn send_user_funds(
        &self,
        receiver: &Bech32Address,
    ) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        self.proxy()
            .request(ChainSimulatorSendFundsRequest::to_address(receiver))
            .await
            .map_err(|err| InteractorError::gateway(format!("send funds to {receiver}"), err))?;
        Ok(ChainSimulatorOutcome::Done)
    }

    pub async fn generate_blocks(
        &self,
        num_blocks: u64,
    ) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        self.proxy()
            .request(ChainSimulatorGenerateBlocksRequest::num_blocks(num_blocks))
            .await
            .map_err(|err| {
                InteractorError::gateway(format!("generate {num_blocks} blocks"), err)
            })?;
        Ok(ChainSimulatorOutcome::Done)
    }

    pub async fn add_key(&self, key: Vec<u8>) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        self.proxy()
            .request(ChainSimulatorAddKeysRequest::with_keys(vec![key]))
            .await
            .map_err(|err| InteractorError::gateway("add a validator key", err))?;
        Ok(ChainSimulatorOutcome::Done)
    }

    pub async fn generate_blocks_until_epoch(
        &self,
        epoch_number: u64,
    ) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        self.proxy()
            .request(ChainSimulatorGenerateBlocksRequest::until_epoch(
                epoch_number,
            ))
            .await
            .map_err(|err| {
                InteractorError::gateway(format!("generate blocks until epoch {epoch_number}"), err)
            })?;
        Ok(ChainSimulatorOutcome::Done)
    }

    /// Convenience method to wait enough blocks until all relevant activations are processed.
    pub async fn try_generate_blocks_until_all_activations(&self) -> InteractorResult<()> {
        self.generate_blocks_until_epoch(ALL_ACTIVATIONS_EPOCH)
            .await?;
        Ok(())
    }

    /// Convenience method to wait enough blocks until all relevant activations are processed.
    ///
    /// # Panics
    ///
    /// Panics if the blocks cannot be generated.
    /// See [`Self::try_generate_blocks_until_all_activations`].
    pub async fn generate_blocks_until_all_activations(&self) {
        self.try_generate_blocks_until_all_activations()
            .await
            .unwrap_or_else(|err| panic!("{err}"))
    }

    pub async fn generate_blocks_until_tx_processed(
        &self,
        tx_hash: &str,
    ) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        self.proxy()
            .request(ChainSimulatorGenerateBlocksRequest::until_tx_processed(
                tx_hash,
            ))
            .await
            .map_err(|err| {
                InteractorError::gateway(
                    format!("generate blocks until transaction {tx_hash} is processed"),
                    err,
                )
            })?;
        Ok(ChainSimulatorOutcome::Done)
    }

    pub async fn set_state(
        &self,
        accounts: Vec<SetStateAccount>,
    ) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        let num_accounts = accounts.len();
        self.proxy()
            .request(ChainSimulatorSetStateRequest::for_accounts(accounts))
            .await
            .map_err(|err| {
                InteractorError::gateway(format!("set the state of {num_accounts} account(s)"), err)
            })?;
        Ok(ChainSimulatorOutcome::Done)
    }

    pub async fn set_state_overwrite(
        &self,
        accounts: Vec<SetStateAccount>,
    ) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        let num_accounts = accounts.len();
        self.proxy()
            .request(ChainSimulatorSetStateOverwriteRequest::for_accounts(
                accounts,
            ))
            .await
            .map_err(|err| {
                InteractorError::gateway(
                    format!("overwrite the state of {num_accounts} account(s)"),
                    err,
                )
            })?;
        Ok(ChainSimulatorOutcome::Done)
    }

    /// Sets the state of the accounts saved in the set-state file
    /// (see [`InteractorBase::retrieve_account`]) on the chain simulator.
    ///
    /// Fails if the file exists but cannot be read or parsed.
    pub async fn set_state_for_saved_accounts(&self) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        let accounts = self.get_accounts_from_file()?;
        self.proxy()
            .request(ChainSimulatorSetStateRequest::for_accounts(accounts))
            .await
            .map_err(|err| InteractorError::gateway("set the state of the saved accounts", err))?;
        Ok(ChainSimulatorOutcome::Done)
    }

    /// The validator rewards an account has accumulated so far, as the protocol records
    /// them under [`VALIDATOR_REWARD_KEY`]. Zero if the key was never written.
    ///
    /// This is a plain storage read, so it also works against a real chain.
    ///
    /// Fails if the storage cannot be retrieved, or if the gateway returns a value that is not hex.
    pub async fn get_cumulated_validator_rewards(
        &self,
        address: &Bech32Address,
    ) -> InteractorResult<RustBigUint> {
        let storage = self.try_get_account_storage(address.as_address()).await?;

        let Some(value_hex) = storage.get(&hex::encode(VALIDATOR_REWARD_KEY)) else {
            return Ok(RustBigUint::default());
        };

        let bytes = hex::decode(value_hex)
            .map_err(|err| InvalidResponse::new("validator reward value", value_hex, err))?;
        Ok(RustBigUint::from_bytes_be(&bytes))
    }

    /// Simulates a validator reward arriving at `address`, on the chain simulator.
    ///
    /// Does what the protocol's reward transaction does: credits the balance, and adds the
    /// same amount to the account's cumulated reward counter. A contract reading
    /// `getCumulatedValidatorRewards` cannot tell the difference, which is what makes this
    /// usable for testing staking providers and other reward-splitting contracts without
    /// waiting for - or arranging - real block rewards.
    ///
    /// The account's nonce is read and written back unchanged, because `set-state` would
    /// otherwise reset it to zero. Code and the remaining fields are left empty, which the
    /// simulator treats as "leave as is".
    ///
    /// Takes `&mut self` on purpose: the method reads the balance and the reward counter, then
    /// writes back absolute values, so two overlapping calls on the same account would both
    /// start from the same state and one reward would be lost. The exclusive borrow rules out
    /// overlapping calls on a single interactor.
    ///
    /// The same applies across clients: nothing else may modify `address` on the simulator
    /// (other interactors, transactions, other `set-state` calls) between the read and the
    /// write. Callers must have exclusive access to the account while injecting.
    ///
    /// Does nothing if the interactor is not connected to a chain simulator.
    pub async fn inject_validator_reward(
        &mut self,
        address: &Bech32Address,
        amount: &RustBigUint,
    ) -> InteractorResult<ChainSimulatorOutcome> {
        if !self.use_chain_simulator {
            return Ok(ChainSimulatorOutcome::NoSimulator);
        }

        let account = self.try_get_account(address.as_address()).await?;
        let new_balance = parse_balance(&account.balance)? + amount;
        let new_cumulated = self.get_cumulated_validator_rewards(address).await? + amount;

        let pairs = HashMap::from([(
            hex::encode(VALIDATOR_REWARD_KEY),
            hex::encode(new_cumulated.to_bytes_be()),
        )]);

        let mut set_state_account =
            SetStateAccount::from_address(address.to_bech32_string()).with_storage(pairs);
        set_state_account.nonce = account.nonce;
        set_state_account.balance = new_balance.to_string();

        self.set_state(vec![set_state_account]).await
    }
}

/// Parses a balance as the gateway reports it: a decimal string, possibly empty.
fn parse_balance(balance: &str) -> Result<RustBigUint, InvalidResponse> {
    if balance.is_empty() {
        return Ok(RustBigUint::default());
    }

    balance
        .parse()
        .map_err(|err| InvalidResponse::new("account balance", balance, err))
}
