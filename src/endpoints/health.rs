/**
 * INVOICES.rs
 * Defines the `/` endpoint.
 * 
 * Methods:
 *     - GET: Perform a health check.
 */


pub async fn health_check() -> &'static str
{
    "Invoice server is running\n"
}
