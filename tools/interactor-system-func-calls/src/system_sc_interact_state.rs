use multiversx_sc_snippets::imports::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// State file
const STATE_FILE: &str = "state.toml";

/// SysFuncCalls Interact state
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    adder_address: Option<Bech32Address>,
}

impl State {
    // Deserializes state from file
    pub fn load_state() -> Result<Self, FileError> {
        let path = Path::new(STATE_FILE);
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(path).map_err(|source| FileError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        toml::from_str(&content).map_err(|err| FileError::Parse {
            path: path.to_path_buf(),
            source: Box::new(err),
        })
    }
}

impl Drop for State {
    // Serializes state to file; errors are reported, since `drop` cannot return them
    fn drop(&mut self) {
        let content = match toml::to_string(self) {
            Ok(content) => content,
            Err(err) => {
                eprintln!("cannot serialize the state: {err}");
                return;
            }
        };
        if let Err(err) = std::fs::write(STATE_FILE, content) {
            eprintln!("cannot write {STATE_FILE}: {err}");
        }
    }
}
