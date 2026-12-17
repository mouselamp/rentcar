use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Bank, User};
use crate::support::listing::{ListQuery, SortDir};

const SORTABLE: [&str; 3] = ["code", "name", "branch_name"];

#[derive(Serialize)]
struct BankRow {
    id: i64,
    code: String,
    name: String,
    branch_name: String,
    description: Option<String>,
}

impl From<Bank> for BankRow {
    fn from(bank: Bank) -> Self {
        Self {
            id: bank.id,
            code: bank.code,
            name: bank.name,
            branch_name: bank.branch_name,
            description: bank.description,
        }
    }
}

pub async fn index(Query(query): Query<ListQuery>) -> laravel::Result<Page> {
    let filters = query.resolve(&SORTABLE, "code");
    let column = match filters.sort.as_str() {
        "name" => Bank::name,
        "branch_name" => Bank::branch_name,
        _ => Bank::code,
    };
    let ordering = match filters.dir {
        SortDir::Asc => column.asc(),
        SortDir::Desc => column.desc(),
    };

    let banks = Bank::query()
        .filter(Bank::is_not_deleted())
        .filter(
            filters
                .q
                .as_deref()
                .map(|text| Bank::code.contains(text) | Bank::name.contains(text)),
        )
        .order_by(ordering)
        .order_by(Bank::id.asc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters)
        .map(BankRow::from);

    head::merge(Head::new().title("Bank"));
    Ok(inertia::render("banks/index", props! { banks, filters }))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut bank: Bank,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    if bank.deleted_at.is_some() {
        return Err(laravel::abort(404));
    }
    let code = bank.code.clone();
    update!(bank {
        deleted_at: laravel::now(),
        deleted_by: user.id as i64
    })
    .await?;
    inertia.flash("success", format!("Bank {code} dihapus."));
    Ok(Redirect::back())
}
