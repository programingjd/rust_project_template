use std::borrow::Cow;
use std::process::exit;
use template::config::ConfigurationKey;
use template::run;
use template::runtime::RUNTIME;
use tracing::error;

fn main() {
    let log_level = ConfigurationKey::LogLevel
        .value()
        .map(|it| Cow::Owned(it.to_ascii_lowercase()))
        .unwrap_or(Cow::Borrowed("debug"));
    #[cfg(debug_assertions)]
    tracing_subscriber::fmt()
        .compact()
        .with_ansi(true)
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .without_time()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .parse(format!("{log_level},tokio=info"))
                .unwrap(),
        )
        .init();
    #[cfg(not(debug_assertions))]
    tracing_subscriber::fmt()
        .compact()
        .with_ansi(true)
        .with_target(false)
        .with_file(false)
        .with_line_number(false)
        .without_time()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder().parse(format!("{log_level},tokio=warn")),
        )
        .init();
    if let Err(err) = RUNTIME.block_on(run()) {
        error!("{err}");
        exit(1);
    }
}
