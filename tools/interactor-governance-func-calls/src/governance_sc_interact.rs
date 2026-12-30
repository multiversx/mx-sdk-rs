mod governance_sc_interact_cli;
mod governance_sc_interact_state;

use clap::Parser;
pub use governance_sc_interact_state::State;

use multiversx_sc_snippets::{imports::*, sdk::gateway::SetStateAccount};

pub async fn governance_sc_interact_cli() -> InteractorResult<()> {
    env_logger::init();

    let mut interactor = GovernanceCallsInteract::from_config().await?;

    let cli = governance_sc_interact_cli::InteractCli::parse();
    match cli.command {
        Some(governance_sc_interact_cli::InteractCliCommand::Propose(args)) => {
            interactor
                .proposal(
                    &parse_address(args.from)?.to_address(),
                    &args.commit_hash,
                    args.start_vote_epoch,
                    args.end_vote_epoch,
                )
                .await
        }
        Some(governance_sc_interact_cli::InteractCliCommand::ViewConfig) => {
            interactor.view_config().await?;
            Ok(())
        }
        Some(governance_sc_interact_cli::InteractCliCommand::ViewProposal(args)) => {
            interactor.view_proposal(args.nonce).await
        }
        Some(governance_sc_interact_cli::InteractCliCommand::Vote(args)) => {
            interactor
                .vote(&parse_address(args.from)?, args.nonce, &args.vote)
                .await
        }
        Some(governance_sc_interact_cli::InteractCliCommand::DelegateVote(args)) => {
            interactor
                .delegate_vote(
                    &parse_address(args.from)?,
                    args.nonce,
                    &args.vote,
                    &parse_address(args.voter)?,
                    args.stake,
                )
                .await
        }
        Some(governance_sc_interact_cli::InteractCliCommand::Stake(args)) => {
            let bls_key = BLSKey::parse_hex(&args.bls_key)
                .ok_or_else(|| InteractorError::setup("invalid BLS key, expected hex"))?;
            let bls_signature = BLSSignature::parse_hex(&args.bls_signature)
                .ok_or_else(|| InteractorError::setup("invalid BLS signature, expected hex"))?;

            interactor
                .stake(
                    parse_address(args.from)?,
                    vec![(bls_key, bls_signature)],
                    args.amount,
                )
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

pub struct GovernanceCallsInteract {
    pub interactor: Interactor,
    pub owner: Bech32Address,
    pub user1: Bech32Address,
    pub user2: Bech32Address,
    pub delegator: Bech32Address,
    pub state: AutoSave<State>,
}

impl GovernanceCallsInteract {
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
        let owner = interactor.try_register_wallet(test_wallets::eve()).await?;
        let user1 = interactor.try_register_wallet(test_wallets::mike()).await?;
        let user2 = interactor.try_register_wallet(test_wallets::judy()).await?;
        let delegator = interactor
            .try_register_wallet(test_wallets::heidi())
            .await?;
        let state = interactor.load_state::<State>()?;

        Ok(Self {
            interactor,
            owner: owner.into(),
            user1: user1.into(),
            user2: user2.into(),
            delegator: delegator.into(),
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

    pub async fn view_config(&mut self) -> InteractorResult<GovernanceConfigResult> {
        let result = self
            .interactor
            .query()
            .to(GovernanceSystemSCAddress)
            .typed(GovernanceSCProxy)
            .view_config()
            .returns(ReturnsResult)
            .try_run()
            .await?;

        println!("view config: {:#?}", result);
        Ok(result)
    }

    pub async fn proposal(
        &mut self,
        sender: &Address,
        commit_hash: &str,
        start_vote_epoch: u64,
        end_vote_epoch: u64,
    ) -> InteractorResult<()> {
        println!(
            "proposing hash: {commit_hash}, start epoch: {start_vote_epoch}, end epoch: {end_vote_epoch}"
        );

        let proposal_fee = self.view_config().await?.proposal_fee;
        let proposal_fee: u128 = proposal_fee.parse().map_err(|err| {
            InteractorError::InvalidResponse(InvalidResponse::new(
                "proposal fee",
                &proposal_fee,
                err,
            ))
        })?;

        let logs = self
            .interactor
            .tx()
            .from(sender)
            .to(GovernanceSystemSCAddress)
            .typed(GovernanceSCProxy)
            .proposal(commit_hash, start_vote_epoch, end_vote_epoch, proposal_fee)
            .gas(60_000_000u64)
            .returns(ReturnsLogs)
            .try_run()
            .await?;

        for log in logs {
            if log.endpoint == "proposal" && log.topics.len() >= 4 {
                let nonce = &log.topics[0];
                println!("proposal nonce: {:?}", nonce);
            }
        }

        Ok(())
    }

    pub async fn view_proposal(&mut self, nonce: u64) -> InteractorResult<()> {
        let result = self
            .interactor
            .query()
            .to(GovernanceSystemSCAddress)
            .typed(GovernanceSCProxy)
            .view_proposal(nonce)
            .returns(ReturnsResult)
            .try_run()
            .await?;

        println!(
            r#"view proposal with nonce {nonce}:
    proposal_cost: {},
    commit_hash: {},
    proposal_nonce: {},
    issuer_address: {},
    start_vote_epoch: {},
    end_vote_epoch: {},
    quorum_stake: {},
    yes: {},
    no: {},
    veto: {},
    abstain: {},
    closed: {},
    passed: {},"#,
            result.proposal_cost.to_display(),
            result.commit_hash,
            result.proposal_nonce,
            Bech32Address::from(result.issuer_address).to_bech32_expr(),
            result.start_vote_epoch,
            result.end_vote_epoch,
            result.quorum_stake.to_display(),
            result.yes.to_display(),
            result.no.to_display(),
            result.veto.to_display(),
            result.abstain.to_display(),
            result.closed,
            result.passed
        );

        Ok(())
    }

    pub async fn vote(
        &mut self,
        sender: &Bech32Address,
        nonce: u64,
        vote_type: &str,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(GovernanceSystemSCAddress)
            .typed(GovernanceSCProxy)
            .vote(nonce, vote_type)
            .gas(60_000_000u64)
            .try_run()
            .await?;

        Ok(())
    }

    /// Delegates a vote. A failed transaction is returned as
    /// [`DispatchError::TxFailed`], wrapped in [`InteractorError::Dispatch`].
    pub async fn delegate_vote(
        &mut self,
        sender: &Bech32Address,
        nonce: u64,
        vote: &str,
        voter: &Bech32Address,
        stake: u64,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(GovernanceSystemSCAddress)
            .typed(GovernanceSCProxy)
            .delegate_vote(nonce, vote, voter, stake)
            .gas(60_000_000u64)
            .try_run()
            .await?;

        println!("Delegate vote successfully done!");
        Ok(())
    }

    pub async fn stake(
        &mut self,
        sender: Bech32Address,
        bls_keys_signatures: Vec<(BLSKey, BLSSignature)>,
        amount: u128,
    ) -> InteractorResult<()> {
        let managed_bls_keys_signatures = MultiValueVec::from(
            bls_keys_signatures
                .into_iter()
                .map(MultiValue2::from)
                .collect::<Vec<_>>(),
        );

        let total_amount = amount * managed_bls_keys_signatures.len() as u128;

        self.interactor
            .tx()
            .from(sender)
            .to(ValidatorSystemSCAddress)
            .typed(ValidatorSCProxy)
            .stake(managed_bls_keys_signatures, total_amount)
            .gas(60_000_000u64)
            .try_run()
            .await?;

        println!("Stake successfully done!");

        Ok(())
    }
}
