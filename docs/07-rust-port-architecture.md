# 07 — Rust Port Architecture and Roadmap

| Field | Value |
|---|---|
| Document | 07-rust-port-architecture |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | All Rust code in this repository |

## 1. Purpose

This document defines the Rust workspace, the dependency decisions, the runtime design, the milestone roadmap, and the risk register.

## 2. Workspace layout

```
jitsi-rust/
  crates/
    protocol/      # Wire models: XMPP extensions, Jingle, Colibri2, colibri JSON (doc 04)
    xmpp/          # XMPP server: c2s, MUC, components, auth (doc 03 section 5)
    focus/         # Conference focus (jicofo equivalent) (doc 03 section 4)
    bridge/        # SFU: transport, pipelines, allocation, control (doc 02)
    recorder/      # Recording service (jibri equivalent)           [later]
    sip/           # SIP gateway (jigasi equivalent)                [later]
    shared/        # Config, telemetry, tracing, health, stats plumbing
  apps/            # Thin binaries that assemble crates: bridge-server, focus-server, xmpp-server
  tests/           # Conformance fixtures and interop harnesses
  tools/           # Analysis and codegen scripts
  docs/            # This document set
  analysis/        # Per-file analysis records, manifests, fixtures
  reference/       # Upstream clones (gitignored)
```

Rules:

1. [R-ar-001] Every crate must build with `cargo build` and pass `cargo test` and `cargo clippy` with no warnings at the milestone gate.
2. [R-ar-002] Crates depend on `protocol` and `shared` only through public types. No crate reaches into another crate's internals.
3. [R-ar-003] The `bridge` hot path must stay free of allocation in steady state where profiling shows it matters. Buffers pass as pooled handles.

## 3. Dependency decisions

### 3.1 Media core: str0m vs webrtc-rs

| Criterion | str0m | webrtc-rs |
|---|---|---|
| Architecture | sans-IO. The app drives the clock and the network. Testable without sockets. | W3C-shaped API with its own event loop assumptions |
| Production use | Lookback runs it in production for their SFU | Sponsored by Recall.ai and Stream; pre-1.0 with breaking changes possible |
| ICE | Yes (no TURN client) | Yes (ICE, STUN, TURN) |
| DTLS-SRTP | Yes, exposes keying decisions | Yes (rustls-based DTLS) |
| SCTP data channels | Yes | Yes |
| RTCP feedback | NACK, transport-cc, PLI/FIR in scope | Partial; interceptor crate is thinner |
| Simulcast | Layer selection support | Some support |
| Control level | Packet/frame level; ideal for projection and rewriting | PeerConnection level; projection needs custom interception |
| Fit for an SFU core | High. We control the loop, matching the upstream transceiver model. | Medium. We fight the API shape for custom forwarding. |

Decision: start with **str0m** as the media core. Rationale: the bridge needs packet-level control (projection, rewriting, allocation) which is the str0m design center. [R-ar-010] Keep the `bridge::transport` module as the only place that touches str0m types. If str0m blocks a parity item, evaluate webrtc-rs for that subsystem behind the same trait.

TURN: keep coturn as the external TURN server in all milestones. str0m has no TURN client, but the server side of the bridge does not need TURN; only P2P clients do. Revisit at M8.

### 3.2 Other core dependencies

| Concern | Choice | Reason |
|---|---|---|
| Async runtime | `tokio` | Ecosystem default; matches per-endpoint task model |
| HTTP/WS server | `axum` + `tokio-tungstenite` | Colibri WS, REST, stats, metrics |
| XML | `quick-xml` first; `xmpp-rs` (parsers) where useful | xmpp-rs server-side MUC support is weak; keep our own stanza model in `protocol` |
| TLS | `rustls` (via str0m for DTLS; `tokio-rustls` for XMPP/WS) | One crypto stack |
| JWT | `jsonwebtoken` | Focus claim parsing; XMPP auth verification |
| Config | `config` crate (HOCON/TOML) | Upstream uses HOCON; we accept TOML for our own config |
| Telemetry | `tracing` + `metrics` + Prometheus exporter | Match upstream observability |
| Crypto primitives | `ring` (via str0m), `openssl` only if a parity gap appears | Prefer pure Rust |

### 3.3 Where we port logic instead of using crates

| Subsystem | Source | Note |
|---|---|---|
| AdaptiveSourceProjection + rewriters | `jvb/.../cc/AdaptiveSourceProjection.java`, `nlj/rtp/ResumableStreamRewriter.kt` | Pure logic; port faithfully with golden tests |
| BandwidthAllocator | `jvb/.../cc/allocation/` | Pure logic; port with fixture tests |
| GoogCC estimators | `nlj/rtp/bandwidthestimation2/` | Port the trendline/AIMD core; str0m has transport-cc parsing |
| Codec context parsers (VP8/VP9/AV1-DD) | `nlj/codec/` | Hand port; highest fidelity risk |
| KeyframeRequester budgets | `nlj/rtcp/KeyframeRequester.kt` | Straight port |

## 4. Runtime design

1. One tokio task per endpoint transport: reads from the ICE socket, writes outbound.
2. One bounded `mpsc` channel per endpoint for ordered packet processing (doc 02, R-mx-006).
3. CPU-heavy pipeline stages (decrypt, parse, projection) run on the endpoint task. Move to a worker pool only if benchmarks show head-of-line blocking.
4. Conference-level state (routing, speech activity, allocation) lives in one actor task per conference. Endpoints exchange messages with it. This mirrors the upstream `Conference` ownership model without locks.
5. Timers (BWE updates, keyframe budgets, stats) come from str0m's timer API plus tokio timers. No busy loops.
6. Config loads at start. Dynamic config (drain mode, allocation strategy) accepts updates through the REST control surface.

## 5. Roadmap

| Milestone | Content | Exit criteria |
|---|---|---|
| M0 | This document set; analysis system scaffold; clones | Docs approved; manifests generated; fixtures seeded |
| M1 | Workspace skeleton; `protocol` crate: XML model, Jingle, Colibri2, colibri JSON | Round-trips golden fixtures (doc 06, 6.1) |
| M2 | `bridge::transport`: ICE + DTLS-SRTP + str0m wiring; single-port UDP demux | Two stock-browser peers negotiate through the bridge; media echo works |
| M3 | SFU forwarding: pipelines, projection, allocation, LastN, BWE, colibri WS | 6-participant stock-client conference with simulcast; switching verified |
| M4 | `focus` crate end-to-end against Prosody | Stock web + RN SDK clients run full conferences on jitsi-rust bridge + focus |
| M5 | `xmpp` crate core: c2s (WS/BOSH), SASL + JWT, MUC with hooks, disco/caps, XEP-0215 | Stock clients complete a conference with zero Prosody processes |
| M6 | Meet features on Rust XMPP: lobby, breakouts, AV moderation, polls, stats, metadata, chat enhancements, reservations | Conformance matrix rows 9-16, 21 pass |
| M7 | `recorder` and `sip` services | Recording and SIP dial-out work with stock control flow |
| M8 | Visitors, multi-bridge relays, load balancing, E2EE record | Conformance matrix rows 19, 20, 23 pass |
| M9 | Nitro RN modules (client), hardening, benchmarks | Benchmark target: 150+ active video participants per bridge on reference hardware; memory and CPU at or below upstream |

M0 to M4 form the minimum viable server. M5 to M6 deliver the full-parity XMPP replacement. M7 to M9 complete parity.

## 6. Testing strategy

1. Unit tests per crate with fixtures from `analysis/fixtures/`.
2. Golden conformance tests (doc 06, section 6.1) gate M1.
3. Interop harness (headless browser + RN SDK app) gates M3, M4, M5.
4. Chaos tests: packet loss, reorder, duplicate sequence numbers (R-mx-001), ICE restarts, endpoint churn.
5. Benchmarks at M9 with a load generator (modified `jitsi-hammer` semantics or a custom bot client).

## 7. Risk register

| # | Risk | Impact | Mitigation |
|---|---|---|---|
| 1 | SVC projection fidelity (VP9/AV1 DD) breaks layer switching | High: visible glitches | Port with golden tests from upstream unit vectors; M3 gate includes switching soak tests |
| 2 | GoogCC port quality degrades throughput | High | Start with transport-cc + simple AIMD; refine with upstream test vectors |
| 3 | str0m hits a wall on a parity item | Medium | Isolate behind `bridge::transport`; swap subsystem to webrtc-rs |
| 4 | XMPP server scope explodes (25 plugins × behaviors) | High | Hook-based MUC design; port plugins against fixtures; Prosody stays the oracle until each module passes |
| 5 | Single-port UDP demux performance in Rust | Medium | Benchmark early in M2 with recvmmsg and tokio; fall back to per-port mode if needed |
| 6 | Race between focus and bridge state (colibri2) | Medium | Port upstream queue semantics (`ColibriQueue`); property tests |
| 7 | RN Nitro maintenance burden | Low (client) | JS fallbacks (R-cl-002); keep protocol logic in TS |
| 8 | Scope: full parity is large | High | Milestone gates; every milestone leaves a working demo |

## Sources

- Upstream source paths as cited in documents 02 and 03.
- str0m: https://github.com/algesten/str0m ; webrtc-rs: https://github.com/webrtc-rs/webrtc
- LiveKit (Go/Pion precedent): https://github.com/livekit/livekit
