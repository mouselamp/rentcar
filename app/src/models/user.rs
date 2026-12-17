use laravel::auth::{Authenticatable, RememberToken, UserProvider};
use laravel::container::singleton;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;

#[model(table = "core_user")]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    #[auth(username)]
    pub username: String,
    pub email: Option<String>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub is_active: bool,
    #[default]
    pub count_login: i32,
    pub last_login: Option<Timestamp>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().user_name().to_lowercase(),
            email: fake.unique().email(),
            password: "password",
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }
}

/// A deactivated account loses its session on the next request.
pub struct ActiveUsers;

#[singleton]
async fn active_users() -> laravel::Result<ActiveUsers> {
    Ok(ActiveUsers)
}

impl UserProvider for ActiveUsers {
    type User = User;

    async fn find(&self, id: &u64) -> laravel::Result<Option<User>> {
        User::query()
            .filter(User::id.eq(*id) & User::is_active.eq(true))
            .first()
            .await
    }

    async fn find_for_login(&self, username: &str) -> laravel::Result<Option<User>> {
        User::query()
            .filter(User::username.eq(username.to_lowercase()))
            .first()
            .await
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> laravel::Result<()> {
        let mut user = user.clone();
        update!(user {
            password: password.clone()
        })
        .await?;
        Ok(())
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let mut user = user.clone();
        update!(user {
            remember_token: RememberToken::from(token)
        })
        .await?;
        Ok(())
    }
}
