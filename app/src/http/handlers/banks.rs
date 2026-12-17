use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Bank, User};
use crate::support::listing::{ListQuery, SortDir};

#[laravel::input(fills = Bank)]
#[validate(authenticated)]
pub struct BankForm {
    #[validate(
        required.message("Nama wajib diisi."),
        max_length(255).message("Nama maksimal 255 karakter.")
    )]
    name: String,
    #[validate(
        required.message("Nama cabang wajib diisi."),
        max_length(255).message("Nama cabang maksimal 255 karakter.")
    )]
    branch_name: String,
    #[validate(max_length(1000).message("Deskripsi maksimal 1000 karakter."))]
    description: Option<String>,
}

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
    ensure_active(&bank)?;
    let code = bank.code.clone();
    update!(bank {
        deleted_at: laravel::now(),
        deleted_by: user.id as i64
    })
    .await?;
    inertia.flash("success", format!("Bank {code} dihapus."));
    Ok(Redirect::back())
}

pub async fn create() -> Page {
    head::merge(Head::new().title("Tambah bank"));
    inertia::render("banks/form", props! { bank => Option::<BankRow>::None })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(input): Valid<BankForm>,
) -> laravel::Result<Redirect> {
    let bank = create!(Bank {
        code: Bank::next_code().await?,
        created_by: user.id as i64,
        ..input
    })
    .await?;
    inertia.flash("success", format!("Bank {} disimpan.", bank.code));
    Ok(Redirect::to("/banks"))
}

pub async fn edit(bank: Bank) -> laravel::Result<Page> {
    ensure_active(&bank)?;
    head::merge(Head::new().title("Ubah bank"));
    Ok(inertia::render("banks/form", props! { bank => BankRow::from(bank) }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut bank: Bank,
    inertia: Inertia,
    Valid(input): Valid<BankForm>,
) -> laravel::Result<Redirect> {
    ensure_active(&bank)?;
    update!(bank {
        updated_by: user.id as i64,
        ..input
    })
    .await?;
    inertia.flash("success", format!("Bank {} diperbarui.", bank.code));
    Ok(Redirect::to("/banks"))
}

fn ensure_active(bank: &Bank) -> laravel::Result<()> {
    if bank.deleted_at.is_some() {
        return Err(laravel::abort(404));
    }
    Ok(())
}
