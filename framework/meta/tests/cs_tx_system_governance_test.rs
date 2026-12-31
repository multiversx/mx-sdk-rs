use multiversx_sc_meta::cmd::tx_cli::system::tx_cli_system_delegation::DelegationInteractor;
use multiversx_sc_meta::cmd::tx_cli::system::tx_cli_system_governance::GovernanceInteractor;
use multiversx_sc_meta::cmd::tx_cli::system::tx_cli_system_validator::ValidatorInteractor;
use multiversx_sc_snippets::{
    imports::{
        BLSSignature, ConnectionConfig, DispatchError, InteractorError, InteractorResult, Validator,
    },
    test_wallets,
};

#[tokio::test]
#[ignore = "configurable chain-simulator is not available in CI"]
async fn cs_governance_run_tests() -> InteractorResult<()> {
    let mut governance_interactor =
        GovernanceInteractor::new(&ConnectionConfig::chain_simulator()).await?;
    governance_interactor
        .set_state(&governance_interactor.owner.to_address())
        .await?;
    governance_interactor
        .set_state(&test_wallets::mike().to_address())
        .await?;
    governance_interactor
        .set_state(&test_wallets::heidi().to_address())
        .await?;

    let _ = governance_interactor
        .interactor
        .generate_blocks_until_epoch(8)
        .await?;

    governance_interactor
        .proposal(
            &governance_interactor.owner.to_address(),
            "6db132d759482f9f3515fe3ca8f72a8d6dc61244",
            9,
            11,
        )
        .await?;

    governance_interactor.view_config().await?;
    governance_interactor.view_proposal(1).await?;

    let mut delegation_interactor =
        DelegationInteractor::new(&ConnectionConfig::chain_simulator()).await?;
    let validator_1 = Validator::from_pem_file("tests/cs_tx_system/validatorKey1.pem")
        .map_err(InteractorError::Setup)?;
    let validator_2 = Validator::from_pem_file("tests/cs_tx_system/validatorKey2.pem")
        .map_err(InteractorError::Setup)?;
    let validator_3 = Validator::from_pem_file("tests/cs_tx_system/validatorKey3.pem")
        .map_err(InteractorError::Setup)?;

    let _ = delegation_interactor
        .interactor
        .add_key(validator_1.private_key.clone())
        .await?;
    let _ = delegation_interactor
        .interactor
        .add_key(validator_2.private_key.clone())
        .await?;
    let _ = delegation_interactor
        .interactor
        .add_key(validator_3.private_key.clone())
        .await?;

    delegation_interactor
        .set_state(&delegation_interactor.owner.to_address())
        .await?;
    delegation_interactor
        .set_state(&test_wallets::bob().to_address())
        .await?;
    delegation_interactor
        .set_state(&test_wallets::dan().to_address())
        .await?;

    let mut validator_interactor =
        ValidatorInteractor::new(&ConnectionConfig::chain_simulator()).await?;
    validator_interactor
        .stake(
            validator_interactor.owner.clone(),
            vec![(validator_1.public_key, BLSSignature::dummy("signed1"))],
            30_000_000_000_000_000_000_000u128,
        )
        .await?;

    validator_interactor
        .stake(
            test_wallets::mike().to_bech32(),
            vec![(validator_2.public_key, BLSSignature::dummy("signed2"))],
            40_000_000_000_000_000_000_000u128,
        )
        .await?;

    delegation_interactor
        .set_state(&delegation_interactor.owner.to_address())
        .await?;

    delegation_interactor
        .create_new_delegation_contract(0u128, 0u64, 40_000_000_000_000_000_000_000_u128)
        .await?;

    delegation_interactor
        .add_nodes(vec![(
            validator_3.public_key,
            BLSSignature::dummy("signed3"),
        )])
        .await?;

    delegation_interactor
        .stake_nodes(vec![validator_3.public_key])
        .await?;

    let err = governance_interactor
        .delegate_vote(
            &test_wallets::heidi().to_bech32(),
            1,
            "yes",
            &test_wallets::judy().to_bech32(),
            40000,
        )
        .await
        .expect_err("delegate vote should fail");
    match err {
        InteractorError::Dispatch(DispatchError::TxFailed(status)) => {
            assert_eq!(status.message, "user error");
        }
        other => panic!("unexpected error: {other}"),
    }

    delegation_interactor
        .delegate(
            &test_wallets::bob().to_bech32(),
            50_000_000_000_000_000_000_000u128,
        )
        .await?;

    let _ = governance_interactor
        .interactor
        .generate_blocks_until_epoch(10)
        .await?;

    governance_interactor
        .vote(&governance_interactor.owner.clone(), 1, "yes")
        .await?;

    Ok(())
}
