# 17 — Roadmap and Agent Workstreams

| Field | Value |
|---|---|
| Document | 20-platform/17-roadmap-workstreams |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | Orchestration, all agents |

## 1. Purpose

This document turns the platform documents into parallel workstreams. Each workstream has tasks, dependencies, deliverables, and gates. Agents can pick one task and implement it without guessing.

## 2. Phase plan

| Phase | Duration | Outcome | Gate |
|---|---|---|---|
| P0 | 2 weeks | Workspace, CI, ADRs, benchmark harness | CI green; benchmark runs |
| P1 | 6-8 weeks | Meets MVP: 1:1 and 6-participant meetings | Stock web + RN clients |
| P2 | 4 weeks | Meeting recording and replay | Record/replay a 6-person meeting |
| P3 | 6-8 weeks | Solo live: WHIP → MoQ → edge → viewer | 10k viewers, sub-second |
| P4 | 8 weeks | Live with guests and compositor | 100k viewers, host + 2 guests |
| P5 | 8-10 weeks | 1M-scale hardening, AV1 ladder, multi-region | 1M simulated viewers |
| P6 | ongoing | VOD, moderation, analytics, breadth | Product backlog |

## 3. Critical path

```
A (workspace) → B (bridge transport) → B (bridge forwarding) → C (focus)
   → E (RN meets) → P1
P1 → G (live ingest) → H (transcode) → I (relay) → N (RN live) → P3
P3 → K (studio/compositor) → P4
P4 → I/H scale + O (load) → P5
```

Parallel from P0:

- F (live control), L (chat), J (HLS/archive), M (recorder), O (observability).

## 4. Workstreams

### A — Workspace, CI, and foundations

| Task | Deliverable | Depends |
|---|---|---|
| A1 | Workspace with `shared`, `proto`, `net`, `codec`, `apps` skeleton | none |
| A2 | CI: fmt, clippy, nextest, deny, audit, doc | A1 |
| A3 | `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml`, `deny.toml` | A1 |
| A4 | Benchmark harness (divan/criterion) with smoke gate | A1 |
| A5 | Load harness skeleton (meets bot, live viewer sim) | A1 |
| A6 | Fix existing `protocol` clippy/fmt; add `target/` to gitignore | none |
| A7 | ADR-001 media core, ADR-002 protocol model, ADR-003 RN integration | none |

Exit: CI green, new crates build, benchmark smoke runs.

### B — Meets media plane

| Task | Deliverable | Depends |
|---|---|---|
| B0 | Spike: `str0m` custom vs `mediasoup` Rust SFU | A1 |
| B1 | `net` UDP socket abstraction: recvmmsg/sendmmsg, pools | A1 |
| B2 | `bridge::transport` with `str0m`; single-port demux | B1 |
| B3 | Two-endpoint echo over SRTP | B2 |
| B4 | SRTP profile matrix and duplicate sequence test | B2 |
| B4a | `libsrtp` FFI spike: six profiles, `window_size=0` | B2 |
| B5 | RTP parse/rewrite for VP8/VP9/AV1/Opus | A1 |
| B6 | Receive pipeline and buffer pool | B3, B5 |
| B7 | Projection and rewriting | B6 |
| B8 | Allocation/LastN/BWE | B7 |
| B9 | Conference routing and immutable snapshots | B6 |
| B10 | Colibri WS and stats | B9 |
| B11 | Recording tap | B9 |
| B12 | Benchmark: 100 endpoints, p99, allocations | B8 |

Exit: 6-participant stock meeting; 100-endpoint benchmark; gate in doc 04.

### C — Meets focus and control

| Task | Deliverable | Depends |
|---|---|---|
| C1 | Focus skeleton: XMPP client, conference registry | A1 |
| C2 | Conference IQ handler, JWT claims | C1 |
| C3 | Jingle offer/accept, source signaling | C2 |
| C4 | Colibri2 client, bridge selection | C3 |
| C5 | Mute, roles, lobby hooks | C4 |
| C6 | Health/REST | C1 |

Exit: stock client joins through Rust bridge + Prosody.

### D — Protocol

| Task | Deliverable | Depends |
|---|---|---|
| D1 | Generic XML extension tree | A1 |
| D2 | Typed Colibri2 models on the tree | D1 |
| D3 | Typed Jingle models on the tree | D1 |
| D4 | Fixture-driven codegen for the typed subset | D2, D3 |
| D5 | Conformance runner for fixtures | D4 |

Exit: `R-pr-001` to `R-pr-004` pass; unknown children preserved.

### E — RN meets integration

| Task | Deliverable | Depends |
|---|---|---|
| E1 | Fork/patch `lib-jitsi-meet` with a native adapter seam | P1 start |
| E2 | Nitro `colibri-channel` module | E1 |
| E3 | Nitro `stats` module | E1 |
| E4 | RN test app: 1:1 and 6-person meeting | E2, C/B |
| E5 | Profile and tune | E4 |

Exit: RN app runs meetings; measured win from Nitro modules.

### F — Live control

| Task | Deliverable | Depends |
|---|---|---|
| F1 | Postgres schema and migrations | A1 |
| F2 | REST API: broadcasts, tokens, playback | F1 |
| F3 | JWT mint/verify/revoke | F1 |
| F4 | Viewer count aggregation | F2 |
| F5 | Event bus | F2 |
| F6 | Studio control API | F2 |
| F7 | Quotas and rate limits | F2 |

Exit: create/start/watch/end broadcast; tokens scoped.

### G — Live ingest

| Task | Deliverable | Depends |
|---|---|---|
| G1 | WHIP endpoint with `str0m`/`moq-webrtc` | A1, B2 |
| G2 | Auth and session mapping | G1, F3 |
| G3 | Depacketize and group into hang | G1 |
| G4 | Native MoQ ingest | G1 |
| G5 | SRT gateway | G3 |
| G6 | RTMP gateway | G3 |
| G7 | Reconnect/takeover/redundancy | G2 |

Exit: RN host publishes; viewers receive; reconnect works.

### H — Live transcode

| Task | Deliverable | Depends |
|---|---|---|
| H1 | Codec probe and encoder selection | A1 |
| H2 | JIT ladder with `moq-transcode` | G3 |
| H3 | GPU decode/encode path | H1 |
| H4 | H.264/H.265 rungs (P3/P4) | H2, H3 |
| H5 | Audio mix/encode | H2 |
| H6 | Quality and bitrate control | H4 |
| H7 | Failure/fallback | H3 |
| H8 | AV1 encoder module (NVENC AV1 / SVT-AV1) (P5) | H4, H3 |

Exit: H.264/H.265 ladder for P3/P4; AV1 ladder for P5; group-aligned; JIT.

### I — Live relay and edge

| Task | Deliverable | Depends |
|---|---|---|
| I1 | Wrap/fork `moq-relay` with config | A1 |
| I2 | Core/edge cluster topology | I1 |
| I3 | Auth integration | I1, F3 |
| I4 | Cache/DVR policy | I1 |
| I5 | Metrics and dashboards | I1 |
| I6 | Edge failover | I2 |
| I7 | 10k/100k viewer load | I2, O |

Exit: 10k viewers per edge; failover; dedup.

### J — Live HLS and archive

| Task | Deliverable | Depends |
|---|---|---|
| J1 | `moq-hls` export (HLS/CMAF) | I1 |
| J1b | LL-HLS packager (Xiu `hls` or extend `moq-hls`) | J1 |
| J2 | CDN integration and signed URLs | J1, J1b |
| J3 | `moq-archive` producer/consumer | I1 |
| J4 | VOD playback | J3 |
| J5 | DVR window | J3, I4 |
| J6 | Retention/deletion | J3 |

Exit: LL-HLS fallback; replay; DVR.

### K — Live studio and compositor

| Task | Deliverable | Depends |
|---|---|---|
| K1 | Studio room: host + guests | C, B |
| K2 | GPU compositor | H3 |
| K3 | Audio mixer | H5 |
| K4 | Program encoder | H4 |
| K5 | Layout/scene/overlay API | F6 |
| K6 | Program preview | K2 |
| K7 | Failure/fallback | K2 |

Exit: host + 2 guests; program output; 100k viewers.

### L — Chat and reactions

| Task | Deliverable | Depends |
|---|---|---|
| L1 | WebSocket gateway | A1 |
| L2 | Chat model/store/bus | F1 |
| L3 | Fan-out and batching | L2 |
| L4 | Moderation and rate limits | L2, F7 |
| L5 | Reactions sampling | L3 |
| L6 | Viewer count | F4 |
| L7 | History/replay | L2 |

Exit: 100k viewers chat; p95 < 500 ms.

### M — Recorder

| Task | Deliverable | Depends |
|---|---|---|
| M1 | Bridge tap consumer | B11 |
| M2 | Per-track muxer | M1 |
| M3 | Audio mix | M2 |
| M4 | Program compositor | K2 |
| M5 | Object-store upload | M2 |
| M6 | Replay manifest | M5 |
| M7 | Failure/gap handling | M2 |

Exit: record/replay a 6-person meeting.

### N — RN live client

| Task | Deliverable | Depends |
|---|---|---|
| N1 | Nitro module over `moq-ffi` | A1 |
| N2 | MoQ viewer (subscribe, rung switch) | N1, I1 |
| N3 | WHIP publisher | G1 |
| N4 | Native MoQ publisher | N1, G4 |
| N5 | Chat/reactions client | L1 |
| N6 | Program preview | K6 |
| N7 | Thermal/power gating | N4 |

Exit: RN host and viewer; H.264/H.265 at P3/P4; AV1 at P5; fallback.

### O — Infra, observability, load

| Task | Deliverable | Depends |
|---|---|---|
| O1 | Prometheus/OTel setup | A1 |
| O2 | Dashboards/alerts | O1 |
| O3 | Load generators | A5 |
| O4 | Chaos harness | O3 |
| O5 | Deployment manifests | A1 |
| O6 | Cost model | O2 |
| O7 | 100k/1M simulation | O3, I7 |

Exit: SLO dashboards; 1M simulation.

### P — Docs and ADRs

| Task | Deliverable | Depends |
|---|---|---|
| P1 | ADR index and decisions | A7 |
| P2 | Protocol/codec ADRs | 03 |
| P3 | Performance budgets | 13 |
| P4 | Runbooks | O2 |
| P5 | Update `docs/README` and `analysis/STATE` | none |

## 5. Parallelization rules

1. One agent owns one crate or one document. Do not edit overlapping files.
2. Use worktrees for parallel branches.
3. Merge in dependency order.
4. Keep PRs under ~600 lines of production code; split hot modules.
5. Every PR includes tests and a benchmark note.
6. Every interface change updates the owning document.
7. No agent invents a protocol; use the documents.
8. If a document is ambiguous, raise it as an ADR, not a silent choice.

## 6. Risk register

| Risk | Impact | Mitigation |
|---|---|---|
| MoQ maturity | High | Dual-stack MoQ + HLS/LL-HLS; use `moq-relay` and Cloudflare/moq.pro. |
| AV1 encode gap | High | `moq-video`/`moq-transcode` are H.264/H.265; add NVENC AV1/SVT-AV1 in P5; H.264/H.265 at launch. |
| LL-HLS gap | Medium | `moq-hls` lacks parts; use Xiu `hls` or extend it. |
| SRTP gap | High | `libsrtp` FFI for all profiles and replay-off; spike B4a. |
| GPU availability | High | Multi-vendor; software fallback; capacity plan. |
| `str0m` SRTP gaps | High | Spike; patch/fork or custom SRTP. |
| 1M edge scale | High | Load test early; horizontal edge; CDN. |
| RN integration | High | Fork/patch plan; profile first. |
| Cost overrun | High | AV1, audio-only, edge cache, cost dashboards. |
| Recorder quality | Medium | Per-track first; compositor later; Jibri fallback. |
| Team parallelism | Medium | Clear crate ownership; worktrees. |

## 7. Definition of done

A task is done when:

1. Code is merged with tests.
2. The module document is updated.
3. The benchmark or load test passes.
4. The failure behavior is tested.
5. Metrics and alerts exist.
6. A stock client or RN app exercises it.
7. The cost/latency report is attached.

## 8. Agent prompt template

```
You are implementing <task-id> from docs/20-platform/17-roadmap-workstreams.md.
Read docs/20-platform/00-index.md, 02, 12, 13, and the module doc <doc>.
Read the relevant analysis records under analysis/records/.
Work only in <crate/paths>. Do not touch other crates.
Write the test first or alongside the code.
Run fmt, clippy, nextest, and the benchmark.
Update the module doc if behavior changes.
Return a summary: files, tests, benchmark numbers, open questions.
```

## 9. Open decisions

1. Team size and agent count.
2. Whether P1 includes screen share and lobby.
3. Whether P3 uses WHIP only or native MoQ.
4. Whether P4 is required before P5.
5. Whether to use managed MoQ/CDN for the first launch.
