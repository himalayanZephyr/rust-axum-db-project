use crate::AppState;
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sea_orm::{ActiveModelTrait, ActiveValue, ColumnTrait, Condition, EntityTrait, QueryFilter};
use serde::Deserialize;
use std::collections::HashMap;
use tracing::info;

use crate::{
    auth::hash::hash_password,
    entities::users::{ActiveModel, Column, Entity, Model},
    utils::app_error::{AppError, AppErrorResponse},
};

pub async fn get_user(
    State(app_state): State<AppState>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Model>, AppErrorResponse> {
    let mut condition: Condition = Condition::all();

    if let Some(id) = query.get("id") {
        match id.parse::<i32>() {
            Ok(val) => {
                condition = condition.add(Column::Id.eq(val)); // Requires ColumnTrait
            }
            Err(_err) => {
                return Err(AppErrorResponse::new(
                    AppError::BadRequest,
                    format!("id {} could not be parsed into integer", id),
                ));
            }
        }
    }
    if let Some(username) = query.get("username") {
        condition = condition.add(Column::Username.eq(username));
    }

    // Note: Required adding EntityTrait and QueryFilter traits

    let result = Entity::find()
        .filter(condition)
        .one(&app_state.db_conn)
        .await;

    let user = match result {
        Ok(model_option) => match model_option {
            Some(val) => val,
            None => {
                return Err(AppErrorResponse::new(
                    AppError::ResourceNotFound,
                    format!("For given id "),
                ));
            }
        },
        Err(_dberr) => {
            return Err(AppErrorResponse::new(AppError::DbError, "DbError"));
        }
    };

    Ok(Json(user))
}

#[derive(Deserialize)]
pub struct UpsertUser {
    id: Option<i32>,
    username: Option<String>,
    password: Option<String>,
}

pub async fn create_user(
    State(app_state): State<AppState>,
    Json(user): Json<UpsertUser>,
) -> Result<Json<Model>, AppErrorResponse> {
    if user.username.is_none() || user.password.is_none() {
        return Err(AppErrorResponse::new(
            AppError::BadRequest,
            "Both username and password should be provided",
        ));
    }

    let hashed_password = hash_password(&user.password.unwrap())?;

    let user = ActiveModel {
        id: ActiveValue::NotSet,
        username: ActiveValue::Set(user.username.unwrap()),
        password: ActiveValue::Set(hashed_password),
    };

    let result = user.insert(&app_state.db_conn).await; // requires ActiveModelTrait

    let new_user = match result {
        Ok(inserted) => inserted,
        Err(_) => {
            return Err(AppErrorResponse::new(
                AppError::DbError,
                "Error while creating a new user",
            ));
        }
    };

    info!("Created a new user with id: {}", new_user.id);

    Ok(Json(new_user))
}

pub async fn update_user(
    State(app_state): State<AppState>,
    Json(body): Json<UpsertUser>,
) -> Result<Json<Model>, AppErrorResponse> {
    let user_id = match body.id {
        Some(id) => id,
        None => {
            return Err(AppErrorResponse::new(
                AppError::BadRequest,
                "No user id passed",
            ));
        }
    };

    let user_result = Entity::find_by_id(user_id).one(&app_state.db_conn).await;

    let user_result = match user_result {
        Ok(model_result) => match model_result {
            Some(user_result) => user_result,
            None => {
                return Err(AppErrorResponse::new(
                    AppError::ResourceNotFound,
                    format!("For user id {}", user_id),
                ));
            }
        },
        Err(_) => {
            return Err(AppErrorResponse::new(
                AppError::DbError,
                format!("Error from db for user id {}", user_id),
            ));
        }
    };

    let to_update_user = ActiveModel {
        id: ActiveValue::Unchanged(body.id.unwrap()),
        username: match body.username {
            Some(val) => ActiveValue::Set(val),
            None => ActiveValue::Unchanged(user_result.username),
        },
        password: match body.password {
            Some(val) => ActiveValue::Set(val),
            None => ActiveValue::Unchanged(user_result.password),
        },
    };

    let updated_user = to_update_user.update(&app_state.db_conn).await;

    match updated_user {
        Ok(user_model) => Ok(Json(user_model)),
        Err(_) => {
            return {
                Err(AppErrorResponse::new(
                    AppError::DbError,
                    "Error while updating user in DB",
                ))
            };
        }
    }
}

pub async fn delete_user(
    State(app_state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Response, AppErrorResponse> {
    // use tokio::time;
    // Testing timeout layer
    // [TESTED] Works!
    //tokio::time::sleep(tokio::time::Duration::from_millis(5000)).await;

    let req_user_id = match params.get("id") {
        Some(id) => id,
        None => {
            return Err(AppErrorResponse::new(
                AppError::BadRequest,
                "No user id passed",
            ));
        }
    };

    let user_id = match req_user_id.parse::<i32>() {
        Ok(id) => id,
        Err(_) => {
            return Err(AppErrorResponse::new(
                AppError::BadRequest,
                format!("Bad user id {}", req_user_id),
            ));
        }
    };

    match Entity::delete_by_id(user_id).exec(&app_state.db_conn).await {
        Ok(_del_result) => Ok((StatusCode::ACCEPTED, "User successfully deleted").into_response()),
        Err(_) => {
            return Err(AppErrorResponse::new(
                AppError::DbError,
                "Error while deleting user from DB",
            ));
        }
    }
}
