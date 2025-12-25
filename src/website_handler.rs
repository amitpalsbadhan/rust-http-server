use crate::handler::Handler;
use crate::http::{Request, Response, StatusCode, Method};
use std::fs;

pub struct WebsiteHandler {
    public_path: String,
}

impl WebsiteHandler {
    pub fn new(public_path: String) -> Self {
        Self { public_path }
    }

    fn read_file(&self, file_path: &str) -> Option<String> {
        let path = format!("{}/{}", self.public_path, file_path);
        
        match fs::canonicalize(path) {
            Ok(path) => {
                if path.starts_with(&self.public_path) {
                    fs::read_to_string(path).ok()
                } else {
                    println!("directory traversal attack attempted: {:?}", path);
                    None
                }
            }
            Err(_) => None,
        }
    }
}

impl Handler for WebsiteHandler {
    // CHANGED &mut self TO &self
    fn handle_request(&self, request: &Request) -> Response {
        match request.method() {
            Method::GET => match request.path() {
                "/" => Response::new(StatusCode::Ok, self.read_file("index.html")),
                "/hello" => {
                    let message = match request.query_string() {
                        Some(q) => format!("<h1>hello from rust! query: {}</h1>", q),
                        None => "<h1>hello from rust</h1>".to_string(),
                    };
                    Response::new(StatusCode::Ok, Some(message))
                }
                path => match self.read_file(path) {
                    Some(content) => Response::new(StatusCode::Ok, Some(content)),
                    None => Response::new(StatusCode::NotFound, Some("<h1>404 Not Found</h1>".to_string())),
                },
            },
            _ => Response::new(StatusCode::NotFound, Some("<h1>404 Not Found</h1>".to_string())),
        }
    }
}