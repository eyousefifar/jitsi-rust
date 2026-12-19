# Platform Document Set — Index

| Field | Value |
|---|---|
| Document | 20-platform/00-index |
| Status | Draft for implementation |
| Date | 2026-12-09 |
| Applies to | Meets, live, recorder, RN client, infrastructure |

## 1. Purpose

This set turns the product decisions into implementation documents. Each document names a bounded module, its interfaces, its performance rules, its tests, and its acceptance gate. Agents can own one document or one workstream.

The set does not replace `docs/00` to `docs/14`. It extends them.

## 2. Product shape

1. **Calls and meets** use the Jitsi stack: XMPP/Jingle, focus, Colibri2, WebRTC SFU. One-to-one calls use P2P plus TURN.
2. **Live** is one host, optionally one or two guests, and a very large audience. The target is 1,000,000 concurrent viewers.
3. **Recording** covers both: live broadcasts are archived for replay; meetings are recorded from the Jitsi platform.
4. **RN client** is the first client. The stock Jitsi SDK is used for meets. Native Nitro modules wrap the Rust live stack for broadcast and playback.

## 3. Core decisions

| Decision | Choice | Document |
|---|---|---|
| Meets media | WebRTC, Jitsi Jingle/Colibri2, SFU | 04 |
| Live studio | Jitsi meet for host + guests; optional MoQ room later | 05 |
| Live ingest | WHIP first; native MoQ ingest second; SRT fallback | 06 |
| Live distribution | MoQ over QUIC/WebTransport, with LL-HLS fallback | 08 |
| Live codec | AV1 target, HEVC/H.264 launch fallback; Opus audio | 03, 07, 19 |
| Live relay | `moq-relay` cluster, core/edge, cache and dedup | 08 |
| Live transcode | `moq-transcode` JIT ladder on GPU | 07 |
| Live archive | `moq-archive` to object storage | 11 |
| Meets recording | Native RTP recorder plus optional GPU compositor | 11 |
| Control plane | REST/gRPC, Postgres, Redis, object store | 09 |
| Chat | WebSocket first; MoQ JSON later | 10 |
| Media runtime | Thread-per-core, io_uring, zero-copy, batched UDP | 13 |
| RN live | Nitro module over `moq-ffi` / `libmoq` | 12, 05 |

## 4. Documents

| Doc | Title | Primary owner |
|---|---|---|
| [01](01-product-slo.md) | Product, scale, SLOs | Product + architecture |
| [02](02-system-architecture.md) | System architecture and data flow | Architecture |
| [03](03-protocols-codecs.md) | Protocol and codec decisions | Architecture + codec |
| [04](04-meets-plane.md) | Meets media plane | Bridge |
| [05](05-live-studio.md) | Live studio and guests | Live studio |
| [06](06-live-ingest.md) | Live ingest | Live ingest |
| [07](07-live-transcode.md) | Live transcode and ladder | Codec/transcode |
| [08](08-live-distribution.md) | Live distribution and edge | Relay/CDN |
| [09](09-live-control.md) | Live control plane | Control/backend |
| [10](10-chat-reactions.md) | Chat, reactions, viewer count | Chat |
| [11](11-recording-replay.md) | Recording and replay | Recorder |
| [12](12-rust-workspace.md) | Rust workspace and modules | Architecture |
| [13](13-performance-architecture.md) | Performance architecture | Performance |
| [14](14-observability-testing.md) | Observability and testing | SRE + QA |
| [15](15-deployment-scaling.md) | Deployment and scaling | Infrastructure |
| [16](16-security-auth.md) | Security and auth | Security |
| [17](17-roadmap-workstreams.md) | Roadmap and agent workstreams | Orchestrator |
| [18](18-adr-index-glossary.md) | ADR index and glossary | Architecture |
| [19](19-open-source-research.md) | Open-source library and project research | Architecture / all owners |
| [20](20-research-handoff.md) | Research handoff, locked decisions, spike plans | Orchestrator / spike owners |

## 5. Reading order

- New agent: 00 → 01 → 02 → 12 → 19 → your module document.
- Bridge agent: 02 → 03 → 04 → 13 → 14.
- Live ingest agent: 02 → 03 → 06 → 13.
- Transcode agent: 03 → 07 → 11 → 13.
- Relay/CDN agent: 03 → 08 → 13 → 15.
- Control/chat agent: 09 → 10 → 16.
- Recorder agent: 04 → 07 → 11 → 13.
- RN agent: 05 → 06 → 08 → 12.
- Infra agent: 13 → 14 → 15 → 16.

## 6. Engineering rules

1. Wire compatibility for meets is non-negotiable. Stock Jitsi clients must work.
2. Live uses a new protocol surface. It does not need Jitsi wire compatibility, but it must be standards-based (WHIP, QUIC/WebTransport, MoQ, HLS).
3. The media path has no allocations, no locks, and no syscalls per packet where the platform allows batching.
4. Control paths may use `tokio`. Media paths use sans-IO cores and thread-per-core runtimes.
5. Every module has a benchmark, a load test, and a failure test.
6. Every external dependency is isolated behind a crate boundary. Vendor or fork is allowed when it is the right performance call.
7. No feature is "done" without an end-to-end test on a stock client or the RN app.
8. A change that improves one metric must not silently degrade another. Record the trade-off.

## 7. Phase map

| Phase | Outcome | Docs |
|---|---|---|
| P0 | Docs, ADRs, workspace, CI, benchmark harness | 00, 12, 13, 14, 17 |
| P1 | Meets MVP: 1:1 and 6-participant meetings | 04, 17 |
| P2 | Meeting recording and replay | 11 |
| P3 | Solo live: WHIP → MoQ → edge → RN viewer | 05, 06, 07, 08, 09, 10 |
| P4 | Live with guests and server compositor | 05, 11 |
| P5 | 1M-scale hardening, AV1 ladder, multi-region | 07, 08, 13, 15 |
| P6 | VOD, moderation, analytics, product breadth | 09, 10, 11 |

## 8. Source research

- Jitsi upstream clones under `reference/`.
- Telegram `tgcalls`: AV1 via SVT-AV1, fallback to H.265/H.264, 30 fps cap, power gating, Go/Pion SFU, Opus. `https://github.com/TelegramMessenger/tgcalls`.
- MoQ: `https://github.com/moq-dev/moq`, `https://doc.moq.dev`, Cloudflare MoQ relay network.
- `moq-uring`: thread-per-core io_uring, multishot recvmsg, UDP GRO/GSO.
- `crabkit`: LiveKit-compatible Rust SFU, thread-per-core io_uring, sans-IO `str0m`, zero-copy fan-out. `https://github.com/sockudo/crabkit`.
- LiveKit egress/HLS, mediamtx, SRS, OvenMediaEngine as prior art.
- `str0m`, `quinn`, `kuic`, `moq-net`, `moq-video`, `moq-transcode`, `moq-archive`, `moq-hls`, `moq-webrtc`.

Research claims that are not verified in this repository carry `unverified`. They must be measured before a gate depends on them.
