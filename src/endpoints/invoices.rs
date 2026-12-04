/**
 * INVOICES.rs
 * Defines the `/invoices` endpoint.
 * 
 * Methods:
 *     - POST: Create an endpoint.
 */


use super::pdf::create_invoice_pdf;
use axum::{
    extract::Json,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateInvoiceRequest
{
    text: String,
}


#[derive(Serialize)]
struct ApiResponse
{
    message: String,
}

pub async fn create_invoice(
    Json(request): Json<CreateInvoiceRequest>,
) -> Response
{
    if request.text.trim().is_empty()
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                message: "Invoice text must not be empty\n".to_string(),
            }),
        ).into_response();
    }

    let pdf_bytes = create_invoice_pdf(&request.text);

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/pdf")),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"invoice.pdf\""),
            ),
        ],
        pdf_bytes,
    )
        .into_response()
}
