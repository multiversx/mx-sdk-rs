use multiversx_sc_meta::cmd::tx_cli::tx_cli_system::system_sc_interact::{
    NftDummyAttributes, SysFuncCallsInteract,
};
use multiversx_sc_snippets::{
    imports::{ConnectionConfig, EsdtLocalRole, EsdtTokenType, InteractorResult, RustBigUint},
    test_wallets,
};

const ISSUE_COST: u64 = 50000000000000000u64;

#[tokio::test]
#[cfg_attr(not(feature = "chain-simulator-tests"), ignore)]
async fn cs_builtin_run_tests() -> InteractorResult<()> {
    cs_builtin_func_tokens_test().await?;
    change_to_dynamic_test().await?;
    update_token_test().await?;
    modify_creator().await?;
    transfer_role().await?;

    Ok(())
}

async fn cs_builtin_func_tokens_test() -> InteractorResult<()> {
    let mut interact = SysFuncCallsInteract::new(&ConnectionConfig::chain_simulator()).await?;

    // issue dynamic NFT
    interact
        .issue_dynamic_token(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            EsdtTokenType::DynamicNFT,
            0usize,
        )
        .await?;

    // issue dynamic SFT
    interact
        .issue_dynamic_token(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            EsdtTokenType::DynamicSFT,
            0usize,
        )
        .await?;

    // issue dynamic META
    interact
        .issue_dynamic_token(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            EsdtTokenType::DynamicMeta,
            18usize,
        )
        .await?;

    // issue dynamic META with all roles
    let _ = interact
        .issue_token_all_roles(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            0usize,
            EsdtTokenType::DynamicMeta,
        )
        .await?;

    // issue dynamic SFT with all roles
    let _ = interact
        .issue_token_all_roles(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            0usize,
            EsdtTokenType::DynamicSFT,
        )
        .await?;

    // issue dynamic NFT with all roles
    let dynamic_nft_token_id = interact
        .issue_token_all_roles(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            0usize,
            EsdtTokenType::DynamicNFT,
        )
        .await?;

    println!("Dynamic NFT token id issued: {dynamic_nft_token_id:?}");

    // mint NFT
    let nonce = interact
        .mint_nft(
            dynamic_nft_token_id.as_bytes(),
            RustBigUint::from(1u64),
            b"myNFT",
            30u64,
            b"",
            &NftDummyAttributes {
                creation_epoch: 2u64,
                cool_factor: 3u8,
            },
            &[],
        )
        .await?;

    println!("Dynamic NFT minted at nonce {nonce:?}");

    // modify royalties
    interact
        .modify_royalties(dynamic_nft_token_id.as_bytes(), nonce, 20u64)
        .await?;

    println!("Royalties changed for {dynamic_nft_token_id:?} with nonce {nonce:?}");

    // set new uris
    let uris = vec!["thisianuri.com".to_string()];
    interact
        .set_new_uris(dynamic_nft_token_id.as_bytes(), nonce, &uris)
        .await?;
    interact
        .check_nft_uris(&dynamic_nft_token_id, nonce, &uris)
        .await?;

    println!("New uris set for {dynamic_nft_token_id:?} with nonce {nonce:?}");

    let uris = vec!["uri1_update1".to_string(), "uri2_update2".to_string()];
    // metadata update
    interact
        .metadata_update(
            dynamic_nft_token_id.as_bytes(),
            nonce,
            b"TESTNFT",
            30u64,
            b"new_hash",
            &NftDummyAttributes {
                creation_epoch: 3u64,
                cool_factor: 5u8,
            },
            &uris,
        )
        .await?;
    interact
        .check_nft_uris(&dynamic_nft_token_id, nonce, &uris)
        .await?;
    println!("Metadata updated for {dynamic_nft_token_id:?} with nonce {nonce:?}");

    let uris = vec!["uri1_recreate1".to_string(), "uri2_recreate2".to_string()];
    // metadata recreate
    interact
        .metadata_recreate(
            dynamic_nft_token_id.as_bytes(),
            nonce,
            b"TESTNFT",
            30u64,
            b"new_hash_recreated",
            &NftDummyAttributes {
                creation_epoch: 100u64,
                cool_factor: 1u8,
            },
            &uris,
        )
        .await?;
    interact
        .check_nft_uris(&dynamic_nft_token_id, nonce, &uris)
        .await?;
    println!(
        "Metadata recreated for {dynamic_nft_token_id:?} with nonce {nonce:?}. A new token has been created."
    );

    // metadata recreate with empty uris
    interact
        .metadata_recreate(
            dynamic_nft_token_id.as_bytes(),
            nonce,
            b"TESTNFT",
            30u64,
            b"new_hash_recreated",
            &NftDummyAttributes {
                creation_epoch: 100u64,
                cool_factor: 1u8,
            },
            &[],
        )
        .await?;
    interact
        .check_nft_uris(&dynamic_nft_token_id, nonce, &[])
        .await?;
    println!(
        "Metadata recreated for {dynamic_nft_token_id:?} with nonce {nonce:?}. A new token has been created."
    );

    Ok(())
}

async fn change_to_dynamic_test() -> InteractorResult<()> {
    let mut interact = SysFuncCallsInteract::new(&ConnectionConfig::chain_simulator()).await?;

    // issue NFT with all roles
    let _ = interact
        .issue_token_all_roles(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            0usize,
            EsdtTokenType::NonFungible,
        )
        .await?;

    // issue META token with all roles
    let meta_token_id = interact
        .issue_token_all_roles(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            18usize,
            EsdtTokenType::MetaFungible,
        )
        .await?;

    // change META to dynamic
    interact.change_to_dynamic(meta_token_id.as_bytes()).await?;

    // issue SFT token with all roles
    let sft_token_id = interact
        .issue_token_all_roles(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            18usize,
            EsdtTokenType::SemiFungible,
        )
        .await?;

    // change SFT to dynamic
    interact.change_to_dynamic(sft_token_id.as_bytes()).await?;

    Ok(())
}

async fn update_token_test() -> InteractorResult<()> {
    let mut interact = SysFuncCallsInteract::new(&ConnectionConfig::chain_simulator()).await?;

    // issue NFT with all roles
    let nft_token_id = interact
        .issue_token_all_roles(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            0usize,
            EsdtTokenType::NonFungible,
        )
        .await?;

    // update NFT
    interact.update_token(nft_token_id.as_bytes()).await?;

    Ok(())
}

async fn modify_creator() -> InteractorResult<()> {
    let mut interact = SysFuncCallsInteract::new(&ConnectionConfig::chain_simulator()).await?;

    // issue dynamic NFT
    let dynamic_nft_token_id = interact
        .issue_dynamic_token(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            EsdtTokenType::DynamicNFT,
            0usize,
        )
        .await?;

    // set roles
    interact
        .set_roles(&dynamic_nft_token_id, vec![EsdtLocalRole::NftCreate])
        .await?;

    // mint NFT
    let nonce = interact
        .mint_nft(
            dynamic_nft_token_id.as_bytes(),
            RustBigUint::from(1u64),
            b"myNFT",
            30u64,
            b"",
            &NftDummyAttributes {
                creation_epoch: 2u64,
                cool_factor: 3u8,
            },
            &[],
        )
        .await?;

    println!("Dynamic NFT minted at nonce {nonce:?}");

    // set roles for mike, the other registered wallet
    let other_address = test_wallets::mike().to_bech32();
    interact
        .set_roles_for(
            &other_address,
            &dynamic_nft_token_id,
            vec![EsdtLocalRole::ModifyCreator],
        )
        .await?;

    // send to mike
    interact
        .send_esdt(
            &other_address,
            dynamic_nft_token_id.as_bytes(),
            1u64,
            1u64.into(),
        )
        .await?;

    // modify creator, from mike
    interact
        .modify_creator(&other_address, dynamic_nft_token_id.as_bytes(), nonce)
        .await?;

    Ok(())
}

async fn transfer_role() -> InteractorResult<()> {
    let mut interact = SysFuncCallsInteract::new(&ConnectionConfig::chain_simulator()).await?;

    // issue dynamic NFT
    let dynamic_nft_token_id = interact
        .issue_dynamic_token(
            RustBigUint::from(ISSUE_COST),
            b"TESTNFT",
            b"TEST",
            EsdtTokenType::DynamicNFT,
            0usize,
        )
        .await?;

    // set roles
    interact
        .set_roles(&dynamic_nft_token_id, vec![EsdtLocalRole::Transfer])
        .await?;

    // get roles
    interact.get_roles(dynamic_nft_token_id.as_bytes()).await?;

    Ok(())
}

#[tokio::test]
#[ignore = "run on demand"]
async fn get_token_properties() -> InteractorResult<()> {
    let mut interact = SysFuncCallsInteract::new(&ConnectionConfig::chain_simulator()).await?;

    // issue dynamic NFT
    let dynamic_meta_esdt_token_id = interact
        .issue_dynamic_token(
            RustBigUint::from(ISSUE_COST),
            b"TESTMETA",
            b"TEST",
            EsdtTokenType::DynamicMeta,
            18usize,
        )
        .await?;

    // get properties
    let token_properties = interact
        .get_token_properties(dynamic_meta_esdt_token_id.as_bytes())
        .await?;

    assert!(token_properties.owner_address == interact.wallet_address.to_address());
    assert!(token_properties.token_name == "TESTMETA");
    assert!(token_properties.token_type == EsdtTokenType::DynamicMeta);
    assert!(token_properties.num_decimals == 18usize);
    assert!(!token_properties.is_paused);
    assert!(token_properties.can_upgrade);
    assert!(!token_properties.can_mint);
    assert!(!token_properties.can_burn);
    assert!(!token_properties.can_change_owner);
    assert!(!token_properties.can_pause);
    assert!(!token_properties.can_freeze);
    assert!(!token_properties.can_wipe);
    assert!(token_properties.can_add_special_roles);
    assert!(!token_properties.can_transfer_nft_create_role);
    assert!(!token_properties.nft_create_stopped);
    assert!(token_properties.num_wiped == 0usize);

    Ok(())
}
