//! Wallet loading failures: `WalletConfig::load` and config loading.

use std::path::PathBuf;

use multiversx_sc_snippets::{
    ConnectionConfig, HttpInteractor, InteractorConfig, InteractorError, WalletConfig, WalletError,
    sdk::{
        chain_core::std::Bech32Hrp,
        wallet::{Keystore, KeystoreRandomness, PrivateKey, Wallet},
    },
};

const ALICE_PRIVATE_KEY_HEX: &str =
    "413f42575f7f26fad3317a778771212fdb80245850981e48b58a4f25e344e8f9";

/// A fresh, empty directory under the system temp dir.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mx-snippets-wallet-errors-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes a keystore for Alice, encrypted with `password`.
fn write_keystore(dir: &std::path::Path, password: &str) -> PathBuf {
    let keystore = Keystore::encrypt(
        &PrivateKey::from_seed_hex_str(ALICE_PRIVATE_KEY_HEX).unwrap(),
        Bech32Hrp::try_from("erd").unwrap(),
        password,
        KeystoreRandomness {
            salt: [0u8; 32],
            iv: [1u8; 16],
            id: "a1b2c3d4-e5f6-7890-abcd-ef1234567890".to_string(),
        },
    );
    let path = dir.join("alice.json");
    std::fs::write(&path, keystore.to_json_string()).unwrap();
    path
}

#[test]
fn no_source() {
    let config: WalletConfig = toml::from_str("").unwrap();
    let err = config.load().unwrap_err();
    assert!(matches!(err, WalletError::NoSource), "{err}");
}

#[test]
fn unknown_test_wallet() {
    let err = WalletConfig::from_test_wallet("zorro").load().unwrap_err();
    assert!(
        matches!(err, WalletError::UnknownTestWallet { .. }),
        "{err}"
    );
    let message = err.to_string();
    assert!(message.contains("\"zorro\""), "{message}");
    assert!(message.contains("alice"), "{message}");
}

#[test]
fn pem_missing() {
    let path = temp_dir("pem-missing").join("missing.pem");
    let err = WalletConfig::from_pem(&path).load().unwrap_err();
    assert!(
        matches!(&err, WalletError::Pem { path: p, .. } if *p == path),
        "{err}"
    );
}

#[test]
fn keystore() {
    let dir = temp_dir("keystore");
    let path = write_keystore(&dir, "right");

    let err = WalletConfig::from_keyfile(&path, None).load().unwrap_err();
    assert!(matches!(err, WalletError::MissingPassword { .. }), "{err}");

    let err = WalletConfig::from_keyfile(&path, Some("wrong".to_owned()))
        .load()
        .unwrap_err();
    assert!(matches!(err, WalletError::Decrypt { .. }), "{err}");
    assert!(err.to_string().contains("invalid password"), "{err}");

    let config = WalletConfig::from_keyfile(&path, Some("right".to_owned()));
    assert!(config.load().unwrap().can_sign());

    let err = WalletConfig::from_keyfile(dir.join("missing.json"), Some("right".to_owned()))
        .load()
        .unwrap_err();
    assert!(matches!(err, WalletError::Keystore { .. }), "{err}");
}

#[test]
fn invalid_no_sig_address() {
    let err = WalletConfig::from_no_sig("erd1nope").load().unwrap_err();
    assert!(
        matches!(&err, WalletError::InvalidAddress { address, .. } if address == "erd1nope"),
        "{err}"
    );
}

#[cfg(not(feature = "ledger"))]
#[test]
fn ledger_unsupported() {
    let err = WalletConfig::from_ledger(0).load().unwrap_err();
    assert!(matches!(err, WalletError::LedgerUnsupported), "{err}");
}

#[test]
fn failed_load_is_not_cached() {
    let dir = temp_dir("retry");
    let path = dir.join("alice.pem");
    let config = WalletConfig::from_pem(&path);
    assert!(config.load().is_err());

    let alice_pem = include_str!("../../../sdk/core/src/test_wallets/alice.pem");
    std::fs::write(&path, alice_pem).unwrap();
    assert_eq!(
        config.address().to_bech32_str(),
        "erd1qyu5wthldzr8wx5c9ucg8kjagg0jfs53s8nr3zpz3hypefsdd8ssycr6th"
    );
}

#[test]
#[should_panic(expected = "unknown test wallet \"zorro\"")]
fn address_panics_with_the_message() {
    WalletConfig::from_test_wallet("zorro").address();
}

struct BadWalletConfig {
    connection: ConnectionConfig,
    wallet: WalletConfig,
}

impl InteractorConfig for BadWalletConfig {
    fn connection(&self) -> &ConnectionConfig {
        &self.connection
    }

    fn register_wallets(&self) -> Result<Vec<Wallet>, WalletError> {
        Ok(vec![self.wallet.load()?.clone()])
    }
}

/// The wallet is loaded before connecting, so the unreachable gateway is never contacted.
#[tokio::test]
async fn config_load_fails_on_the_wallet_first() {
    let config = BadWalletConfig {
        connection: toml::from_str("gateway_uri = 'http://127.0.0.1:1'\nchain_type = 'real'")
            .unwrap(),
        wallet: WalletConfig::from_test_wallet("zorro"),
    };
    let err = HttpInteractor::empty()
        .with_config(&config)
        .await
        .err()
        .unwrap();
    assert!(
        matches!(
            err,
            InteractorError::Wallet(WalletError::UnknownTestWallet { .. })
        ),
        "{err}"
    );
}
