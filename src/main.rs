use axum::{
    extract::Json,
    http::StatusCode,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;


#[derive(Deserialize)]
struct CreateInvoiceRequest
{
    text: String,
}


#[derive(Serialize)]
struct ApiResponse
{
    message: String,
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // use a router, which lets us define which method handles each endpoint.
    let app = Router::new()
        .route("/", get(health_check))
        .route("/invoices", post(create_invoice));

    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address).await?;

    println!("Listening at http://{address}");

    // serve to keep the app running
    axum::serve(listener, app).await?;
    Ok(())
}


async fn health_check() -> &'static str
{
    "Invoice server is running\n"
}

async fn create_invoice(
    Json(request): Json<CreateInvoiceRequest>,
) -> (StatusCode, Json<ApiResponse>)
{
    if request.text.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                message: "Invoice text must not be empty\n".to_string(),
            }),
        );
    }

    (
        StatusCode::ACCEPTED,
        Json(ApiResponse {
            message: format!("Invoice text received ({} characters)\n", request.text.len()),
        }),
    )
}
