# CrossPath

Initial runnable scaffold for the CrossPath customer journey analytics platform.

## Run

```bash
cargo run -p crosspath-backend
```

The server listens on `0.0.0.0:8080`.

## Test

```bash
cargo test -p crosspath-backend
```

## Workspace

- `backend`: Actix-Web API and HTML shell
- `shared`: domain models and validation helpers
- `frontend`: Yew/WebAssembly SPA scaffold for later work
