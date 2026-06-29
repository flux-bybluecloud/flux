<p align="center">
  <img src="fluxlogo.png" alt="Flux Logo" width="200" />
  <h1 align="center">⚡ Flux</h1>
  <p align="center"><strong>A modern, general-purpose programming language for everything.</strong></p>
  <p align="center">
    Simple like Python · Fast like Rust · Expressive like Kotlin · Modern like TypeScript · Elegant like Swift · Productive like Go
  </p>
</p>

---

## What is Flux?

Flux is a statically typed, compiled programming language designed for the modern era. It combines the best ideas from Python, Rust, Go, Swift, Kotlin, TypeScript, and C# into a cohesive, elegant language with its own identity.

One language. Every platform. Every domain.

```flux
// Hello, World!
fn main() {
    print("Hello, World! ⚡")
}
```

```flux
// A taste of Flux
struct User {
    name: String
    email: String
    age: Int
}

impl User {
    fn greet(self) -> String {
        return "Hi, I'm {self.name} and I'm {self.age} years old."
    }

    fn is_adult(self) -> Bool {
        return self.age >= 18
    }
}

fn main() {
    let user = User {
        name: "Alice"
        email: "alice@example.com"
        age: 30
    }

    print(user.greet())

    match user.is_adult() {
        true  -> print("{user.name} is an adult.")
        false -> print("{user.name} is a minor.")
    }
}
```

---

## Why Flux?

| Goal | How Flux Achieves It |
|------|---------------------|
| **Simple** | Clean syntax, no semicolons, minimal punctuation, intuitive keywords |
| **Fast** | Compiles to native code via LLVM, zero-cost abstractions, no GC overhead |
| **Safe** | Ownership + ARC hybrid, null safety, thread safety, immutable by default |
| **Expressive** | Generics, traits, pattern matching, closures, async/await, algebraic types |
| **Modern** | Built-in package manager, formatter, linter, test framework, LSP |
| **Universal** | Desktop, mobile, web, server, AI, games, embedded, robotics, OS dev |

---

## Features

### Language
- 🔒 **Null safety** — no null pointer exceptions, ever
- 📦 **Immutable by default** — `let` is immutable, `mut` opts into mutability
- 🧩 **Generics** with trait bounds and type inference
- 🎯 **Pattern matching** with exhaustiveness checking
- ⚡ **Async/await** with structured concurrency
- 🏗️ **Classes, structs, enums, traits, interfaces** — the full toolkit
- 🔄 **Closures and lambdas** with capture semantics
- 📝 **String interpolation** — `"Hello {name}"`
- 🛡️ **Result and Option types** — errors as values
- 🔬 **Compile-time evaluation** — `comptime` blocks
- 🧬 **Macros** — procedural and declarative
- 🌐 **C/C++ FFI** — seamless interoperability

### Memory Model
- Ownership system with move semantics
- Borrowing with shared (`&`) and exclusive (`&mut`) references
- Automatic Reference Counting for heap objects
- No garbage collector pauses
- Deterministic destruction (RAII)
- `unsafe` blocks for low-level control

### Tooling
- `flux build` — compile your project
- `flux run` — build and execute
- `flux test` — run tests
- `flux format` — auto-format code
- `flux lint` — static analysis
- `flux docs` — generate documentation
- `flux add` — add dependencies
- `flux publish` — publish packages
- `flux bench` — run benchmarks

### Platforms
| Platform | Architecture | Status |
|----------|-------------|--------|
| Linux | x86_64, ARM64 | 🎯 Primary |
| macOS | x86_64, ARM64 | 🎯 Primary |
| Windows | x86_64 | 🎯 Primary |
| Android | ARM64, ARM32 | 🔜 Planned |
| iOS | ARM64 | 🔜 Planned |
| WebAssembly | wasm32 | 🔜 Planned |

---

## Quick Start

### Installation

```bash
# Linux / macOS
curl -fsSL https://flux-lang.org/install.sh | sh

# Windows (PowerShell)
irm https://flux-lang.org/install.ps1 | iex

# From source
git clone https://github.com/flux-bybluecloud/flux.git
cd flux
cargo build --release
```

### Create a Project

```bash
flux new my_project
cd my_project
flux run
```

### Project Structure

```
my_project/
├── Flux.toml          # Project manifest
├── src/
│   └── main.flux      # Entry point
└── tests/
    └── main_test.flux  # Tests
```

### Flux.toml

```toml
[package]
name = "my_project"
version = "0.1.0"
edition = "2026"

[dependencies]
flux_http = "1.0"
```

---

## Code Examples

### Variables and Types

```flux
let name = "Flux"              // Type inferred as String
let version: Float64 = 1.0     // Explicit type
mut counter = 0                 // Mutable variable
const MAX_SIZE = 1024           // Compile-time constant
```

### Functions

```flux
fn add(a: Int, b: Int) -> Int {
    return a + b
}

// Single-expression functions
fn double(x: Int) -> Int = x * 2

// Default parameters
fn greet(name: String, greeting: String = "Hello") -> String {
    return "{greeting}, {name}!"
}

// Named arguments
print(greet(name: "World", greeting: "Hi"))
```

### Enums and Pattern Matching

```flux
enum Shape {
    Circle(radius: Float64)
    Rectangle(width: Float64, height: Float64)
    Triangle(base: Float64, height: Float64)
}

fn area(shape: Shape) -> Float64 {
    match shape {
        Shape.Circle(r)    -> 3.14159 * r * r
        Shape.Rectangle(w, h) -> w * h
        Shape.Triangle(b, h)  -> 0.5 * b * h
    }
}
```

### Error Handling

```flux
fn read_file(path: String) -> Result<String, IoError> {
    let file = File.open(path)?
    let content = file.read_all()?
    return Ok(content)
}

fn main() {
    match read_file("config.toml") {
        Ok(content) -> print(content)
        Err(error)  -> print("Failed: {error}")
    }
}
```

### Async/Await

```flux
async fn fetch_data(url: String) -> Result<String, HttpError> {
    let response = await http.get(url)?
    return Ok(response.body)
}

async fn main() {
    let data = await fetch_data("https://api.example.com/data")
    print(data)
}
```

### Generics and Traits

```flux
trait Printable {
    fn to_string(self) -> String
}

struct Stack<T> {
    items: List<T>
}

impl<T> Stack<T> {
    fn push(mut self, item: T) {
        self.items.append(item)
    }

    fn pop(mut self) -> Option<T> {
        return self.items.pop()
    }

    fn is_empty(self) -> Bool {
        return self.items.length == 0
    }
}

impl<T: Printable> Stack<T> {
    fn print_all(self) {
        for item in self.items {
            print(item.to_string())
        }
    }
}
```

### Web Server

```flux
use flux.http.{Server, Request, Response}

fn main() {
    let server = Server.new("0.0.0.0:8080")

    server.get("/", fn(req: Request) -> Response {
        return Response.html("<h1>Welcome to Flux!</h1>")
    })

    server.get("/api/hello", fn(req: Request) -> Response {
        return Response.json({"message": "Hello, World!"})
    })

    print("Server running on http://localhost:8080")
    server.start()
}
```

---

## Roadmap

| Milestone | Description | Status |
|-----------|------------|--------|
| 1 | Language Specification & Documentation | 🔄 In Progress |
| 2 | Lexer | ⬜ Planned |
| 3 | Parser | ⬜ Planned |
| 4 | Abstract Syntax Tree | ⬜ Planned |
| 5 | Semantic Analysis | ⬜ Planned |
| 6 | Type Checker | ⬜ Planned |
| 7 | LLVM Backend | ⬜ Planned |
| 8 | Runtime | ⬜ Planned |
| 9 | CLI | ⬜ Planned |
| 10 | Package Manager | ⬜ Planned |
| 11 | Standard Library | ⬜ Planned |
| 12 | IDE Extensions | ⬜ Planned |
| 13 | Web Framework | ⬜ Planned |
| 14 | GUI Toolkit | ⬜ Planned |
| 15 | Game Engine | ⬜ Planned |
| 16 | AI Framework | ⬜ Planned |

---

## Documentation

| Document | Description |
|----------|------------|
| [Language Specification](docs/spec/) | Formal definition of Flux |
| [Getting Started](docs/guides/getting-started.md) | Installation and first steps |
| [Tutorial](docs/guides/tutorial.md) | Learn Flux step by step |
| [Style Guide](docs/guides/style-guide.md) | Coding conventions |
| [Standard Library](docs/stdlib/api-reference.md) | API reference |
| [Compiler Architecture](docs/architecture/compiler-architecture.md) | How the compiler works |
| [Contributing](CONTRIBUTING.md) | How to contribute |

---

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

---

## License

Flux is released under the [MIT License](LICENSE).

---

<p align="center">
  Built with ❤️ for the future of programming.
</p>
