# rocket-factory service

This small binary runs the Rocket-based HTTP endpoints exposed by the `rocket-factory` library.

Usage

From repo root:

```
cd services/rocket-factory
cargo run
```

The service mounts the `/generator` endpoints from the library and uses environment-controlled logging via `RUST_LOG`.

