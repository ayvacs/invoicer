# Invoicer

Invoicer is a small HTTP API written in Rust. It takes in invoice details as JSON, and it returns a PDF you can save or download.

* Accepts structured invoice fields, freeform text, or a combination of both.
* Creates a PDF with invoice details and line items.
* Wraps long text and tables across pages.
* Characters the PDF font cannot display may appear as `?`.

## Compile and run

Install and set up the Rust toolchain, [rustup](https://rustup.rs/). Then, from the project folder, compile and start the server:

```sh
just run
```

By default, the server listens at `http://127.0.0.1:3000`. The address can be changed in `Config.toml`. Stop the server with `Ctrl+C`.

## Try the endpoints

Check that the server is running:

```sh
curl http://127.0.0.1:3000/
```

Create a PDF from structured invoice fields (`from`, `bill_to`, `ship_to`, `invoice_number`, `issue_date`, `due_date`, `po_number`, `status`, `currency`, `items`, `discount`, `tax_rate`, `shipping`, `amount_paid`, `payment_terms`, `payment_instructions`, `notes`, `terms`, `footer`, and optional `text`).

The response is a PDF attachment named `invoice.pdf`.

```sh
curl -X POST http://127.0.0.1:3000/invoices \
  -H 'Content-Type: application/json' \
  -d '{
    "invoice_number": "INV-2026-0001",
    "issue_date": "2026-12-04",
    "due_date": "2026-12-18",
    "status": "DUE",
    "from": {
      "name": "Example Sender, Inc.",
      "address": "123 Street St, Suite 456\nSan Francisco, CA 12345",
      "email": "sender@example.com"
    },
    "bill_to": {
      "name": "Example Recipient, LLC",
      "address": "789 Road Rd\nSpringfield, IL 54321",
      "email": "recipient@example.com"
    },
    "items": [
      {"description": "Architecture & API Design", "quantity": 12, "unit": "hrs", "unit_price": 175.00},
      {"description": "PDF Rendering Upgrade", "quantity": 1, "unit_price": 650.00}
    ],
    "tax_rate": 8.25,
    "payment_terms": "Net 14",
    "payment_instructions": "ACH Routing: 121000358 | Account: 0019283746",
    "notes": "Thank you for your business!"
  }' \
  --output invoice.pdf
```

The above `curl` generates the following beautiful PDF:

<img
    alt="Output PDF"
    src="private/output.png" />

Meanwhile, the server logs that an endpoint was received while retaining no sensitive information:

<img
    alt="Server view"
    src="private/server.png" />

Calculate and preview invoice totals as JSON without generating a PDF. This accepts the same request fields as `POST /invoices` and returns resolved line items, subtotal, discount, taxable base, tax, shipping, total, amount paid, and balance due:

```sh
curl -X POST http://127.0.0.1:3000/invoices/calculate \
  -H 'Content-Type: application/json' \
  -d '{
    "items": [
      {"description": "Architecture & API Design", "quantity": 12, "unit": "hrs", "unit_price": 175.00},
      {"description": "PDF Rendering Upgrade", "quantity": 1, "unit_price": 650.00}
    ],
    "tax_rate": 8.25
  }'
```

Example JSON response:

```json
{
  "currency": "$",
  "items": [
    {
      "description": "Architecture & API Design",
      "quantity": 12.0,
      "unit": "hrs",
      "unit_price": 175.0,
      "amount": 2100.0
    },
    {
      "description": "PDF Rendering Upgrade",
      "quantity": 1.0,
      "unit_price": 650.0,
      "amount": 650.0
    }
  ],
  "subtotal": 2750.0,
  "discount": 0.0,
  "taxable_base": 2750.0,
  "tax_label": "Tax",
  "tax_rate": 8.25,
  "tax_amount": 226.88,
  "shipping": 0.0,
  "total": 2976.88,
  "amount_paid": 0.0,
  "balance_due": 2976.88
}
```

## Crates used

- **Axum** maps HTTP routes to handler functions.
- **Tokio** runs the asynchronous server.
- **Serde** converts JSON request and response data to Rust structs and back.
- **printpdf** creates the PDF response.
