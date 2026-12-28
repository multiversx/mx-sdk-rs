extern crate tiny_interactor;

#[tokio::main]
pub async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    tiny_interactor::tiny_interactor_cli().await
}
