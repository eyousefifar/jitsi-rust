# 12 — Rust Workspace and Module Architecture

| Field | Value |
|---|---|
| Document | 20-platform/12-rust-workspace |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | All Rust code |

## 1. Purpose

This document defines the workspace layout, crate boundaries, dependencies, coding rules, and build/test gates. Agents must follow it so modules compose without rework.

## 2. Workspace layout

```
jitsi-rust/
  Cargo.toml
  rust-toolchain.toml
  clippy.toml
  rustfmt.toml
  deny.toml
  .cargo/config.toml
  crates/
    shared/          # config, errors, ids, time, telemetry
    proto/           # XMPP/Jingle/Colibri2 + live API types
    net/             # sockets, batching, io_uring, QUIC adapters
    codec/           # AV1/HEVC/H.264/Opus/AAC wrappers and probes
    xmpp/            # XMPP server, MUC, components
    focus/           # conference focus
    bridge/          # Jitsi SFU
    recorder/        # meeting recorder
    live-control/    # broadcast lifecycle, tokens
    live-ingest/     # WHIP/MoQ/SRT/RTMP ingest
    live-transcode/  # JIT ladder
    live-relay/      # MoQ relay cluster wrapper/fork
    live-hls/        # LL-HLS export/import
    live-archive/    # archive/VOD
    live-studio/     # studio room + compositor
    chat/            # chat, reactions, presence
    auth/            # JWT, mTLS, grants
    storage/         # Postgres, Redis, object store
  apps/
    jitsi-rust/      # unified binary with subcommands
    live-origin/     # optional dedicated binary
    live-edge/       # optional dedicated binary
    recorder/        # optional dedicated binary
  tests/
    conformance/
    load/
    chaos/
    e2e/
  xtask/             # codegen, fixtures, releases
  tools/             # existing analysis tools
  docs/
  analysis/
  reference/
```

## 3. Crate rules

1. One crate, one responsibility.
2. No cyclic dependencies. Use events or a lower-level crate.
3. Public APIs are small and documented.
4. Hot-path types are concrete; traits are for boundaries, not per-packet dispatch.
5. No crate reaches into another crate's `pub(crate)` internals.
6. `shared` and `proto` are dependency-free of media crates.
7. `net` is the only crate that touches socket syscalls.
8. `codec` is the only crate that touches FFmpeg/SVT/GPU APIs.
9. `bridge` and `live-*` do not depend on each other except through `proto`/`net`.
10. `apps` only assemble and configure.

## 4. Dependency map

```
proto ── shared
net ── shared
codec ── shared
xmpp ── proto, shared
focus ── proto, xmpp-client, shared
bridge ── proto, net, codec, shared
recorder ── bridge-tap, codec, storage, shared
live-control ── auth, storage, shared
live-ingest ── net, codec, auth, shared
live-transcode ── codec, net, shared
live-relay ── net, auth, shared
live-hls ── live-relay, net, shared
live-archive ── live-relay, storage, shared
live-studio ── bridge/live-ingest, codec, shared
chat ── auth, storage, shared
auth ── shared
storage ── shared
```

## 5. Dependency choices

| Concern | Choice | Notes |
|---|---|---|
| Async control | `tokio` | Control plane only. |
| Media runtime | `compio` / `moq-uring` / `epoll` | Thread-per-core; choose per module. |
| WebRTC | `str0m` | Sans-IO; behind `bridge::transport`. |
| SFU alternative | `mediasoup` Rust crate | ISC; C++ worker; proven SVC/BWE; spike only. |
| SRTP | `libsrtp` via FFI | All six Jitsi profiles; `window_size=0` disables replay. |
| TURN | `coturn` first; `turn-server` later | `turn-rs` is MIT and fast; fewer features than coturn. |
| QUIC | `quinn` / `kuic` / `moq-net` | Use the MoQ stack for live. |
| MoQ | `moq-dev/moq` crates | Relay, transcode, archive, HLS, WebRTC. |
| MoQ edge runtime | `moq-uring` / `compio` | Thread-per-core io_uring. |
| Live gateway | `moq-srt`, `moq-rtmp`, `moq-webrtc`; Xiu `xsrt`/`xwebrtc`/`hls` | Pick by maturity; see doc 19. |
| AV1 encode | NVENC AV1 / SVT-AV1 | `moq-video` does H.264/H.265 only. |
| AV1 decode | `dav1d` / `rav1d` / NVDEC | `rav1e` only for offline. |
| HLS/LL-HLS | `moq-hls` (HLS); Xiu `hls` (LL-HLS) | `moq-hls` lacks partial segments. |
| XML | `quick-xml` | Reuse buffers; no DOM. |
| JSON | `sonic-rs` / `serde` | `serde` for schema; `sonic-rs` for hot decode. |
| HTTP | `axum` / `hyper` | Control plane. |
| TLS | `rustls` | One crypto stack. |
| Crypto | `aws-lc-rs` / `ring` | Benchmark. |
| JWT | `jsonwebtoken` / `aws-lc-rs` | Verify and mint. |
| Buffer | `bytes` | Shared immutable buffers. |
| Sync | `crossbeam` / `rtrb` / `arc-swap` | SPSC and snapshots. |
| Allocator | `mimalloc` / `jemalloc` | Benchmark. |
| Metrics | `metrics` + Prometheus | Per-core counters. |
| Tracing | `tracing` + OpenTelemetry | Sampled. |
| Testing | `nextest`, `proptest`, `cargo-fuzz`, `loom`, `divan` | See doc 14. |
| FFI | `cxx` / `bindgen` / `uniffi` | Isolated. |
| Storage | `sqlx`, `redis`, `object_store` | Async. |

Rules:

- Pin versions in `Cargo.toml`.
- Run `cargo deny` in CI.
- Keep the dependency graph small.
- Fork or vendor a dependency only with an ADR.
- Do not use the crates.io `jingle` or `colibri` crates for Jitsi. They are unrelated projects. The Jitsi models live in `proto`.

## 6. Async vs sans-IO

- **Control plane**: async (`tokio`), because it is I/O-bound and not per-packet.
- **Media plane**: sans-IO cores driven by a thread-per-core loop.
- **Live edge**: `moq-uring`/`compio` thread-per-core; no `tokio` on the packet path.
- **Bridge**: `str0m` sans-IO + a custom loop; no `tokio` per packet.
- **Transcode**: async orchestration; GPU work on dedicated threads.
- **Archive**: async uploads; bounded queues.

Do not mix async runtimes on the same thread. Pick one per module.

## 7. Error handling

- Libraries use `thiserror` with typed errors.
- Binaries use `anyhow` at the top.
- No `unwrap` on network input.
- No `panic` on malformed packets.
- Use `Result` for fallible operations; use explicit `Option` for absence.
- Log errors with context; never log per packet.

## 8. Unsafe and FFI

- `#![deny(unsafe_op_in_unsafe_fn)]`.
- Every `unsafe` block has a `// SAFETY:` comment.
- Isolate FFI in `codec/ffi` and `live-relay/ffi`.
- Do not pass Rust ownership across FFI without a clear contract.
- Use `bytemuck`/`zerocopy` for safe casts where possible.
- Run `miri` on pure-Rust modules; run ASan/UBSan on FFI tests.
- Keep FFI call counts low; batch frames.

## 9. Performance rules

1. No allocation per packet/frame in steady state.
2. No lock on the media path.
3. No `String` on the packet path.
4. No `serde` on the packet path.
5. No unbounded queue.
6. No blocking call on the media thread.
7. Batch syscalls.
8. Pin threads and memory.
9. Measure before optimizing.
10. Keep a benchmark for every hot path.

## 10. Feature flags

```toml
[features]
default = ["meets", "live-origin", "live-edge"]
meets = []
live-origin = ["live-ingest", "live-transcode", "live-archive"]
live-edge = ["live-relay", "live-hls"]
recorder = []
gpu = ["codec/gpu"]
io-uring = ["net/io-uring"]
nvidia = ["codec/nvidia"]
vaapi = ["codec/vaapi"]
videotoolbox = ["codec/videotoolbox"]
mediafoundation = ["codec/mediafoundation"]
```

Feature flags must not change wire behavior. They select implementations.

## 11. Build

- Rust stable, edition 2024, MSRV pinned in `rust-toolchain.toml`.
- `cargo-nextest` for tests.
- `sccache` + `mold`/`lld` for build speed.
- `cargo-hakari` to unify workspace features if build times hurt.
- Cross-compile for Linux x86_64/aarch64; later macOS/Windows for tools.
- Static or musl builds for edge where possible; glibc for GPU/FFmpeg.

## 12. CI gates

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
cargo test --doc
cargo deny check
cargo audit
cargo doc --no-deps
```

Plus:

- Fixture conformance tests.
- Benchmark smoke (no regression > 5%).
- Fuzz smoke (10 minutes per PR? nightly).
- License check.

## 13. Coding standards

- `rustfmt` default; no custom style wars.
- `clippy` pedantic? Start with default + selected lints.
- Names: `snake_case` functions, `CamelCase` types, `SCREAMING_SNAKE_CASE` consts.
- Modules by feature, not by type.
- Keep files under ~800 lines; split hot modules.
- Document public items with `///`.
- Use `#[must_use]` on builders and results.
- Prefer `&[u8]`/`Bytes` over `Vec<u8>` in APIs.
- Use newtypes for IDs (`BroadcastId`, `EndpointId`).

## 14. Module acceptance template

Every module document must define:

1. Responsibility and non-goals.
2. Public interfaces.
3. Data model.
4. Performance budget.
5. Failure behavior.
6. Tests and fixtures.
7. Acceptance gates.
8. Open decisions.

## 15. Open decisions

1. `compio` vs `moq-uring` vs raw `io_uring` for the live edge.
2. `mimalloc` vs `jemalloc`.
3. `aws-lc-rs` vs `ring`.
4. `sonic-rs` vs `serde_json` for control JSON.
5. Mono-repo binary vs separate role binaries.
