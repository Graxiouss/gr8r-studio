# Gr8r Studio

A project management workspace implemented entirely in Rust.

The Leptos SPA is compiled to WebAssembly. Axum serves the WASM application and API endpoints.

## Development

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --open
```

For a production build:

```bash
trunk build --release
cargo run -p gr8r-studio-server --release
```

Set `PORT` to override the default server port (`8080`).

## Layout

- `app/` - Leptos WebAssembly SPA
- `server/` - Axum Rust server
- `static/` - Styles and public assets
- `dist/` - Trunk production output

## License

[MIT](LICENSE) © 2026 Gr8r Studio
