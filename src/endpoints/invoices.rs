/**
 * INVOICES.rs
 * Defines the `/invoices` endpoint.
 * 
 * Methods:
 *     - POST: Create an endpoint.
 */


use axum::{extract::Json, http::StatusCode};
use serde::{Deserialize, Serialize};


#[derive(Deserialize)]
pub struct CreateInvoiceRequest
{
    text: String,
}


#[derive(Serialize)]
pub struct ApiResponse
{
    message: String,
}


pub async fn create_invoice(
    Json(request): Json<CreateInvoiceRequest>,
) -> (StatusCode, Json<ApiResponse>)
{
    if request.text.trim().is_empty()
    {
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
