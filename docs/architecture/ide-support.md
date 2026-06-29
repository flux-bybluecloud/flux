# Flux IDE Support

---

## 1. Overview

Flux provides first-class IDE support through the Language Server Protocol (LSP) and Debug Adapter Protocol (DAP). Official extensions are provided for VS Code and JetBrains IDEs.

---

## 2. Language Server (`flux-lsp`)

### 2.1 Architecture

```
IDE (VS Code / JetBrains / Neovim / etc.)
    │
    │  LSP Protocol (JSON-RPC over stdio/TCP)
    ▼
flux-lsp (Language Server)
    │
    ├── Lexer + Parser (incremental)
    ├── Semantic Analysis (incremental)
    ├── Type Checker (incremental)
    └── Query Engine (cached)
```

### 2.2 Supported LSP Features

| Feature | Method | Description |
|---------|--------|-------------|
| **Diagnostics** | `textDocument/publishDiagnostics` | Real-time error/warning reporting |
| **Completion** | `textDocument/completion` | Context-aware autocomplete |
| **Hover** | `textDocument/hover` | Type info and docs on hover |
| **Go to Definition** | `textDocument/definition` | Jump to symbol definition |
| **Find References** | `textDocument/references` | Find all usages of a symbol |
| **Rename** | `textDocument/rename` | Rename a symbol across files |
| **Code Actions** | `textDocument/codeAction` | Quick fixes and refactorings |
| **Formatting** | `textDocument/formatting` | Format document |
| **Signature Help** | `textDocument/signatureHelp` | Function parameter hints |
| **Document Symbols** | `textDocument/documentSymbol` | Outline view |
| **Workspace Symbols** | `workspace/symbol` | Search symbols across project |
| **Semantic Tokens** | `textDocument/semanticTokens` | Rich syntax highlighting |
| **Inlay Hints** | `textDocument/inlayHint` | Inline type annotations |
| **Folding Ranges** | `textDocument/foldingRange` | Code folding |
| **Call Hierarchy** | `callHierarchy/incomingCalls` | Incoming/outgoing calls |
| **Type Hierarchy** | `typeHierarchy/subtypes` | Type inheritance hierarchy |

### 2.3 Completion Capabilities

The completion engine provides:

- **Keyword completion**: Context-appropriate keywords
- **Type completion**: Available types from imports and current scope
- **Method completion**: Methods available on the current type
- **Field completion**: Fields of structs/classes
- **Import completion**: Available modules and packages
- **Snippet completion**: Common code patterns
- **Postfix completion**: `.if`, `.match`, `.let` on expressions

```
user.    →  .name, .email, .age, .greet(), .is_adult()
items.fi →  .filter(), .find(), .first()
Result.  →  .Ok(), .Err(), .is_ok(), .is_err()
```

### 2.4 Code Actions

| Action | Trigger |
|--------|---------|
| **Import missing symbol** | Unresolved identifier |
| **Implement trait methods** | Incomplete `impl` block |
| **Generate match arms** | Incomplete `match` expression |
| **Convert to if-let** | `match` with two arms |
| **Add type annotation** | Variable without explicit type |
| **Extract function** | Selected code block |
| **Extract variable** | Selected expression |
| **Inline variable** | Variable used only once |
| **Add missing fields** | Struct literal with missing fields |
| **Remove unused import** | Unused `use` declaration |
| **Fix borrow issues** | Suggest `&`, `clone()`, etc. |

### 2.5 Inlay Hints

```flux
let x/* : Int */ = 42
let name/* : String */ = get_user_name()
let items/* : List<User> */ = fetch_users()

// Function parameter names
greet(/* name: */ "Alice", /* greeting: */ "Hi")
```

---

## 3. Debug Adapter (`flux-dap`)

### 3.1 Supported DAP Features

| Feature | Description |
|---------|-------------|
| **Breakpoints** | Line, conditional, function, and exception breakpoints |
| **Step execution** | Step over, step into, step out |
| **Variable inspection** | View local, global, and closure variables |
| **Watch expressions** | Evaluate expressions during debugging |
| **Call stack** | Full call stack with source locations |
| **Threads** | Multi-threaded debugging |
| **Evaluate** | REPL-style expression evaluation |
| **Hot reload** | (Future) — reload code without restarting |

### 3.2 Debug Configuration

```json
// .vscode/launch.json
{
    "version": "0.2.0",
    "configurations": [
        {
            "type": "flux",
            "request": "launch",
            "name": "Debug",
            "program": "${workspaceFolder}/src/main.flux",
            "args": [],
            "cwd": "${workspaceFolder}",
            "env": {}
        },
        {
            "type": "flux",
            "request": "launch",
            "name": "Debug Tests",
            "program": "${workspaceFolder}",
            "args": ["test"],
            "cwd": "${workspaceFolder}"
        }
    ]
}
```

---

## 4. VS Code Extension

### 4.1 Extension ID

`flux-lang.flux`

### 4.2 Features

- Syntax highlighting (TextMate grammar + semantic tokens)
- Full LSP integration
- Integrated debugger (DAP)
- Test explorer integration
- Task provider (`flux build`, `flux test`, `flux run`)
- Problem matcher for compiler output
- Snippets for common patterns
- Status bar (compiler version, target, errors/warnings count)

### 4.3 TextMate Grammar Scopes

| Scope | Elements |
|-------|----------|
| `keyword.control.flux` | `if`, `else`, `match`, `for`, `while`, `loop`, `return` |
| `keyword.declaration.flux` | `fn`, `let`, `mut`, `const`, `struct`, `class`, `enum`, `trait` |
| `keyword.operator.flux` | `and`, `or`, `not`, `is`, `as`, `in` |
| `entity.name.function.flux` | Function names |
| `entity.name.type.flux` | Type names |
| `variable.other.flux` | Variable names |
| `constant.numeric.flux` | Numeric literals |
| `string.quoted.double.flux` | String literals |
| `comment.line.flux` | `//` comments |
| `comment.block.flux` | `/* */` comments |
| `comment.documentation.flux` | `///` doc comments |

### 4.4 Snippets

| Prefix | Expansion |
|--------|-----------|
| `fn` | Function declaration |
| `struct` | Struct declaration |
| `impl` | Implementation block |
| `match` | Match expression |
| `if let` | If-let unwrapping |
| `for` | For loop |
| `test` | Test function |
| `enum` | Enum declaration |
| `trait` | Trait declaration |

---

## 5. JetBrains Plugin

### 5.1 Plugin ID

`com.flux-lang.flux`

### 5.2 Features

- PSI-based parser for syntax analysis
- Full LSP integration as backend
- Run configurations (build, run, test)
- Integrated debugger
- Code structure view
- Refactoring support
- Inspections and quick-fixes
- Flux REPL tool window
- New Flux project wizard

### 5.3 Supported IDEs

- IntelliJ IDEA (Community and Ultimate)
- CLion
- WebStorm
- All JetBrains IDEs (via plugin)

---

## 6. Syntax Highlighting

### 6.1 Token Types

| Token Type | Color (Dark Theme) | Elements |
|------------|-------------------|----------|
| Keyword | `#C678DD` (purple) | `fn`, `let`, `struct`, `if`, etc. |
| Type | `#E5C07B` (yellow) | `Int`, `String`, `Option`, etc. |
| Function | `#61AFEF` (blue) | Function names |
| Variable | `#ABB2BF` (white) | Variable names |
| Parameter | `#E06C75` (red) | Function parameters |
| String | `#98C379` (green) | String literals |
| Number | `#D19A66` (orange) | Numeric literals |
| Comment | `#5C6370` (gray) | All comments |
| Operator | `#56B6C2` (cyan) | Operators |
| Attribute | `#C678DD` (purple) | `#[...]` attributes |
| Lifetime | `#E06C75` (red italic) | `'a`, `'static` |
| Macro | `#61AFEF` (blue bold) | Macro invocations |
| Enum variant | `#E5C07B` (yellow) | Enum variants |
| Trait | `#E5C07B` (yellow italic) | Trait names |

---

## 7. Configuration Files

### 7.1 LSP Settings

```json
// .vscode/settings.json
{
    "flux.server.path": "flux-lsp",
    "flux.inlayHints.typeHints": true,
    "flux.inlayHints.parameterHints": true,
    "flux.inlayHints.chainingHints": false,
    "flux.checkOnSave": true,
    "flux.formatOnSave": true,
    "flux.lintOnSave": true,
    "flux.target": "x86_64-unknown-linux-gnu",
    "flux.features": ["json", "yaml"],
    "flux.diagnostics.disabled": [],
    "flux.completion.postfix": true,
    "flux.completion.snippets": true
}
```
