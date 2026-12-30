mod delegation_sc_interact_cli;
mod delegation_sc_interact_state;

use std::vec;

use clap::Parser;
pub use delegation_sc_interact_state::State;

use multiversx_sc_snippets::{imports::*, sdk::gateway::SetStateAccount};

pub async fn delegation_sc_interact_cli() -> InteractorResult<()> {
    env_logger::init();

    let mut interact = DelegateCallsInteract::from_config().await?;

    let cli = delegation_sc_interact_cli::InteractCli::parse();
    match cli.command {
        Some(delegation_sc_interact_cli::InteractCliCommand::Create(args)) => {
            interact.set_state(&interact.owner.to_address()).await?;
            interact
                .create_new_delegation_contract(
                    args.total_delegation_cap,
                    args.service_fee,
                    1250000000000000000000u128,
                )
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::GetAllContractAddresses) => {
            interact.get_all_contract_addresses().await?;
            Ok(())
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::SetMetadata(args)) => {
            interact
                .set_metadata(&args.name, &args.website, &args.identifier)
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::ChangeServiceFee(args)) => {
            interact.change_service_fee(args.fee).await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::SetAutomaticActivation(args)) => {
            interact
                .set_automatic_activation(args.automatic_activation)
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::ModifyTotalDelegationCap(args)) => {
            interact
                .modify_total_delegation_cap(args.total_delegation_cap)
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::AddNode(args)) => {
            let bls_key = parse_bls_key(&args.public_key)?;
            let bls_sig = BLSSignature::parse_hex(&args.verified_message)
                .ok_or_else(|| InteractorError::setup("invalid BLS signature, expected hex"))?;
            interact.add_nodes(vec![(bls_key, bls_sig)]).await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::GetAllNodeStates) => {
            interact.get_all_node_states().await?;
            Ok(())
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::StakeNode(args)) => {
            interact
                .stake_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::UnstakeNode(args)) => {
            interact
                .unstake_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::RestakeNode(args)) => {
            interact
                .restake_unstaked_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::UnbondNode(args)) => {
            interact
                .unbond_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::RemoveNode(args)) => {
            interact
                .remove_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::UnjailNode(args)) => {
            interact
                .unjail_nodes(vec![parse_bls_key(&args.public_key)?])
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::Delegate(args)) => {
            interact
                .delegate(&parse_address(args.from)?, args.egld)
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::ClaimRewards(args)) => {
            interact.claim_rewards(&parse_address(args.from)?).await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::RedelegateRewards(args)) => {
            interact
                .redelegate_rewards(&parse_address(args.from)?)
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::UndelegateFunds(args)) => {
            interact
                .undelegate(&parse_address(args.from)?, args.egld)
                .await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::Withdraw(args)) => {
            interact.withdraw(&parse_address(args.from)?).await
        }
        Some(delegation_sc_interact_cli::InteractCliCommand::SetCheckCapOnRedelegateRewards(
            args,
        )) => {
            interact
                .set_check_cap_on_redelegate_rewards(args.check_cap_redelegate_rewards)
                .await
        }
        None => Ok(()),
    }
}

/// Parses a bech32 address given on the command line.
fn parse_address(address: String) -> InteractorResult<Bech32Address> {
    Bech32Address::try_from_bech32_string(address.clone())
        .map_err(|err| InteractorError::setup(format!("invalid address {address}: {err}")))
}

/// Parses a hex-encoded BLS key given on the command line.
fn parse_bls_key(public_key: &str) -> InteractorResult<BLSKey> {
    BLSKey::parse_hex(public_key).ok_or_else(|| {
        InteractorError::setup(format!("invalid BLS key {public_key}, expected hex"))
    })
}

/// The unjail price per node in the default chain config (2.5 EGLD).
const UNJAIL_PRICE_PER_NODE: u128 = 2_500_000_000_000_000_000;

pub struct DelegateCallsInteract {
    pub interactor: Interactor,
    pub owner: Bech32Address,
    pub delegator1: Bech32Address,
    pub delegator2: Bech32Address,
    pub state: AutoSave<State>,
}

impl DelegateCallsInteract {
    /// Connects as configured in the crate's `config.toml`, and loads its `state.toml`.
    pub async fn from_config() -> InteractorResult<Self> {
        let mut interactor = Interactor::empty().with_current_dir(env!("CARGO_MANIFEST_DIR"));
        let _: ConnectionConfig = interactor.load_config_toml().await?;
        Self::with_interactor(interactor).await
    }

    /// Connects as given, e.g. with [`ConnectionConfig::chain_simulator`].
    pub async fn new(config: &ConnectionConfig) -> InteractorResult<Self> {
        let interactor = Interactor::empty()
            .with_current_dir(env!("CARGO_MANIFEST_DIR"))
            .with_config(config)
            .await?;
        Self::with_interactor(interactor).await
    }

    /// Registers the test wallets on a connected interactor, and loads the state.
    async fn with_interactor(mut interactor: Interactor) -> InteractorResult<Self> {
        let owner = interactor
            .try_register_wallet(test_wallets::alice())
            .await?;
        let delegator1 = interactor.try_register_wallet(test_wallets::bob()).await?;
        let delegator2 = interactor.try_register_wallet(test_wallets::dan()).await?;
        let state = interactor.load_state::<State>()?;

        Ok(Self {
            interactor,
            owner: owner.into(),
            delegator1: delegator1.into(),
            delegator2: delegator2.into(),
            state,
        })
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
            .gas(60_000_000u64)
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

        println!(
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

        println!("All delegation contract addresses:");
        for address in addresses.iter() {
            println!("{}", Bech32Address::from(address).to_bech32_expr());
        }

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
            .gas(60_000_000u64)
            .try_run()
            .await?;

        println!("Metadata set successfully");

        Ok(())
    }

    pub async fn change_service_fee(&mut self, service_fee: u64) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .change_service_fee(service_fee)
            .gas(60_000_000u64)
            .try_run()
            .await?;

        println!("Change service fee successfully");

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
            .gas(60_000_000u64)
            .try_run()
            .await?;

        println!("Automatic activation set.");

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
            .gas(60_000_000u64)
            .try_run()
            .await?;

        println!("Automatic activation set.");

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

        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .add_nodes(arg)
            .gas(60_000_000u64)
            .try_run()
            .await?;

        println!("Nodes added successfully");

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

        println!("Node states: {node_states:?}");
        Ok(node_states)
    }

    pub async fn stake_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(1000000u64 + bls_keys.len() as u64 * 6000000u64)
            .typed(DelegationSCProxy)
            .stake_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        println!("Nodes staked successfully");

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
            .gas(12000000)
            .try_run()
            .await?;

        println!("Delegate successfully");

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

        println!("Total active stake: {}", total_stake);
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

        println!("User active stake: {}", active_stake);
        Ok(active_stake)
    }

    pub async fn unstake_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(1000000u64 + bls_keys.len() as u64 * 6000000u64)
            .typed(DelegationSCProxy)
            .unstake_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        println!("Nodes unstaked successfully");

        Ok(())
    }

    pub async fn restake_unstaked_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .restake_unstaked_nodes(MultiValueVec::from(bls_keys))
            .gas(30_000_000u64)
            .try_run()
            .await?;

        println!("Nodes restaked successfully");

        Ok(())
    }

    pub async fn unbond_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(1000000u64 + bls_keys.len() as u64 * 6000000u64)
            .typed(DelegationSCProxy)
            .unbond_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        println!("Nodes unbond successfully");

        Ok(())
    }

    pub async fn remove_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(1000000u64 + bls_keys.len() as u64 * 6000000u64)
            .typed(DelegationSCProxy)
            .remove_nodes(MultiValueVec::from(bls_keys))
            .try_run()
            .await?;

        println!("Nodes removed successfully");

        Ok(())
    }

    pub async fn unjail_nodes(&mut self, bls_keys: Vec<BLSKey>) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(&self.owner)
            .to(self.state.current_delegation_address()?)
            .gas(1000000u64 + bls_keys.len() as u64 * 6000000u64)
            .typed(DelegationSCProxy)
            .unjail_nodes(
                MultiValueVec::from(bls_keys),
                BigUint::from(UNJAIL_PRICE_PER_NODE),
            )
            .try_run()
            .await?;

        println!("Nodes unjailed successfully");

        Ok(())
    }

    pub async fn claim_rewards(&mut self, sender: &Bech32Address) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .claim_rewards() // Example delegation amount
            .gas(12000000)
            .try_run()
            .await?;

        println!("Claim rewards successfully");

        Ok(())
    }

    pub async fn redelegate_rewards(&mut self, sender: &Bech32Address) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .redelegate_rewards() // Example delegation amount
            .gas(12000000)
            .try_run()
            .await?;

        println!("Redelegate rewards successfully");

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
            .gas(12000000)
            .try_run()
            .await?;

        println!("Undelegate successfully");

        Ok(())
    }

    pub async fn withdraw(&mut self, sender: &Bech32Address) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_delegation_address()?)
            .typed(DelegationSCProxy)
            .withdraw() // Example delegation amount
            .gas(12000000)
            .try_run()
            .await?;
        println!("Withdraw successfully");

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
            .gas(12000000)
            .try_run()
            .await?;

        println!("Set check cap on redelegate rewards to: {}", state);

        Ok(())
    }
}
