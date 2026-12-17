use laravel::db;

pub async fn next(prefix: &str, sequence: &str) -> laravel::Result<String> {
    // This advances a sequence and must always go through the write connection.
    let number = db::query!("SELECT nextval({sequence}::text::regclass)")
        .use_write_connection()
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("code sequence did not return a value"))?;
    Ok(format!("{prefix}{number:06}"))
}
