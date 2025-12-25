# rust-http-server

A high-performance, multi-threaded HTTP/1.1 server built entirely from scratch in Rust with zero external dependencies.

## Features

- **Multi-Threaded**: Implements a custom `ThreadPool` to handle multiple concurrent TCP connections.
- **Zero-Copy Parsing**: Utilizes Rust lifetimes and string slices to parse HTTP requests without unnecessary heap allocations.
- **Memory Safe**: Leverages Rust's ownership model to ensure thread safety without race conditions.
- **Modular Design**: Clean separation between networking, concurrency, and HTTP protocol logic.

## Project Structure

- `server.rs`: Handles TCP connection acceptance and routing.
- `thread_pool.rs`: Manages worker threads and job dispatching via channels.
- `http/`: Contains the request parser, response builder, and protocol definitions.

## Getting Started

1. **Clone the repo**
   ```bash
   git clone https://github.com/amitpalsbadhan/rust-http-server.git
   ```
