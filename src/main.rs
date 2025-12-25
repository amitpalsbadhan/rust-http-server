use server::Server;
use website_handler::WebsiteHandler;
use std::env;

mod http;
mod server;
mod thread_pool;
mod website_handler;
mod handler; // make sure this module is accessible

fn main() {
    let default_path = format!("{}/public", env!("CARGO_MANIFEST_DIR"));
    let public_path = env::var("PUBLIC_PATH").unwrap_or(default_path);
    
    let server = Server::new("127.0.0.1:8080".to_string());
    let handler = WebsiteHandler::new(public_path);
    
    server.run(handler);
}
