use axum::{
    extract::State,
    Router,
    routing::{get, post},
    http::{StatusCode, Uri},
    Json,
};

use crate::{
    model::{CreateUserInput, User},
    users::{create_user, list_users, CreateUserError},
};

pub fn user_routers(pool: sqlx::SqlitePool) -> Router {
    let routers = Router::new()
        .route("/health", get(health_check))
        .route("/users", get(get_users).merge(post(create_user_handler)))
        .fallback(fallback)
        .with_state(pool);

    routers
}



async fn fallback(url: Uri) -> (StatusCode, String) {
    println!("未知路由：{}", url);
    (StatusCode::INTERNAL_SERVER_ERROR,"未知路由：".to_string())
}

async fn health_check() -> Json<&'static str> {
    Json("ok")
}

async fn get_users(
    State(pool): State<sqlx::SqlitePool>,
) -> Result<Json<Vec<User>>, (StatusCode, String)> {
    let users = list_users(&pool).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            e.to_string(),
        )
    })?;

    Ok(Json(users))
}


async fn create_user_handler(
    State(pool): State<sqlx::SqlitePool>,
    Json(input): Json<CreateUserInput>,
) -> Result<(StatusCode, Json<User>), (StatusCode, String)> {
    // 简单参数校验
    if input.name.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "name 不能为空".to_string(),
        ));
    }

    if input.email.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "email 不能为空".to_string(),
        ));
    }

    let user = create_user(&pool, input).await.map_err(|e| {
        // // 唯一邮箱冲突时返回 409
        // if e.to_string().contains("UNIQUE constraint failed") {
        //     return (
        //         StatusCode::CONFLICT,
        //         "邮箱已存在".to_string(),
        //     );
        // }

        // (
        //     StatusCode::INTERNAL_SERVER_ERROR,
        //     e.to_string(),
        // )

        // // 邮箱重复：先判断业务层返回的 RowNotFound
        // if matches!(e, sqlx::Error::RowNotFound) {
        //     return (
        //         StatusCode::CONFLICT,
        //         "邮箱已被注册".to_string(),
        //     );
        // }

        // // 兜底：数据库唯一约束冲突
        // if e.to_string().contains("UNIQUE constraint failed") {
        //     return (
        //         StatusCode::CONFLICT,
        //         "邮箱已存在".to_string(),
        //     );
        // }

        // (
        //     StatusCode::INTERNAL_SERVER_ERROR,
        //     e.to_string(),
        // )

        match e {
            CreateUserError::EmailAlreadyExists => (
            StatusCode::CONFLICT,
            e.to_string(),
        ),
        CreateUserError::Database(db_error) => {
            if db_error.to_string().contains("UNIQUE constraint failed") {
                (
                    StatusCode::CONFLICT,
                    "邮箱已存在".to_string(),
                )
            } else {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    db_error.to_string(),
                )
            }
        }
        }
    })?;

    Ok((StatusCode::CREATED, Json(user)))
}
