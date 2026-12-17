use app::models::{Bank, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

async fn bank(code: &str, name: &str) -> laravel::Result<Bank> {
    create!(Bank::factory() { code: code, name: name }).await
}

#[laravel::test]
async fn bank_list_requires_login(app: Application) {
    app.get("/banks").await.assert_redirect_to("/login");
    app.delete("/banks/1").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn bank_list_excludes_soft_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    bank("TBNK00001", "Bank Satu").await?;
    bank("TBNK00002", "Bank Dua").await?;
    let mut gone = bank("TBNK00003", "Bank Tiga").await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/banks")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("banks/index")
        .equals("banks.total", 2);
    Ok(())
}

#[laravel::test]
async fn bank_list_defaults_to_15_per_page_sorted_by_code(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for number in 1..=16 {
        bank(&format!("TBNK{number:06}"), &format!("Bank {number}")).await?;
    }

    app.get("/banks")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("banks.data", 15)
        .equals("banks.total", 16)
        .equals("banks.data.0.code", "TBNK000001")
        .equals(
            "filters",
            json!({ "q": null, "sort": "code", "dir": "asc", "per_page": 15 }),
        );
    Ok(())
}

#[laravel::test]
async fn bank_list_searches_code_and_name_case_insensitively(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    bank("TBNK000001", "Bank Nusantara").await?;
    bank("TBNK000002", "Bank Pelita").await?;
    bank("BNK000003", "Bank Lentera").await?;

    app.get("/banks?q=NUSANTARA")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("banks.total", 1)
        .equals("banks.data.0.code", "TBNK000001");
    app.get("/banks?q=bnk000003")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("banks.total", 1)
        .equals("banks.data.0.name", "Bank Lentera");
    Ok(())
}

#[laravel::test]
async fn bank_search_treats_wildcards_and_quotes_literally(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    bank("TBNK000001", "Bank 100% Syariah").await?;
    bank("TBNK000002", "Bank 1000 Pulau").await?;
    // "Amb" would match `a_b` and "O'Neil" must be found verbatim if the characters were not treated literally.
    bank("TBNK000003", "Bank Ambon").await?;
    bank("TBNK000004", "Bank O'Neil").await?;

    app.get("/banks?q=100%25")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("banks.total", 1)
        .equals("banks.data.0.name", "Bank 100% Syariah");
    app.get("/banks?q=a_b")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("banks.total", 0);
    app.get("/banks?q=O%27Neil")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("banks.total", 1)
        .equals("banks.data.0.name", "Bank O'Neil");
    Ok(())
}

#[laravel::test]
async fn bank_list_sorts_by_name_descending(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    bank("TBNK000001", "Bank Alfa").await?;
    bank("TBNK000002", "Bank Zeta").await?;
    bank("TBNK000003", "Bank Mega").await?;

    app.get("/banks?sort=name&dir=desc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("banks.data.0.name", "Bank Zeta")
        .equals("banks.data.2.name", "Bank Alfa")
        .equals("filters.sort", "name")
        .equals("filters.dir", "desc");
    Ok(())
}

#[laravel::test]
async fn bank_list_ignores_invalid_query_values(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    bank("TBNK000001", "Bank Alfa").await?;
    bank("TBNK000002", "Bank Beta").await?;

    app.get("/banks?sort=password&dir=sideways&per_page=7")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "filters",
            json!({ "q": null, "sort": "code", "dir": "asc", "per_page": 15 }),
        );
    app.get("/banks?page=999")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("banks.data", 0)
        .equals("banks.total", 2);
    Ok(())
}

#[laravel::test]
async fn deleting_a_bank_soft_deletes_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let target = bank("TBNK000001", "Bank Alfa").await?;

    app.delete(format!("/banks/{}", target.id))
        .acting_as(&user)
        .from("/banks")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("success", "Bank TBNK000001 dihapus.")
        .equals("banks.total", 0);

    let stored = Bank::query().filter(Bank::id.eq(target.id)).first_or_fail().await?;
    assert!(stored.deleted_at.is_some());
    assert_eq!(stored.deleted_by, Some(user.id as i64));
    Ok(())
}

#[laravel::test]
async fn deleting_a_deleted_bank_returns_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut gone = bank("TBNK000001", "Bank Alfa").await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.delete(format!("/banks/{}", gone.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn bank_create_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/banks/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("banks/form")
        .equals("bank", json!(null));
    Ok(())
}

#[laravel::test]
async fn bank_forms_require_login(app: Application) {
    app.get("/banks/create").await.assert_redirect_to("/login");
    app.post("/banks").await.assert_redirect_to("/login");
    app.get("/banks/1/edit").await.assert_redirect_to("/login");
    app.put("/banks/1").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn storing_a_bank_generates_a_code_and_records_the_creator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let saved = app
        .post("/banks")
        .acting_as(&user)
        .from("/banks/create")
        .form([
            ("name", "Bank Baru"),
            ("branch_name", "KCP Pusat"),
            ("description", "Rekening operasional."),
            ("code", "HACKED"),
        ])
        .await;
    saved.assert_redirect_to("/banks");

    let stored = Bank::query().filter(Bank::name.eq("Bank Baru")).first_or_fail().await?;
    assert!(stored.code.starts_with("BNK") && stored.code.len() == 9);
    assert!(stored.code[3..].chars().all(|c| c.is_ascii_digit()));
    assert_eq!(stored.created_by, Some(user.id as i64));
    assert_eq!(stored.branch_name, "KCP Pusat");
    assert_eq!(stored.description.as_deref(), Some("Rekening operasional."));

    app.get("/banks")
        .with_cookies_from(&saved)
        .acting_as(&user)
        .await
        .assert_inertia()
        .flash("success", format!("Bank {} disimpan.", stored.code));
    Ok(())
}

#[laravel::test]
async fn bank_name_and_branch_are_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/banks")
        .acting_as(&user)
        .from("/banks/create")
        .form([("name", ""), ("branch_name", ""), ("description", "")])
        .await
        .assert_redirect_back_with_errors(&["name", "branch_name"])
        .assert_invalid_messages(&[
            ("name", "Nama wajib diisi."),
            ("branch_name", "Nama cabang wajib diisi."),
        ]);
    assert_eq!(Bank::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn bank_fields_have_length_limits(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long = "x".repeat(256);
    let note = "y".repeat(1001);
    app.post("/banks")
        .acting_as(&user)
        .from("/banks/create")
        .form([
            ("name", long.as_str()),
            ("branch_name", long.as_str()),
            ("description", note.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "branch_name", "description"])
        .assert_invalid_messages(&[
            ("name", "Nama maksimal 255 karakter."),
            ("branch_name", "Nama cabang maksimal 255 karakter."),
            ("description", "Deskripsi maksimal 1000 karakter."),
        ]);
    Ok(())
}

#[laravel::test]
async fn bank_edit_page_shows_the_bank(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let target = bank("TBNK000001", "Bank Alfa").await?;

    app.get(format!("/banks/{}/edit", target.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("banks/form")
        .equals("bank.id", target.id)
        .equals("bank.code", "TBNK000001")
        .equals("bank.name", "Bank Alfa");
    Ok(())
}

#[laravel::test]
async fn updating_a_bank_records_the_editor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let target = bank("TBNK000001", "Bank Alfa").await?;

    app.put(format!("/banks/{}", target.id))
        .acting_as(&user)
        .from(&format!("/banks/{}/edit", target.id))
        .form([
            ("name", "Bank Alfa Baru"),
            ("branch_name", "Cabang Baru"),
            ("description", ""),
            ("code", "HACKED"),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("banks/index")
        .flash("success", "Bank TBNK000001 diperbarui.");

    let stored = Bank::query().filter(Bank::id.eq(target.id)).first_or_fail().await?;
    assert_eq!(stored.code, "TBNK000001");
    assert_eq!(stored.name, "Bank Alfa Baru");
    assert_eq!(stored.branch_name, "Cabang Baru");
    assert_eq!(stored.description, None);
    assert_eq!(stored.updated_by, Some(user.id as i64));
    Ok(())
}

#[laravel::test]
async fn editing_or_updating_a_deleted_bank_returns_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut gone = bank("TBNK000001", "Bank Alfa").await?;
    update!(gone {
        deleted_at: laravel::now()
    })
    .await?;

    app.get(format!("/banks/{}/edit", gone.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.put(format!("/banks/{}", gone.id))
        .acting_as(&user)
        .form([("name", "Bank X"), ("branch_name", "Cabang X")])
        .await
        .assert_not_found();
    Ok(())
}
