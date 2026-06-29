pub mod manifest;

use clap::{Parser as ClapParser, Subcommand};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use flux_parser::Parser;
use flux_sema::Resolver;
use flux_types::TypeChecker;
use flux_codegen::Codegen;
use flux_interpreter::Interpreter;
use manifest::FluxManifest;

#[derive(ClapParser)]
#[command(
    author,
    version,
    about = "The Flux Programming Language",
    long_about = "Flux — Simple like Python, fast like Rust.\n\nUsage:\n  flux file.flux          Run a Flux script instantly\n  flux init my_project    Create a new project\n  flux build              Compile to native binary"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Run a .flux file directly (like `python file.py`)
    #[arg(trailing_var_arg = true)]
    file: Vec<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Flux project
    Init {
        /// The name of the new project
        name: String,
    },
    /// Compile to native binary (requires clang)
    Build {
        /// Optional: The input file to compile
        file: Option<PathBuf>,

        /// Optional: The output file
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Run a Flux script (same as `flux file.flux`)
    Run {
        /// The input file to run
        file: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();

    // If a subcommand was given, use it
    if let Some(cmd) = &cli.command {
        match cmd {
            Commands::Init { name } => {
                init_project(name);
            }
            Commands::Build { file, output } => {
                let target_file = resolve_target_file(file.as_ref());
                compile_file(&target_file, output.as_deref());
            }
            Commands::Run { file } => {
                let target_file = if let Some(f) = file {
                    f.clone()
                } else {
                    env::current_dir().unwrap().join("src").join("main.flux")
                };
                interpret_file(&target_file);
            }
        }
        return;
    }

    // No subcommand — check if a .flux file was passed directly
    // This enables: `flux file.flux` (like `python file.py`)
    if !cli.file.is_empty() {
        let filename = &cli.file[0];
        if filename.ends_with(".flux") {
            let path = PathBuf::from(filename);
            interpret_file(&path);
            return;
        }
    }

    // Nothing provided — try to run src/main.flux in current directory
    let default = env::current_dir().unwrap().join("src").join("main.flux");
    if default.exists() {
        interpret_file(&default);
    } else {
        // Show help
        eprintln!("Flux — The easiest programming language.");
        eprintln!();
        eprintln!("Usage:");
        eprintln!("  flux file.flux          Run a script");
        eprintln!("  flux init my_project    Create a new project");
        eprintln!("  flux build              Compile to native binary");
        eprintln!();
        eprintln!("Examples:");
        eprintln!("  flux hello.flux");
        eprintln!("  flux run");
        process::exit(1);
    }
}

fn init_project(name: &str) {
    let project_dir = env::current_dir().unwrap().join(name);
    if project_dir.exists() {
        eprintln!("Error: Directory '{}' already exists.", name);
        process::exit(1);
    }

    fs::create_dir_all(&project_dir.join("src")).unwrap();

    let manifest_content = format!(
r#"[package]
name = "{}"
version = "0.1.0"
authors = ["Your Name <you@example.com>"]

[dependencies]
"#, name);

    fs::write(project_dir.join("Flux.toml"), manifest_content).unwrap();

    let main_flux_content =
r#"fn main() {
    print(42)
}
"#;
    fs::write(project_dir.join("src").join("main.flux"), main_flux_content).unwrap();

    println!("✨ Created new Flux project `{}`", name);
    println!();
    println!("  cd {}", name);
    println!("  flux src/main.flux");
}

fn resolve_target_file(file: Option<&PathBuf>) -> PathBuf {
    if let Some(f) = file {
        return f.clone();
    }

    let current_dir = env::current_dir().unwrap();
    let manifest_path = current_dir.join("Flux.toml");

    if !manifest_path.exists() {
        eprintln!("Error: No Flux.toml found. Pass a file: flux build file.flux");
        process::exit(1);
    }

    let manifest = match FluxManifest::parse_from_file(&manifest_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{}", e);
            process::exit(1);
        }
    };

    println!("Compiling {} v{}", manifest.package.name, manifest.package.version);

    let src_main = current_dir.join("src").join("main.flux");
    if !src_main.exists() {
        eprintln!("Error: expected src/main.flux");
        process::exit(1);
    }
    src_main
}

fn prepare_compilation(file: &Path) -> (Vec<flux_ast::item::Item>, Resolver) {
    if !file.exists() {
        eprintln!("Error: File '{}' does not exist.", file.display());
        process::exit(1);
    }

    let source = fs::read_to_string(file).unwrap_or_else(|err| {
        eprintln!("Error reading file: {}", err);
        process::exit(1);
    });

    let mut items = Vec::new();

    // Load standard library
    let std_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../flux_std/src/core.flux");
    if std_path.exists() {
        let std_source = fs::read_to_string(&std_path).unwrap();
        let mut std_parser = Parser::new(&std_source);
        let mut std_items = std_parser.parse_file();
        items.append(&mut std_items);
    }

    // Load HTTP module (only needed for server programs)
    let http_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../flux_std/src/http.flux");
    if http_path.exists() {
        let http_source = fs::read_to_string(&http_path).unwrap();
        let mut http_parser = Parser::new(&http_source);
        let mut http_items = http_parser.parse_file();
        items.append(&mut http_items);
    }

    let mut parser = Parser::new(&source);
    let mut user_items = parser.parse_file();
    items.append(&mut user_items);

    if !parser.errors.is_empty() {
        eprintln!("Syntax errors:");
        for err in parser.errors {
            eprintln!("  → {}", err.message);
        }
        process::exit(1);
    }

    let mut resolver = Resolver::new();
    resolver.resolve(&items);

    if !resolver.errors.is_empty() {
        eprintln!("Errors:");
        for err in resolver.errors {
            eprintln!("  → {:?}", err);
        }
        process::exit(1);
    }

    (items, resolver)
}

fn compile_file(file: &Path, output: Option<&Path>) {
    let (items, resolver) = prepare_compilation(file);

    let mut checker = TypeChecker::new(&resolver);
    checker.check(&items);

    if !checker.errors.is_empty() {
        eprintln!("Type errors:");
        for err in checker.errors {
            eprintln!("  → {:?}", err);
        }
        process::exit(1);
    }

    let mut codegen = Codegen::new(&resolver, &mut checker);
    let ir = codegen.generate(&items);

    let out_path = output.map(PathBuf::from).unwrap_or_else(|| file.with_extension("ll"));
    fs::write(&out_path, ir).unwrap_or_else(|err| {
        eprintln!("Error writing output: {}", err);
        process::exit(1);
    });

    println!("Compiled {} → {}", file.display(), out_path.display());

    let out_bin = out_path.with_extension("bin");
    println!("Linking with clang...");

    let status = process::Command::new("clang")
        .arg(&out_path)
        .arg("-Wno-override-module")
        .arg("-o")
        .arg(&out_bin)
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("✨ Built {}", out_bin.display());
        }
        _ => {
            eprintln!("Error: clang not found. Install with: sudo apt install clang");
            process::exit(1);
        }
    }
}

fn interpret_file(file: &Path) {
    let (items, resolver) = prepare_compilation(file);

    let mut checker = TypeChecker::new(&resolver);
    checker.check(&items);

    let mut interpreter = Interpreter::new(&resolver);
    let exit_code = interpreter.run(&items);
    if exit_code != 0 {
        process::exit(exit_code);
    }
}
