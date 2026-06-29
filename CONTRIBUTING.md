# Contributing to Flux

Thank you for your interest in contributing to the Flux programming language! This guide covers everything you need to get started.

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Prerequisites](#development-prerequisites)
- [Repository Layout](#repository-layout)
- [Building from Source](#building-from-source)
- [Development Workflow](#development-workflow)
- [Code Style](#code-style)
- [Testing](#testing)
- [Documentation](#documentation)
- [Issue Guidelines](#issue-guidelines)
- [Pull Request Process](#pull-request-process)
- [RFC Process](#rfc-process)
- [Release Process](#release-process)

---

## Code of Conduct

All contributors are expected to follow our Code of Conduct. Be respectful, constructive, and inclusive. We are building something for everyone.

---

## Getting Started

1. **Fork** the repository on GitHub
2. **Clone** your fork locally
3. **Create a branch** for your change
4. **Make your changes** with tests
5. **Submit a pull request**

---

## Development Prerequisites

### Required

| Tool | Version | Purpose |
|------|---------|---------|
| **Rust** | 1.82+ (stable) | Compiler implementation language |
| **LLVM** | 18.x | Backend code generation |
| **Cargo** | (bundled with Rust) | Rust build system |
| **Git** | 2.30+ | Version control |

### Optional

| Tool | Purpose |
|------|---------|
| **Node.js 20+** | VS Code extension development |
| **Python 3.12+** | Documentation generation, test scripts |
| **Docker** | Reproducible builds, CI environments |
| **Valgrind** | Memory debugging (Linux) |

### Installation

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install LLVM 18 (Ubuntu/Debian)
sudo apt install llvm-18 llvm-18-dev libpolly-18-dev clang-18

# Install LLVM 18 (macOS)
brew install llvm@18

# Install LLVM 18 (Windows)
# Download from https://releases.llvm.org/
```

---

## Repository Layout

```
flux/
├── compiler/           # The Flux compiler
│   ├── flux_lexer/     # Lexical analysis (tokenizer)
│   ├── flux_parser/    # Syntax analysis (parser)
│   ├── flux_ast/       # Abstract Syntax Tree definitions
│   ├── flux_sema/      # Semantic analysis
│   ├── flux_types/     # Type checker
│   ├── flux_mir/       # Mid-level intermediate representation
│   ├── flux_codegen/   # LLVM IR generation
│   └── flux_driver/    # Compiler driver (orchestration)
├── runtime/            # Runtime support library
├── stdlib/             # Flux standard library
├── cli/                # Command-line interface (`flux` command)
├── ide/                # IDE extensions
│   ├── vscode/         # Visual Studio Code extension
│   ├── jetbrains/      # JetBrains plugin
│   └── lsp/            # Language Server Protocol implementation
├── docs/               # Documentation
│   ├── spec/           # Language specification
│   ├── guides/         # User guides and tutorials
│   ├── architecture/   # Architecture design docs
│   ├── frameworks/     # Framework specifications
│   └── stdlib/         # Standard library API reference
├── website/            # Official website source
├── examples/           # Example Flux programs
├── tests/              # Integration and end-to-end tests
├── benchmarks/         # Performance benchmarks
└── packages/           # First-party packages
```

---

## Building from Source

```bash
# Clone the repository
git clone https://github.com/flux-bybluecloud/flux.git
cd flux

# Build the compiler (debug mode)
cargo build

# Build the compiler (release mode)
cargo build --release

# Run all tests
cargo test --workspace

# Run the compiler
cargo run -- build examples/hello.flux
```

### Environment Variables

| Variable | Description | Default |
|----------|------------|---------|
| `FLUX_LLVM_PATH` | Path to LLVM installation | System default |
| `FLUX_LOG` | Logging level (`trace`, `debug`, `info`, `warn`, `error`) | `warn` |
| `FLUX_THREADS` | Number of compilation threads | CPU count |

---

## Development Workflow

### Branch Naming

| Prefix | Purpose | Example |
|--------|---------|---------|
| `feature/` | New features | `feature/pattern-matching` |
| `fix/` | Bug fixes | `fix/lexer-unicode-crash` |
| `refactor/` | Code improvements | `refactor/parser-error-recovery` |
| `docs/` | Documentation | `docs/tutorial-update` |
| `test/` | Test additions | `test/type-checker-generics` |
| `perf/` | Performance improvements | `perf/incremental-compilation` |

### Commit Messages

Follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
```

**Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`

**Scopes:** `lexer`, `parser`, `ast`, `sema`, `types`, `codegen`, `cli`, `stdlib`, `lsp`, `docs`

**Examples:**
```
feat(lexer): add support for binary and octal integer literals
fix(parser): handle trailing commas in function parameters
docs(spec): update pattern matching section with guard clauses
perf(codegen): batch LLVM IR instruction emission
test(types): add generics inference edge cases
```

---

## Code Style

### Rust Code (Compiler Implementation)

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Run `cargo fmt` before every commit
- Run `cargo clippy` and fix all warnings
- Maximum line length: 100 characters
- Use `///` doc comments for all public items
- Prefer `thiserror` for error types
- Prefer `miette` for diagnostic rendering

### Documentation

- Use American English spelling
- Write in present tense ("The lexer produces tokens" not "The lexer will produce tokens")
- Include code examples for every public API
- Cross-reference related sections

### Naming Conventions (Rust)

| Item | Convention | Example |
|------|-----------|---------|
| Crate | `snake_case` | `flux_lexer` |
| Module | `snake_case` | `token_stream` |
| Type | `PascalCase` | `TokenKind` |
| Function | `snake_case` | `parse_expression` |
| Constant | `SCREAMING_SNAKE_CASE` | `MAX_IDENT_LENGTH` |
| Lifetime | `'lowercase` | `'src` |

---

## Testing

### Test Structure

```
tests/
├── lexer/              # Lexer tests
│   ├── keywords.flux   # Keyword tokenization
│   ├── literals.flux   # Literal parsing
│   └── errors.flux     # Error cases
├── parser/             # Parser tests
├── type_checker/       # Type checking tests
├── codegen/            # Code generation tests
├── integration/        # End-to-end compilation tests
└── ui/                 # UI tests (error message snapshots)
```

### Running Tests

```bash
# All tests
cargo test --workspace

# Specific crate
cargo test -p flux_lexer

# Specific test
cargo test -p flux_parser -- test_function_declaration

# With output
cargo test -- --nocapture

# Update UI test snapshots
FLUX_BLESS=1 cargo test
```

### Writing Tests

- Every new feature must have tests
- Every bug fix must have a regression test
- Use snapshot testing for error messages
- Aim for >90% code coverage on core compiler modules
- Include both positive tests (valid programs) and negative tests (expected errors)

---

## Documentation

### Doc Comments

All public APIs in the Rust codebase must have doc comments:

```rust
/// Parses a function declaration.
///
/// # Grammar
///
/// ```text
/// function_decl = "fn" IDENT "(" params? ")" ("->" type)? block
/// ```
///
/// # Examples
///
/// ```flux
/// fn add(a: Int, b: Int) -> Int {
///     return a + b
/// }
/// ```
///
/// # Errors
///
/// Returns `ParseError::ExpectedIdentifier` if the function name is missing.
pub fn parse_function_declaration(&mut self) -> Result<FunctionDecl, ParseError> {
    // ...
}
```

### Specification Changes

Any change to the language specification requires:

1. Update the relevant `docs/spec/` document
2. Update `docs/guides/` if it affects user-facing behavior
3. Update `examples/` with new syntax demonstrations
4. Update the migration guide if it's a breaking change

---

## Issue Guidelines

### Bug Reports

Please include:

1. **Flux version** (`flux --version`)
2. **Operating system and architecture**
3. **Minimal reproduction** (smallest possible Flux program that triggers the bug)
4. **Expected behavior**
5. **Actual behavior**
6. **Error output** (full compiler output with `--verbose`)

### Feature Requests

For significant language features, please use the RFC process (see below).

For smaller improvements:
1. Check existing issues and RFCs
2. Describe the problem you're trying to solve
3. Propose a solution
4. Consider alternatives

---

## Pull Request Process

1. **Ensure all tests pass** — `cargo test --workspace`
2. **Ensure code is formatted** — `cargo fmt --check`
3. **Ensure no clippy warnings** — `cargo clippy -- -D warnings`
4. **Update documentation** for any user-facing changes
5. **Add a changelog entry** if applicable
6. **Request review** from at least one maintainer
7. **Squash commits** into logical units before merge

### PR Size Guidelines

| Size | Lines Changed | Review Expectation |
|------|--------------|-------------------|
| XS | 1–10 | Quick review |
| S | 11–50 | Same-day review |
| M | 51–200 | 1–2 day review |
| L | 201–500 | May need splitting |
| XL | 500+ | Must be split |

---

## RFC Process

Significant changes to Flux require a Request for Comments (RFC):

1. **Create an RFC** — Copy `docs/rfcs/0000-template.md` and fill it in
2. **Submit a PR** with the RFC document
3. **Discussion period** — minimum 10 days for community feedback
4. **Final Comment Period (FCP)** — 7 days after consensus emerges
5. **Accept or reject** — maintainers make the final decision
6. **Implementation** — accepted RFCs can be implemented

### What Requires an RFC?

- New language syntax or semantics
- New standard library modules
- Changes to the memory model
- Changes to the type system
- Removal of existing features
- Changes to the compiler pipeline architecture

### What Does NOT Require an RFC?

- Bug fixes
- Performance improvements
- Documentation improvements
- Additional tests
- Minor API additions to existing stdlib modules
- Tooling improvements (formatter, linter, etc.)

---

## Release Process

### Versioning

Flux follows [Semantic Versioning](https://semver.org/):

- **Major** (X.0.0) — Breaking language changes
- **Minor** (0.X.0) — New features, backward compatible
- **Patch** (0.0.X) — Bug fixes, backward compatible

### Release Channels

| Channel | Frequency | Stability |
|---------|-----------|-----------|
| **Nightly** | Daily | Experimental features, may break |
| **Beta** | Every 6 weeks | Feature-complete, stabilization |
| **Stable** | Every 6 weeks | Production ready |
| **LTS** | Annual | Long-term support, security fixes only |

---

## Getting Help

- **Documentation** — [docs/](docs/)
- **Discussions** — GitHub Discussions
- **Chat** — Discord server (link TBD)
- **Issues** — GitHub Issues

Thank you for helping make Flux better! ⚡
