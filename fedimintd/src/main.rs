use std::convert::Infallible;

use fedimint_core::fedimint_build_code_version_env;
use fedimint_escrow_server::EscrowInit;

#[tokio::main]
async fn main() -> anyhow::Result<Infallible> {
    let mut modules = fedimintd::default_modules();
    modules.attach(EscrowInit);
    fedimintd::run(modules, fedimint_build_code_version_env!(), Some("escrow")).await
}
