fn main() -> Int {
    // Start an HTTP server on port 8080
    // start_server blocks the thread and handles connections, 
    // responding with HTTP 200 OK "Hello from Flux!"
    start_server(8080)
    return 0
}
