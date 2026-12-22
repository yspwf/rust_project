// use axum::{
//     routing::{ get, post },
//     Router,
//     extract::Path,
//     Json,
//     middleware::Next
// };

// use axum::http::Request;
// use axum::response::Response;

// use serde::{Deserialize, Serialize};
// // use serde::Serialize;
// use serde_json::{json, Value};


// use tower_http::trace::TraceLayer;
// use tracing_subscriber::{fmt, EnvFilter};
// use tracing_subscriber::prelude::*;
// use tracing::{info, error};

// use std::net::SocketAddr;

// // 新增：导入信号处理模块
// use tokio::signal;


// async fn first_middleware(req: Request<axum::body::Body>, next: Next) -> Response {
//     println!("Before handler!");
//     let response = next.run(req).await;
//     println!("After handler!");
//     response
// }


// #[derive(Serialize)]
// struct User {
//     id: u32,
//     name: String,
// }


// async fn get_user(Path(id): Path<u32>) -> Json<User> {
//     Json(User{
//         id,
//         name: "Alice".to_string(),
//     })
// }


// #[derive(Debug, Deserialize)]
// struct CreateUserReq {
//     name: String,
// }

// async fn create_user(Json(payload): Json<CreateUserReq>) -> Json<User> {
//     let user = User {
//         id:1,
//         name: payload.name
//     };
//     Json(user)
// }


// #[tokio::main]
// async fn main(){
//     // tracing_subscriber::registry()
//     //     .with(fmt::layer())
//     //     .with(EnvFilter::from_default_env())
//     //     .int();
//     tracing_subscriber::registry()
//         .with(fmt::layer())
//         .with(EnvFilter::from_default_env())
//         .init();

//     // tracing::info!("tracing initialized");
//     info!("Starting axum server...");
//     error!("something went wrong");

//     let app = Router::new()
//         .route("/", get(root))
//         .route("/hello", get(hello))
//         .route("/create/user", post(create_user))
//         .route("/users/{id}", get(get_user))
//         .layer(axum::middleware::from_fn(first_middleware))
//         .layer(TraceLayer::new_for_http());

//     let addr = SocketAddr::from(([0,0,0,0], 8080));

//     info!("binding to address:{}", addr);

//     // let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

//     let listener = match tokio::net::TcpListener::bind(addr).await{
//         Ok(listener) => listener,
//         Err(e) => {
//             error!("Failed to bind to address {}:{}", addr, e);
//             return;
//         }
//     };

//     info!("Server started, listening on {}", addr);

//     // axum::serve(listener, app).await.unwrap();
//     let server = axum::serve(listener, app);

//      // 新增：添加优雅关闭处理
//     if let Err(e) = server.with_graceful_shutdown(shutdown_signal()).await {
//         // 服务器运行出错时记录错误信息
//         error!("Server error: {}", e);
//     }
    
//     // 记录信息日志：提示服务器已正常关闭
//     info!("Server shutdown");
// }


// async fn root() -> &'static str {
//     "Hello World!"
// }

// async fn hello() -> Json<Value> {
//     Json(json!({
//         "message": "欢迎来到 Rust Web 服务！",
//         "version": "1.0.0",
//         "endpoints": {
//             "health": "/health",
//             "hello": "/api/v1/hello"
//         }
//     }))
// }




// // 新增：处理关闭信号的函数
// async fn shutdown_signal() {
//     // 等待Ctrl+C信号
//     let ctrl_c = async {
//         signal::ctrl_c()
//             .await
//             .expect("Failed to install Ctrl+C handler");
//     };
 
//     // 在Unix系统上额外监听终止信号
//     #[cfg(unix)]
//     let terminate = async {
//         signal::unix::signal(signal::unix::SignalKind::terminate())
//             .expect("Failed to install SIGTERM handler")
//             .recv()
//             .await;
//     };
 
//     // 等待任一信号
//     #[cfg(unix)]
//     tokio::select! {
//         _ = ctrl_c => {},
//         _ = terminate => {},
//     }
 
//     #[cfg(not(unix))]
//     ctrl_c.await;
 
//     info!("Received shutdown signal, starting graceful shutdown...");
// }



// use axum::{
//     routing::{get, post, put, delete},
//     Router,
//     Json,
//     extract::{Path, State},
//     response::IntoResponse,
//     http::StatusCode,
// };

// use serde::{Serialize, Deserialize};
// use std::sync::Arc;
// use tokio::sync::RwLock;
// use std::collections::HashMap;

// // 应用状态
// #[derive(Clone)]
// struct AppState {
//     todos: Arc<RwLock<HashMap<u32, Todo>>>,
//     next_id: Arc<RwLock<u32>>,
// }

// // 数据模型
// #[derive(Serialize, Deserialize, Clone)]
// struct Todo {
//     id: u32,
//     title: String,
//     completed: bool,
// }

// #[derive(Deserialize)]
// struct CreateTodo {
//     title: String,
// }

// #[derive(Deserialize)]
// struct UpdateTodo {
//     title: Option<String>,
//     completed: Option<bool>,
// }

// // 路由处理器

// // 获取全部 Todo
// async fn list_todos(
//     State(state): State<AppState>,
// ) -> impl IntoResponse {
//     let todos = state.todos.read().await;

//     let mut list: Vec<Todo> = todos.values().cloned().collect();
//     list.sort_by_key(|todo| todo.id);

//     Json(list)
// }

// // 创建 Todo
// async fn create_todo(
//     State(state): State<AppState>,
//     Json(payload): Json<CreateTodo>,
// ) -> impl IntoResponse {
//     if payload.title.trim().is_empty() {
//         return Err((StatusCode::BAD_REQUEST, "title 不能为空"));
//     }

//     let mut todos = state.todos.write().await;
//     let mut next_id = state.next_id.write().await;

//     let id = *next_id;
//     *next_id += 1;

//     let todo = Todo {
//         id,
//         title: payload.title.trim().to_string(),
//         completed: false,
//     };

//     todos.insert(id, todo.clone());

//     Ok((StatusCode::CREATED, Json(todo)))
// }

// // 获取单个 Todo
// async fn get_todo(
//     Path(id): Path<u32>,
//     State(state): State<AppState>,
// ) -> impl IntoResponse {
//     let todos = state.todos.read().await;

//     todos
//         .get(&id)
//         .cloned()
//         .map(Json)
//         .ok_or((StatusCode::NOT_FOUND, "TODO 不存在"))
// }

// // 更新 Todo
// async fn update_todo(
//     Path(id): Path<u32>,
//     State(state): State<AppState>,
//     Json(payload): Json<UpdateTodo>,
// ) -> impl IntoResponse {
//     let mut todos = state.todos.write().await;

//     let todo = todos
//         .get_mut(&id)
//         .ok_or((StatusCode::NOT_FOUND, "TODO 不存在"))?;

//     if let Some(title) = payload.title {
//         if title.trim().is_empty() {
//             return Err((StatusCode::BAD_REQUEST, "title 不能为空"));
//         }
//         todo.title = title.trim().to_string();
//     }

//     if let Some(completed) = payload.completed {
//         todo.completed = completed;
//     }

//     Ok(Json(todo.clone()))
// }

// // 删除 Todo
// async fn delete_todo(
//     Path(id): Path<u32>,
//     State(state): State<AppState>,
// ) -> impl IntoResponse {
//     let mut todos = state.todos.write().await;

//     if todos.remove(&id).is_some() {
//         Ok(StatusCode::NO_CONTENT)
//     } else {
//         Err((StatusCode::NOT_FOUND, "TODO 不存在"))
//     }
// }

// #[tokio::main]
// async fn main() {
//     let state = AppState {
//         todos: Arc::new(RwLock::new(HashMap::new())),
//         next_id: Arc::new(RwLock::new(1)),
//     };

//     let app = Router::new()
//         .route(
//             "/todos",
//             get(list_todos).merge(post(create_todo)),
//         )
//         .route(
//             "/todos/{id}",
//             get(get_todo)
//                 .merge(put(update_todo))
//                 .merge(delete(delete_todo)),
//         )
//         .with_state(state);

//     let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
//         .await
//         .unwrap();

//     println!("🚀 TODO API 运行在 http://127.0.0.1:3000");

//     axum::serve(listener, app).await.unwrap();
// }



// use sqlx::sqlite::SqlitePoolOptions;

// #[tokio::main]
// async fn main() -> Result<(), sqlx::Error> {
//     let database_url = "sqlite://app.db?mode=rwc";

//     let pool = SqlitePoolOptions::new()
//         .max_connections(5)
//         .connect(database_url)
//         .await?;

//     // 创建表
//     sqlx::query(
//         r#"
//         CREATE TABLE IF NOT EXISTS users (
//             id INTEGER PRIMARY KEY AUTOINCREMENT,
//             name TEXT NOT NULL,
//             email TEXT NOT NULL UNIQUE
//         )
//         "#,
//     )
//     .execute(&pool)
//     .await?;

//     // 插入数据
//     sqlx::query(
//         r#"
//         INSERT INTO users (name, email)
//         VALUES (?1, ?2)
//         "#,
//     )
//     .bind("Alice")
//     .bind("alice@example.com")
//     .execute(&pool)
//     .await?;

//     // 查询数据
//     #[derive(sqlx::FromRow, Debug)]
//     struct User {
//         id: i64,
//         name: String,
//         email: String,
//     }

//     let users = sqlx::query_as::<_, User>(
//         r#"
//         SELECT id, name, email
//         FROM users
//         ORDER BY id
//         "#,
//     )
//     .fetch_all(&pool)
//     .await?;

//     for user in users {
//         println!(
//             "id: {}, name: {}, email: {}",
//             user.id, user.name, user.email
//         );
//     }

//     Ok(())
// }


use std::env;

fn main(){
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    println!("port = {}", port);


    let app_env = env::var("APP_ENV").unwrap_or_else(|_| "test".to_string());
    println!("appEnv = {}", app_env);
}