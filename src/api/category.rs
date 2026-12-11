use std::collections::HashMap;

use crate::AppState;
use crate::entities::category::{ActiveModel, Column, Entity, Model};
use crate::utils::app_error::{AppError, AppErrorResponse};
use axum::extract::{Json, Query, State, rejection::JsonRejection};
use axum::http::StatusCode;
use sea_orm::{ActiveModelTrait, ActiveValue, ColumnTrait, Condition, EntityTrait, QueryFilter};

#[axum::debug_handler]
pub async fn create_category(
    State(app_state): State<AppState>,
    req_body: Result<Json<Model>, JsonRejection>,
) -> Result<Json<Model>, AppErrorResponse> {
    let req_body = req_body.map_err(|_| {
        AppErrorResponse::new(
            AppError::BadRequest,
            "Provide a valid string value to category name",
        )
    })?;

    let category_name = &req_body.name;
    if category_name.is_empty() {
        return Err(AppErrorResponse::new(
            AppError::BadRequest,
            "Provide a valid string value to category name",
        ));
    }

    let record = ActiveModel {
        name: ActiveValue::Set(category_name.to_string()),
    };

    match record.insert(&app_state.db_conn).await {
        Ok(model) => Ok(Json(model)),
        Err(_) => Err(AppErrorResponse::new(
            AppError::DbError,
            "Unable to create new record for category",
        )),
    }
}

pub async fn get_category(
    State(app_state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Vec<Model>>, AppErrorResponse> {
    let mut condition = Condition::all();

    if let Some(category_name) = params.get("name") {
        condition = condition.add(Column::Name.eq(category_name))
    }

    match Entity::find()
        .filter(condition)
        .all(&app_state.db_conn)
        .await
    {
        Ok(result) => Ok(Json(result)),
        Err(_) => {
            return Err(AppErrorResponse::new(
                AppError::DbError,
                "Error while retrieving results from Database",
            ));
        }
    }
}

pub async fn delete_category(
    State(app_state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<StatusCode, AppErrorResponse> {
    let category_name = match params.get("name") {
        Some(val) => val,
        None => {
            return Err(AppErrorResponse::new(
                AppError::BadRequest,
                "No category passed in to delete",
            ));
        }
    };

    let cat_to_delete = ActiveModel {
        name: ActiveValue::Set(category_name.to_string()),
    };

    match Entity::delete(cat_to_delete).exec(&app_state.db_conn).await {
        Ok(_result) => Ok(StatusCode::OK),
        Err(_db_err) => {
            return Err(AppErrorResponse::new(
                AppError::DbError,
                "Failed to delete record from DB",
            ));
        }
    }
}
