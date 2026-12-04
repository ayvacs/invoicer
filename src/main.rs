mod endpoints;


use axum::{routing::{get, post}, Router};
use std::net::SocketAddr;


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>
{
    // use a router, which lets us define which method handles each endpoint.
    let app = Router::new()
        .route("/",
            get(endpoints::health::health_check))
        .route("/invoices",
            post(endpoints::invoices::create_invoice));

    
    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address).await?;

    println!("Listening at http://{address}");

    // serve to keep the app running
    axum::serve(listener, app).await?;
    Ok(())
}
