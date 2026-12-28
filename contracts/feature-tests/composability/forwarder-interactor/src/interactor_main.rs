use forwarder_interact::forwarder_cli;
use multiversx_sc_snippets::imports::*;

#[tokio::main]
async fn main() -> multiversx_sc_snippets::InteractorResult<()> {
    forwarder_cli().await
}
