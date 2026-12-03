# Conformance

| Version | Contract status | Fixture index |
| --- | --- | --- |
| `v1alpha1` | Functionally frozen | [Ten suites](v1alpha1/README.md) |

The shared [Rust generator](rebuild-rs/README.md) reproduces versioned fixtures.
`CONFORMANCE_ROOT` names the parent output directory and defaults to `/work`.
`CONFORMANCE_VERSION` defaults to `v1alpha1` only when unset. Empty and
unsupported values fail before writes. Output goes to
`<root>/v1alpha1/<suite>`; no mutable version alias is used.

Run `cargo xtask check` from the repository root for validation, and
`cargo xtask image` separately for local image generation and its offline
smoke test. The image command never publishes an image. Read the
[maintenance instructions](AGENTS.md) before changing fixtures or generators.
