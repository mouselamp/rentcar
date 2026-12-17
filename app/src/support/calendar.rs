use laravel::time::{ZonedDateTime, civil::Date};

use crate::config::rentcar::Rentcar;

pub const TIMEZONE: &str = "Asia/Jakarta";

pub fn today() -> laravel::Result<Date> {
    let config = laravel::config();
    let reference = config
        .get::<Rentcar>()
        .and_then(|rentcar| rentcar.reference_date.as_deref());
    resolve(reference, &laravel::now())
}

pub fn resolve(reference: Option<&str>, now: &ZonedDateTime) -> laravel::Result<Date> {
    match reference.filter(|value| !value.is_empty()) {
        Some(value) => Ok(value.parse()?),
        None => Ok(now.in_tz(TIMEZONE)?.date()),
    }
}
