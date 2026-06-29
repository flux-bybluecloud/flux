// The Flux Standard Library HTTP Module

// These functions map directly to the LLVM IR preamble functions injected by flux_codegen
fn flux_http_start_server(port: Int) -> Int {}
fn flux_http_accept(server_fd: Int) -> Int {}
fn flux_http_respond(client_fd: Int) -> Int {}

// High-level start server function
fn start_server(port: Int) -> Int {
    let server_fd = flux_http_start_server(port)
    print_int(1000) // Print "1000" to indicate server is listening

    while (1 == 1) {
        let client_fd = flux_http_accept(server_fd)
        
        // Check if connection is valid
        if (client_fd != 0) {
            // Respond with HTTP 200 OK "Hello from Flux!"
            flux_http_respond(client_fd)
        }
    }

    return 0
}
