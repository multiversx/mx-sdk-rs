mod adder_interactor_cli;

use adder::adder_proxy;
use clap::Parser;
use multiversx_sc_snippets::imports::*;
use serde::{Deserialize, Serialize};

/// Adder Interact general settings
#[derive(Debug, Deserialize)]
pub struct GeneralConfig {
    pub contract_path: ConfigPath,
}

/// Adder Interact configuration
#[derive(Debug, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub connection: ConnectionConfig,
    pub owner: WalletConfig,
    pub wallet: WalletConfig,
    #[serde(rename = "ledger-wallet")]
    pub ledger_wallet: Option<WalletConfig>,
    pub relayer: Option<WalletConfig>,
}

impl InteractorConfig for Config {
    fn connection(&self) -> &ConnectionConfig {
        &self.connection
    }

    fn register_wallets(&self) -> Result<Vec<Wallet>, WalletError> {
        let mut wallets = vec![self.owner.load()?.clone(), self.wallet.load()?.clone()];
        #[cfg(feature = "ledger")]
        if let Some(ledger_wallet) = &self.ledger_wallet {
            wallets.push(ledger_wallet.load()?.clone());
        }
        if let Some(relayer) = &self.relayer {
            wallets.push(relayer.load()?.clone());
        }
        Ok(wallets)
    }
}

/// Adder Interact state
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    pub adder_address: Option<Bech32Address>,
}

impl State {
    /// Returns the adder contract
    pub fn current_adder_address(&self) -> InteractorResult<&Bech32Address> {
        self.adder_address
            .as_ref()
            .ok_or_else(|| InteractorError::setup("no known adder contract, deploy first"))
    }
}

pub async fn adder_cli() -> InteractorResult<()> {
    env_logger::init();

    let mut adder_interact = AdderInteractor::from_config().await?;

    let cli = adder_interactor_cli::InteractCli::parse();
    match &cli.command {
        Some(adder_interactor_cli::InteractCliCommand::Deploy) => adder_interact.deploy().await,
        Some(adder_interactor_cli::InteractCliCommand::Upgrade(args)) => {
            let owner_address = adder_interact.config.owner.address();
            adder_interact.upgrade(args.value, &owner_address).await
        }
        Some(adder_interactor_cli::InteractCliCommand::Sum) => {
            let sum = adder_interact.get_sum().await?;
            println!("sum: {sum}");
            Ok(())
        }
        Some(adder_interactor_cli::InteractCliCommand::Add(args)) => {
            adder_interact.add(args.value).await
        }
        Some(adder_interactor_cli::InteractCliCommand::AddRelayed(args)) => {
            adder_interact.add_relayed(args.value).await
        }
        Some(adder_interactor_cli::InteractCliCommand::AddLedger(args)) => {
            adder_interact.add_ledger(args.value).await
        }
        None => Ok(()),
    }
}

pub struct AdderInteractor {
    pub interactor: Interactor,
    pub config: Config,
    pub state: AutoSave<State>,
}

impl AdderInteractor {
    pub async fn from_config() -> InteractorResult<Self> {
        let mut interactor = Interactor::empty().with_current_dir(env!("CARGO_MANIFEST_DIR"));
        let config: Config = interactor.load_config_toml().await?;
        let state = interactor.load_state::<State>()?;
        Ok(AdderInteractor {
            interactor,
            config,
            state,
        })
    }

    pub async fn generate_blocks(&self, num_blocks: u64) -> InteractorResult<()> {
        self.interactor.generate_blocks(num_blocks).await?;
        Ok(())
    }

    pub async fn deploy(&mut self) -> InteractorResult<()> {
        let owner_address = self.config.owner.address();
        let new_address = self
            .interactor
            .tx()
            .id("interactor deploy")
            .from(&owner_address)
            .gas(100_000_000)
            .typed(adder_proxy::AdderProxy)
            .init(0u64)
            .code(&self.config.general.contract_path)
            .returns(ReturnsNewBech32Address)
            .try_run()
            .await?;

        println!("new address: {new_address}");
        self.state.adder_address = Some(new_address);
        Ok(())
    }

    /// Upgrades the contract. A failed upgrade is returned as
    /// [`DispatchError::TxFailed`], wrapped in [`InteractorError::Dispatch`].
    pub async fn upgrade(
        &mut self,
        new_value: u32,
        sender: &Bech32Address,
    ) -> InteractorResult<()> {
        self.interactor
            .tx()
            .from(sender)
            .to(self.state.current_adder_address()?)
            .gas(6_000_000)
            .typed(adder_proxy::AdderProxy)
            .upgrade(new_value)
            .code(&self.config.general.contract_path)
            .code_metadata(CodeMetadata::UPGRADEABLE)
            .try_run()
            .await?;

        println!("Contract successfully upgraded.");
        Ok(())
    }

    pub async fn get_sum(&mut self) -> InteractorResult<RustBigUint> {
        self.interactor
            .query()
            .to(self.state.current_adder_address()?)
            .typed(adder_proxy::AdderProxy)
            .sum()
            .returns(ReturnsResultUnmanaged)
            .try_run()
            .await
    }

    pub async fn add(&mut self, value: u32) -> InteractorResult<()> {
        self.interactor
            .tx()
            .id("interactor add")
            .from(self.config.wallet.address())
            .to(self.state.current_adder_address()?)
            .gas(6_000_000u64)
            .typed(adder_proxy::AdderProxy)
            .add(value)
            .try_run()
            .await?;

        println!("Successfully performed add");
        Ok(())
    }

    pub async fn add_ledger(&mut self, value: u32) -> InteractorResult<()> {
        let ledger_wallet = self
            .config
            .ledger_wallet
            .as_ref()
            .ok_or_else(|| InteractorError::setup("ledger wallet not configured"))?;
        self.interactor
            .tx()
            .id("interactor add")
            .from(ledger_wallet.address())
            .to(self.state.current_adder_address()?)
            .gas(6_000_000u64)
            .typed(adder_proxy::AdderProxy)
            .add(value)
            .try_run()
            .await?;

        println!("Successfully performed add via ledger");
        Ok(())
    }

    /// Same as `add`, but uses the configured relayer to pay the gas.
    /// Requires `[relayer]` to be set in config.toml.
    /// The gas limit includes an extra base cost (50 000) for the relay operation.
    pub async fn add_relayed(&mut self, value: u32) -> InteractorResult<()> {
        let relayer = self
            .config
            .relayer
            .as_ref()
            .ok_or_else(|| InteractorError::setup("relayer expected in config"))?;
        self.interactor
            .tx()
            .id("interactor add relayed")
            .from(self.config.wallet.address())
            .relayer(relayer.address())
            .to(self.state.current_adder_address()?)
            .gas(6_050_000u64)
            .typed(adder_proxy::AdderProxy)
            .add(value)
            .try_run()
            .await?;

        println!("Successfully performed relayed add");
        Ok(())
    }
}
