# 10 — Performance Playbook

| Field | Value |
|---|---|
| Document | 10-performance-playbook |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | All per-file records; the `bridge`, `focus`, `xmpp` crates; Nitro client modules |

## 1. Purpose

This document is the checklist that turns "find every opportunity to squeeze out performance" into repeatable engineering. Every file record with a hot-path concern must evaluate the items here. Every accepted item lands in the record's `Performance opportunities` table with an expected gain, a risk, and a first-principles reason.

Principles, in order:

1. Measure before you optimize. Every accepted optimization needs a benchmark plan.
2. Correctness first. Wire compatibility never bends for speed (document 00, R1 to R12 apply here too).
3. The packet path is sacred. Allocation, locks, and syscalls on the per-packet path need justification.

## 2. Server hot path (the `bridge` crate)

| # | Technique | Where | Expected gain | Risk / constraint |
|---|---|---|---|---|
| S1 | Buffer pools with explicit ownership. Reuse packet buffers end to end. Upstream leaves headroom at the buffer start (`ByteBufferPool`, `RtpPacket.BYTES_TO_LEAVE_AT_START_OF_PACKET`). | transport, pipelines | Removes per-packet allocation; big win at 100+ endpoints | Ownership discipline; mirror upstream's rules |
| S2 | Batch socket syscalls: `recvmmsg`/`sendmmsg`, and UDP GSO (`IP_UVPGRO`/`UDP_SEGMENT`) on Linux. | single-port UDP listener | 2-5x packet-rate headroom on the same core (typical; verify) | Platform-specific; needs fallback path |
| S3 | Lock-free or channel-based handoff between IO and processing. Bounded `tokio::mpsc` per endpoint (R-mx-006); `crossbeam`/`ringbuf` only if `tokio` wakeup costs show in profiles. | endpoint tasks | Predictable latency; avoids lock contention | Channel bounds shape backpressure; choose sizes deliberately |
| S4 | Zero-copy header rewriting: parse once into a borrowed view; write SSRC/seq/timestamp edits in place inside the pool buffer. | projection, rewriters | Removes a full copy per forwarded packet | Lifetimes; keep a `bytes::BytesMut` discipline |
| S5 | SRTP with hardware AES: `ring`/`aws-lc` use AES-NI. Prefer AEAD-GCM profiles (less CPU than HMAC-SHA1). | srtp layer | SRTP is the top CPU consumer at scale | Profile table must keep SHA1 profiles for compat (doc 02) |
| S6 | Avoid `serde_json` on the bridge-channel hot path. Parse with `simd-json` or a hand-rolled typed decoder for the fixed `colibriClass` message set (document 04, section 6). | websocket channel | JSON parsing is per-control-message, not per-packet; moderate win | Keep `serde` types as the schema source |
| S7 | One timer wheel instead of many timers. str0m provides timer callbacks; batch BWE/stats/pacing decisions per tick. | endpoint, conference | Fewer wakeups; lower jitter | Keep budget semantics exact (R-mx-004) |
| S8 | CPU pinning and NUMA notes at deployment; one worker per core for the UDP listener, processing pinned to the same NUMA node as the NIC. | deployment (apps/) | Tail latency reduction | Ops concern; document, do not over-engineer |
| S9 | Compression: enable WebSocket `permessage-deflate` for XMPP signaling and BOSH zlib (both standard). Media stays codec-compressed; never gzip RTP. | xmpp crate | 60-80% signaling bytes on joins | CPU cost per client; cap window size |

## 3. Client hot path (Nitro modules)

| # | Technique | Where | Expected gain | Risk / constraint |
|---|---|---|---|---|
| C1 | Move XMPP XML tokenization and SMACKS state into a Nitro native module. JS sees typed events. | `xmpp-core` module | Removes per-stanza JS string work; visible at 100+ participants | Fallback JS path required (R-cl-002) |
| C2 | Colibri channel decode in native; typed structs over JSI; no `JSON.parse` on the JS thread. | `colibri-channel` module | Steady win under active speaker churn | Schema drift between versions |
| C3 | Hardware decode with failure counters and software fallback (doc 09, 3.1). MediaCodec surface mode on Android; VideoToolbox on iOS. Probe once, cache by device profile. | client native | Battery and CPU; enables 1080p+ on low-end devices | Surface mode hides pixels; snapshots need a fallback path |
| C4 | Render via registered platform textures with a C-ABI `on_rgba(ptr, stride, w, h)` or SurfaceTexture; double buffer; drop-if-unconsumed (doc 09, 3.2). | render module | Zero per-frame copies into the UI | Lifetime discipline on FFI pointers |
| C5 | Stats ring buffers in native; `snapshot()` returns one typed struct. | `stats` module | Kills per-packet JS loops | Keep units identical to bridge stats |
| C6 | Decode-fps feedback to the SFU (doc 09, 3.2, damped). | client + bridge | Prevents death spirals on weak devices | Oscillation risk; copy RustDesk dampers |

## 4. Media and protocol level wins

| # | Technique | Note |
|---|---|---|
| M1 | Prefer AV1/VP9 SVC over three-layer VP8 simulcast where clients support it. Fewer streams, better rate/distortion. | Negotiation must stay per-client (doc 09, 3.1) |
| M2 | Opus with inband FEC and DTX for audio; RED only where loss demands it. | Audio is the floor of every conference |
| M3 | Long GOP for screenshare tracks; short GOP for camera tracks (doc 09, 3.1). | Cuts screenshare bitrate hard |
| M4 | TWCC precision and pacing: keep the libwebrtc pacing profile. Faster feedback beats bigger buffers. | GCC quality depends on it |
| M5 | Keyframe budget discipline: PLI storms are a self-inflicted outage. Upstream's rate limits and cost budgets exist for a reason (doc 02, 4.4). | Port `KeyframeRequester` semantics exactly |
| M6 | Permessage-deflate on the colibri WebSocket is optional; measure first. Messages are small JSON. | Probably not worth it; record the measurement |

## 5. First-principles checklist for every record

Answer these in the record when the file sits on a data path:

1. How many allocations does this code do per packet or per message? Can the count be zero?
2. How many copies does the data take from input to output? Can one be removed?
3. What locks or channel operations run per item? Can they move off the hot path?
4. What is the syscall count per unit of work? Can syscalls batch?
5. What does this code cost at 10x scale? What breaks first?
6. Which technique from section 2, 3, or 4 applies? If none, say "none applies" and why.

## 6. Benchmark gates

| Gate | Tool | Pass rule |
|---|---|---|
| M2 transport | local echo harness | 1 Gbps single-core media echo with < 1 ms added latency |
| M3 SFU | bot mesh (jitsi-hammer semantics) | 100 endpoints, 3-layer simulcast, CPU < 1 core per 25 endpoints |
| M5 XMPP | stanza replay harness | 10k concurrent clients, join storm 500/s |
| M9 parity | full deployment | 150+ active video participants per bridge; document 07 target |

## Sources

- Upstream buffer and pipeline discipline: `jitsi-videobridge` (doc 02 citations).
- RustDesk patterns: `reference/rustdesk`, distilled in docs/09.
- GSO/GRO and batch syscall references: Linux kernel documentation (unverified numbers; measure).
