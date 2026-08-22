use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

pub async fn home() -> Result<Response, StatusCode> {
    let body = r#"
        <html>
            <head><title>Invest App</title></head>
            <body>
                <h1>Invest App</h1>
                <p>Welcome to the investment tracking app!</p>
                <a href="/login">Login</a> |
                <a href="/register">Register</a>
            </body>
        </html>
    "#;

    Ok(Html(body.to_string()).into_response())
}
