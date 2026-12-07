mod endpoints;


use axum::{
    extract::{DefaultBodyLimit, Request},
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

macro_rules! logln {
    ($($arg:tt)*) => {
        println!(
            "{} | {}",
            Local::now().format("%Y-%m-%d %H:%M:%S"),
            format!($($arg)*)
        )
    };
}


async fn log_requests(req: Request, next: Next) -> Response
{
    logln!("Received {} request to {}",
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
        .route("/invoices/calculate",
            post(endpoints::invoices::calculate_invoice))
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .layer(middleware::from_fn(log_requests)); // define the logging middleware method!

    let host = config.host;
    let port = config.port;
    let address = SocketAddr::from((host, port));
    let listener = tokio::net::TcpListener::bind(address).await?;

    // serve to keep the app running
    logln!("Invoicer web-server is running! :D");
    logln!("Listening at {address}");
    axum::serve(listener, app).await?;
    Ok(())
}
