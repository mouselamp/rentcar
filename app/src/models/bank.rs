use laravel::db::Condition;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::support::codes;

#[model]
pub struct Bank {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub branch_name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub updated_by: Option<i64>,
    pub deleted_by: Option<i64>,
}

impl Bank {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }

    pub async fn next_code() -> laravel::Result<String> {
        codes::next("BNK", "bank_code_seq").await
    }
}

#[factory(Bank)]
pub struct BankFactory;

impl BankFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Bank> {
        let number = fake.unique().number(1..=99_999);
        create!(Bank {
            code: format!("TBNK{number:05}"),
            name: fake.company(),
            branch_name: fake.city(),
        })
    }
}
