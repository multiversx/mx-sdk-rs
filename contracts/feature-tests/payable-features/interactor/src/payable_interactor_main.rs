extern crate payable_interactor;

#[tokio::main]
pub async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    payable_interactor::payable_features_cli().await
}
