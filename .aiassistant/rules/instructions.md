---
apply: always
---

For the project `Cargo.toml`

- Use the latest rust edition
- For dependencies:
  - use the long version (one section for each dependency)
  - use `{major}.{minor}` for the version number, don't pin to a more specific version
  - always use `default_features = false` and specify the feature set explicitly
  - use only the features that are actually needed for the project
  - if using TLS, prefer `rustls` with the `ring` backend.


Formatting

- Run `cargo fmt` after each change to format the code correctly.
- Use `use` imports rather than `crate::`, `{dependency}::` or things like `{std::...}` unless there's a serious ambiguity. And even then, prefer renaming the import first if it makes sense.
- For modules, create a directory and `mod.rs`, unless the content is only a few lines.

Code organization

Don't put too much code in main, but separate the code as modules and submodules for logical separation of concern.
Don't use `pub` visibility everywhere, but think carefully about what should be available to other modules. `mod.rs` should usually only have pub re-exports of submodules or very short pub fns, traits or structs.

Global state should be accessible from a static `LazyLock`, including the tokio runtime for async (which implies not using the `#[tokio::main]` macro.

Pay attention to not use blocking code in async context. Use the static runtime accessor if necessary to call `spawn_blocking` if necessary.
Try not to use `Mutex`, and prefer `Arc` of a thread-safe structure like an `scc` (https://crates.io/crates/scc) collection or `pinboard` (https://crates.io/crates/pinboard).

Don't use cloning unless it's really needed or the alternative leads to significantly more complicated code.