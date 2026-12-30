use multiversx_sc_snippets::{hex, imports::*, sdk::gateway::SetStateAccount};

use crate::cli::{
    cli_args_tx_system::SystemCommandArgs,
    cli_args_tx_system_governance::{
        GovernanceCliAction, GovernanceCliArgs, ValidatorCliAction, ValidatorCliArgs,
    },
};
use crate::cmd::tx_cli::tx_cli_common::{
    create_interactor, load_relayer_for_interactor, load_wallet, parse_bech32_address,
};

/// `sc-meta tx system governance`: sends from the CLI wallet, through the given gateway.
pub async fn tx_system_governance(args: &GovernanceCliArgs) -> InteractorResult<()> {
    let mut interact = GovernanceCallsInteract::from_cli(args.command.args()).await?;
    let sender = interact.owner.clone();

    match &args.command {
        GovernanceCliAction::ViewConfig(_) => {
            let config = interact.view_config().await?;
            print_json(&serde_json::json!({
                "proposalFee": config.proposal_fee,
                "lostProposalFee": config.lost_proposal_fee,
                "minQuorum": config.min_quorum,
                "minVetoThreshold": config.min_veto_threshold,
                "minPassThreshold": config.min_pass_threshold,
                "lastProposalNonce": config.last_proposal_nonce,
            }))
        }
        GovernanceCliAction::ViewProposal(args) => {
            let proposal = interact.view_proposal(args.proposal_nonce).await?;
            let hrp = interact.interactor.get_hrp();
            print_json(&serde_json::json!({
                "proposalCost": proposal.proposal_cost.to_display().to_string(),
                "commitHash": proposal.commit_hash,
                "proposalNonce": proposal.proposal_nonce,
                "issuer": proposal.issuer_address.to_bech32(hrp).to_bech32_string(),
                "startVoteEpoch": proposal.start_vote_epoch,
                "endVoteEpoch": proposal.end_vote_epoch,
                "quorumStake": proposal.quorum_stake.to_display().to_string(),
                "yes": proposal.yes.to_display().to_string(),
                "no": proposal.no.to_display().to_string(),
                "veto": proposal.veto.to_display().to_string(),
                "abstain": proposal.abstain.to_display().to_string(),
                "closed": proposal.closed,
                "passed": proposal.passed,
            }))
        }
        GovernanceCliAction::Propose(args) => {
            interact
                .proposal(
                    &sender.to_address(),
                    &args.commit_hash,
                    args.start_vote_epoch,
                    args.end_vote_epoch,
                )
                .await
        }
        GovernanceCliAction::Vote(args) => {
            interact
                .vote(&sender, args.proposal_nonce, &args.vote)
                .await
        }
        GovernanceCliAction::DelegateVote(args) => {
            let voter = parse_bech32_address(&args.voter)?;
            interact
                .delegate_vote(&sender, args.proposal_nonce, &args.vote, &voter, args.stake)
                .await
        }
    }
}

/// `sc-meta tx system validator`: sends from the CLI wallet, through the given gateway.
pub async fn tx_system_validator(args: &ValidatorCliArgs) -> InteractorResult<()> {
    let mut interact = GovernanceCallsInteract::from_cli(args.command.args()).await?;
    let sender = interact.owner.clone();

    match &args.command {
        ValidatorCliAction::Stake(args) => {
            let bls_key = BLSKey::parse_hex(&args.bls_key).ok_or_else(|| {
                InteractorError::setup(format!("invalid BLS key {}, expected hex", args.bls_key))
            })?;
            let bls_signature = BLSSignature::parse_hex(&args.bls_signature)
                .ok_or_else(|| InteractorError::setup("invalid BLS signature, expected hex"))?;
            interact
                .stake(sender, vec![(bls_key, bls_signature)], args.amount)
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

pub struct GovernanceCallsInteract {
    pub interactor: Interactor,
    /// The sender of all transactions.
    pub owner: Bech32Address,
    /// Overrides the default gas limit of each operation.
    pub gas_limit: Option<u64>,
    /// Pays the gas, if set (relayed v3).
    pub relayer: Option<Bech32Address>,
}

impl GovernanceCallsInteract {
    /// Connects as given, e.g. with [`ConnectionConfig::chain_simulator`], for tests.
    ///
    /// The owner is the test wallet eve. Also registers mike, judy and heidi.
    pub async fn new(config: &ConnectionConfig) -> InteractorResult<Self> {
        let mut interactor = Interactor::empty()
            .with_current_dir(env!("CARGO_MANIFEST_DIR"))
            .with_config(config)
            .await?;
        let owner = interactor.try_register_wallet(test_wallets::eve()).await?;
        interactor.try_register_wallet(test_wallets::mike()).await?;
        interactor.try_register_wallet(test_wallets::judy()).await?;
        interactor
            .try_register_wallet(test_wallets::heidi())
            .await?;

        Ok(Self {
            interactor,
            owner: owner.into(),
            gas_limit: None,
            relayer: None,
        })
    }

    /// Connects as given on the command line.
    ///
    /// A query needs no wallet: then there is no sender (the zero address, not registered),
    /// so a transaction would fail.
    pub(crate) async fn from_cli(args: SystemCommandArgs<'_>) -> InteractorResult<Self> {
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
                    gas_limit: Some(common.tx.gas_limit),
                    relayer,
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

        Ok(result)
    }

    pub async fn proposal(
        &mut self,
        sender: &Address,
        commit_hash: &str,
        start_vote_epoch: u64,
        end_vote_epoch: u64,
    ) -> InteractorResult<()> {
        eprintln!(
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
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .returns(ReturnsLogs)
            .try_run()
            .await?;

        for log in logs {
            if log.endpoint == "proposal" && log.topics.len() >= 4 {
                let nonce = u64::top_decode(log.topics[0].as_slice()).map_err(|err| {
                    InteractorError::InvalidResponse(InvalidResponse::new(
                        "proposal nonce",
                        &hex::encode(&log.topics[0]),
                        err.message_str(),
                    ))
                })?;
                eprintln!("proposal nonce: {nonce}");
            }
        }

        Ok(())
    }

    pub async fn view_proposal(
        &mut self,
        nonce: u64,
    ) -> InteractorResult<ProposalViewResult<StaticApi>> {
        let result = self
            .interactor
            .query()
            .to(GovernanceSystemSCAddress)
            .typed(GovernanceSCProxy)
            .view_proposal(nonce)
            .returns(ReturnsResult)
            .try_run()
            .await?;

        Ok(result)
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
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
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
        stake: u128,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(GovernanceSystemSCAddress)
            .typed(GovernanceSCProxy)
            .delegate_vote(nonce, vote, voter, stake)
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Delegate vote successfully done!");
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
            .gas(self.gas_limit.unwrap_or(60_000_000u64))
            .opt_relayer(self.relayer.clone())
            .try_run()
            .await?;

        eprintln!("Stake successfully done!");

        Ok(())
    }
}
