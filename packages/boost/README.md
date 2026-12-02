# Laravel Boost for Rust

Laravel Boost gives coding agents read-only access to the real runtime context of a local Laravel for Rust application. It is developer tooling, not an AI endpoint for application users.

## Installation

Add the package and register its service provider in the application:

```toml
[dependencies]
laravel-rust-boost = "0.1"
```

```rust
use laravel::Application;
use laravel_boost::BoostServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(BoostServiceProvider);
    })
    .run()
```

Boost enables SQLite support by default. Applications that use another database can avoid compiling SQLite:

```toml
laravel-rust-boost = { version = "0.1", default-features = false, features = ["database-postgres"] }
```

Available database features are `database-sqlite`, `database-postgres`, and `database-mysql`.

Run the installer from the application root:

```shell
cargo run -- boost:install
```

The installer:

- adds a managed Laravel Boost block to `AGENTS.md` without replacing user instructions;
- installs `.agents/skills/laravel-rust-development/SKILL.md`;
- merges a `laravel-boost` stdio server into strict JSON OpenCode configuration without replacing other settings or servers.

The installer deliberately refuses to rewrite JSONC because doing so would discard comments. Register the server manually in that case:

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "laravel-boost": {
        "type": "local",
        "command": ["cargo", "run", "--quiet", "--", "boost:start"],
        "protocol": "legacy"
      }
    }
  }
}
```

Run `cargo run -- boost:update` after upgrading Boost to refresh only its managed resources.

## Tools

`boost:start` serves these tools over MCP stdio:

- `application_info`
- `list_routes`
- `list_commands`
- `database_connections`
- `database_schema`
- `read_log_entries`
- `last_error`
- `get_absolute_url`

The diagnostic API is independent of MCP and is also available through `laravel_boost::Diagnostics`.

Boost does not accept arbitrary SQL, return database rows, expose the environment, or reveal configuration secrets. Log reads are bounded to 1 MiB across the newest seven daily files. Schema output is bounded to 200 matching tables.

## Environment boundary

Every Boost entry point fails closed unless `APP_ENV` is exactly `local` or `testing`. Missing `APP_ENV` defaults to production in Laravel for Rust, so Boost remains unavailable until a development environment is selected explicitly.

The current stdio adapter uses the official `rmcp` SDK. It intentionally owns no MCP registry, routing, authentication, or protocol abstraction and can be replaced by Laravel Rust's native MCP integration when that API is available.
