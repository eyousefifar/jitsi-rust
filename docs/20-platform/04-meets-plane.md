# 04 — Meets Media Plane

| Field | Value |
|---|---|
| Document | 20-platform/04-meets-plane |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `bridge`, `focus` media hooks, `recorder` |

## 1. Purpose

This document defines the Rust SFU for calls and meetings. It covers transport, packet processing, forwarding, allocation, congestion control, and the recording tap. It keeps the Jitsi wire behavior.

## 2. Goals

- 1:1 calls work through P2P; the bridge is the fallback.
- 6-participant meetings work with audio, video, screen share, and simulcast.
- 100 endpoints per bridge with predictable p99 latency.
- Zero allocations per forwarded packet in steady state.
- A recording tap that does not backpressure media.
- Wire compatibility with stock Jitsi clients.

## 3. Architecture

```
                 single UDP port (ICE)
                        │
              ┌─────────▼─────────┐
              │  UDP receive shard │  recvmmsg batch
              │  STUN/RTP/RTCP demux│
              └─────────┬─────────┘
                        │ per-endpoint SPSC
        ┌───────────────┼────────────────┐
        ▼               ▼                ▼
  ┌───────────┐   ┌───────────┐   ┌───────────┐
  │ shard 0   │   │ shard 1   │   │ shard N   │
  │ endpoints │   │ endpoints │   │ endpoints │
  │ str0m Rtc │   │ str0m Rtc │   │ str0m Rtc │
  │ pipeline  │   │ pipeline  │   │ pipeline  │
  └─────┬─────┘   └─────┬─────┘   └─────┬─────┘
        │               │                │
        └───────────────┼────────────────┘
                        ▼
              ┌───────────────────┐
              │  sendmmsg batches │
              └───────────────────┘
```

Two receive modes:

- **Mode A, single socket:** one receive shard reads a batch and dispatches packets to endpoint shards over SPSC rings. Simple, preserves a single advertised port. The receive core is the first bottleneck.
- **Mode B, reuseport shards:** each shard owns a `SO_REUSEPORT` socket on the same port. The kernel hashes 4-tuples. Each endpoint is pinned to a shard. ICE ufrag routing recovers state if a flow moves. More complex, higher ceiling.

Start with Mode A. Benchmark at 50k, 100k, and 200k pps. Move to Mode B only if the receive core is the bottleneck.

## 4. Transport

- `str0m` owns ICE, DTLS, and SRTP state per endpoint. Only `bridge::transport` touches `str0m` types.
- `Rtc` is sans-IO. Feed it `Instant`, incoming datagrams, and events. Poll outputs and transmit.
- One `Rtc` per endpoint. One endpoint per conference member.
- The single-port demux maps source address and ICE ufrag to an endpoint.
- ICE restart uses a pending/current/retiring agent bundle.
- Consent freshness and candidate pairs follow the Jitsi behavior; capture a STUN/consent fixture at the M2 gate.

### SRTP profile gap

`docs/02` requires six SRTP profiles and disabled replay checking (`R-mx-001`). `str0m` currently supports three profiles and drops duplicate sequence numbers before decrypt.

Resolution options:

1. **Use `libsrtp` (BSD-3) behind a trait.** It supports all six Jitsi profiles and `srtp_policy_set_window_size(policy, 0)` disables replay checking. Keep `str0m` for ICE/DTLS and route SRTP through `libsrtp`. This is the lowest-risk path.
2. Patch or fork `str0m` to expose a replay-check switch and the missing profiles.
3. Use `str0m` for ICE/DTLS only and write the SRTP/forwarding path around its keying material.
4. Extend the `srtp` crate (libsrtp2 bindings) with GCM and window size.

The spike must decide. Do not ship a bridge that silently rejects a stock client's profile.

Also spike the `mediasoup` Rust crate (ISC, C++ worker) on the same 6-participant scenario. It already has SVC and BWE. Keep it as a benchmark and fallback; do not let it replace the Rust-native path without an ADR.

## 5. Packet pipeline

### 5.1 Receive

```
UDP datagram
  → classify STUN | DTLS | RTP | RTCP
  → per-endpoint queue (bounded, drop-oldest for media)
  → parse RTP header once
  → SRTP decrypt in place
  → audio level / video parse
  → RTX untwine
  → duplicate terminate
  → NACK/RTX request generator
  → video quality layer lookup
  → conference route
```

Rules:

- Parse once. Store a borrowed header view plus the buffer.
- Do not allocate per packet.
- Do not take a lock per packet.
- Do not log per packet.
- Drop media under overload. Never grow an unbounded queue.

### 5.2 Forward

```
routing snapshot (ArcSwap)
  → per-receiver projection (accept/drop, rewrite)
  → per-receiver SRTP encrypt into a preallocated buffer
  → per-endpoint send queue
  → sendmmsg batch
```

Rules:

- One decrypt per ingress packet.
- N encryptions per receiver; this is unavoidable with per-receiver keys.
- Share the decrypted `Bytes` as `Arc` across receivers when the pipeline allows.
- Rewrite SSRC, sequence, timestamp, picture ID, and AV1 DD in place.
- Use a per-receiver cursor for sequence and picture IDs.
- Align keyframes with the allocation decision; do not switch layers mid-GOP.

### 5.3 Buffer pool

- Fixed-size buffers with headroom at the start and tailroom for SRTP tags.
- Pool per shard, never shared across cores.
- `Bytes`/`BytesMut` for ownership; `Arc<[u8]>` only at the fan-out boundary.
- Return buffers on drop, not via a GC or channel.
- Track allocation counts in debug builds.

## 6. Conference state

- One actor per conference owns membership, allocation, and routing.
- The packet path reads an immutable `RoutingSnapshot` via `arc-swap`.
- Updates come from the focus (Colibri2), the colibri WebSocket, and the allocator.
- The actor batches updates per tick. It does not run on every packet.
- Endpoint IDs are interned `u32` indices. No strings on the packet path.

## 7. Allocation and congestion control

- `BandwidthAllocator` port from upstream: LastN, selected sources, resolution constraints, stage view.
- BWE: transport-cc + delay-based estimator; consume with the 15% threshold.
- One timer wheel per shard for BWE, RR, REMB, keyframe budgets, and stats.
- Keyframe requests: rate-limited per receiver and per source; PLI first, FIR fallback.
- Do not run allocation per packet. Run it on changes and on a periodic tick.

## 8. Recording tap

- Tap point: after SRTP decrypt, before projection.
- A tap is optional per conference and per track.
- The tap is a bounded SPSC ring. If the recorder is slow, drop frames and record a gap; never backpressure live media.
- The recorder receives plaintext RTP with metadata: endpoint, source, SSRC, timestamp, keyframe.
- The recorder can record per-track or a selected program.
- The bridge exposes metrics: tap drops, tap lag, recorder health.

## 9. Module layout

```
crates/bridge/
  src/
    lib.rs
    config.rs
    transport/
      mod.rs        # str0m boundary
      demux.rs      # single-port / reuseport
      ice.rs
      dtls.rs
      srtp.rs
    rtp/
      packet.rs     # parsed view, header
      rewrite.rs
      extensions/
    pipeline/
      receive.rs
      forward.rs
      pool.rs
      queue.rs
    codec/
      vp8.rs
      vp9.rs
      av1.rs
      opus.rs
    projection/
      mod.rs
      vp8.rs
      vp9.rs
      av1.rs
    alloc/
      mod.rs
      last_n.rs
      bwe.rs
    conference/
      mod.rs
      routing.rs
      actor.rs
    record/
      tap.rs
    stats.rs
```

Crate boundaries:

- `bridge` depends on `proto`, `net`, `codec`, `shared`.
- `net` owns sockets, batching, and io_uring.
- `codec` owns codec parsing helpers.
- `focus` does not depend on `bridge`; they speak Colibri2 over XMPP.

## 10. Performance rules

1. Thread-per-core. No work stealing on the media path.
2. One buffer pool per core. No cross-core allocator contention.
3. `recvmmsg` batches of 32-64; `sendmmsg` batches of 32-64.
4. `UDP_GRO` on receive and `UDP_SEGMENT` on send where available.
5. `mimalloc` or `jemalloc`; benchmark both.
6. CPU pinning and NUMA awareness in deployment.
7. No async mutex on the media path.
8. No timers per packet.
9. No `String` on the packet path.
10. No `serde` on the packet path.

## 11. Tests

### Unit

- RTP parse/rewrite round-trip for VP8, VP9, AV1, Opus.
- SRTP profiles and duplicate sequence behavior.
- Projection accept/drop and rewrite continuity.
- Allocator LastN and constraint outcomes.
- Buffer pool ownership and reuse.

### Conformance

- Jitsi fixtures for Colibri2, Jingle, and colibri WebSocket.
- VP8/VP9/AV1 packet vectors from `analysis/fixtures/rtp/`.
- SRTP golden vectors.

### Integration

- Two stock browsers through the bridge.
- 6-participant meeting with simulcast and screen share.
- 100 endpoints with synthetic RTP.
- Packet loss, reorder, duplicate, and ICE restart.
- Recording tap with zero media loss at 1% loss.

### Benchmarks

- 1 Gbps echo with < 1 ms added latency.
- 100 endpoints, 3-layer simulcast, CPU per endpoint.
- p99 forwarding latency at 50k/100k/200k pps.
- Allocations per forwarded packet (target 0).

## 12. Acceptance gates

- Stock web and RN clients complete a 6-participant meeting.
- 100 synthetic endpoints for 10 minutes with < 10 ms p99 added latency.
- Zero allocations per forwarded packet in steady state.
- Recording tap drops no frames at 1% network loss.
- An ICE restart preserves media within 2 s.
- All six SRTP profiles decrypt; duplicate sequence numbers follow `R-mx-001`.

## 13. Open decisions

1. Mode A vs Mode B for the single-port demux.
2. `str0m` patch vs custom SRTP fast path.
3. Hardware SRTP/AES backend: `aws-lc-rs`, `ring`, or OpenSSL.
4. Recording tap: copy always, or zero-copy until the recorder is active.
5. Buffer pool size and queue depths per endpoint.
