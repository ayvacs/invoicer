/**
 * INVOICES.rs
 * Defines the `/invoices` and `/invoices/calculate` endpoints and models.
 *
 * Methods:
 *     - POST /invoices: Create an invoice PDF.
 *     - POST /invoices/calculate: Calculate and return invoice totals as JSON.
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

#[derive(Debug, Serialize, Clone, PartialEq)]
pub struct ResolvedLineItem
{
    pub description: String,
    pub quantity: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub unit_price: f64,
    pub amount: f64,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
pub struct InvoiceTotals
{
    pub currency: String,
    pub items: Vec<ResolvedLineItem>,
    pub subtotal: f64,
    pub discount: f64,
    pub taxable_base: f64,
    pub tax_label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_rate: Option<f64>,
    pub tax_amount: f64,
    pub shipping: f64,
    pub total: f64,
    pub amount_paid: f64,
    pub balance_due: f64,
}

fn round_cents(value: f64) -> f64
{
    let rounded = (value * 100.0).round() / 100.0;
    if rounded == -0.0 { 0.0 } else { rounded }
}

pub(super) fn resolve_line_item(item: &LineItem) -> ResolvedLineItem
{
    let quantity = item.quantity.unwrap_or(1.0);
    let unit_price = item.unit_price.unwrap_or_else(|| {
        if let Some(amt) = item.amount {
            if quantity.abs() > 1e-9 {
                amt / quantity
            } else {
                amt
            }
        } else {
            0.0
        }
    });
    let amount = item.amount.unwrap_or(quantity * unit_price);

    ResolvedLineItem {
        description: item.description.clone(),
        quantity,
        unit: item
            .unit
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        unit_price,
        amount,
    }
}

pub(super) fn calculate_totals(req: &CreateInvoiceRequest) -> InvoiceTotals
{
    let currency = req
        .currency
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("$")
        .to_string();

    let items: Vec<ResolvedLineItem> = req.items.iter().map(resolve_line_item).collect();
    let computed_subtotal: f64 = items.iter().map(|item| item.amount).sum();
    let subtotal = req.subtotal.unwrap_or(computed_subtotal);

    let discount = req.discount.unwrap_or_else(|| {
        req.discount_percent
            .map(|pct| subtotal * pct / 100.0)
            .unwrap_or(0.0)
    });

    let taxable_base = (subtotal - discount).max(0.0);
    let tax_amount = req.tax_amount.unwrap_or_else(|| {
        req.tax_rate
            .map(|rate| taxable_base * rate / 100.0)
            .unwrap_or(0.0)
    });

    let tax_label = req
        .tax_label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Tax")
        .to_string();

    let shipping = req.shipping.unwrap_or(0.0);
    let total = req.total.unwrap_or(taxable_base + tax_amount + shipping);
    let amount_paid = req.amount_paid.unwrap_or(0.0);
    let balance_due = total - amount_paid;

    InvoiceTotals {
        currency,
        items,
        subtotal,
        discount,
        taxable_base,
        tax_label,
        tax_rate: req.tax_rate,
        tax_amount,
        shipping,
        total,
        amount_paid,
        balance_due,
    }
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

pub async fn calculate_invoice(Json(request): Json<CreateInvoiceRequest>) -> Response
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

    let mut totals = calculate_totals(&request);
    for item in &mut totals.items
    {
        item.unit_price = round_cents(item.unit_price);
        item.amount = round_cents(item.amount);
    }
    totals.subtotal = round_cents(totals.subtotal);
    totals.discount = round_cents(totals.discount);
    totals.taxable_base = round_cents(totals.taxable_base);
    totals.tax_amount = round_cents(totals.tax_amount);
    totals.shipping = round_cents(totals.shipping);
    totals.total = round_cents(totals.total);
    totals.amount_paid = round_cents(totals.amount_paid);
    totals.balance_due = round_cents(totals.balance_due);

    (StatusCode::OK, Json(totals)).into_response()
}

#[cfg(test)]
mod tests
{
    use super::*;
    use axum::body::to_bytes;

    #[test]
    fn calculates_totals_with_discount_tax_shipping_and_payment()
    {
        let req = CreateInvoiceRequest {
            currency: Some("€".to_string()),
            items: vec![
                LineItem {
                    description: "Architecture & API Design".to_string(),
                    quantity: Some(12.0),
                    unit: Some("hrs".to_string()),
                    unit_price: Some(175.0),
                    ..Default::default()
                },
                LineItem {
                    description: "PDF Rendering Upgrade".to_string(),
                    quantity: Some(1.0),
                    unit_price: Some(650.0),
                    ..Default::default()
                },
            ],
            discount_percent: Some(10.0),
            tax_rate: Some(8.25),
            tax_label: Some("VAT".to_string()),
            shipping: Some(25.0),
            amount_paid: Some(500.0),
            ..Default::default()
        };

        let totals = calculate_totals(&req);
        assert_eq!(totals.currency, "€");
        assert_eq!(totals.items.len(), 2);
        assert_eq!(totals.items[0].amount, 2100.0);
        assert_eq!(totals.items[1].amount, 650.0);
        assert_eq!(totals.subtotal, 2750.0);
        assert_eq!(totals.discount, 275.0);
        assert_eq!(totals.taxable_base, 2475.0);
        assert_eq!(totals.tax_label, "VAT");
        assert!((totals.tax_amount - 204.1875).abs() < 1e-9);
        assert_eq!(totals.shipping, 25.0);
        assert!((totals.total - 2704.1875).abs() < 1e-9);
        assert_eq!(totals.amount_paid, 500.0);
        assert!((totals.balance_due - 2204.1875).abs() < 1e-9);
    }

    #[test]
    fn resolves_unit_price_from_amount_and_respects_overrides()
    {
        let req = CreateInvoiceRequest {
            items: vec![LineItem {
                description: "Retainer".to_string(),
                quantity: Some(4.0),
                amount: Some(1000.0),
                ..Default::default()
            }],
            subtotal: Some(1200.0),
            discount: Some(200.0),
            tax_amount: Some(50.0),
            total: Some(1100.0),
            ..Default::default()
        };

        let totals = calculate_totals(&req);
        assert_eq!(totals.items[0].unit_price, 250.0);
        assert_eq!(totals.items[0].amount, 1000.0);
        assert_eq!(totals.subtotal, 1200.0);
        assert_eq!(totals.taxable_base, 1000.0);
        assert_eq!(totals.tax_amount, 50.0);
        assert_eq!(totals.total, 1100.0);
        assert_eq!(totals.balance_due, 1100.0);
    }

    #[tokio::test]
    async fn calculate_invoice_rejects_empty_request()
    {
        let response = calculate_invoice(Json(CreateInvoiceRequest::default())).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(text.contains("Invoice request must include text, line items, or invoice details"));
    }

    #[tokio::test]
    async fn calculate_invoice_returns_rounded_json_totals()
    {
        let req = CreateInvoiceRequest {
            items: vec![
                LineItem {
                    description: "Architecture & API Design".to_string(),
                    quantity: Some(12.0),
                    unit: Some("hrs".to_string()),
                    unit_price: Some(175.0),
                    ..Default::default()
                },
                LineItem {
                    description: "PDF Rendering Upgrade".to_string(),
                    quantity: Some(1.0),
                    unit_price: Some(650.0),
                    ..Default::default()
                },
            ],
            tax_rate: Some(8.25),
            ..Default::default()
        };

        let response = calculate_invoice(Json(req)).await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(text.contains("\"subtotal\":2750.0"));
        assert!(text.contains("\"tax_amount\":226.88"));
        assert!(text.contains("\"total\":2976.88"));
        assert!(text.contains("\"balance_due\":2976.88"));
    }
}
