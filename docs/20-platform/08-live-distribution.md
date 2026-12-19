# 08 — Live Distribution, Relay Cluster, and Edge

| Field | Value |
|---|---|
| Document | 20-platform/08-live-distribution |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `live-relay`, `live-hls`, CDN, edge network |

## 1. Purpose

This document defines how one broadcast reaches 1,000,000 viewers. It covers the MoQ relay cluster, edge caching, fan-out, QUIC/WebTransport, LL-HLS fallback, and capacity.

## 2. Core model

```
Publisher → ingest → origin relay
                         │
                         ├── archive
                         └── core relay cluster
                                  │
                    ┌─────────────┼─────────────┐
                    ▼             ▼             ▼
                 edge EU       edge US       edge APAC
                    │             │             │
                    ▼             ▼             ▼
                 viewers       viewers       viewers
```

- The origin relay is the authoritative source for the broadcast.
- Core relays aggregate and cache across regions.
- Edge relays terminate viewer connections and fan out.
- One upstream subscription per track per relay serves all local viewers.
- The relay never parses media.
- The relay caches the latest groups, not the whole stream.

This is the user's design: the server shares frames/buffers with CDN edges; viewers connect to the nearest edge.

## 3. Why MoQ relays are the right edge

- **Decoupled from codecs**: the relay forwards immutable objects.
- **Dedup**: one upstream fetch serves many viewers.
- **Cache**: late joiners start at the latest group.
- **Priority**: subgroups let the edge drop enhancement layers under congestion.
- **Pull-based**: an edge only pulls when a viewer subscribes; unused tracks cost nothing.
- **QUIC**: no TCP head-of-line blocking; connection migration; TLS 1.3.
- **WebTransport**: browser-compatible; WebSocket fallback where needed.

## 4. Relay topology

### 4.1 Roles

| Role | Function | Placement |
|---|---|---|
| Origin relay | Authoritative broadcast source; receives from ingest | Origin region |
| Core relay | Aggregates regions; caches; routes | 2-3 regions |
| Edge relay | Terminates viewers; large fan-out | Many PoPs |
| HLS export | Serves HLS/CMAF to CDN; LL-HLS via Xiu `hls` | Edge or separate |
| Archive | Writes tracks to object store | Origin |

### 4.2 Links

- Edge → core links are marked `upstream` so edges do not transit between cores.
- Core ↔ core links form a mesh or chain with link costs.
- Use `?cost=N` to prefer cheap links.
- Use mTLS for cluster links.
- Use JWT for client auth.
- Use `moq-relay` clustering: hop lists, identity/epoch, failover, route selection.
- Topology is static from config or dynamic from an API.

### 4.3 Anycast and DNS

- Viewers resolve `live.example.com` to the nearest edge via anycast or GeoDNS.
- QUIC connection IDs and TLS SNI identify the broadcast; no per-viewer IP affinity is required.
- If an edge fails, the client reconnects and gets another edge.
- Keep the broadcast identity stable across edges.

## 5. Broadcast naming

```
live/<broadcast-id>/<track>
```

Examples:

```
live/01J.../video-1080p-av1
live/01J.../video-720p-av1
live/01J.../video-480p-h264
live/01J.../audio-opus
live/01J.../catalog
live/01J.../captions
live/01J.../chat
```

The catalog (`hang`) describes codecs, renditions, sync interval, timeline, and priorities.

## 6. Subscriber flow

1. Viewer authenticates and gets a playback token.
2. Viewer resolves the nearest edge.
3. Viewer opens a QUIC/WebTransport session.
4. Viewer subscribes to the catalog track.
5. Viewer selects a rendition and an audio track.
6. Edge relay pulls from core if it does not have the track.
7. Edge caches the latest groups and forwards frames.
8. Viewer switches rungs on bandwidth or user action.
9. Viewer disconnects; edge drops the subscription when the last viewer leaves.

Rules:

- A new viewer starts at the latest group boundary (keyframe).
- A viewer may request a DVR window if the archive/relay cache supports it.
- A viewer may subscribe audio-only.
- A viewer never receives a track it did not request.
- A viewer's token is scoped to the broadcast and role.

## 7. Caching

- Cache the latest N groups per track at the edge.
- Cache the catalog at every relay.
- Cache key: broadcast + track + group.
- Evict oldest groups first.
- Keep a short DVR window if the product requires seek-back.
- Never cache across broadcasts.
- Do not cache encrypted per-viewer data; MoQ objects are shared.

Sizing:

- 1080p30 at 4 Mbps: ~15 MB per 30 s.
- 720p30 at 2 Mbps: ~7.5 MB per 30 s.
- A 30 s DVR window for 6 tracks is ~50 MB per broadcast per edge.
- A 5 min window is ~500 MB; size the cache deliberately.

## 8. Priority and congestion

- Use subgroups: base layer first, enhancement layers later.
- Under congestion, drop the highest subgroup before the base.
- Audio has higher priority than video enhancement.
- The player chooses the rung; the edge enforces object priority.
- Use per-viewer flow control to avoid one slow viewer affecting others.
- Use QUIC stream limits and datagram priorities.
- Do not buffer unboundedly at the edge.

## 9. LL-HLS fallback

- `moq-hls` exports the same broadcast as HLS/CMAF. It does **not** implement LL-HLS partial segments, blocking reload, or preload hints.
- For true LL-HLS, use Xiu's `hls` crate (MIT, LL-HLS/CMAF, blocking reload, `EXT-X-PRELOAD-HINT`, delta updates) or extend `moq-hls`.
- Put a CDN in front for scale and cache.
- Segment duration: 1-2 s; part duration: 200-500 ms for LL-HLS.
- Target latency: 2-5 s for LL-HLS; 3-8 s for standard HLS.
- Use the same codecs where possible; H.264/AAC are the safest fallback.
- The multivariant playlist lists the rungs.
- Signed URLs and token auth apply at the CDN edge.
- The HLS path is independent of MoQ; a MoQ outage must not take down HLS.

## 10. WHEP / WebRTC viewers

- Optional for low-latency web viewers that cannot use MoQ.
- `moq-webrtc` can export a broadcast via WHEP.
- This is an SFU-like path; use it for a small VIP tier, not 1M.
- It terminates ICE/DTLS/SRTP at the edge.
- Do not use it as the primary mass path.

## 11. Capacity model

### 11.1 Edge

Assume one edge relay handles 50,000 concurrent viewers per 8-core node (verify). 1M viewers need at least 20 nodes, plus 2x headroom for failover and spikes: 40 nodes across 3+ regions.

Measure:

- QUIC connections per core.
- Packets per second per core.
- Cache memory per broadcast.
- Fan-out copies per packet.
- CPU per 1,000 viewers.

### 11.2 Egress

At 1 Mbps average per viewer, 1M viewers = 1 Tbps. At 0.5 Mbps AV1 = 500 Gbps. At 64 kbps audio-only = 64 Gbps.

The edge must be placed close to viewers to reduce transit cost. Use CDN/ISP peering where possible.

### 11.3 Origin

- One ingest and one transcode ladder per broadcast.
- Two origins for redundancy.
- Core relays fan out to edges.
- Archive writes are asynchronous.

## 12. Monitoring

- Viewers per edge, per track, per rung.
- Join time, first-frame time, rebuffer ratio.
- Edge upstream bytes vs downstream bytes (dedup ratio).
- Cache hit ratio for group requests.
- QUIC connection errors, handshake failures, migration events.
- Packet loss, RTT, delivery delay.
- Token failures, auth errors.
- HLS segment latency and 404/500 rates.
- Cost per viewer-hour.

## 13. Failure handling

| Failure | Behavior |
|---|---|
| Edge dies | Clients reconnect to another edge; HLS CDN continues. |
| Core dies | Edges fail over to standby; resume at the last missing group. |
| Origin dies | Standby origin takes over; viewers see a short gap. |
| Cache miss | Edge pulls from core; if unavailable, retry/backoff. |
| Token expired | Player refreshes; session continues if the grant allows. |
| DDoS | CDN/anycast absorbs; rate limits; drop abusive sessions. |
| Broadcast ends | Edge lingers for a short tail; then evicts. |

## 14. Module layout

```
crates/live-relay/
  src/
    lib.rs
    config.rs
    route.rs
    cache.rs
    session.rs
    cluster.rs
    auth.rs
    metrics.rs
crates/live-hls/
  src/
    lib.rs
    export.rs
    playlist.rs
    cmaf.rs
    cdn.rs
```

Fork or wrap `moq-relay` and `moq-hls`. Reuse their wire, cache, cluster, auth, and HLS logic. Add our control integration, metrics, and deployment defaults. For LL-HLS, use Xiu `hls` or add partial segments to `moq-hls`.

## 15. Tests

- 10k simulated viewers per edge; 100k across 10 edges.
- 1M simulated viewers across 20+ edges (scaled-down clients).
- Edge kill and reconnect.
- Core kill and failover.
- Cache miss and DVR seek.
- Token expiry and refresh.
- HLS fallback from a MoQ failure.
- Network loss, delay, and reorder.
- Dedup ratio and upstream bytes.
- Cost report.

## 16. Acceptance gates

- A viewer connects to the nearest edge and starts in < 1 s p95.
- One upstream subscription serves 10k local viewers.
- Edge kill causes < 2 s interruption.
- HLS fallback works when MoQ is blocked.
- 1M simulated viewers pass at 10% scale with linear extrapolation.
- Cost per viewer-hour is within budget.

## 17. Open decisions

1. Self-host the global edge, or use Cloudflare MoQ/moq.pro?
2. Is LL-HLS required at launch?
3. Is WHEP required for web viewers?
4. What is the DVR window?
5. What is the per-edge connection target?
6. Is multi-region required at launch or phase 5?
