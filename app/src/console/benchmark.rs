use laravel::config::database::Source;
use laravel::console::{Console, command};
use laravel::db;

/// Verify the connection used by the benchmark service before it accepts HTTP requests.
#[command("bench:check-db")]
pub async fn check_database(console: &mut Console) -> laravel::Result<()> {
    let config = laravel::config();
    let database = &config.database;
    let allowed = database.default == "postgres"
        && database.connections.len() == 1
        && database.connections.get("postgres").is_some_and(|connection| {
            connection.read.is_none()
                && connection.write.is_none()
                && matches!(&connection.source, Source::Url(url)
                    if url.starts_with("postgres://postgres:")
                        && url.ends_with("@bench-db:5432/rentcar_bench")
                        && url.matches('@').count() == 1)
        });
    if !allowed {
        return Err(laravel::Error::msg("benchmark connection configuration refused"));
    }

    let identity = db::query!(
        "SELECT current_database()::text || '|' || current_schema()::text || '|' || current_setting('search_path')"
    )
    .scalar::<String>()
    .await?
    .ok_or_else(|| laravel::Error::msg("missing benchmark database identity"))?;
    if !identity.starts_with("rentcar_bench|public|") {
        return Err(laravel::Error::msg("benchmark database identity refused"));
    }
    console.info(identity);
    Ok(())
}
