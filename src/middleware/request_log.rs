use axum::{
    // extract::{Request, Response},
    // middleware::Next,
    extract::Request,
    middleware::Next,
    response::Response,
};
use tracing::info;

pub async fn log_request(
    req: Request,
    next: Next,
) -> Response {
    info!(
        method = %req.method(),
        uri = %req.uri(),
        version = ?req.version(),
        "收到请求"
    );

    let response = next.run(req).await;

    info!(
        status = %response.status(),
        "请求完成"
    );

    response
}
