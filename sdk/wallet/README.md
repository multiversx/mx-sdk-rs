# MultiversX SDK wallets for Rust

[![Crates.io](https://img.shields.io/crates/v/multiversx-sdk-wallet)](https://crates.io/crates/multiversx-sdk-wallet)

Wallets for the MultiversX blockchain: private and public keys, PEM files, encrypted JSON keystores, mnemonics, Ledger hardware wallets (behind the `ledger` feature), and transaction signing. Also validator (node) keys from validator PEM files, with BLS signing behind the `bls` feature (not supported on Windows MSVC).

Communication with the blockchain lives in [`multiversx-sdk`](https://crates.io/crates/multiversx-sdk).
