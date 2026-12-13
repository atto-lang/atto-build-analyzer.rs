# atto-build-analyzer CLI

The root virtual workspace selects this crate by default. Existing binary name, implementation, tests and lockfile are preserved. Run `cargo test --locked --workspace` and `cargo test --locked --manifest-path cli/Cargo.toml`.

The [CLI layout](https://github.com/atto-lang/atto-cli-spec.md/blob/main/spec/repository-layout-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/main/spec/dispatch-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/main/spec/conformance-v1.md) contracts apply. [CLI conformance](https://github.com/atto-lang/atto-cli-conformance) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance) evidence is separate. Migration to the canonical flags-2-env parser and launcher-mediated operation qualification remain outstanding. No release or backend parity is implied.
