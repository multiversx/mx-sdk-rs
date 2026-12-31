use multiversx_sc_snippets::imports::*;

use crate::cli::{
    cli_args_tx_system::SystemCommandArgs,
    cli_args_tx_system_validator::{ValidatorCliAction, ValidatorCliArgs},
};
use crate::cmd::tx_cli::tx_cli_common::{
    create_interactor, load_relayer_for_interactor, load_wallet,
};

/// `sc-meta tx system validator`: sends from the CLI wallet, through the given gateway.
pub async fn tx_system_validator(args: &ValidatorCliArgs) -> InteractorResult<()> {
    let mut interact = ValidatorInteractor::from_cli(args.command.args()).await?;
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

pub struct ValidatorInteractor {
    pub interactor: Interactor,
    /// The sender of all transactions, owner of the staked nodes.
    pub owner: Bech32Address,
    /// Overrides the default gas limit of each operation.
    pub gas_limit: Option<u64>,
    /// Pays the gas, if set (relayed v3).
    pub relayer: Option<Bech32Address>,
}

impl ValidatorInteractor {
    /// Connects as given, e.g. with [`ConnectionConfig::chain_simulator`], for tests.
    ///
    /// The owner is the test wallet eve. Also registers mike, to stake from.
    pub async fn new(config: &ConnectionConfig) -> InteractorResult<Self> {
        let mut interactor = Interactor::empty()
            .with_current_dir(env!("CARGO_MANIFEST_DIR"))
            .with_config(config)
            .await?;
        let owner = interactor.try_register_wallet(test_wallets::eve()).await?;
        interactor.try_register_wallet(test_wallets::mike()).await?;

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
                    gas_limit: common.tx.gas_limit,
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

    /// Stakes the given nodes, `amount` each, from `sender`, who becomes their owner.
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
