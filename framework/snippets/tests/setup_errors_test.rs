//! Setup failures that do not need a gateway: config, state and set-state files.

use std::path::{Path, PathBuf};

use multiversx_sc_snippets::{
    ConnectionConfig, FileError, HttpInteractor, InteractorError, load_toml_config,
};

/// A fresh, empty directory under the system temp dir.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mx-snippets-setup-errors-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn interactor_in(dir: &Path) -> HttpInteractor {
    HttpInteractor::empty().with_current_dir(dir)
}

#[derive(Default, serde::Serialize, serde::Deserialize, Debug, PartialEq)]
struct State {
    counter: u32,
}

#[test]
fn config_file_missing() {
    let dir = temp_dir("config-missing");
    let path = dir.join("config.toml");

    let err = load_toml_config::<ConnectionConfig>(&path).unwrap_err();
    assert!(matches!(&err, FileError::Read { .. }), "{err}");
    assert_eq!(err.path(), &path);
    assert!(err.to_string().starts_with("cannot read "), "{err}");
}

#[test]
fn config_file_invalid() {
    let dir = temp_dir("config-invalid");
    let path = dir.join("config.toml");
    std::fs::write(
        &path,
        "gateway_uri = 'http://localhost'\nchain_type = 'moon'\n",
    )
    .unwrap();

    let err = load_toml_config::<ConnectionConfig>(&path).unwrap_err();
    assert!(matches!(&err, FileError::Parse { .. }), "{err}");
    assert!(err.to_string().contains("moon"), "{err}");
}

#[test]
fn config_file_valid() {
    let dir = temp_dir("config-valid");
    let path = dir.join("config.toml");
    std::fs::write(
        &path,
        "gateway_uri = 'http://localhost'\nchain_type = 'real'\n",
    )
    .unwrap();

    let config = load_toml_config::<ConnectionConfig>(&path).unwrap();
    assert_eq!(config.gateway_uri, "http://localhost");
}

#[tokio::test]
async fn config_load_stops_at_the_file() {
    let dir = temp_dir("config-load");
    let mut interactor = interactor_in(&dir);

    let err = interactor
        .load_config_toml::<ConnectionConfig>()
        .await
        .unwrap_err();
    assert!(
        matches!(err, InteractorError::File(FileError::Read { .. })),
        "{err}"
    );
}

#[tokio::test]
async fn debug_prints_the_message() {
    let dir = temp_dir("debug");
    let mut interactor = interactor_in(&dir);

    let err = interactor
        .load_config_toml::<ConnectionConfig>()
        .await
        .unwrap_err();
    assert!(err.to_string().starts_with("cannot read "), "{err}");
    assert_eq!(format!("{err:?}"), err.to_string());

    let InteractorError::File(file_err) = err else {
        panic!("expected a file error");
    };
    assert_eq!(format!("{file_err:?}"), file_err.to_string());
}

#[test]
fn state_file() {
    let dir = temp_dir("state");
    let interactor = interactor_in(&dir);

    // missing: default
    let mut state = interactor.load_state::<State>().unwrap();
    assert_eq!(*state, State::default());
    state.disable();

    // invalid
    std::fs::write(dir.join("state.toml"), "counter = 'not a number'").unwrap();
    let Err(err) = interactor.load_state::<State>() else {
        panic!("expected a parse error");
    };
    assert!(matches!(&err, FileError::Parse { .. }), "{err}");

    // valid
    std::fs::write(dir.join("state.toml"), "counter = 3").unwrap();
    let mut state = interactor.load_state::<State>().unwrap();
    assert_eq!(state.counter, 3);
    state.disable();
}

#[test]
fn set_state_file() {
    let dir = temp_dir("set-state");
    let interactor = interactor_in(&dir);

    // missing: empty
    assert!(interactor.get_accounts_from_file().unwrap().is_empty());

    // invalid
    std::fs::write(interactor.get_state_file_path(), "not json").unwrap();
    let err = interactor.get_accounts_from_file().unwrap_err();
    assert!(matches!(&err, FileError::Parse { .. }), "{err}");
}
