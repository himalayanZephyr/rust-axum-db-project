mod api;
mod auth;
mod db;
mod entities;
mod utils;

use axum::{
    Router,
    http::StatusCode,
    middleware,
    routing::{get, post},
};

use dotenvy::dotenv;
use sea_orm::DatabaseConnection;

use std::{env, time::Duration};
use tower_http::{compression::CompressionLayer, timeout::TimeoutLayer, trace::TraceLayer};

use tracing::info;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

use crate::{
    api::{
        auth::login,
        category::{create_category, delete_category, get_category},
        product::{create_product, delete_product, get_product, update_product},
        text::text,
        users::{create_user, delete_user, get_user, update_user},
    },
    auth::jwt::authenticate_token,
};

#[derive(Clone, Debug)]
struct AppState {
    db_conn: DatabaseConnection,
    jwt_secret: String,
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env())
        .init();

    info!("Connecting to DB...");
    let db_conn = db::init_db().await;
    info!("Successfully connected to the DB!");

    let jwt_secret = env::var("JWT_SECRET").expect("Failed to retrieve jwt secret");
    let app_state = AppState {
        db_conn,
        jwt_secret,
    };

    let protected_routes = Router::new()
        .route("/users", get(get_user).put(update_user).delete(delete_user))
        .route(
            "/category",
            get(get_category)
                .post(create_category)
                .delete(delete_category),
        )
        .route(
            "/product",
            get(get_product)
                .post(create_product)
                .put(update_product)
                .delete(delete_product),
        )
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            authenticate_token,
        ));

    let api_routes = Router::new()
        .route("/auth/login", post(login))
        .route("/auth/signup", post(create_user))
        .route("/text", get(text))
        .merge(protected_routes)
        .with_state(app_state)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_millis(3000),
        ))
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new()); // Request moves from outward layer to inward and Response opposite

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, api_routes).await.unwrap();
}
