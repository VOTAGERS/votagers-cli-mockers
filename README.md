# votagers-CLI (EXPERIMENTAL)

This is Votagers-cli experimentals is an interactive CLI tool built in Rust that helps developers quickly generate project templates, mock services, and perform automation system tasks. based our votagers-team style architecture pattern

## 🚀 Features

- **Interactive Menu**: Easy-to-use terminal interface using `dialoguer`.
- **gRPC Mock Generator (Go)**: Generate single-file Go gRPC mock stubs.
- **go gRPC Mock Project**: Generate a complete project mocks gRPC service.
- **Rust gRPC Mock Project**: Bootstrap a complete Rust gRPC service with full Unary CRUD (Create, Get, Update, Delete, List) capabilities using `tonic`.
- **Laravel Rust Project**: Generate a Laravel for Rust application by wrapping the Laravel CLI `laravel new <name> --rust` (non-interactive), default project name `votagers-engineering-tools`.
- **Laravel Go Project**: Generate a Laravel for Go application by wrapping the Laravel CLI `laravel new <name> --go` (non-interactive), default project name `votagers-engineering-tools`.
- **Spring Boot gRPC Mock Project**: Generate a unary CRUD gRPC service with an in-memory store.
- **Spring Boot REST Mock Project**: Generate REST CRUD endpoints with an in-memory store and Actuator health endpoint.

## 📋 Prerequisites

- **Rust**: Ensure you have the Rust toolchain installed. [Install Rust](https://www.rust-lang.org/tools/install).
- **Protobuf Compiler**: Required by the Go and Rust gRPC templates.
  - Linux: `sudo apt install -y protobuf-compiler`
  - macOS: `brew install protobuf`
  - Windows: `winget install protobuf` (or `choco install protoc`)
- **Spring Boot templates**: JDK 17+ and either Maven or Gradle. The CLI checks Java/Javac and the selected build tool before creating a project.

### Platforms

Laravel Rust / Laravel Go templates are not Linux-only; this tool builds on Linux, macOS, and Windows.

- **Laravel CLI**: auto-installed if missing — `curl -fsSL https://laravel.com/install.sh | sh` on macOS/Linux, `powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"` on Windows; installed to `~/.laravel/bin` (`%USERPROFILE%\.laravel\bin` on Windows); `laravel` must start with `Laravel CLI`.
- **Laravel Rust**: needs Rust >= 1.99, Node.js, Git. On Windows, install Rust via rustup with the MSVC toolchain (Visual Studio Build Tools). **Laravel Go**: needs Go >= 1.27, Node.js, Git.
- **`LARAVEL_BIN`**: point to your `laravel`/`laravel.exe` binary.
- **`LARAVEL_NO_AUTO_INSTALL=1`**: disable automatic CLI installation.
- **Private / air-gapped servers**: auto-install and `laravel new` need outbound access (laravel.com, npm registry, crates.io / Go module proxies) unless caches/mirrors are primed. Pre-install the CLI and set `LARAVEL_BIN` + `LARAVEL_NO_AUTO_INSTALL=1`. Building this tool itself needs Rust; `cargo build --release` (or `cargo install --path .`); for offline builds, vendor dependencies / `cargo build --offline` (`Cargo.lock` is checked in).

## 🛠️ Installation

Clone the repository and build the project:

```bash
git clone https://github.com/VOTAGERS/dev-mockers.git
cd dev-mockers
cargo build --release
```

To install the binary globally:

```bash
cargo install --path .
```

## 📖 Usage

Run the tool using cargo:

```bash
cargo run
```

Or run the installed binary:

```bash
votagers
```

### Navigating the Menu

Use the **Up/Down arrow keys** to select a template and press **Enter** to execute.

### Available Tools


1.  **go gRPC Mock Project**
    - Prompts for Project Name, Service Name, and Target Directory.
    - Initializes a full go mod project at the specified path.

2.  **Rust gRPC Mock Project**
    - Prompts for Project Name, Service Name, and Target Directory.
    - Initializes a full Cargo project at the specified path.
    - Includes `Cargo.toml` with dependencies, `build.rs` for proto compilation, and a full CRUD mock implementation in `src/main.rs`.

3.  **Laravel Rust Project**
    - Prompts for Project Name (default `votagers-engineering-tools`) and Target Directory.
    - Generates a Laravel for Rust application by wrapping `laravel new <name> --rust` (non-interactive).
    - Installs the Laravel CLI automatically if it is missing (`curl -fsSL https://laravel.com/install.sh | sh`).

4.  **Laravel Go Project**
    - Prompts for Project Name (default `votagers-engineering-tools`) and Target Directory.
    - Generates a Laravel for Go application by wrapping `laravel new <name> --go` (non-interactive).
    - Needs Go >= 1.27, Node.js, Git; Laravel CLI auto-installs if missing.

5. **Spring Boot gRPC Mock Project**
    - Prompts for project name, group/package, service name, build tool, and target directory, then asks for confirmation.
    - Generates Unary CRUD methods (`Create`, `Get`, `Update`, `Delete`, `List`) with an in-memory store.
    - Checks JDK 17+ and the selected build tool before generating. Maven needs 3.9.6+ for the protobuf plugin; Gradle needs 8.14+ or 9.
    - The build plugin downloads `protoc`; a system protobuf compiler is not required. The first build needs network access to resolve dependencies.

6. **Spring Boot REST Mock Project**
    - Prompts for project name, group/package, resource name, build tool, and target directory, then asks for confirmation.
    - Generates CRUD endpoints under `/api/<resources>` with a thread-safe in-memory store and `/actuator/health`.
    - Checks JDK 17+ and the selected build tool before generating. Maven 3.6.3+ or Gradle 8.14+ / 9 is required.

Spring Boot templates use Spring Boot 4.1.2 and Java 17. See [docs/springboot-planning.md](docs/springboot-planning.md) for design and references.

## 🛠️ Development

To add a new template:
1. Create a new file in `src/templates/<your_tool>.rs`.
2. Add `pub mod <your_tool>;` to `src/templates/mod.rs`.
3. Register the tool in the `selections` array and `match` block in `src/main.rs`.

## 📄 License
For the longterm development this is designed always grow with time by time by everyone developer community or individuals geek in this whole world, please support this platform in official place https://votagers.or.id

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---
Built with ❤️ by **imurra and votagers core-teams**
