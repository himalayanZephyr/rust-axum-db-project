use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
};
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::AppState;
use crate::auth::hash::verify_password;
use crate::auth::jwt::create_token;
use crate::entities::users::{Column, Entity};
use crate::utils::app_error::{AppError, AppErrorResponse};
use sea_orm::{ColumnTrait, Condition, EntityTrait, QueryFilter};

#[derive(Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    access_token: String,
}

pub async fn login(
    State(app_state): State<AppState>,
    req_body: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Json<LoginResponse>, AppErrorResponse> {
    let req_body = match req_body {
        Ok(val) => val,
        Err(_err) => {
            return Err(AppErrorResponse::new(
                AppError::BadRequest,
                "Invalid request body for login",
            ));
        }
    };

    let condition = Condition::all().add(Column::Username.eq(&req_body.username));
    let user_row = Entity::find()
        .filter(condition)
        .one(&app_state.db_conn)
        .await;
    //map_err?.ok_or_else()?

    let user_model = match user_row {
        Ok(row) => match row {
            // Works with ok_or_else
            Some(val) => val,
            None => {
                return Err(AppErrorResponse::new(
                    AppError::ResourceNotFound,
                    "No such user exists with this username",
                ));
            }
        },
        Err(_) => {
            return Err(AppErrorResponse::new(
                AppError::DbError,
                "Error while fetching this user from DB",
            ));
        }
    };

    let verified = verify_password(&req_body.password, &user_model.password)?;

    if !verified {
        return Err(AppErrorResponse::new(
            AppError::BadRequest,
            "Invalid Password",
        ));
    }
    debug!("User verified!");

    let access_token = create_token(&app_state, &req_body.username)?;

    Ok(Json(LoginResponse { access_token }))
}
