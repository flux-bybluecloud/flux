/// Error handling — demonstrates Result, Option, ?, try/catch, and custom errors.

use flux.io.{File, IoError}
use flux.json

fn main() {
    demo_result_basics()
    demo_option_basics()
    demo_error_propagation()
    demo_try_catch()
    demo_custom_errors()
}


fn demo_result_basics() {
    print("=== Result Basics ===")

    // A function that can fail
    let r1 = divide(10, 3)
    let r2 = divide(10, 0)

    print("  10 / 3 = {r1}")
    print("  10 / 0 = {r2}")

    // Pattern matching
    match divide(42, 7) {
        Ok(value)  -> print("  42 / 7 = {value}")
        Err(error) -> print("  Error: {error}")
    }

    // Unwrap with default
    let safe = divide(10, 0).unwrap_or(0)
    print("  10 / 0 (with default) = {safe}")

    // Map
    let doubled = divide(10, 2).map(fn(v) { v * 2 })
    print("  (10 / 2) * 2 = {doubled}")
}

fn divide(a: Int, b: Int) -> Result<Int, String> {
    if b == 0 {
        return Err("Division by zero")
    }
    return Ok(a / b)
}


fn demo_option_basics() {
    print("\n=== Option Basics ===")

    let names = ["Alice", "Bob", "Carol"]

    let found = find_name(names, "Bob")
    let not_found = find_name(names, "Dave")

    print("  Find 'Bob': {found}")
    print("  Find 'Dave': {not_found}")

    // If-let
    if let Some(index) = find_name(names, "Carol") {
        print("  Carol found at index {index}")
    }

    // None coalescing
    let index = find_name(names, "Dave") ?? -1
    print("  Dave index (with default): {index}")

    // Optional chaining
    let user = get_user(1)
    let city = user?.address?.city ?? "Unknown"
    print("  User city: {city}")
}

fn find_name(names: List<String>, target: String) -> Option<Int> {
    for (i, name) in names.enumerate() {
        if name == target {
            return Some(i)
        }
    }
    return None
}

struct Address {
    city: String
    country: String
}

struct UserProfile {
    name: String
    address: Option<Address>
}

fn get_user(id: Int) -> Option<UserProfile> {
    if id == 1 {
        return Some(UserProfile {
            name: "Alice"
            address: Some(Address { city: "London", country: "UK" })
        })
    }
    return None
}


fn demo_error_propagation() {
    print("\n=== Error Propagation (?) ===")

    match process_data("valid_data") {
        Ok(result)  -> print("  Success: {result}")
        Err(error)  -> print("  Error: {error}")
    }

    match process_data("") {
        Ok(result)  -> print("  Success: {result}")
        Err(error)  -> print("  Error: {error}")
    }
}

fn process_data(input: String) -> Result<String, String> {
    let validated = validate(input)?
    let transformed = transform(validated)?
    let formatted = format_output(transformed)?
    return Ok(formatted)
}

fn validate(input: String) -> Result<String, String> {
    if input.is_empty() {
        return Err("Input cannot be empty")
    }
    return Ok(input)
}

fn transform(data: String) -> Result<String, String> {
    return Ok(data.to_upper())
}

fn format_output(data: String) -> Result<String, String> {
    return Ok("[{data}]")
}


fn demo_try_catch() {
    print("\n=== Try/Catch ===")

    try {
        let result = risky_operation(true)?
        print("  Got result: {result}")
    } catch error {
        print("  Caught error: {error}")
    }

    let safe_result = try {
        risky_operation(false)?
    } catch {
        "fallback value"
    }
    print("  Safe result: {safe_result}")
}

fn risky_operation(should_fail: Bool) -> Result<String, String> {
    if should_fail {
        return Err("Something went wrong!")
    }
    return Ok("Success!")
}


fn demo_custom_errors() {
    print("\n=== Custom Errors ===")

    enum AppError {
        NotFound(resource: String),
        Unauthorized(reason: String),
        Validation(field: String, message: String),
        Internal(message: String),
    }

    impl Display for AppError {
        fn to_string(self) -> String {
            match self {
                NotFound(r)         -> "Not found: {r}"
                Unauthorized(r)     -> "Unauthorized: {r}"
                Validation(f, m)    -> "Validation error on '{f}': {m}"
                Internal(m)         -> "Internal error: {m}"
            }
        }
    }

    let errors: List<AppError> = [
        AppError.NotFound(resource: "User #42"),
        AppError.Unauthorized(reason: "Token expired"),
        AppError.Validation(field: "email", message: "Invalid format"),
        AppError.Internal(message: "Database connection lost"),
    ]

    for error in errors {
        print("  {error}")
    }
}
