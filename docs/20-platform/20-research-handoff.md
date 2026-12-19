# 20 — Research Handoff and Spike Plan

| Field | Value |
|---|---|
| Document | 20-platform/20-research-handoff |
| Status | Handoff |
| Date | 2026-12-09 |
| Applies to | Bridge, live, codec, RN, infrastructure |
| Depends on | `19-open-source-research.md` |

## 1. Purpose

This document turns the research in `19-open-source-research.md` into an execution plan. It records the locked decisions, the open decisions, the two required spikes, their metrics and acceptance gates, and the first implementation tasks.

It exists so later agents do not re-litigate the research or lose the rationale.

## 2. Locked decisions

| # | Decision | Evidence | Consequence |
|---|---|---|---|
| L1 | Live distribution uses `moq-dev/moq` as the backbone | MoQ relay/cache/fan-out matches 1M one-to-many; Rust stack is complete | Do not build a relay from zero |
| L2 | Meets keep Jitsi/WebRTC wire compatibility | Stock clients; Jitsi RN SDK | No wire changes |
| L3 | Bridge WebRTC core is `str0m` | MIT, sans-IO, active, 3.8M downloads | Keep behind `bridge::transport` |
| L4 | SRTP parity uses `libsrtp` behind a trait | All six profiles; `window_size=0` disables replay | Add `bridge::srtp` FFI |
| L5 | Live launch codecs are H.264/H.265; AV1 is P5 | `moq-video`/`moq-transcode` encode H.264/H.265 only | Do not block launch on AV1 |
| L6 | HLS and LL-HLS are separate packagers | `moq-hls` has no LL-HLS parts; Xiu `hls` does | Use `moq-hls` for HLS; Xiu for LL-HLS |
| L7 | Chat is a separate service | Mass viewers must not use XMPP | WebSocket + Redis/NATS |
| L8 | Live control is separate from media | 1M viewers; independent failure domains | REST/gRPC + Postgres/Redis |
| L9 | Meeting recording is native RTP tap first | Avoid Jibri/Chrome in primary path | Per-track + audio mix; compositor later |
| L10 | Media runtime is thread-per-core and batched | `moq-uring`, `compio`, crabkit evidence | No `tokio` on packet path |
| L11 | `moq-srt`/`moq-rtmp` are the preferred gateways | Pure Rust, direct-to-MoQ, no FFmpeg | Xiu crates are alternatives |
| L12 | `jingle`/`colibri` crates are not Jitsi | Unrelated projects | Jitsi models live in `proto` |
| L13 | `x264`/`x265`/AGPL/GPL media servers are not linked | License | Study only |
| L14 | RN live uses `moq-ffi`/`libmoq` through Nitro | Rust core + UniFFI/C ABI | Fork/patch `lib-jitsi-meet` for meets |

## 3. Open decisions

| # | Decision | Options | Recommended | Blocks |
|---|---|---|---|---|
| O1 | Meets SFU path | A: `str0m` + custom; B: `mediasoup` Rust | Spike both; default A | P1 |
| O2 | AV1 launch | H.264/H.265 launch; AV1 P5 | H.264/H.265 launch | P3/P5 |
| O3 | LL-HLS launch | Standard HLS only; Xiu LL-HLS | Xiu `hls` if latency target needs it | P3 |
| O4 | Managed vs self-host MoQ | Cloudflare MoQ / moq.pro; self-host `moq-relay` | Managed first, self-host core/edge later | P3 |
| O5 | `moq-webrtc` vs Xiu `xwebrtc` for WHIP | Spike | `moq-webrtc` first | P3 |
| O6 | TURN | coturn; `turn-rs` | coturn launch; evaluate `turn-rs` | P1 |
| O7 | RN fork | Fork `lib-jitsi-meet`; patch; JSI shim | Fork with adapter seam | P1 |
| O8 | Guest production | Server compositor; client compositor | Server compositor for RN | P4 |
| O9 | Recording default | Per-track + mix; program MP4 | Per-track + mix first | P2 |
| O10 | 1M meaning | Per broadcast; platform total | Confirm with product | P5 |

## 4. Spike 1 — Meets SFU A/B

### 4.1 Goal

Choose the meets SFU core with data, not opinion. Both arms run the same 6-participant and 100-endpoint scenarios.

### 4.2 Arms

| Arm | Core | SRTP | Runtime | Why |
|---|---|---|---|---|
| A | `str0m` | `libsrtp` FFI | `compio` or `str0m` loop | Rust-native, Jitsi control, zero-copy potential |
| B | `mediasoup` Rust crate | mediasoup internal | C++ worker + async Rust | Proven SVC/BWE, faster to a working SFU |

### 4.3 Test matrix

- Two stock browsers, audio + video.
- Six participants, simulcast, screen share.
- 100 synthetic endpoints, 3-layer simulcast.
- SRTP profiles: SHA1_80, SHA1_32, NULL_32, NULL_80, AEAD-128, AEAD-256.
- Duplicate sequence numbers with replay-off (`R-mx-001`).
- ICE restart.
- Packet loss 1%, 3%, 5%; reorder; duplication.
- Keyframe/PLI budget.
- LastN and resolution constraints.
- CPU, memory, allocations per packet, p50/p99 latency.

### 4.4 Metrics

| Metric | Target |
|---|---|
| p99 added forwarding latency | < 10 ms |
| 100 endpoints CPU | < 4 cores |
| Allocations per forwarded packet | 0 for A; measure B |
| SRTP profiles | 6/6 |
| Duplicate sequence handling | pass |
| Simulcast/SVC | pass |
| Integration effort to Colibri2 | days, not months |
| License | compatible |

### 4.5 Acceptance

- Arm A passes SRTP parity and a 6-participant stock meeting.
- Arm B passes the same meeting through a small Colibri2 adapter.
- Both produce a benchmark report.
- One is chosen, or A is chosen with B as fallback.
- Write the result into ADR-015/ADR-026 and `04-meets-plane.md`.

### 4.6 Deliverables

- `analysis/SPIKE-MEETS.md` with data.
- `bridge` spike branch.
- Updated ADRs.
- A recorded pcap/stat trace.

## 5. Spike 2 — Live backbone

### 5.1 Goal

Prove the live path end-to-end before building the control plane and app:

```
WHIP publisher
  → moq-webrtc
  → moq-relay (origin)
  → moq-transcode (H.264/H.265 ladder)
  → MoQ viewer
  → archive
  → HLS fallback
```

### 5.2 Test matrix

- One host, one synthetic program source.
- 10k simulated MoQ viewers.
- 1k simulated HLS viewers.
- Rung switch: top → 720p → 480p → audio-only.
- Join at live edge; join with DVR window.
- Archive record and replay.
- HLS and LL-HLS playback (Xiu `hls` if enabled).
- Ingest reconnect.
- Relay kill; viewer reconnect.
- 1% packet loss; 200 ms delay.
- CPU, memory, join time, glass-to-glass latency, egress bytes.

### 5.3 Metrics

| Metric | Target |
|---|---|
| Viewer join p95 | < 1 s |
| Glass-to-glass p95 (MoQ) | < 1 s |
| Glass-to-glass p95 (HLS) | < 8 s |
| Glass-to-glass p95 (LL-HLS) | < 5 s |
| 10k viewers per edge | pass |
| Upstream dedup | 1 upstream per track per edge |
| Archive replay | < 30 s after end |
| CPU per 10k viewers | measure |
| Allocations per object | 0 steady state |

### 5.4 Acceptance

- One host reaches 10k simulated MoQ viewers.
- The same broadcast plays via HLS.
- LL-HLS plays if the Xiu packager is wired.
- Archive replay works.
- Viewer reconnect after relay kill < 2 s.
- Write the result into ADR-024/ADR-025 and `08-live-distribution.md`.

### 5.5 Deliverables

- `analysis/SPIKE-LIVE.md` with data.
- `live-ingest`/`live-relay` spike branch.
- A cost estimate for 1M viewers.
- A decision on `moq-webrtc` vs `xwebrtc` and `moq-hls` vs Xiu `hls`.

## 6. First implementation tasks

These are the first tasks to hand to agents. They map to `17-roadmap-workstreams.md`.

| Task | Owner | Deliverable |
|---|---|---|
| A1 | Workspace | `shared`, `proto`, `net`, `codec`, `apps` skeleton |
| A2 | CI | fmt, clippy, nextest, deny, audit |
| A3 | Hygiene | Fix current clippy/fmt; ignore `target/` |
| A6 | Docs | ADR-001/002/003, update status docs |
| B0 | Bridge | Meets SFU A/B spike |
| B4a | Bridge | `libsrtp` FFI spike |
| G1 | Live ingest | WHIP → MoQ spike |
| I1 | Live relay | `moq-relay` origin + edge |
| H2 | Transcode | `moq-transcode` H.264/H.265 ladder |
| J1b | HLS | Xiu LL-HLS spike |
| N1 | RN | `moq-ffi`/`libmoq` Nitro skeleton |
| O1 | Infra | Metrics/dashboards skeleton |

## 7. Implementation sequence

```
A1/A2/A3
  → B0 + B4a (parallel)
  → B1/B2/B3 (chosen path)
  → C1/C2/C3 focus
  → E1/E2 RN seam
  → P1 gate

P1
  → G1/G3 ingest
  → I1/I2 relay
  → H2/H4 transcode
  → N1/N2 viewer
  → P3 gate

P3
  → K1/K2 compositor
  → P4 gate

P4
  → H8 AV1
  → I7/O7 1M load
  → P5 gate
```

## 8. What not to do

1. Do not build a custom MoQ relay from zero.
2. Do not build a custom SFU from zero before the A/B spike.
3. Do not claim LL-HLS from `moq-hls` without partial segments.
4. Do not claim AV1 encode from `moq-video`/`moq-transcode`.
5. Do not use `str0m` SRTP for Jitsi profiles until `libsrtp` is wired.
6. Do not use `jingle`/`colibri` crates.
7. Do not link GPL/AGPL media servers.
8. Do not put mass viewers on XMPP.
9. Do not use WebSocket binary framing for media.
10. Do not use RTMP as the primary live path.
11. Do not optimize for 1M before 10k works.
12. Do not ship without the benchmark numbers in the PR.

## 9. Agent prompt

```
You are implementing <task-id> from docs/20-platform/17-roadmap-workstreams.md.
Read 00-index, 19-open-source-research, 20-research-handoff, 12, 13, and your module doc.
Use the library choices in 19. Do not substitute a different library without an ADR.
Work only in <crate/paths>. Do not edit other crates.
Add tests and a benchmark. Record p50/p95/p99, CPU, memory, allocations.
Update the module doc and the ADR if behavior changes.
Return: files, tests, benchmark numbers, open questions.
```

## 10. Exit criteria for the handoff

- Both spikes have reports.
- ADR-015/024/025/026 are updated.
- The chosen libraries are pinned in `Cargo.toml`.
- The CI gate runs.
- The first vertical slice is scheduled.
- The product decisions O1-O10 are closed or explicitly deferred.

## 11. Sources

- `docs/20-platform/19-open-source-research.md`.
- `docs/20-platform/04-meets-plane.md`, `07-live-transcode.md`, `08-live-distribution.md`, `12-rust-workspace.md`, `17-roadmap-workstreams.md`, `18-adr-index-glossary.md`.
- crates.io and GitHub metadata, 2026-12-09.
- `moq-dev/moq`, `str0m`, `libsrtp`, `mediasoup`, `crabkit`, `Xiu`, `LiveKit`, `Pion`, `tgcalls`.
