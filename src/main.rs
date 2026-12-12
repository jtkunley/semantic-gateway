//! CLI entry point — interactive prompt or one-shot commands.

use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    if let Err(err) = semantic_gateway::commands::run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}
