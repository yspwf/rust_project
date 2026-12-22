use sqlx::{SqlitePool, Sqlite, Transaction};

use crate::model::{CreateUserInput, User};

#[derive(Debug, thiserror::Error)]
pub enum CreateUserError {
    #[error("邮箱已被注册")]
    EmailAlreadyExists,

    #[error("数据库错误: {0}")]
    Database(#[from] sqlx::Error),
}

pub async fn list_users(pool: &SqlitePool) -> Result<Vec<User>, sqlx::Error> {
    let users = sqlx::query_as::<_, User>(
        r#"
        select id, name, email
        from users order by id
        "#,
    ).fetch_all(pool)
    .await?;

    Ok(users)
}


// pub async fn list_users(pool: &SqlitePool) -> Result<Vec<User>, sqlx::Error> {
//     let users = sqlx::query_as::<_, User>(
//         r#"
//         SELECT id, name, email
//         FROM users
//         ORDER BY id
//         "#,
//     )
//     .fetch_all(pool)
//     .await?;

//     Ok(users)
// }


pub async fn create_user(
    pool: &SqlitePool,
    input: CreateUserInput,
// ) -> Result<User, sqlx::Error> {
) -> Result<User, CreateUserError> {
    // let user = sqlx::query_as::<_, User>(
    //     r#"
    //     INSERT INTO users (name, email)
    //     VALUES (?, ?)
    //     RETURNING id, name, email
    //     "#,
    // )
    // .bind(input.name)
    // .bind(input.email)
    // .fetch_one(pool)
    // .await?;

    // Ok(user)

    let mut tx: Transaction<'_, Sqlite> = pool.begin().await?;

    // 检查邮箱是否存在
    let exists: u64 = sqlx::query_scalar(
        r#"select exists(
            select 1 from users where email = ?
        )"#,
    )
    .bind(&input.email)
    .fetch_one(&mut *tx)
    .await?;

    if exists == 1 {
        // 提前返回，事务会自动 rollback
        // return Err(sqlx::Error::RowNotFound);
        return Err(CreateUserError::EmailAlreadyExists);
    }

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (name, email)
        VALUES (?, ?)
        RETURNING id, name, email
        "#,
    )
    .bind(&input.name)
    .bind(&input.email)
    .fetch_one(&mut *tx)
    .await?;

    // 提交事务
    tx.commit().await?;

    Ok(user)
}
