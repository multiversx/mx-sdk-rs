extern crate validator_rewards_interactor;

#[tokio::main]
pub async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    validator_rewards_interactor::validator_rewards_cli().await
}
