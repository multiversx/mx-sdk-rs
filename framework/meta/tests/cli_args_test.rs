use clap::CommandFactory;
use multiversx_sc_meta::cli::StandaloneCliArgs;

/// Clap checks the arguments (e.g. unique flag names) only when a command is used,
/// in debug builds. This checks all of them.
#[test]
fn standalone_cli_args_are_consistent() {
    StandaloneCliArgs::command().debug_assert();
}
