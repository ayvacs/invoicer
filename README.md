# invoicer

* install rust w/ [rustup](https://formulae.brew.sh/formula/rustup):
    ```bash
    brew install rustup
    ```
* start the server:
    ```sh
    cargo run
    ```

The server listens on `http://127.0.0.1:3000`. Stop it with `Ctrl+C`.

## Try the endpoints

Check that the server is running:

```sh
curl http://127.0.0.1:3000/
```

## Crates used

- **Axum** maps HTTP routes to handler functions.
- **Tokio** runs the asynchronous server.
- **Serde** converts JSON request and response data to Rust structs and back.
