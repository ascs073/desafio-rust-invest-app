use askama::Template;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use sqlx::PgPool;

use crate::{
    models::{Asset, AssetRequest, AssetView, PortfolioSummary, UpdateAssetRequest},
    routes::auth::decode_jwt,
};

#[derive(Template)]
#[template(path = "assets.html")]
struct DashboardTemplate {
    assets: Vec<AssetView>,
    summary: PortfolioSummary,
}

#[derive(Template)]
#[template(path = "create_asset.html")]
struct CreateAssetTemplate {
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "update_asset.html")]
struct UpdateAssetTemplate {
    asset: Asset,
    error: Option<String>,
}

pub async fn list_assets(State(pool): State<PgPool>, headers: HeaderMap) -> Result<Response, StatusCode> {
    let user_id = match authenticated_user_id(&headers) {
        Ok(id) => id,
        Err(_) => return Ok(Redirect::to("/login").into_response()),
    };

    let assets = sqlx::query_as::<_, Asset>(
        "SELECT id, user_id, name, symbol, asset_type, quantity, purchase_price, current_price, notes FROM assets WHERE user_id = $1 ORDER BY id",
    )
    .bind(user_id)
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let asset_views = assets
        .into_iter()
        .map(|asset| {
            let current_value = asset.quantity * asset.current_price;
            let profit = (asset.current_price - asset.purchase_price) * asset.quantity;
            AssetView {
                asset: asset.clone(),
                current_value,
                profit,
            }
        })
        .collect::<Vec<_>>();

    let summary = calculate_portfolio_summary(&asset_views);
    let rendered = DashboardTemplate { assets: asset_views, summary }
        .render()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Html(rendered).into_response())
}

pub async fn create_asset_page() -> Result<Response, StatusCode> {
    let rendered = CreateAssetTemplate { error: None }
        .render()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Html(rendered).into_response())
}

pub async fn create_asset(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    form: Form<AssetRequest>,
) -> Result<Response, StatusCode> {
    let user_id = match authenticated_user_id(&headers) {
        Ok(id) => id,
        Err(_) => return Ok(Redirect::to("/login").into_response()),
    };

    if let Err(message) = validate_asset_request(&form) {
        let rendered = CreateAssetTemplate {
            error: Some(message),
        }
        .render()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        return Ok(Html(rendered).into_response());
    }

    let asset = sqlx::query_as::<_, Asset>(
        "INSERT INTO assets (user_id, name, symbol, asset_type, quantity, purchase_price, current_price, notes) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id, user_id, name, symbol, asset_type, quantity, purchase_price, current_price, notes",
    )
    .bind(user_id)
    .bind(form.name.trim())
    .bind(form.symbol.trim().to_uppercase())
    .bind(form.asset_type.trim())
    .bind(form.quantity)
    .bind(form.purchase_price)
    .bind(form.current_price)
    .bind(form.notes.as_deref())
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = asset;
    Ok(Redirect::to("/assets").into_response())
}

pub async fn update_asset_page(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Path(id): Path<i32>,
) -> Result<Response, StatusCode> {
    let user_id = match authenticated_user_id(&headers) {
        Ok(id) => id,
        Err(_) => return Ok(Redirect::to("/login").into_response()),
    };

    let asset = sqlx::query_as::<_, Asset>(
        "SELECT id, user_id, name, symbol, asset_type, quantity, purchase_price, current_price, notes FROM assets WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let rendered = UpdateAssetTemplate {
        asset,
        error: None,
    }
    .render()
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Html(rendered).into_response())
}

pub async fn update_asset(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Path(id): Path<i32>,
    form: Form<UpdateAssetRequest>,
) -> Result<Response, StatusCode> {
    let user_id = match authenticated_user_id(&headers) {
        Ok(id) => id,
        Err(_) => return Ok(Redirect::to("/login").into_response()),
    };

    let existing = sqlx::query_as::<_, Asset>(
        "SELECT id, user_id, name, symbol, asset_type, quantity, purchase_price, current_price, notes FROM assets WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    if let Err(message) = validate_update_asset_request(&form) {
        let rendered = UpdateAssetTemplate {
            asset: existing,
            error: Some(message),
        }
        .render()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        return Ok(Html(rendered).into_response());
    }

    let name = form.name.clone().unwrap_or_else(|| existing.name.clone());
    let symbol = form.symbol.clone().unwrap_or_else(|| existing.symbol.clone());
    let asset_type = form.asset_type.clone().unwrap_or_else(|| existing.asset_type.clone());
    let quantity = form.quantity.unwrap_or(existing.quantity);
    let purchase_price = form.purchase_price.unwrap_or(existing.purchase_price);
    let current_price = form.current_price.unwrap_or(existing.current_price);
    let notes = form.notes.clone().or(existing.notes.clone());

    sqlx::query(
        "UPDATE assets SET name = $1, symbol = $2, asset_type = $3, quantity = $4, purchase_price = $5, current_price = $6, notes = $7 WHERE id = $8 AND user_id = $9",
    )
    .bind(name.trim())
    .bind(symbol.trim().to_uppercase())
    .bind(asset_type.trim())
    .bind(quantity)
    .bind(purchase_price)
    .bind(current_price)
    .bind(notes.as_deref())
    .bind(id)
    .bind(user_id)
    .execute(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Redirect::to("/assets").into_response())
}

pub fn validate_asset_request(input: &AssetRequest) -> Result<(), String> {
    if input.name.trim().is_empty() {
        return Err("O nome do ativo é obrigatório.".to_string());
    }

    if input.symbol.trim().is_empty() {
        return Err("O símbolo do ativo é obrigatório.".to_string());
    }

    if input.asset_type.trim().is_empty() {
        return Err("O tipo do ativo é obrigatório.".to_string());
    }

    if input.quantity <= 0.0 {
        return Err("A quantidade deve ser maior que zero.".to_string());
    }

    if input.purchase_price <= 0.0 {
        return Err("O preço de compra deve ser maior que zero.".to_string());
    }

    if input.current_price <= 0.0 {
        return Err("O preço atual deve ser maior que zero.".to_string());
    }

    Ok(())
}

pub fn validate_update_asset_request(input: &UpdateAssetRequest) -> Result<(), String> {
    if let Some(name) = &input.name {
        if name.trim().is_empty() {
            return Err("O nome do ativo não pode ficar vazio.".to_string());
        }
    }

    if let Some(symbol) = &input.symbol {
        if symbol.trim().is_empty() {
            return Err("O símbolo do ativo não pode ficar vazio.".to_string());
        }
    }

    if let Some(asset_type) = &input.asset_type {
        if asset_type.trim().is_empty() {
            return Err("O tipo do ativo não pode ficar vazio.".to_string());
        }
    }

    if let Some(quantity) = input.quantity {
        if quantity <= 0.0 {
            return Err("A quantidade deve ser maior que zero.".to_string());
        }
    }

    if let Some(purchase_price) = input.purchase_price {
        if purchase_price <= 0.0 {
            return Err("O preço de compra deve ser maior que zero.".to_string());
        }
    }

    if let Some(current_price) = input.current_price {
        if current_price <= 0.0 {
            return Err("O preço atual deve ser maior que zero.".to_string());
        }
    }

    Ok(())
}

pub fn calculate_portfolio_summary(assets: &[AssetView]) -> PortfolioSummary {
    let total_invested = assets.iter().map(|item| item.asset.quantity * item.asset.purchase_price).sum::<f64>();
    let total_current_value = assets.iter().map(|item| item.current_value).sum::<f64>();
    let total_profit = total_current_value - total_invested;
    let total_quantity = assets.iter().map(|item| item.asset.quantity).sum::<f64>();

    PortfolioSummary {
        total_invested,
        total_current_value,
        total_profit,
        total_quantity,
    }
}

fn authenticated_user_id(headers: &HeaderMap) -> Result<i32, StatusCode> {
    let cookie_header = headers
        .get("cookie")
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token = cookie_header
        .split(';')
        .map(str::trim)
        .find(|part| part.starts_with("auth_token="))
        .and_then(|part| part.strip_prefix("auth_token="))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    decode_jwt(token).map_err(|_| StatusCode::UNAUTHORIZED)
}

#[cfg(test)]
mod tests {
    use super::{calculate_portfolio_summary, validate_asset_request};
    use crate::models::{Asset, AssetRequest, AssetView};

    #[test]
    fn summary_calculates_total_invested_and_value() {
        let assets = vec![
            AssetView {
                asset: Asset {
                    id: 1,
                    user_id: 1,
                    name: "AAPL".to_string(),
                    symbol: "AAPL".to_string(),
                    asset_type: "Ação".to_string(),
                    quantity: 10.0,
                    purchase_price: 100.0,
                    current_price: 120.0,
                    notes: None,
                },
                current_value: 1200.0,
                profit: 200.0,
            },
            AssetView {
                asset: Asset {
                    id: 2,
                    user_id: 1,
                    name: "PETR4".to_string(),
                    symbol: "PETR4".to_string(),
                    asset_type: "Ação".to_string(),
                    quantity: 20.0,
                    purchase_price: 30.0,
                    current_price: 25.0,
                    notes: None,
                },
                current_value: 500.0,
                profit: -100.0,
            },
        ];

        let summary = calculate_portfolio_summary(&assets);
        assert_eq!(summary.total_invested, 1600.0);
        assert_eq!(summary.total_current_value, 1700.0);
        assert_eq!(summary.total_profit, 100.0);
    }

    #[test]
    fn rejects_invalid_asset_data() {
        let invalid = AssetRequest {
            name: "".to_string(),
            symbol: "AAPL".to_string(),
            asset_type: "Ação".to_string(),
            quantity: 0.0,
            purchase_price: 100.0,
            current_price: 110.0,
            notes: None,
        };

        assert!(validate_asset_request(&invalid).is_err());
    }
}
