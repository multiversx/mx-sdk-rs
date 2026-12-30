extern crate adder_interactor;

#[tokio::main]
pub async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    adder_interactor::adder_cli().await
}
