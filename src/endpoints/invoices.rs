/**
 * INVOICES.rs
 * Defines the `/invoices` endpoint and request models.
 *
 * Methods:
 *     - POST: Create an invoice PDF.
 */

use super::pdf::create_invoice_pdf;
use axum::{
    extract::Json,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct CreateInvoiceRequest
{
    // Freeform invoice text (supported standalone or alongside structured fields).
    pub text: Option<String>,

    // Document heading (defaults to "INVOICE").
    pub title: Option<String>,
    pub invoice_number: Option<String>,
    #[serde(alias = "date")]
    pub issue_date: Option<String>,
    pub due_date: Option<String>,
    pub po_number: Option<String>,
    pub status: Option<String>,
    pub currency: Option<String>,

    // Sender / seller information.
    #[serde(alias = "seller")]
    pub from: Option<PartyInput>,
    // Recipient / client billing information.
    #[serde(alias = "client")]
    pub bill_to: Option<PartyInput>,
    // Optional shipping information.
    pub ship_to: Option<PartyInput>,

    // Line items table.
    pub items: Vec<LineItem>,

    // Financial summary overrides and adjustments.
    pub subtotal: Option<f64>,
    pub discount: Option<f64>,
    pub discount_percent: Option<f64>,
    pub tax_rate: Option<f64>,
    pub tax_label: Option<String>,
    pub tax_amount: Option<f64>,
    pub shipping: Option<f64>,
    pub amount_paid: Option<f64>,
    pub total: Option<f64>,

    // Payment and additional text sections.
    pub payment_terms: Option<String>,
    #[serde(alias = "payment_details")]
    pub payment_instructions: Option<String>,
    pub notes: Option<String>,
    #[serde(alias = "terms_and_conditions")]
    pub terms: Option<String>,
    pub footer: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
pub enum PartyInput
{
    Text(String),
    Details(PartyDetails),
}

impl PartyInput
{
    pub fn is_empty(&self) -> bool {
        match self {
            PartyInput::Text(s) => s.trim().is_empty(),
            PartyInput::Details(d) => {
                is_blank(&d.name)
             && is_blank(&d.company)
             && is_blank(&d.address)
             && is_blank(&d.email)
             && is_blank(&d.phone)
             && is_blank(&d.website)
             && is_blank(&d.tax_id)
            }
        }
    }
}

#[derive(Debug, Deserialize, Default, Clone)]
#[serde(default)]
pub struct PartyDetails
{
    pub name: Option<String>,
    pub company: Option<String>,
    pub address: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub tax_id: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
#[serde(default)]
pub struct LineItem
{
    pub description: String,
    pub details: Option<String>,
    pub quantity: Option<f64>,
    pub unit: Option<String>,
    pub unit_price: Option<f64>,
    pub amount: Option<f64>,
}

#[derive(Serialize)]
struct ApiResponse
{
    message: String,
}

fn is_blank(opt: &Option<String>) -> bool
{
    opt.as_deref()
       .map(|s| s.trim()
       .is_empty())
       .unwrap_or(true)
}

fn has_invoice_content(req: &CreateInvoiceRequest) -> bool 
{
    !is_blank(&req.text)
 || !req.items.is_empty()
 || req.from.as_ref().is_some_and(|p| !p.is_empty())
 || req.bill_to.as_ref().is_some_and(|p| !p.is_empty())
 || req.ship_to.as_ref().is_some_and(|p| !p.is_empty())
 || !is_blank(&req.invoice_number)
 || !is_blank(&req.notes)
 || !is_blank(&req.terms)
 || !is_blank(&req.payment_instructions)
 || req.subtotal.is_some()
 || req.total.is_some()
}

pub async fn create_invoice(Json(request): Json<CreateInvoiceRequest>) -> Response
{
    if !has_invoice_content(&request)
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse {
                message: "Invoice request must include text, line items, or invoice details\n"
                    .to_string(),
            }),
        )
            .into_response();
    }

    let pdf_bytes = create_invoice_pdf(&request);

    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/pdf"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"invoice.pdf\""),
            ),
        ],
        pdf_bytes,
    )
        .into_response()
}
