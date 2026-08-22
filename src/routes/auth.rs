use askama::Template;
use axum::{
    extract::State,
    http::{HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use sqlx::PgPool;
use std::env;

use crate::models::{LoginRequest, RegisterRequest, TokenClaims, User};

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "register.html")]
struct RegisterTemplate {
    error: Option<String>,
}

pub async fn login_page() -> Result<Response, StatusCode> {
    let rendered = LoginTemplate { error: None }
        .render()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Html(rendered).into_response())
}

pub async fn register_page() -> Result<Response, StatusCode> {
    let rendered = RegisterTemplate { error: None }
        .render()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Html(rendered).into_response())
}

pub async fn login(State(pool): State<PgPool>, form: Form<LoginRequest>) -> Result<Response, StatusCode> {
    let username = form.username.trim();
    let password = form.password.trim();

    if username.is_empty() || password.is_empty() {
        return render_login_error("Informe usuário e senha válidos.");
    }

    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash FROM users WHERE username = $1",
    )
    .bind(username)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let Some(user) = user else {
        return render_login_error("Usuário não encontrado");
    };

    let valid = verify(password, &user.password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if !valid {
        return render_login_error("Senha incorreta.");
    }

    let token = generate_jwt(user.id);
    let cookie = format!("auth_token={token}; HttpOnly; Path=/; SameSite=Lax; Max-Age=3600");

    let mut response = Redirect::to("/assets").into_response();
    response.headers_mut().insert(
        "Set-Cookie",
        HeaderValue::from_str(&cookie).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );

    Ok(response)
}

pub async fn register(
    State(pool): State<PgPool>,
    form: Form<RegisterRequest>,
) -> Result<Response, StatusCode> {
    let username = form.username.trim();
    let password = form.password.trim();

    if username.is_empty() || password.is_empty() {
        return render_register_error("Usuário e senha são obrigatórios.");
    }

    if username.len() < 3 {
        return render_register_error("O usuário deve ter pelo menos 3 caracteres.");
    }

    if password.len() < 6 {
        return render_register_error("A senha deve ter pelo menos 6 caracteres.");
    }

    let password_hash = hash(password, DEFAULT_COST).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let result = sqlx::query(
        "INSERT INTO users (username, password_hash) VALUES ($1, $2) ON CONFLICT (username) DO NOTHING",
    )
    .bind(username)
    .bind(&password_hash)
    .execute(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected() == 0 {
        return render_register_error("Este usuário já está cadastrado.");
    }

    Ok(Redirect::to("/login").into_response())
}

fn generate_jwt(user_id: i32) -> String {
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-key".to_string());
    let expiration = (Utc::now() + Duration::hours(1)).timestamp() as usize;
    let claims = TokenClaims {
        sub: user_id.to_string(),
        exp: expiration,
    };

    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .expect("Failed to create JWT")
}

pub fn decode_jwt(token: &str) -> Result<i32, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-key".to_string());
    let validation = Validation::new(Algorithm::HS256);
    let token_data = decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )?;

    token_data
        .claims
        .sub
        .parse::<i32>()
        .map_err(|_| jsonwebtoken::errors::Error::from(jsonwebtoken::errors::ErrorKind::InvalidToken))
}

fn render_login_error(message: &str) -> Result<Response, StatusCode> {
    let rendered = LoginTemplate {
        error: Some(message.to_string()),
    }
    .render()
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Html(rendered).into_response())
}

fn render_register_error(message: &str) -> Result<Response, StatusCode> {
    let rendered = RegisterTemplate {
        error: Some(message.to_string()),
    }
    .render()
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Html(rendered).into_response())
}
