extern crate delegation_sc_interact;

#[tokio::main]
pub async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    delegation_sc_interact::delegation_sc_interact_cli().await
}
