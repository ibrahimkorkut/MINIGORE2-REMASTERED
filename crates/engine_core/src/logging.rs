//! Structured logging setup powered by `tracing_subscriber`.

use tracing_subscriber::EnvFilter;

/// Initializes global tracing logging using `RUST_LOG` (defaulting to `info`).
/// Safe to invoke multiple times; subsequent calls are no-ops.
pub fn init_logging() {
    init_logging_with_filter("info");
}

/// Initializes global tracing logging with a fallback filter directive.
/// Safe to invoke multiple times; subsequent calls are no-ops.
pub fn init_logging_with_filter(default_filter: &str) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(false)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_logging_is_idempotent() {
        init_logging();
        init_logging_with_filter("debug");
        tracing::info!("logging test message");
    }
}
