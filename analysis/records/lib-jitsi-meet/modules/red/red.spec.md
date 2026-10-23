---
id: lib-jitsi-meet:modules/red/red.spec.ts
repo: lib-jitsi-meet
path: modules/red/red.spec.ts
lang: ts
loc: 205
kind: test
priority: 2
target: client
subsystem: client.audio
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: [RED]
rust_crates: []
perf_items: 0
tests_to_port: ["modules/red/red.spec.ts"]
fixtures_needed: ["audio-red/"]
links:
  - "[[lib-jitsi-meet:modules/red/red.ts]]"
---
## Purpose

Tests the RFC 2198 RED encoder: how `RFC2198Encoder` wraps redundant Opus payloads at redundancy levels 1 and 2, including DTX handling.

## In the system

Karma unit test. It builds an encoder with payload type 111 and feeds timestamped payloads into `addRedundancy`, capturing the enqueued bytes (lib-jitsi-meet:modules/red/red.spec.ts:3-10).

## Behavior notes

1. With redundancy 1, the first packet emits just the payload-prefixed block `0x6f, <data>` where 0x6f is the RED header for PT 111 with one block (lib-jitsi-meet:modules/red/red.spec.ts:16-25).
2. With redundancy 1 and timestamp deltas of 960, subsequent packets prepend one redundant block: `0xef, 0x0f, 0x00, 0x01` followed by the previous payload, and the third packet carries the second block as redundant while the first ages out (lib-jitsi-meet:modules/red/red.spec.ts:45-67).
3. A 400 ms timestamp gap (19200 ticks) drops the stale block instead of wrapping it, matching DTX semantics (lib-jitsi-meet:modules/red/red.spec.ts:69-89).
4. With redundancy 2, the third packet carries two redundant blocks: `0xef, 0x1e, 0x00, 0x01` then `0xef, 0x0f, 0x00, 0x02`, before the current payload (lib-jitsi-meet:modules/red/red.spec.ts:96-118). `setRedundancy` adjusts the depth up and down at runtime (lib-jitsi-meet:modules/red/red.spec.ts:152-205).

## Rust design

Port `RFC2198Encoder` to the client Rust core audio module (a Nitro audio path candidate): a ring of the last N payloads plus the RED block header builder. Byte-exact vectors exist, so the port is mechanically verifiable.

## Performance opportunities

None applies to the test. In production the encoder runs per audio packet; the Rust port should write the RED header in place over one output buffer with zero per-packet allocation (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port all seven cases (redundancy 1 x4, redundancy 2 x2, setRedundancy x2) with the exact byte arrays as Rust test constants. Fixture `analysis/fixtures/audio-red/` holds one encoded triple.

## Open questions

none.
