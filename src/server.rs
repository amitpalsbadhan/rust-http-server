use crate::http::Request;
use crate::thread_pool::ThreadPool;
use crate::handler::Handler;
use std::convert::TryFrom;
use std::io::Read;
use std::net::TcpListener;
use std::sync::Arc;

pub struct Server {
    addr: String,
}

impl Server {
    pub fn new(addr: String) -> Self {
        Self { addr }
    }

    pub fn run(self, handler: impl Handler + Send + Sync + 'static) {
        println!("listening on {}", self.addr);
        
        let listener = TcpListener::bind(&self.addr).unwrap();
        let pool = ThreadPool::new(4);
        
        let handler = Arc::new(handler);

        for stream in listener.incoming() {
            match stream {
                Ok(mut stream) => {
                    let handler_clone = Arc::clone(&handler);
                    
                    pool.execute(move || {
                        let mut buffer = [0; 1024];
                        match stream.read(&mut buffer) {
                            Ok(0) => {
                                return;
                            }
                            Ok(bytes_read) => {
                                println!("received request: {}", String::from_utf8_lossy(&buffer[..bytes_read]));
                                
                                let response = match Request::try_from(&buffer[..bytes_read]) {
                                    Ok(request) => handler_clone.handle_request(&request),
                                    Err(e) => handler_clone.handle_bad_request(&e),
                                };
                                
                                if let Err(e) = response.send(&mut stream) {
                                    println!("failed to send response: {}", e);
                                }
                            }
                            Err(e) => println!("failed to read: {}", e),
                        }
                    });
                }
                Err(e) => println!("connection failed: {}", e),
            }
        }
    }
}
