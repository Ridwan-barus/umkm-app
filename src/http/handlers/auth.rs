use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Auth/Login",
        props! {
            status => Option::<String>::None,
        },
    ))
}

pub async fn show_register() -> laravel::Result<Page> {
    Ok(inertia::render("Auth/Register", props! {}))
}

pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    Ok(redirect!(crate::http::handlers::products::index))
}

pub async fn sign_up(auth: Auth<User>, Valid(form): Valid<SignUp>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(crate::http::handlers::products::index))
}
