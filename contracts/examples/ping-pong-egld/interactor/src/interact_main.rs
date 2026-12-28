extern crate ping_pong_egld_interact;

#[tokio::main]
pub async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    ping_pong_egld_interact::ping_pong_egld_cli().await
}
