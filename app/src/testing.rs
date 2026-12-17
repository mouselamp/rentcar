use laravel::Application;
use laravel::foundation::ApplicationBuilder;

const TEST_DATABASE: &str = "rentcar_test";

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "postgres"),
            ("DB_READ_HOSTS", "null"),
            ("DB_WRITE_URL", "null"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .with_env("DATABASE_URL", test_database_url())
        .refresh_database()
}

/// The framework rebuilds numbered copies of the configured database.
pub fn test_database_url() -> String {
    let url = std::env::var("DATABASE_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .or_else(database_url_from_env_file)
        .expect("DATABASE_URL is set neither in the shell nor in .env");
    let (server, database) = url
        .split_once('?')
        .map_or(url.as_str(), |(base, _)| base)
        .rsplit_once('/')
        .expect("DATABASE_URL names no database");
    let credentials = server
        .strip_prefix("postgres://")
        .and_then(|authority| authority.strip_suffix("@127.0.0.1:15432"));
    assert!(
        matches!(database, "rentcar_dev" | "rentcar_test")
            && credentials.is_some_and(|value| {
                let (user, password) = value.split_once(':').unwrap_or((value, ""));
                user == "postgres"
                    && password
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"-._~%".contains(&byte))
            }),
        "refusing to run tests outside the local Rentcar PostgreSQL relay"
    );
    format!("{server}/{TEST_DATABASE}")
}

fn database_url_from_env_file() -> Option<String> {
    let contents = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok()?;
    contents
        .lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("DATABASE_URL="))
        .map(|value| value.trim().trim_matches(['"', '\'']).to_owned())
}
