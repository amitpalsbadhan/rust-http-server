use crate::http::{Request, Response, StatusCode, ParseError};

pub trait Handler {
    fn handle_request(&self, request: &Request) -> Response;

    fn handle_bad_request(&self, e: &ParseError) -> Response {
        println!("parse error: {}", e);
        Response::new(StatusCode::BadRequest, None)
    }
}
