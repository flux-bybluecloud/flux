//! A demonstration of the Flux Programming Language

use flux.io.print
use flux.net.http
use flux.collections.List

// 1. Structs and Instantiation
struct User {
    id: Int
    username: String
    is_active: Bool = true
}

// 2. Traits and Implementation
trait Identifiable {
    fn get_id(self) -> Int
}

impl Identifiable for User {
    fn get_id(self) -> Int = self.id
}

// 3. Enums and Pattern Matching
enum UserRole {
    Admin(permissions: List<String>),
    Moderator,
    Member,
}

fn check_access(role: UserRole) -> Bool {
    return match role {
        UserRole.Admin(perms) if perms.contains("write") -> true
        UserRole.Admin(_) -> false
        UserRole.Moderator -> true
        UserRole.Member -> false
    }
}

// 4. Async/Await and Error Handling
async fn fetch_user(id: Int) -> Result<User, String> {
    // The `?` operator unwraps Ok or propagates Err
    let response = await http.get("https://api.example.com/users/{id}")?
    
    if response.status == 200 {
        return Ok(User {
            id: id,
            username: response.json().name,
        })
    } else {
        return Err("User not found")
    }
}

// 5. Main function
async fn main() {
    let result = await fetch_user(42)
    
    match result {
        Ok(user) -> print("Welcome back, {user.username}!")
        Err(e)   -> print("Failed to login: {e}")
    }
}
