/// A simple web server — demonstrates HTTP handling, routing, and JSON.

use flux.http.{Server, Request, Response, Status}
use flux.json

struct User {
    id: Int
    name: String
    email: String
}

// In-memory store
static mut USERS: List<User> = [
    User { id: 1, name: "Alice", email: "alice@example.com" }
    User { id: 2, name: "Bob", email: "bob@example.com" }
    User { id: 3, name: "Carol", email: "carol@example.com" }
]

static mut NEXT_ID: Int = 4

fn main() {
    let server = Server.new("0.0.0.0:8080")

    // Routes
    server.get("/", handle_home)
    server.get("/api/users", handle_list_users)
    server.get("/api/users/{id}", handle_get_user)
    server.post("/api/users", handle_create_user)
    server.delete("/api/users/{id}", handle_delete_user)
    server.get("/api/health", handle_health)

    print("🚀 Server running on http://localhost:8080")
    print("   GET  /api/users       — List all users")
    print("   GET  /api/users/{id}  — Get user by ID")
    print("   POST /api/users       — Create user")
    print("   DEL  /api/users/{id}  — Delete user")
    server.start()
}

fn handle_home(req: Request) -> Response {
    return Response.html("<h1>Welcome to Flux Web Server! ⚡</h1>")
}

fn handle_list_users(req: Request) -> Response {
    return Response.json(USERS)
}

fn handle_get_user(req: Request) -> Response {
    let id = req.param("id").parse_int().unwrap_or(0)

    match USERS.iter().find(fn(u) { u.id == id }) {
        Some(user) -> return Response.json(user)
        None -> return Response.status(Status.NotFound)
            .json({"error": "User not found"})
    }
}

fn handle_create_user(req: Request) -> Response {
    let body = req.json()

    match body {
        Ok(data) -> {
            let user = User {
                id: NEXT_ID
                name: data["name"].as_string().unwrap_or("Unknown")
                email: data["email"].as_string().unwrap_or("")
            }
            NEXT_ID += 1
            USERS.append(user)
            return Response.status(Status.Created).json(user)
        }
        Err(_) -> {
            return Response.status(Status.BadRequest)
                .json({"error": "Invalid JSON body"})
        }
    }
}

fn handle_delete_user(req: Request) -> Response {
    let id = req.param("id").parse_int().unwrap_or(0)

    let index = USERS.iter().position(fn(u) { u.id == id })

    match index {
        Some(i) -> {
            let removed = USERS.remove(i)
            return Response.json({"message": "Deleted user: {removed.name}"})
        }
        None -> {
            return Response.status(Status.NotFound)
                .json({"error": "User not found"})
        }
    }
}

fn handle_health(req: Request) -> Response {
    return Response.json({
        "status": "ok"
        "version": "1.0.0"
        "users_count": USERS.length
    })
}
