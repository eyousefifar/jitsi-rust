# 13 — Port Review and Execution Plan

| Field | Value |
|---|---|
| Document | 13-port-review-and-execution-plan |
| Status | Review |
| Date | 2026-12-09 |
| Applies to | The whole port; the `bridge`, `focus`, `xmpp`, `protocol` crates; the RN client workstream |

## 1. Purpose

This document reviews the project state after the analysis phase. It names what is strong, what is risky, and what to do next. It is a working document. It does not replace documents 00 to 12.

## 2. Current state (evidence)

| Area | State | Evidence |
|---|---|---|
| Documents | 00-12 approved | `docs/README.md` |
| Analysis corpus | 1,668 worklist items, 1,667 records, 100% done | `analysis/STATE.md`, `analysis/worklist.json` |
| Fixtures | 653 files, ~66 MB, 226/266 families extracted | `analysis/FIXTURE-REPORT.md` |
| Upstream defects | 40 verified defects with port stances | `docs/12-upstream-defect-ledger.md` |
| Open questions | 389 open, 294 resolved inline, 368 `unverified` lines | `analysis/OPEN-QUESTIONS.md` |
| Rust code | One crate, `jitsi-protocol`, 1,200 source lines, Colibri2 create/expire slice | `crates/protocol/` |
| Tests | 4 tests pass | `cargo test` |
| Quality gates | `cargo clippy` fails with 2 errors; `cargo fmt --check` fails in 3 files; no CI | `crates/protocol/src/colibri2.rs:857,869` |
| Roadmap status | README, `docs/README.md`, and `docs/07` disagree | `README.md:7`, `docs/README.md:53-55`, `docs/07` §5 |

The analysis phase is complete. The implementation phase has not started in earnest. The current Rust code is a well-tested protocol slice, not a working server.

## 3. Verdict

The research base is unusually strong. The main risk has moved from "we do not understand Jitsi" to "we analyze forever and never prove the media plane." The next work must be a vertical slice through ICE, DTLS, SRTP, forwarding, focus signaling, and a stock client. It must not be more protocol modelling in isolation.

Second, the `str0m` decision is not yet validated. `str0m` is a good ICE/DTLS/SRTP endpoint library. It is not an SFU core. Its packet path makes choices that conflict with the parity and performance requirements. Validate this in a two-week spike before building the bridge on it.

Third, the RN plan is directionally right but under-estimates integration cost. `@jitsi/react-native-sdk` bundles `lib-jitsi-meet`; Nitro modules cannot replace its internals without a fork or a patch layer. Profile first. Build only the modules with a measured win.

## 4. Findings

### F1 — Analysis is complete; implementation is at 1,200 lines (high)

The corpus is about 6.8 MB of records for 1,668 upstream files. The Rust source is 1,200 lines for one protocol element. That ratio is not a problem by itself, but it creates a false sense of completion. The corpus is now a specification, not a deliverable. Freeze it except for corrections that code proves wrong. Convert records into executable tests as each slice lands.

### F2 — The media-core assumptions need a spike (high)

`docs/07` chooses `str0m` and keeps it behind `bridge::transport`. The choice is reasonable, but the source shows concrete gaps:

| Gap | Evidence | Impact |
|---|---|---|
| Duplicate RTP sequence numbers are dropped before SRTP decrypt; there is no replay-check-off switch | `reference/str0m/src/session.rs:652-662` | Conflicts with `[R-mx-001]` (docs/02 §3.2 item 4). Validate whether RTX and duplicate ingress still work. Do not assume a config flag exists. |
| Only three SRTP profiles: `Aes128CmSha1_80`, `AeadAes128Gcm`, `AeadAes256Gcm` | `reference/str0m/src/crypto/srtp.rs:10-22` | Missing `SRTP_AES128_CM_HMAC_SHA1_32` and the two NULL profiles in docs/02 §3.2.3. Full parity needs a plan. |
| One `Arc<[u8]>` allocation per received packet | `reference/str0m/src/streams/mod.rs:44-58`; `reference/str0m/src/session.rs` decrypt comment | Conflicts with `[R-ar-003]` and docs/10 S1 (zero allocation in steady state). |
| Media is exposed through an endpoint API (`DirectApi`, `StreamTx::write_rtp`), not an SFU forwarding API | `reference/str0m/src/streams/send.rs:437` | Projection, SSRC/sequence rewriting, and per-receiver encryption must be built around it. Validate the per-packet cost. |

Decision: run a two-week transport spike. The spike must answer one question: can `str0m` carry the forwarding fast path at the target packet rate, or do we use `str0m` only for ICE/DTLS and write the SRTP/forwarding path ourselves? Keep the trait boundary either way.

### F3 — Per-packet `tokio::mpsc` is the wrong default for the media path (high)

`docs/07` §4 and the `RtpReceiverImpl` record prescribe "one bounded `tokio::mpsc` per endpoint for ordered packet processing." That is one channel send, one wakeup, and one receive per packet. At 100k packets per second it is measurable. It also adds latency and scheduler jitter.

Use worker-owned endpoints instead: N media workers, each owns a set of endpoints, reads a batch from the shared UDP socket, processes inline, and writes to per-receiver SPSC rings. Use `tokio` for control and signalling, not for per-packet media. Keep ordering by pinning each endpoint to one worker. Keep cross-worker hops for control events only.

### F4 — The protocol crate strategy does not scale (high)

One IQ took 1,200 lines. `protocol-index.json` names 771 elements. Hand-writing each element is months of work and guarantees drift. The current parser is also strict: "unknown attributes and unknown child elements are errors" (`crates/protocol/src/colibri2.rs:23-24`). That contradicts `[R-pr-003]` (unknown children must not break parsing).

Use a two-level model:

1. A generic extension tree: element name, namespace, ordered attributes, ordered children, text. It parses and re-serializes anything, preserves unknown data, and satisfies `[R-pr-003]`.
2. Typed accessors and typed builders for the hot and correctness-critical elements: Colibri2, Jingle, mute, conference, jibri, visitors.
3. A hand-curated `wire-schema.yaml` for the typed subset, built from the records, with code generation for structs, parsers, writers, and fixture tests. Do not generate from prose.

This keeps byte-exact output for known elements and forward compatibility for unknown ones. It also lets `focus`, `bridge`, and `xmpp` share one model.

### F5 — Quality gates are red and there is no CI (medium)

`cargo test` passes. `cargo clippy` fails at `crates/protocol/src/colibri2.rs:857` and `:869` (`never_loop`). `cargo fmt --check` fails in three files. `.gitignore` does not ignore `target/`. There is no CI workflow.

Fix these before the next code slice. Add a CI job with `fmt`, `clippy -D warnings`, `test`, and `doc`. Make it the milestone gate. The gate is cheap and catches drift early.

### F6 — Traceability and fixture tooling disagree (medium)

`analysis/indexes/fixture-coverage.md` reports 41/229 families. `analysis/FIXTURE-REPORT.md` reports 226/266 extracted. The two tools use different family sets and different matching rules. Make `FIXTURE-REPORT.json` the single source and have `build_indexes.py` consume it.

The worklist has 1,668 items, but there are 1,667 records. `lib-jitsi-meet:.eslintrc.js` was dropped without a record. Mark it `skipped` with a reason or add a record. `R-pr-004` is `[none]` in `by-requirement.md` even though the `VisitorsIq` record proves it. Add the citation.

### F7 — Some open questions are blocked on missing clones (medium)

Many open items cite missing Smack, `jitsi-utils`, and `jicoco` sources. The answers affect error mapping, `MediaType` parsing, and IQ dispatch. Clone these shallowly under `reference/` and close the questions, or write a named deviation and move on. Do not let them block the media slice.

### F8 — RN Nitro integration is harder than the document implies (high)

`docs/05` chooses "stock client stack + Nitro Modules." The stock `@jitsi/react-native-sdk` mounts the full app and bundles `lib-jitsi-meet`. There is no supported injection point for a replacement XMPP stack or colibri decoder. A Nitro module can be called from JS, but `lib-jitsi-meet` must be patched to call it.

Plan for one of these:

1. A maintained fork of `lib-jitsi-meet` with an optional native adapter. This is the cleanest path and can be upstreamed as an optional feature.
2. A patch layer (`patch-package` or a Yarn resolution) that swaps the WebSocket/XML/JSON paths. This is faster but fragile.
3. A global JSI shim that `lib-jitsi-meet` detects. This is the least invasive and the least clean.

Do not start with `xmpp-core` (SASL + SMACKS + XML in native). It is the largest module and the least proven win. Start with `colibri-channel` (JSON decode + typed events) and `stats` (native ring buffers). Measure a 50-100 participant room before and after. Add `xmpp-core` only if the profile proves the JS parser is the bottleneck.

### F9 — The Prosody replacement is the widest scope; do not let it gate the demo (high)

`crates/xmpp` is 84 records and about 22k lines of Lua behavior. That is larger than the bridge in feature surface, and it is not needed to prove the media plane. Keep Prosody as the production/control oracle through M4. Build `focus` and `bridge` against it. Grow `xmpp` in parallel behind a conformance suite. The current roadmap already puts `xmpp` at M5; enforce that boundary.

### F10 — Benchmark targets are under-specified (medium)

"150+ active video participants per bridge" is not a measurable scenario. It does not say codec, resolution, frame rate, simulcast layers, LastN, audio mix, packet rate, egress Gbps, or p99 latency. Define the scenario before optimizing. Suggested first target:

| Dimension | Target |
|---|---|
| Endpoints | 100 concurrent, 1 send stream each (3-layer simulcast) |
| Receive | LastN 20, 720p30 top layer, 360p15 for the rest |
| Packet rate | Measure at 50k, 100k, 200k pps |
| Egress | Measure at 1, 5, 10 Gbps |
| CPU | p99 forwarding cost per packet; cores per 100 endpoints |
| Memory | steady-state bytes per endpoint; zero allocations per forwarded packet |
| Latency | added p50/p99 forwarding latency |

Measure the packet path with a synthetic RTP generator before a browser is involved. A browser test measures the client as much as the server.

### F11 — 1:1 is client-side P2P; the server lever is TURN, not a custom relay (medium)

The hybrid decision is correct (`docs/06`). For 1:1, the clients exchange Jingle through the MUC and use ICE/TURN. The Rust server does not carry the media. Do not port RustDesk's KCP relay or custom framing for this case. Keep coturn. The 1:1 optimization is ICE candidate quality, TURN placement, and keepalive behavior. The RustDesk lessons that transfer are client-side: hardware codec fallback, bounded decode queues, keyframe-on-demand, and decode-fps feedback (`docs/09`).

### F12 — Codec choice is an RN performance lever (medium)

`jitsi_participant_codecList` and the focus codec configuration can prefer H.264 on mobile, where hardware decode is common. VP8/VP9/AV1 may fall back to software on some devices. This is a server-side negotiation choice that changes battery and CPU on RN without changing the wire. Measure it per device class. Keep the stock client behavior; do not special-case the server by user agent.

## 5. Recommended architecture

### 5.1 Media plane

Two layers, one trait boundary:

1. **Transport control**: ICE, DTLS, SCTP handshake, consent, ICE restart. `str0m` is a candidate. One `Rtc`-like state per endpoint, fed by a single-port UDP demux.
2. **Media fast path**: a worker-owned packet pipeline. It decrypts once, applies projection, rewrites in place, encrypts per receiver, and batches sends. It owns buffer pools and SRTP contexts. It does not use async channels per packet.

Start with `str0m` for both, behind `bridge::transport`. Instrument allocations and CPU. If the fast path misses the target, replace only the media path with a custom SRTP/forwarding implementation. Keep `str0m` for ICE/DTLS if it wins there.

Fast-path rules:

- One UDP receiver per worker with `recvmmsg` batches; `sendmmsg` batches on egress. Add `io_uring` or `quinn-udp` GSO/GRO as a Linux fast path with a portable fallback.
- Sharded endpoint table keyed by source address and ICE ufrag; `arc-swap` snapshots for routing changes.
- Pooled fixed-size buffers with headroom; zero allocations per forwarded packet.
- Per-endpoint SPSC queue, not `tokio::mpsc`, on the media path.
- One timer wheel per worker for BWE, stats, keyframe budgets, and RTCP.
- Per-CPU counters; no shared atomics on the packet path.
- CPU pinning and NUMA notes for deployment; busy-poll option for tail latency.

### 5.2 Control plane

- One actor per conference/room. Control messages are small and infrequent relative to media.
- Publish an immutable routing/allocation snapshot to the media workers with `arc-swap`. The packet path reads it without locks.
- Batch presence and source-signaling fan-out. Serialize once into `Bytes`, write to many sockets.
- Use `sonic-rs`/`simd-json` for colibri JSON if profiling shows it; keep `serde` as the schema.
- Use `quick-xml` with reused buffers. Do not build a DOM per stanza.
- Keep Prosody until `xmpp` passes the conformance suite.

### 5.3 Protocol

Generic extension tree plus typed subset plus schema codegen. The generic tree is the default for unknown data. Typed models cover the hot and correctness-critical paths. Fixture tests are generated per typed element.

### 5.4 RN client

- Fork `lib-jitsi-meet` (or patch it) with a narrow native adapter interface. Keep the wire behavior identical.
- Build Nitro modules in ROI order: `colibri-channel`, `stats`, `xml-tokenizer`, `media-device`. Keep JS fallbacks (`[R-cl-002]`).
- Profile the stock SDK first: Hermes CPU profile, native systrace, participant-list renders, stanza rate, `JSON.parse` rate, stats loops.
- Do not promise E2EE on RN. It is not available in `react-native-webrtc`. If it is a product requirement, it is a separate frame-level native project.
- Prefer H.264 on mobile when hardware decode wins; measure.

## 6. Revised roadmap

The milestone numbers stay for traceability. The order changes: prove the media plane before completing the protocol crate.

| Phase | Duration | Content | Exit criteria |
|---|---|---|---|
| R0 — Hygiene | 3 days | Fix `fmt`/`clippy`, add CI, ignore `target/`, update status docs, write ADR-001/002/003 | CI green; one status source of truth |
| R1 — Transport spike | 2 weeks | `str0m` ICE/DTLS, single-port demux, 2-endpoint echo, SRTP profile/duplicate tests, synthetic RTP load | 1 Gbps echo, < 1 ms added latency, allocation and CPU numbers; go/no-go on `str0m` fast path |
| R2 — First vertical slice | 3 weeks | Minimal `focus`, Colibri2 create + endpoint + Jingle offer/accept, source signaling, generic XML tree, Prosody as-is | Stock web client joins a Rust bridge; two participants see video |
| R3 — SFU core | 4 weeks | Projection, rewriting, LastN, allocation, transport-cc, BWE, colibri WS | 6-participant stock conference with simulcast; switching soak passes |
| R4 — RN integration | 3 weeks (overlap) | `lib-jitsi-meet` fork adapter, `colibri-channel` + `stats` Nitro, profile 50-100 participants | Measured CPU/JS-thread win; JS fallback works |
| R5 — Parity breadth | after R3 | `xmpp` replacement, recorder, SIP, visitors, relays, E2EE pass-through | Conformance matrix rows 9-23 |

M1 (protocol crate) is not a phase gate by itself. It grows with R2 and R3.

## 7. Immediate backlog (next two weeks)

1. Fix `cargo fmt` and the two `clippy` errors; add CI; add `target/` to `.gitignore`.
2. Update `README.md`, `docs/README.md`, `analysis/ANCHOR.md`, and `analysis/STATE.md` to one current status.
3. Write ADR-001 (media core and fast path), ADR-002 (protocol model), ADR-003 (RN integration).
4. Create `crates/transport` (or `bridge::transport`) with a single-port UDP demux and `str0m` ICE/DTLS echo.
5. Add SRTP tests for every profile in docs/02 and for duplicate sequence numbers (`[R-mx-001]`).
6. Build a synthetic RTP load generator; record pps, CPU, allocations, and p99 latency.
7. Decide: `str0m` fast path, custom SRTP/forwarding, or hybrid.
8. Implement the generic XML extension tree; port Colibri2 and the minimal Jingle subset on top of it.
9. Build the minimal focus; run a stock web client against Prosody + Rust bridge.
10. Spike the `lib-jitsi-meet` native adapter; profile a 50-participant room before building Nitro modules.

## 8. Decisions needed

1. Is the 150-participant target per bridge or per deployment? What exact codec/layer/LastN scenario?
2. Must v1 replace Prosody, or can Prosody stay while `bridge` + `focus` + RN ship?
3. Is E2EE on React Native a product requirement? If yes, scope it as a client project.
4. Is a fork of `@jitsi/react-native-sdk` / `lib-jitsi-meet` acceptable?
5. Is a Linux-only fast path (io_uring, GSO, busy poll) acceptable with a portable fallback?
6. Which codecs are mandatory on day one: H.264, VP8, VP9, AV1?
7. Is single-port UDP mandatory from the first demo, or can the spike use per-endpoint ports?

## 9. Sources

- `docs/02-media-plane.md`, `docs/05-client-integration-rn.md`, `docs/06-topology.md`, `docs/07-rust-port-architecture.md`, `docs/09-rustdesk-transport-lessons.md`, `docs/10-performance-playbook.md`, `docs/12-upstream-defect-ledger.md`.
- `analysis/STATE.md`, `analysis/worklist.json`, `analysis/FIXTURE-REPORT.md`, `analysis/OPEN-QUESTIONS.md`, `analysis/indexes/`.
- `reference/str0m/src/session.rs`, `reference/str0m/src/crypto/srtp.rs`, `reference/str0m/src/streams/mod.rs`, `reference/str0m/src/streams/send.rs`.
- `crates/protocol/src/colibri2.rs`, `crates/protocol/tests/`.
