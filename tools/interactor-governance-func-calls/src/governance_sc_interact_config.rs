use multiversx_sc_snippets::imports::FileError;
use serde::Deserialize;
use std::path::Path;

/// Config file
const CONFIG_FILE: &str = "config.toml";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChainType {
    Real,
    Simulator,
}

/// GovernanceFuncCalls Interact configuration
#[derive(Debug, Deserialize)]
pub struct Config {
    gateway_uri: String,
    chain_type: ChainType,
}

impl Config {
    // Deserializes config from file
    pub fn load_config() -> Result<Self, FileError> {
        let path = Path::new(CONFIG_FILE);
        let content = std::fs::read_to_string(path).map_err(|source| FileError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        toml::from_str(&content).map_err(|err| FileError::Parse {
            path: path.to_path_buf(),
            source: Box::new(err),
        })
    }

    pub fn chain_simulator_config() -> Self {
        Config {
            gateway_uri: "http://localhost:8085".to_owned(),
            chain_type: ChainType::Simulator,
        }
    }

    // Returns the gateway URI
    pub fn gateway_uri(&self) -> &str {
        &self.gateway_uri
    }

    // Returns if chain type is chain simulator
    pub fn is_chain_simulator(&self) -> bool {
        match self.chain_type {
            ChainType::Real => false,
            ChainType::Simulator => true,
        }
    }
}
