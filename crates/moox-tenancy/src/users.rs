use laravel::auth::{Authenticatable, RememberToken, UserProvider};
use laravel::db::{self, Values, col};
use laravel::hash::PasswordHash;
use laravel::model::model;

use crate::context::{self, State};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub tenant_id: Option<String>,
    pub super_admin: bool,
    pub admin: bool,
    pub disabled: bool,
}

#[derive(Default)]
pub struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, id: &i64) -> laravel::Result<Option<User>> {
        lookup_id(*id).await
    }

    async fn find_for_login(&self, login: &str) -> laravel::Result<Option<User>> {
        lookup_email(login).await
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> laravel::Result<()> {
        let id = user.id;
        let hash = password.as_str().to_owned();
        with_user_store(async {
            db::query!("UPDATE users SET password = {hash} WHERE id = {id}")
                .update()
                .await?;
            Ok(())
        })
        .await
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let id = user.id;
        let token = token.to_owned();
        with_user_store(async {
            db::query!("UPDATE users SET remember_token = {token} WHERE id = {id}")
                .update()
                .await?;
            Ok(())
        })
        .await
    }
}

pub async fn create_super_admin(name: &str, email: &str, password: &str) -> laravel::Result<User> {
    if find_super_admin_by_email(email).await?.is_some() {
        return Err(laravel::Error::msg("super-admin already exists"));
    }
    let hash = laravel::hash::make(password).await?;
    with_central(async {
        db::table("users")
            .insert(
                Values::new()
                    .set("name", name)
                    .set("email", email)
                    .set("password", hash.as_str())
                    .set("super_admin", true)
                    .set("admin", false)
                    .set("disabled", false),
            )
            .await?;
        find_super_admin_by_email(email)
            .await?
            .ok_or_else(|| laravel::Error::msg("super-admin was not stored"))
    })
    .await
}

pub async fn create_tenant_user(
    tenant_id: &str,
    name: &str,
    email: &str,
    password: &str,
) -> laravel::Result<User> {
    if email_taken(tenant_id, email).await? {
        return Err(laravel::Error::msg("email already exists in this tenant"));
    }
    let hash = laravel::hash::make(password).await?;
    context::bind_current(async {
        db::table("users")
            .insert(
                Values::new()
                    .set("name", name)
                    .set("email", email)
                    .set("password", hash.as_str())
                    .set("tenant_id", tenant_id)
                    .set("super_admin", false)
                    .set("admin", false)
                    .set("disabled", false),
            )
            .await?;
        lookup_email(email)
            .await?
            .ok_or_else(|| laravel::Error::msg("tenant user was not stored"))
    })
    .await
}

pub async fn email_taken(tenant_id: &str, email: &str) -> laravel::Result<bool> {
    let tenant_id = tenant_id.to_owned();
    let email = email.to_owned();
    context::bind_current(async {
        let row = db::query!(
            "SELECT id FROM users WHERE email = {email} AND tenant_id = {tenant_id} AND super_admin = false"
        )
        .select_one()
        .await?;
        Ok(row.is_some())
    })
    .await
}

pub async fn find_tenant_user(id: i64) -> laravel::Result<Option<User>> {
    lookup_id(id).await
}

async fn lookup_id(id: i64) -> laravel::Result<Option<User>> {
    match context::state() {
        State::Central => {
            with_central(async {
                db::query!(
                    "SELECT id, name, email, password, remember_token, tenant_id, super_admin, admin, disabled FROM users WHERE id = {id} AND super_admin = true"
                )
                .select_one_as::<User>()
                .await
            })
            .await
        }
        State::Tenant => {
            let tenant_id = context::require()?.as_str().to_owned();
            context::bind_current(async {
                db::query!(
                    "SELECT id, name, email, password, remember_token, tenant_id, super_admin, admin, disabled FROM users WHERE id = {id} AND tenant_id = {tenant_id} AND super_admin = false"
                )
                .select_one_as::<User>()
                .await
            })
            .await
        }
        State::Outside => Ok(None),
    }
}

async fn lookup_email(email: &str) -> laravel::Result<Option<User>> {
    match context::state() {
        State::Central => find_super_admin_by_email(email).await,
        State::Tenant => {
            let tenant = context::require()?;
            let email = email.to_owned();
            let tenant_id = tenant.as_str().to_owned();
            context::bind_current(async {
                db::query!(
                    "SELECT id, name, email, password, remember_token, tenant_id, super_admin, admin, disabled FROM users WHERE email = {email} AND tenant_id = {tenant_id} AND super_admin = false"
                )
                .select_one_as::<User>()
                .await
            })
            .await
        }
        State::Outside => Ok(None),
    }
}

pub async fn find_super_admin_email(email: &str) -> laravel::Result<Option<User>> {
    find_super_admin_by_email(email).await
}

pub async fn find_super_admin(id: i64) -> laravel::Result<Option<User>> {
    crate::within_central(async {
        db::query!(
            "SELECT id, name, email, password, remember_token, tenant_id, super_admin, admin, disabled FROM users WHERE id = {id} AND super_admin = true"
        )
        .select_one_as::<User>()
        .await
    })
    .await
}

pub async fn create_tenant_admin(
    tenant_id: &str,
    name: &str,
    email: &str,
    password: &str,
) -> laravel::Result<User> {
    if email_taken(tenant_id, email).await? {
        return Err(laravel::Error::msg("email already exists in this tenant"));
    }
    let hash = laravel::hash::make(password).await?;
    context::bind_current(async {
        db::table("users")
            .insert(
                Values::new()
                    .set("name", name)
                    .set("email", email)
                    .set("password", hash.as_str())
                    .set("tenant_id", tenant_id)
                    .set("super_admin", false)
                    .set("admin", true)
                    .set("disabled", false),
            )
            .await?;
        lookup_email(email)
            .await?
            .ok_or_else(|| laravel::Error::msg("tenant admin was not stored"))
    })
    .await
}

pub async fn disable_super_admin(id: i64) -> laravel::Result<()> {
    crate::within_central(async {
        db::table("users")
            .filter(col("id").eq(id))
            .filter(col("super_admin").eq(true))
            .update(Values::new().set("disabled", true))
            .await?;
        Ok(())
    })
    .await
}

async fn find_super_admin_by_email(email: &str) -> laravel::Result<Option<User>> {
    let email = email.to_owned();
    with_central(async {
        db::query!(
            "SELECT id, name, email, password, remember_token, tenant_id, super_admin, admin, disabled FROM users WHERE email = {email} AND super_admin = true"
        )
        .select_one_as::<User>()
        .await
    })
    .await
}

async fn with_user_store<T: Send>(
    work: impl std::future::Future<Output = laravel::Result<T>> + Send,
) -> laravel::Result<T> {
    if context::state() == State::Central
        || (crate::config::settings().mode()? == crate::config::Mode::Database
            && context::state() != State::Tenant)
    {
        with_central(work).await
    } else {
        context::bind_current(work).await
    }
}

async fn with_central<T: Send>(
    work: impl std::future::Future<Output = laravel::Result<T>> + Send,
) -> laravel::Result<T> {
    if crate::config::settings().mode()? == crate::config::Mode::Database {
        db::using_connection(crate::database::central_name(), work).await
    } else {
        work.await
    }
}

pub async fn disable_user(id: i64) -> laravel::Result<()> {
    context::bind_current(async {
        db::table("users")
            .filter(col("id").eq(id))
            .update(Values::new().set("disabled", true))
            .await?;
        Ok(())
    })
    .await
}
