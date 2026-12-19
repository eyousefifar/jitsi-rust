# 13 — Performance Architecture

| Field | Value |
|---|---|
| Document | 20-platform/13-performance-architecture |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | Bridge, live edge, transcode, control, recorder |

## 1. Purpose

This document is the performance contract. Every module must meet its budget. It covers the runtime model, memory, syscalls, zero-copy, encryption, GPU, scheduling, and benchmarks.

## 2. Principles

1. Measure first. Every optimization has a benchmark and a regression gate.
2. The packet path is sacred. No allocation, lock, syscall, log, or string formatting per packet.
3. Batch work. Syscalls, timers, and statistics are batched.
4. Share immutable data. Copy only when a per-receiver transformation requires it.
5. Keep hot state per core. No false sharing, no cross-core allocator contention.
6. Pin threads and memory. NUMA and cache locality matter.
7. Correctness first. Wire compatibility never bends for speed.
8. One change, one metric. Record trade-offs.

## 3. Runtime model

### 3.1 Thread-per-core

- One thread per physical core for media.
- Each thread owns its event loop, sockets, buffers, and state.
- No work stealing on the media path.
- Cross-core communication uses SPSC rings or `Arc` handoff, not locks.
- Control plane uses `tokio`; it never blocks media threads.

### 3.2 io_uring

Use io_uring on Linux for the live edge and bridge where available:

- `SINGLE_ISSUER | DEFER_TASKRUN | COOP_TASKRUN` ring.
- Multishot `recvmsg` with a registered provided-buffer ring.
- One whole buffer per completion; `UDP_GRO` coalesced.
- `sendmsg` with `UDP_SEGMENT` (GSO) from a staging buffer pool.
- Registered buffers and files.
- Userspace timer queue.
- Relaxed per-worker counters.

Fallback: `epoll` + `recvmmsg`/`sendmmsg` on older kernels or non-Linux. The API must hide the backend.

### 3.3 Sans-IO

- Media protocol logic is sans-IO: `str0m`, `kuic`, `moq-net`.
- The runtime feeds time, datagrams, and events; polls outputs.
- Testable with a fake clock and fake network.
- No async in the protocol core.

## 4. Memory

### 4.1 Buffers

- Fixed-size packet buffers: 1500-2000 bytes, with headroom.
- Pool per core; no global pool.
- `Bytes`/`BytesMut` for ownership.
- `Arc<[u8]>` at the fan-out boundary.
- Return buffers on drop; no GC.
- Preallocate for the expected concurrency.

### 4.2 Allocations

- Zero per packet in steady state.
- Zero per frame in steady state (transcode reuses surfaces).
- Connection setup may allocate.
- Control messages may allocate.
- Use `smallvec`/`arrayvec` for small collections.
- Use `slab` for session slots.
- Use interned IDs for endpoints, tracks, and broadcasts.

### 4.3 Allocator

- `mimalloc` or `jemalloc`; benchmark on the target hardware.
- Per-thread arenas; avoid cross-thread frees.
- Huge pages for large pools where supported.
- Track allocation counts in debug builds.

## 5. Syscalls and batching

- Receive batch: 32-64 datagrams per `recvmmsg`.
- Send batch: 32-64 datagrams per `sendmmsg`.
- UDP GSO: one `sendmsg` for a burst.
- UDP GRO: coalesced receive.
- Timers: one timer wheel per worker, not one timer per connection.
- Stats: per-CPU counters, merged periodically.
- Avoid `clock_gettime` per packet; use a cached coarse time or `Instant` batching.
- Avoid `epoll_ctl` per packet; register once.
- Avoid `accept` per viewer on the hot path; use QUIC connection IDs.

## 6. Zero-copy and fan-out

### 6.1 Meets

- Decrypt once into a pooled buffer.
- Parse once; keep a header view.
- Share the decrypted `Bytes` across receivers.
- Per receiver: rewrite in place, encrypt into a per-receiver buffer, send.
- Per-subscriber SRTP is the unavoidable copy. Minimize other copies.
- Use `Arc` across shards; each shard encrypts and sends to its subscribers.

### 6.2 Live

- Ingest repacketizes into MoQ objects; no decode.
- Relay forwards immutable objects; no copy if possible.
- Edge caches group references; no media parsing.
- Transcode decodes once, composites on GPU, encodes per rung; no CPU copies.

## 7. Encryption

- SRTP: AES-NI / AES-GCM; prefer AEAD profiles.
- QUIC: TLS 1.3, AES-GCM or ChaCha20-Poly1305; hardware offload where possible.
- DTLS: hardware crypto.
- Benchmark `aws-lc-rs` vs `ring` vs OpenSSL.
- Batch SRTP operations where the API allows.
- Do not re-encrypt the same packet per viewer if a shared-key design is possible; with per-viewer keys it is not. Keep the per-receiver cost minimal.

## 8. QUIC and MoQ

- One QUIC connection per viewer at the edge.
- Connection IDs steer to the right worker.
- Streams are independent; no head-of-line blocking across tracks.
- Use datagrams for low-latency audio if appropriate; streams for video groups.
- Use subgroups for priority: base layer high, enhancement low.
- Use flow control per stream; do not let one track starve another.
- Use 0-RTT resumption for returning viewers.
- Use connection migration for Wi-Fi/cellular handover.
- Cache the catalog at every relay.
- Cache the latest groups at the edge.
- Do not parse media in the relay.

## 9. GPU and transcode

- One decode per source; share across rungs.
- One encode per active rung.
- GPU-resident frames: decode → resize → composite → encode.
- No CPU readback.
- Use hardware encoders first: NVENC, VideoToolbox, Media Foundation, VAAPI, MediaCodec.
- Software fallback: SVT-AV1, x265 (license), OpenH264.
- AV1: 30 fps cap on battery-powered devices; power gating.
- Audio: one decode per source; one mix; encode Opus/AAC.
- Backpressure: drop video frames before audio; drop enhancement rungs before base.

## 10. Scheduling and latency

- Audio priority over video.
- Base layer priority over enhancement.
- Keyframes on layer switch.
- One timer wheel per worker; batch BWE, stats, RR, PLI.
- Avoid priority inversion: no lock held across GPU or disk I/O.
- Use bounded queues with explicit drop policy.
- Measure p50/p99/p999, not just averages.
- Keep clock domains explicit: RTP, media, wall clock, QUIC.

## 11. Kernel and host tuning

- `SO_REUSEPORT` for multi-queue.
- `SO_BUSY_POLL` for tail latency (optional).
- `SO_INCOMING_CPU` / RPS/RFS.
- NIC queue count = core count.
- IRQ affinity.
- `isolcpus` / `nohz_full` for media cores.
- Huge pages.
- `memlock` limits for io_uring.
- `ulimit -n` high.
- Disable swap or set low swappiness.
- Use `seccomp` profile that allows io_uring.
- Container: host networking, CPU pinning, huge pages.

## 12. Performance budgets

### Meets

| Metric | Budget |
|---|---|
| Allocations per forwarded packet | 0 |
| Copies per forwarded packet | 1 SRTP encrypt + 1 send |
| Locks per packet | 0 |
| Syscalls per packet | < 1/32 (batched) |
| p99 added latency | < 10 ms |
| CPU per 100 endpoints | < 4 cores (target) |
| Memory per endpoint | < 2 MB |

### Live edge

| Metric | Budget |
|---|---|
| Allocations per object | 0 steady state |
| Copies per object | 0-1 |
| Locks per object | 0 |
| Syscalls per object | < 1/32 |
| p99 delivery delay | < 250 ms |
| CPU per 10k viewers | measure |
| Memory per viewer | < 200 KB |

### Transcode

| Metric | Budget |
|---|---|
| Decodes per source | 1 |
| Encodes per active rung | 1 |
| CPU copies per frame | 0 |
| GPU utilization | < 80% at target |
| Frame latency | < 1 frame interval |
| Keyframe alignment | exact |

## 13. Benchmark harness

- Synthetic RTP generator for meets.
- Synthetic MoQ publisher and 1M-subscriber simulator for live.
- Fake clock and fake network for protocol tests.
- `divan` or `criterion` for microbenchmarks.
- `perf`, `flamegraph`, `dhat`, `heaptrack` for profiles.
- `loom` for concurrency.
- `miri` for unsafe.
- CI regression: fail if a benchmark regresses > 5%.

## 14. Anti-patterns

1. `tokio::mpsc` per packet.
2. `Mutex`/`RwLock` on the packet path.
3. `serde_json` on the packet path.
4. `String` keys on the packet path.
5. `Vec` growth per packet.
6. `println!`/`tracing` per packet.
7. One timer per connection.
8. One syscall per packet.
9. Unbounded queues.
10. CPU readback in the GPU path.
11. Per-viewer transcode.
12. Per-viewer SFU at 1M scale.

## 15. Acceptance gates

- Meets: 100 endpoints, < 10 ms p99, zero allocations, 1 Gbps echo.
- Live edge: 10k viewers per node, < 250 ms p99, zero-copy fan-out.
- Transcode: 10 broadcasts per GPU, no CPU copies, aligned GOPs.
- Control: 10k requests/s, p99 < 50 ms.
- End-to-end: 1M simulated viewers at 10% scale with linear extrapolation.

## 16. Open decisions

1. `compio` vs `moq-uring` vs raw io_uring.
2. `mimalloc` vs `jemalloc`.
3. `aws-lc-rs` vs `ring`.
4. Single-port vs per-shard UDP for meets.
5. GPU vendor and driver baseline.
