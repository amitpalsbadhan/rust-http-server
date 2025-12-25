# rust-http-server

A high-performance, multi-threaded HTTP/1.1 server built entirely from scratch in Rust with zero external dependencies.

## Features

- **Multi-Threaded**: Implements a custom `ThreadPool` using `std::thread`, `Arc`, and `Mutex` to handle concurrent TCP connections.
- **Zero-Copy Parsing**: Utilizes Rust lifetimes (`'buf`) and string slices to parse HTTP requests without unnecessary heap allocations.
- **Secure Static File Serving**: Serves files from a public directory with path canonicalization to prevent directory traversal attacks.
- **Modular Architecture**: Decouples TCP networking from application logic using a custom `Handler` trait system.

## Project Structure

- `src/server.rs`: Manages TCP connections and dispatches tasks to the thread pool.
- `src/thread_pool.rs`: Custom concurrency engine managing worker threads.
- `src/http/`: Zero-dependency HTTP/1.1 protocol implementation (Request/Response parsing).
- `src/handler.rs`: Trait definition for abstracting request handling logic.
- `src/website_handler.rs`: Concrete implementation for serving static files and dynamic routes.

## Getting Started

1. **Clone the repo**

   ```bash
   git clone https://github.com/amitpalsbadhan/rust-http-server.git
   cd rust-http-server
   ```

2. **Setup Static Files**
   The server serves files from a `public` directory in the project root.

   ```bash
   mkdir public
   echo "<h1>Hello from Rust!</h1>" > public/index.html
   ```

3. **Run the Server**

   ```bash
   cargo run --release
   ```

4. **Verify**
   - Visit `http://127.0.0.1:8080` to see your HTML file.
   - Visit `http://127.0.0.1:8080/hello?name=User` to test the query string parser.
