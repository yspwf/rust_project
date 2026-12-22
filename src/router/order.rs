use axum::{
    response::IntoResponse,
    routing::{delete, get, post, put},
    Router,
};

async fn get_order() -> impl IntoResponse {
    "Get order"
}

async fn create_order() -> impl IntoResponse {
    "Create order"
}

async fn update_order() -> impl IntoResponse {
    "Update order"
}

async fn delete_order() -> impl IntoResponse {
    "Delete order"
}


pub fn order_router() -> Router{
    // let routers = Router::new()
    //     .route("/{id}", get(get_order))
    //     .route("/", post(create_order))
    //     .route("/{id}", put(update_order))
    //     .route("/{id}", delete(delete_order));

    // routers
    Router::new()
        .route("/", post(create_order))
        .route(
            "/{id}",
            get(get_order)
                .merge(put(update_order))
                .merge(delete(delete_order)),
        )
}

