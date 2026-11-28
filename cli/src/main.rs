use fedimint_cli::FedimintCli;
use fedimint_core::fedimint_build_code_version_env;
use fedimint_escrow_client::EscrowClientInit;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    FedimintCli::new(fedimint_build_code_version_env!())?
        .with_default_modules()
        .with_module(EscrowClientInit)
        .run()
        .await;

    Ok(())
}
