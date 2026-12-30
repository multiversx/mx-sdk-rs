extern crate basic_features_interact;

#[tokio::main]
pub async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    basic_features_interact::basic_features_cli().await
}
