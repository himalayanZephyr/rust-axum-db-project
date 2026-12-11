// Define create_token, validate_token, authenticate
use crate::{
    AppState,
    utils::app_error::{AppError, AppErrorResponse},
};
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use tracing::{debug, error};

// Serialize during create token and Deserialize during validate
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    username: String,
    exp: u64,
}

pub fn create_token(app_state: &AppState, username: &str) -> Result<String, AppErrorResponse> {
    let my_claims = Claims {
        username: username.to_owned(),
        exp: (Utc::now() + Duration::hours(1)).timestamp() as u64,
    };

    // This will create a JWT using HS256 as algorithm
    encode(
        &Header::default(),
        &my_claims,
        &EncodingKey::from_secret(&app_state.jwt_secret.as_ref()),
    )
    .map_err(|_| AppErrorResponse::new(AppError::InternalServerError, "Error while creating token"))
}

// decode failure returns AppErrorResponse
// because of impl block From<jsonwebtoken::errors::Error> for AppErrorResponse
pub fn validate_token(app_state: &AppState, token_str: &str) -> Result<Claims, AppErrorResponse> {
    let token = token_str.strip_prefix("Bearer ").unwrap_or(token_str);

    // Claims is a struct that implements Deserialize
    let token_data = decode::<Claims>(
        &token,
        &DecodingKey::from_secret(&app_state.jwt_secret.as_ref()),
        &Validation::new(Algorithm::HS256),
    )?;

    Ok(token_data.claims)
}

// used in middleware to protect routes except login & signup
pub async fn authenticate_token(
    State(app_state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppErrorResponse> {
    if let Some(token) = request.headers().get("Authorization") {
        let token_str = token.to_str().map_err(|err| {
            error!("Error reading auth header as string {:?}", err);
            AppErrorResponse::new(AppError::Unauthorized, "Invalid Authorization Header")
        })?;

        let token_claims = validate_token(&app_state, &token_str)?;
        debug!("Authenticated user: {}", token_claims.username);

        if token_claims.exp < Utc::now().timestamp() as u64 {
            return Err(AppErrorResponse::new(
                AppError::Unauthorized,
                "Token expired. Login again",
            ));
        }
        Ok(next.run(request).await)
    } else {
        Err(AppErrorResponse::new(
            AppError::Unauthorized,
            "Missing Authorization header",
        ))
    }
}
