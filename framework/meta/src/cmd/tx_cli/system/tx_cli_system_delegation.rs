use std::vec;

pub use super::delegation_state::DelegationState;

use multiversx_sc_snippets::{hex, imports::*, sdk::gateway::SetStateAccount};

use super::validator_keys::bls_keys_signatures;
use crate::cli::{
    cli_args_tx_system::SystemCommandArgs,
    cli_args_tx_system_delegation::{
        DelegationCliAction, DelegationCliArgs, DelegationManagerCliAction,
        DelegationManagerCliArgs,
    },
};
use crate::cmd::tx_cli::tx_cli_common::{
    create_interactor, load_relayer_for_interactor, load_wallet, parse_bech32_address,
};

/// `sc-meta tx system delegation-manager`: sends from the CLI wallet, through the given gateway.
pub async fn tx_system_delegation_manager(args: &DelegationManagerCliArgs) -> InteractorResult<()> {
    let mut interact = DelegationInteractor::from_cli(args.command.args(), None).await?;

    match &args.command {
        DelegationManagerCliAction::Create(args) => {
            interact
                .create_new_delegation_contract(
                    args.total_delegation_cap,
                    args.service_fee,
                    args.amount,
                )
                .await
        }
        DelegationManagerCliAction::GetAllContractAddresses(_) => {
            let addresses = interact.get_all_contract_addresses().await?;
            let addresses = addresses
                .iter()
                .map(Bech32Address::to_bech32_string)
                .collect::<Vec<_>>();
            print_json(&addresses)
        }
    }
}

/// `sc-meta tx system delegation <contract>`: sends from the CLI wallet, through the given gateway.
///
/// The delegator commands (delegate, claim, ...) are also sent from the CLI wallet.
pub async fn tx_system_delegation(args: &DelegationCliArgs) -> InteractorResult<()> {
    let contract = parse_bech32_address(&args.contract)?;
    let mut interact =
        DelegationInteractor::from_cli(args.command.args(), Some(contract.clone())).await?;
    let sender = interact.owner.clone();

    match &args.command {
        DelegationCliAction::GetAllNodeStates(_) => {
            let node_states = interact.get_all_node_states().await?;
            print_json(&serde_json::json!({
                "staked": bls_keys_hex(&node_states.staked),
                "notStaked": bls_keys_hex(&node_states.not_staked),
                "unStaked": bls_keys_hex(&node_states.un_staked),
            }))
        }
        DelegationCliAction::SetMetadata(args) => {
            interact
                .set_metadata(&args.name, &args.website, &args.identifier)
                .await
        }
        DelegationCliAction::ChangeServiceFee(args) => interact.change_service_fee(args.fee).await,
        DelegationCliAction::SetAutomaticActivation(args) => {
            interact
                .set_automatic_activation(args.automatic_activation)
                .await
        }
        DelegationCliAction::ModifyTotalDelegationCap(args) => {
            interact
                .modify_total_delegation_cap(args.total_delegation_cap)
                .await
        }
        DelegationCliAction::AddNode(args) => {
            let bls_keys_signatures = bls_keys_signatures(
                args.public_key.as_deref(),
                args.verified_message.as_deref(),
                args.validators_pem.as_deref(),
                &contract.to_address(),
            )?;
            interact.add_nodes(bls_keys_signatures).await
        }
        DelegationCliAction::StakeNode(args) => {
            interact
                .stake_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        DelegationCliAction::UnstakeNode(args) => {
            interact
                .unstake_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        DelegationCliAction::RestakeNode(args) => {
            interact
                .restake_unstaked_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        DelegationCliAction::UnbondNode(args) => {
            interact
                .unbond_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        DelegationCliAction::RemoveNode(args) => {
            interact
                .remove_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        DelegationCliAction::UnjailNode(args) => {
            interact
                .unjail_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        DelegationCliAction::Delegate(args) => interact.delegate(&sender, args.egld).await,
        DelegationCliAction::ClaimRewards(_) => interact.claim_rewards(&sender).await,
        DelegationCliAction::RedelegateRewards(_) => interact.redelegate_rewards(&sender).await,
        DelegationCliAction::UndelegateFunds(args) => interact.undelegate(&sender, args.egld).await,
        DelegationCliAction::Withdraw(_) => interact.withdraw(&sender).await,
        DelegationCliAction::SetCheckCapOnRedelegateRewards(args) => {
            interact
                .set_check_cap_on_redelegate_rewards(args.check_cap_redelegate_rewards)
                .await
        }
    }
}

/// Prints a query result as JSON, on stdout.
fn print_json<T: serde::Serialize>(value: &T) -> InteractorResult<()> {
    let json = Interactor::to_json_pretty(value).map_err(InteractorError::Setup)?;
    println!("{json}");
    Ok(())
}

fn bls_keys_hex(keys: &[BLSKey]) -> Vec<String> {
    keys.iter().map(|key| hex::encode(key.as_bytes())).collect()
}

/// Parses a hex-encoded BLS key given on the command line.
fn parse_bls_key(public_key: &str) -> InteractorResult<BLSKey> {
    BLSKey::parse_hex(public_key).ok_or_else(|| {
        InteractorError::setup(format!("invalid BLS key {public_key}, expected hex"))
    })
}

/// The unjail price per node in the default chain config (2.5 EGLD).
const UNJAIL_PRICE_PER_NODE: u128 = 2_500_000_000_000_000_000;

/// Default gas limit of a node operation: base cost (as in mxpy) ...
const NODE_OPS_BASE_GAS: u64 = 1_000_000;

/// ... plus this, per node (as in mxpy) ...
const NODE_OPS_GAS_PER_NODE: u64 = 6_000_000;

/// ... plus this, for the node operations that call the validator system SC:
/// stake, unstake, unbond, restake (as in mxpy).
const NODE_OPS_VALIDATOR_SC_EXTRA_GAS: u64 = 5_000_000;

pub struct DelegationInteractor {
    pub interactor: Interactor,
    /// The sender of the owner transactions, and in the CLI also of the delegator ones.
    pub owner: Bech32Address,
    /// Overrides the default gas limit of each operation.
    pub gas_limit: Option<u64>,
    /// Pays the gas, if set (relayed v3).
    pub relayer: Option<Bech32Address>,
    /// The delegation contract, set on creation or given.
    pub state: DelegationState,
}

impl DelegationInteractor {
    /// Connects as given, e.g. with [`ConnectionConfig::chain_simulator`], for tests.
    ///
    /// The owner is the test wallet alice. Also registers bob and dan, to delegate from.
    pub async fn new(config: &ConnectionConfig) -> InteractorResult<Self> {
        let mut interactor = Interactor::empty()
            .with_current_dir(env!("CARGO_MANIFEST_DIR"))
            .with_config(config)
            .await?;
        let owner = interactor
            .try_register_wallet(test_wallets::alice())
            .await?;
        interactor.try_register_wallet(test_wallets::bob()).await?;
        interactor.try_register_wallet(test_wallets::dan()).await?;

        Ok(Self {
            interactor,
            owner: owner.into(),
            gas_limit: None,
            relayer: None,
            state: DelegationState::default(),
        })
    }

    /// Connects as given on the command line.
    ///
    /// A query needs no wallet: then there is no sender (the zero address, not registered),
    /// so a transaction would fail.
    pub(crate) async fn from_cli(
        args: SystemCommandArgs<'_>,
        delegation_address: Option<Bech32Address>,
    ) -> InteractorResult<Self> {
        let state = DelegationState { delegation_address };
        match args {
            SystemCommandArgs::Tx(common) => {
                let sender_wallet = load_wallet(&common.sender)?;
                let mut interactor = create_interactor(&common.gateway, &common.tx).await?;
                let owner = interactor
                    .try_register_wallet(sender_wallet)
                    .await?
                    .to_bech32(interactor.get_hrp());
                let relayer = load_relayer_for_interactor(&mut interactor, &common.relayer).await?;
                Ok(Self {
                    interactor,
                    owner,
                    gas_limit: common.tx.gas_limit,
                    relayer,
                    state,
                })
            }
            SystemCommandArgs::Query(gateway) => {
                let interactor = Interactor::empty()
                    .with_connection(&gateway.proxy)
                    .await?
                    .use_chain_simulator_auto();
                if let Some(chain_id) = &gateway.chain {
                    interactor.validate_chain_id(chain_id)?;
                }
                Ok(Self {
                    interactor,
                    owner: Bech32Address::zero_default_hrp(),
                    gas_limit: None,
                    relayer: None,
                    state,
                })
            }
        }
    }

    pub async fn set_state(&mut self, address: &Address) -> InteractorResult<()> {
        let mut account = self.interactor.try_get_account(address).await?;
        account.balance = "100000000000000000000000".to_owned();
        let set_state_account = SetStateAccount::from(account);
        self.interactor.set_state(vec![set_state_account]).await?;
        Ok(())
    }

    pub async fn get_balance(&mut self, address: &Address) -> InteractorResult<u128> {
        let balance = self.interactor.try_get_account(address).await?.balance;
        balance.parse().map_err(|err| {
            InteractorError::InvalidResponse(InvalidResponse::new("account balance", &balance, err))
        })
    }

    pub async fn create_new_delegation_contract(
        &mut self,
        total_delegation_cap: u128,
        service_fee: u64,
        amount: u128,
    ) -> InteractorResult<()> {
        let logs = self
            .interactor
            .tx()
            .from(&self.owner)
            .to(DelegationManagerSCAddress)
            .typed(DelegationManagerSCProxy)
            .create_new_delegation_contract(total_delegation_cap, service_fee, amount)
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .returns(ReturnsLogs)
            .try_run()
            .await?;

        let deploy_address = logs
            .iter()
            .find(|log| log.endpoint == "SCDeploy")
            .and_then(|log| log.topics.first())
            .and_then(|topic| <&[u8; 32]>::try_from(topic.as_slice()).ok())
            .map(Address::from)
            .ok_or_else(|| {
                InteractorError::InvalidResponse(InvalidResponse::new(
                    "SCDeploy log",
                    "",
                    "missing, or without the new contract address",
                ))
            })?;
        self.state
            .set_delegation_address(Bech32Address::from(deploy_address));

        eprintln!(
            "New delegation contract deployed at: {}",
            self.state.current_delegation_address()?.to_bech32_expr()
        );
        Ok(())
    }

    pub async fn get_all_contract_addresses(&mut self) -> InteractorResult<Vec<Bech32Address>> {
        let addresses = self
            .interactor
            .query()
            .to(DelegationManagerSCAddress)
            .typed(DelegationManagerSCProxy)
            .get_all_contract_addresses()
            .returns(ReturnsResultUnmanaged)
            .try_run()
            .await?;

        Ok(addresses.iter().map(Bech32Address::from).collect())
    }

    pub async fn set_metadata(
        &mut self,
        name: &str,
        website: &str,
        identifier: &str,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .set_metadata(name, website, identifier)
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Metadata set successfully");

        Ok(())
    }

    pub async fn change_service_fee(&mut self, service_fee: u64) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .change_service_fee(service_fee)
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Change service fee successfully");

        Ok(())
    }

    pub async fn set_automatic_activation(
        &mut self,
        automatic_activation: bool,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .set_automatic_activation(automatic_activation)
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Automatic activation set.");

        Ok(())
    }

    pub async fn modify_total_delegation_cap(
        &mut self,
        total_delegation_cap: u128,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .modify_total_delegation_cap(total_delegation_cap)
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Total delegation cap modified.");

        Ok(())
    }

    pub async fn add_nodes(
        &mut self,
        bls_keys_signatures: Vec<(BLSKey, BLSSignature)>,
    ) -> InteractorResult<()> {
        let arg = MultiValueVec::from(
            bls_keys_signatures
                .into_iter()
                .map(MultiValue2::from)
                .collect::<Vec<_>>(),
        );
        let gas_limit = self
            .gas_limit
            .unwrap_or(NODE_OPS_BASE_GAS + NODE_OPS_GAS_PER_NODE * arg.len() as u64);

        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .add_nodes(arg)
            .gas(gas_limit)
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Nodes added successfully");

        Ok(())
    }

    pub async fn get_all_node_states(&mut self) -> InteractorResult<DelegationNodeStatesResult> {
        let node_states = self
            .interactor
            .query()
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .get_all_node_states()
            .returns(ReturnsResult)
            .try_run()
            .await?;

        Ok(node_states)
    }

    pub async fn stake_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(self.gas_limit.unwrap_or(
                NODE_OPS_BASE_GAS
                    + NODE_OPS_VALIDATOR_SC_EXTRA_GAS
                    + NODE_OPS_GAS_PER_NODE * bls_keys.len() as u64,
            ))
            .opt_relayer(self.relayer.clone())
            .typed(DelegationSCProxy)
            .stake_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        eprintln!("Nodes staked successfully");

        Ok(())
    }

    pub async fn delegate(
        &mut self,
        sender: &Bech32Address,
        egld_value: u128,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .delegate(BigUint::from(egld_value)) // Example delegation amount
            .gas(self.gas_limit.unwrap_or(12000000))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Delegate successfully");

        Ok(())
    }

    pub async fn get_total_active_stake(&mut self) -> InteractorResult<RustBigUint> {
        let total_stake = self
            .interactor
            .query()
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .get_total_active_stake()
            .returns(ReturnsResultUnmanaged)
            .try_run()
            .await?;

        eprintln!("Total active stake: {}", total_stake);
        Ok(total_stake)
    }

    pub async fn get_user_active_stake(&mut self) -> InteractorResult<RustBigUint> {
        let active_stake = self
            .interactor
            .query()
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .get_user_active_stake(ManagedAddress::from_address(&self.owner.to_address()))
            .returns(ReturnsResultUnmanaged)
            .try_run()
            .await?;

        eprintln!("User active stake: {}", active_stake);
        Ok(active_stake)
    }

    pub async fn unstake_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(self.gas_limit.unwrap_or(
                NODE_OPS_BASE_GAS
                    + NODE_OPS_VALIDATOR_SC_EXTRA_GAS
                    + NODE_OPS_GAS_PER_NODE * bls_keys.len() as u64,
            ))
            .opt_relayer(self.relayer.clone())
            .typed(DelegationSCProxy)
            .unstake_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        eprintln!("Nodes unstaked successfully");

        Ok(())
    }

    pub async fn restake_unstaked_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        let gas_limit = self.gas_limit.unwrap_or(
            NODE_OPS_BASE_GAS
                + NODE_OPS_VALIDATOR_SC_EXTRA_GAS
                + NODE_OPS_GAS_PER_NODE * bls_keys.len() as u64,
        );

        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .restake_unstaked_nodes(MultiValueVec::from(bls_keys))
            .gas(gas_limit)
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Nodes restaked successfully");

        Ok(())
    }

    pub async fn unbond_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(self.gas_limit.unwrap_or(
                NODE_OPS_BASE_GAS
                    + NODE_OPS_VALIDATOR_SC_EXTRA_GAS
                    + NODE_OPS_GAS_PER_NODE * bls_keys.len() as u64,
            ))
            .opt_relayer(self.relayer.clone())
            .typed(DelegationSCProxy)
            .unbond_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        eprintln!("Nodes unbond successfully");

        Ok(())
    }

    pub async fn remove_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(
                self.gas_limit
                    .unwrap_or(NODE_OPS_BASE_GAS + NODE_OPS_GAS_PER_NODE * bls_keys.len() as u64),
            )
            .opt_relayer(self.relayer.clone())
            .typed(DelegationSCProxy)
            .remove_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        eprintln!("Nodes removed successfully");

        Ok(())
    }

    pub async fn unjail_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(
                self.gas_limit
                    .unwrap_or(NODE_OPS_BASE_GAS + NODE_OPS_GAS_PER_NODE * bls_keys.len() as u64),
            )
            .opt_relayer(self.relayer.clone())
            .typed(DelegationSCProxy)
            .unjail_nodes(
                MultiValueVec::from(bls_keys),
                BigUint::from(UNJAIL_PRICE_PER_NODE),
            )
            .try_run()
            .await?;

        eprintln!("Nodes unjailed successfully");

        Ok(())
    }

    pub async fn claim_rewards(&mut self, sender: &Bech32Address) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .claim_rewards() // Example delegation amount
            .gas(self.gas_limit.unwrap_or(12000000))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Claim rewards successfully");

        Ok(())
    }

    pub async fn redelegate_rewards(&mut self, sender: &Bech32Address) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .redelegate_rewards() // Example delegation amount
            .gas(self.gas_limit.unwrap_or(12000000))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Redelegate rewards successfully");

        Ok(())
    }

    pub async fn undelegate(
        &mut self,
        sender: &Bech32Address,
        egld_value: u128,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .undelegate(egld_value) // Example delegation amount
            .gas(self.gas_limit.unwrap_or(12000000))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Undelegate successfully");

        Ok(())
    }

    pub async fn withdraw(&mut self, sender: &Bech32Address) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .withdraw() // Example delegation amount
            .gas(self.gas_limit.unwrap_or(12000000))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;
        eprintln!("Withdraw successfully");

        Ok(())
    }

    pub async fn set_check_cap_on_redelegate_rewards(
        &mut self,
        state: bool,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(self.owner.clone())
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .set_check_cap_on_redelegate_rewards(state) // Example delegation amount
            .gas(self.gas_limit.unwrap_or(12000000))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Set check cap on redelegate rewards to: {}", state);

        Ok(())
    }
}
