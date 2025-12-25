use crate::handler::Handler;
use crate::http::{Request, Response, StatusCode, Method};
use std::fs;
use std::path::PathBuf; // <--- Added this for safe path handling

pub struct WebsiteHandler {
    public_path: String,
}

impl WebsiteHandler {
    pub fn new(public_path: String) -> Self {
        let path = fs::canonicalize(&public_path).unwrap_or_else(|_| {
            panic!("CRITICAL ERROR: Could not find 'public' directory at: {}. Please create it.", public_path);
        });
        
        Self { public_path: path.to_string_lossy().to_string() }
    }

    fn read_file(&self, file_path: &str) -> Option<String> {
        let mut path = PathBuf::from(&self.public_path);
        path.push(file_path);
        
        match fs::canonicalize(&path) {
            Ok(canon_path) => {
                let canon_str = canon_path.to_string_lossy().to_string();
                
                if canon_str.starts_with(&self.public_path) {
                    println!("--> Serving file: {}", canon_str);
                    fs::read_to_string(canon_path).ok()
                } else {
                    println!("--> Security Warning: Attempted traversal to {}", canon_str);
                    None
                }
            }
            Err(_) => {
                println!("--> Error: File not found: {:?}", path);
                None
            }
        }
    }
}

impl Handler for WebsiteHandler {
    fn handle_request(&self, request: &Request) -> Response {
        match request.method() {
            Method::GET => match request.path() {
                "/" => {
                    match self.read_file("index.html") {
                        Some(content) => Response::new(StatusCode::Ok, Some(content)),
                        None => Response::new(StatusCode::NotFound, Some("<h1>404: index.html not found</h1>".to_string())),
                    }
                },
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
