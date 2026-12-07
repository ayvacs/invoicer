<div align="center">
    <h1>Invoicer</h1>
    <h3>
        <a
            target="_blank"
            href="https://ayvacs.com/invoicer/"
        >🔗 OpenAPI Documentation</a>
    </h3>
    <img alt="GitHub Actions Workflow Status" src="https://img.shields.io/github/actions/workflow/status/ayvacs/invoicer/deploy.yml">
    <img alt="GitHub License" src="https://img.shields.io/github/license/ayvacs/invoicer">
    <img alt="GitHub top language" src="https://img.shields.io/github/languages/top/ayvacs/invoicer">
    <hr>
</div>

**Invoicer** is an HTTP API for generating professional PDF invoices from JSON data. Built with Rust, it provides a simple way to turn structured invoice information into ready-to-download PDF documents without requiring a frontend, external invoicing service, or manual document formatting.

The API is designed to be straightforward to integrate into existing applications, automation workflows, and backend services. Send an HTTP request containing invoice details, and Invoicer handles the calculations, layout, pagination, and PDF generation before returning the finished document.

Whether you're generating a single invoice or incorporating invoice creation into a larger application, Invoicer provides a consistent, programmatic approach to producing printable, shareable invoices.

In addition to PDF generation, the API includes an endpoint for calculating and previewing invoice totals independently. This makes it possible to validate amounts, discounts, taxes, and outstanding balances before generating the final document.

This repository also provides an OpenAPI spec, and a simple Swagger site built with Next.js.

### Features

* Flexible input (accepts structured invoice fields, freeform text, or a combination of both.)
* PDF generation (produces downloadable, shareable PDF invoices.
* Automatic calculations (calculates subtotals, discounts, )taxes, shipping, payments, and outstanding balances.)
* Multi-page support (automatically wraps long text and distributes tables and invoice content across multiple pages.)
* Calculation validity (preview resolved line items and invoice totals as JSON without generating a PDF.)
* Simple HTTP interface (integrates with applications and scripts using standard JSON requests.)
* Privacy-conscious (server retains no sensitive invoice information.)

Characters that cannot be displayed by the PDF font will appear as `?`.

## Compile and run

Invoicer is written in Rust and uses Cargo to compile and run. Before getting started, install and configure the Rust toolchain using [rustup](https://rustup.rs/).

Once Rust is installed, clone the project and navigate to its root directory. Start the server with:

```sh
just run
```

This compiles the application and launches the HTTP server.

By default, the server listens at `http://127.0.0.1:3000`. You can change the listening address and other server settings in `Config.toml`.

To stop the server, press `Ctrl+C` in the terminal.

## Try the endpoints

Once the server is running, you can interact with it using any HTTP client. The following examples use `curl` to demonstrate the available endpoints.

### Health check

Start by checking that the server is responding:

```sh
curl http://127.0.0.1:3000/
```

### Generate an invoice

The `POST /invoices` endpoint accepts a JSON request containing invoice information and returns a generated PDF document.

The request supports the following fields:

- **Invoice details:** `invoice_number`, `issue_date`, `due_date`, `po_number`, and `status`.
- **Parties:** `from`, `bill_to`, and `ship_to`.
- **Financial information:** `currency`, `items`, `discount`, `tax_rate`, `shipping`, and `amount_paid`.
- **Payment information:** `payment_terms` and `payment_instructions`.
- **Additional content:** `notes`, `terms`, and `footer`.
- **Freeform content:** Optional `text` field.

The response is a PDF attachment named `invoice.pdf`, ready to save or download.

For example:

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
      {
        "description": "Architecture & API Design",
        "quantity": 12,
        "unit": "hrs",
        "unit_price": 175.00
      },
      {
        "description": "PDF Rendering Upgrade",
        "quantity": 1,
        "unit_price": 650.00
      }
    ],
    "tax_rate": 8.25,
    "payment_terms": "Net 14",
    "payment_instructions": "ACH Routing: 121000358 | Account: 0019283746",
    "notes": "Thank you for your business!"
  }' \
  --output invoice.pdf
```

The generated document contains the supplied invoice information, formatted into a PDF layout with line items, calculated totals, and payment details.

**Example generated invoice:**

![Output PDF](private/output.png)

The server also logs incoming endpoint activity while avoiding the retention of sensitive invoice data.

**Example server output:**

![Server view](private/server.png)

### Calculate invoice totals

In some workflows, you may want to calculate and validate invoice amounts without generating a PDF. For this purpose, Invoicer provides the `POST /invoices/calculate` endpoint.

It accepts the same request fields as `POST /invoices` and returns a JSON response containing:

* Resolved line items and individual amounts.
* Subtotal and applied discount.
* Taxable base and calculated tax.
* Shipping charges.
* Invoice total.
* Amount already paid.
* Remaining balance due.

This endpoint is useful for applications that need to display invoice totals, validate calculations, or preview financial information before requesting a PDF.

For example:

```sh
curl -X POST http://127.0.0.1:3000/invoices/calculate \
  -H 'Content-Type: application/json' \
  -d '{
    "items": [
      {
        "description": "Architecture & API Design",
        "quantity": 12,
        "unit": "hrs",
        "unit_price": 175.00
      },
      {
        "description": "PDF Rendering Upgrade",
        "quantity": 1,
        "unit_price": 650.00
      }
    ],
    "tax_rate": 8.25
  }'
```

**Example JSON response:**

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

The response provides a breakdown of the invoice calculations, making it easy to use the results in another application or use them to verify the final invoice before PDF generation.

## Crates used

* [Axum](https://github.com/tokio-rs/axum): Maps HTTP routes to handler functions and provides the API interface.
* [Tokio](https://tokio.rs/): Runs the asynchronous HTTP server and manages concurrent request processing.
* [Serde](https://serde.rs/): Serializes and deserializes JSON data between HTTP requests, responses, and Rust data structures.
* [printpdf](https://crates.io/crates/printpdf): Generates the PDF documents returned by the API.