use app::models::{Bank, Vehicle};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn bank_codes_are_bnk_and_six_digits(_app: Application) -> laravel::Result<()> {
    let code = Bank::next_code().await?;
    assert!(code.starts_with("BNK"));
    assert_eq!(code.len(), 9);
    assert!(code[3..].bytes().all(|byte| byte.is_ascii_digit()));
    Ok(())
}

#[laravel::test]
async fn vehicle_codes_are_vhc_and_six_digits(_app: Application) -> laravel::Result<()> {
    let code = Vehicle::next_code().await?;
    assert!(code.starts_with("VHC"));
    assert_eq!(code.len(), 9);
    assert!(code[3..].bytes().all(|byte| byte.is_ascii_digit()));
    Ok(())
}

#[laravel::test]
async fn codes_never_repeat_even_when_requested_together(_app: Application) -> laravel::Result<()> {
    let (first, second) = tokio::join!(Bank::next_code(), Bank::next_code());
    let first: u64 = first?[3..].parse().expect("numeric suffix");
    let second: u64 = second?[3..].parse().expect("numeric suffix");
    let next: u64 = Bank::next_code().await?[3..].parse().expect("numeric suffix");
    assert_ne!(first, second);
    assert!(next > first.max(second));
    Ok(())
}

#[laravel::test]
async fn deleted_bank_code_is_not_reused(_app: Application) -> laravel::Result<()> {
    let code = Bank::next_code().await?;
    let mut bank = create!(Bank::factory() { code: code.clone() }).await?;
    update!(bank {
        deleted_at: laravel::now()
    })
    .await?;
    assert_ne!(Bank::next_code().await?, code);
    Ok(())
}
