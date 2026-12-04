# invoicer

* Install rust w/ [rustup](https://formulae.brew.sh/formula/rustup):
    ```bash
    brew install rustup
    rustup install stable
    ```
* Start the server:
    ```sh
    cargo run
    ```

By default, the server listens on `http://127.0.0.1:3000` (but this can be changed in `Config.toml`).

Stop the server with `Ctrl+C`.

## Try the endpoints

Check that the server is running:

```sh
curl http://127.0.0.1:3000/
```

Create a basic PDF from invoice text. The response is a PDF attachment named
`invoice.pdf`:

```sh
curl -X POST http://127.0.0.1:3000/invoices \
  -H 'Content-Type: application/json' \
  -d '{"text":"Invoice for Acme Ltd.\nConsulting: $500"}' \
  --output invoice.pdf
```

This starter prints the submitted text with a simple `INVOICE` heading. It
wraps long lines and continues onto additional pages. Characters outside the
built-in font's supported set are shown as `?`.

## Crates used

- **Axum** maps HTTP routes to handler functions.
- **Tokio** runs the asynchronous server.
- **Serde** converts JSON request and response data to Rust structs and back.
- **printpdf** creates the PDF response.
