mod endpoints;


use axum::{
    extract::Request,
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use std::net::IpAddr;
use serde::Deserialize;
use std::fs;
use chrono::Local;


#[derive(Debug, Deserialize)]
struct Config
{
    host: IpAddr,
    port: u16
}


async fn log_requests(req: Request, next: Next) -> Response
{
    let time = Local::now();
    println!("{} | Received {} request to {}",
        time.format("%H:%M:%S"),
        req.method(),
        req.uri());
    
    // pass the request to the matching handler
    next.run(req).await
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>
{
    // read the contents of our Config.toml
    // to make sure it exists
    let config_path = "Config.toml";
    let contents = fs::read_to_string(config_path)
        .map_err(|e| format!("Failed to read '{}': {}", config_path, e))?;
    let config: Config = toml::from_str(&contents)
        .map_err(|e| format!("Failed to parse '{}': {}", config_path, e))?;

    // use a router, which lets us define which method handles each endpoint.
    let app = Router::new()
        .route("/",
            get(endpoints::health::health_check))
        .route("/invoices",
            post(endpoints::invoices::create_invoice))
        .layer(middleware::from_fn(log_requests)); // define the logging middleware method!

    let host = config.host;
    let port = config.port;
    let address = SocketAddr::from((host, port));
    let listener = tokio::net::TcpListener::bind(address).await?;

    // serve to keep the app running
    println!("Invoicer web-server is running! :D");
    println!("Listening at {address}");
    axum::serve(listener, app).await?;
    Ok(())
}
