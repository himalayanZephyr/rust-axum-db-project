use std::collections::HashMap;

use crate::AppState;
use axum::extract::{Json, Query, State, rejection::JsonRejection};
use axum::http::StatusCode;
use sea_orm::{ActiveModelTrait, ActiveValue, ColumnTrait, Condition, EntityTrait, QueryFilter};
use serde::Deserialize;

use crate::entities::product::{ActiveModel, Column, Entity, Model};
use crate::utils::app_error::{AppError, AppErrorResponse};

#[derive(Deserialize)]
pub struct InsertModel {
    title: String,
    price: i32,
    category: String,
}

#[derive(Deserialize)]
pub struct UpdateModel {
    id: i32,
    title: Option<String>,
    price: Option<i32>,
    category: Option<String>,
}

#[axum::debug_handler]
pub async fn create_product(
    State(app_state): State<AppState>,
    req_body: Result<Json<InsertModel>, JsonRejection>,
) -> Result<Json<Model>, AppErrorResponse> {
    let req_body =
        req_body.map_err(|_| AppErrorResponse::new(AppError::BadRequest, "Invalid req body"))?;

    let row = ActiveModel {
        id: ActiveValue::NotSet,
        title: ActiveValue::Set(req_body.title.clone()),
        price: ActiveValue::Set(req_body.price),
        category: ActiveValue::Set(req_body.category.clone()),
    };

    match row.insert(&app_state.db_conn).await {
        Ok(model) => Ok(Json(model)),
        Err(db_err) => {
            return Err(AppErrorResponse::new(
                AppError::DbError,
                format!("Failed to insert product in table. Error: {}", db_err),
            ));
        }
    }
}

pub async fn get_product(
    State(app_state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Vec<Model>>, AppErrorResponse> {
    let mut condition = Condition::all();

    if let Some(id) = params.get("id") {
        match id.parse::<i32>() {
            Ok(val) => {
                condition = condition.add(Column::Id.eq(val));
            }
            Err(_) => {
                return Err(AppErrorResponse::new(
                    AppError::BadRequest,
                    "Invalid value for id",
                ));
            }
        }
    }

    match Entity::find()
        .filter(condition)
        .all(&app_state.db_conn)
        .await
    {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(AppErrorResponse::new(
            AppError::InternalServerError,
            "Something went wrong while fetching products from DB",
        )),
    }
}

pub async fn update_product(
    State(app_state): State<AppState>,
    req_body: Result<Json<UpdateModel>, JsonRejection>,
) -> Result<Json<Model>, AppErrorResponse> {
    //! {
    let req_body = req_body.map_err(|_| {
        AppErrorResponse::new(AppError::BadRequest, "Invalid body for update product.")
    })?;

    let condition = Condition::all();

    let product = match Entity::find()
        .filter(condition)
        .one(&app_state.db_conn)
        .await
    {
        Ok(res) => match res {
            //could have used ok_or()?
            Some(val) => val,
            None => {
                return Err(AppErrorResponse::new(
                    AppError::ResourceNotFound,
                    format!("Product with id {}", { req_body.id }),
                ));
            }
        },
        Err(_) => return Err(AppErrorResponse::new(AppError::InternalServerError, "")),
    };

    let result = ActiveModel {
        id: ActiveValue::Set(req_body.id),
        title: match &req_body.title {
            //Could have used unwrap_or
            Some(val) => ActiveValue::Set(val.to_string()),
            None => ActiveValue::Unchanged(product.title),
        },
        price: match req_body.price {
            Some(val) => ActiveValue::Set(val),
            None => ActiveValue::Unchanged(product.price),
        },
        category: match &req_body.category {
            Some(val) => ActiveValue::Set(val.to_string()),
            None => ActiveValue::Unchanged(product.category),
        },
    };

    match result.update(&app_state.db_conn).await {
        Ok(result) => Ok(Json(result)),
        Err(db_err) => Err(AppErrorResponse::new(
            AppError::DbError,
            format!("Encountered error while updating record: {}", db_err),
        )),
    }
}

pub async fn delete_product(
    State(app_state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<StatusCode, AppErrorResponse> {
    let product_id = match params.get("id") {
        Some(id) => match id.parse::<i32>() {
            Ok(val) => val,
            Err(_) => {
                return Err(AppErrorResponse::new(
                    AppError::BadRequest,
                    "Invalid product id. Should be integer",
                ));
            }
        },
        None => {
            return Err(AppErrorResponse::new(
                AppError::BadRequest,
                "No product id passed",
            ));
        }
    };

    match Entity::delete_by_id(product_id)
        .exec(&app_state.db_conn)
        .await
    {
        Ok(_) => Ok(StatusCode::OK),
        Err(err) => Err(AppErrorResponse::new(
            AppError::DbError,
            format!("Encountered error while deleting from DB with err: {}", err),
        )),
    }
}
