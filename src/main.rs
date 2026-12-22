// use std::env;
// use sqlx::sqlite::SqlitePoolOptions;
// use sqlx::FromRow;

// #[derive(FromRow, Debug)]
// struct User {
//     id: u64,
//     name: String,
//     email: String,
// }


// #[tokio::main]
// async fn main() -> Result<(), sqlx::Error> {
//     dotenvy::dotenv().ok();

//     let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
//     println!("port = {}", port);


//     let app_env = env::var("APP_ENV").unwrap_or_else(|_| "test".to_string());
//     println!("appEnv = {}", app_env);

//     let sql_url = env::var("SQL_URL").unwrap_or_else(|_| "sqlite://data/rustapi.db?mode=rwc".to_string());
//     println!("sql_url = {}", sql_url);

//     let pool = SqlitePoolOptions::new()
//         .max_connections(5)
//         .connect(&sql_url)
//         .await?;

//     // #[derive(FromRow, Debug)]
//     // struct User {
//     //     id: i64,
//     //     name: String,
//     //     email: String,
//     // }

//     let users = sqlx::query_as::<_, User>(
//         r#"
//         SELECT id, name, email
//         FROM users
//         ORDER BY id
//         "#,
//     )
//     .fetch_all(&pool)
//     .await?;

//     // println!("{users:?}");
//     for user in users {
//         println!(
//             "id: {}, name: {}, email: {}",
//             user.id, user.name, user.email
//         );
//     }

//     Ok(())
// }


use std::env;

use axum::{
    Router,
    // Json,
    // extract::State,
    // routing::{get, post},
    // http::{StatusCode, Uri},
};

use crate::db::{create_pool, init_schema, init_data};
// use crate::users::{list_users, create_user};
// use crate::model::{User, CreateUserInput};
// use crate::routers::user_routers;
use crate::router::users::user_routers;
use crate::router::order::order_router;

use crate::config::MODULE_NAME;

use crate::middleware::request_log::log_request;

mod db;
mod model;
mod users;
// mod routers;
mod router;
mod config;
mod middleware;


#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    dotenvy::dotenv().ok();

    println!("{}", MODULE_NAME);

    let args:Vec<String> = env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("init_db") {
        let pool = create_pool().await?;
        init_schema(&pool).await?;
        return Ok(());
    }

    if args.get(1).map(|s| s.as_str()) == Some("init_data") {
        let pool = create_pool().await?;
        init_data(&pool).await?;
        return Ok(());
    }

    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let app_env = env::var("APP_ENV").unwrap_or_else(|_| "test".to_string());

    println!("PORT = {port}");
    println!("APP_ENV = {app_env}");

    let pool = create_pool().await?;
    // init_schema(&pool).await?;

    // let users = list_users(&pool).await?;

    // for user in users {
    //     println!(
    //         "id: {}, name: {}, email: {}",
    //         user.id, user.name, user.email
    //     );
    // }

    // let app = Router::new()
    //     .route("/health", get(health_check))
    //     .route("/users", get(get_users).merge(post(create_user_handler)))
    //     .fallback(fallback)
    //     .with_state(pool);

    let entry_user_routers = user_routers(pool);
    let entry_order_routes = order_router();

    let app = Router::new()
        .nest("/api/users", entry_user_routers).nest("/api/orders", entry_order_routes)
        .layer(axum::middleware::from_fn(log_request));

        // .nest("/api/orders", order_routes);

    let bind_address = format!("0.0.0.0:{port}");

    println!("🚀 HTTP 服务启动: http://{bind_address}");

    let listener = tokio::net::TcpListener::bind(bind_address).await?;

    axum::serve(listener, app).await?;

    Ok(())
}


// async fn fallback(url: Uri) -> (StatusCode,String) {
//     println!("未知路由：{}", url);
//     (StatusCode::INTERNAL_SERVER_ERROR,"未知路由：".to_string())
// }

// async fn health_check() -> Json<&'static str> {
//     Json("ok")
// }

// async fn get_users(
//     State(pool): State<sqlx::SqlitePool>,
// ) -> Result<Json<Vec<User>>, (StatusCode, String)> {
//     let users = list_users(&pool).await.map_err(|e| {
//         (
//             StatusCode::INTERNAL_SERVER_ERROR,
//             e.to_string(),
//         )
//     })?;

//     Ok(Json(users))
// }


// async fn create_user_handler(
//     State(pool): State<sqlx::SqlitePool>,
//     Json(input): Json<CreateUserInput>,
// ) -> Result<(StatusCode, Json<User>), (StatusCode, String)> {
//     // 简单参数校验
//     if input.name.trim().is_empty() {
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "name 不能为空".to_string(),
//         ));
//     }

//     if input.email.trim().is_empty() {
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "email 不能为空".to_string(),
//         ));
//     }

//     let user = create_user(&pool, input).await.map_err(|e| {
//         // 唯一邮箱冲突时返回 409
//         if e.to_string().contains("UNIQUE constraint failed") {
//             return (
//                 StatusCode::CONFLICT,
//                 "邮箱已存在".to_string(),
//             );
//         }

//         (
//             StatusCode::INTERNAL_SERVER_ERROR,
//             e.to_string(),
//         )
//     })?;

//     Ok((StatusCode::CREATED, Json(user)))
// }
