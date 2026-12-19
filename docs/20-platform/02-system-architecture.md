# 02 — System Architecture and Data Flow

| Field | Value |
|---|---|
| Document | 20-platform/02-system-architecture |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | All modules |

## 1. Purpose

This document defines the system planes, the module map, the data flows, and the interfaces between modules. It is the map every implementation agent must share.

## 2. Planes

| Plane | Responsibility | Runtime |
|---|---|---|
| Signaling | XMPP, Jingle, Colibri2, conference control | `tokio`, XML, WebSocket |
| Meets media | WebRTC SFU, RTP forwarding, SRTP, BWE | Sans-IO + thread-per-core |
| Live studio | Host/guest meeting, program compositor | WebRTC SFU + GPU |
| Live ingest | WHIP, native MoQ, SRT, RTMP gateway | Thread-per-core QUIC + media |
| Live transcode | JIT ladder, codec adaptation, audio | GPU/CPU |
| Live distribution | Relay cluster, edge cache, fan-out, LL-HLS | Thread-per-core QUIC |
| Live control | Broadcast lifecycle, auth, tokens, viewer state | `tokio`, REST/gRPC |
| Chat/data | Chat, reactions, viewer count, moderation | `tokio`, WebSocket, Redis |
| Recording | Meeting recorder, live archive, VOD | Media mux + object store |
| Storage | Postgres, Redis, object store | External |
| Observability | Metrics, traces, logs, load tests | OpenTelemetry/Prometheus |

## 3. High-level diagram

### 3.1 Meets

```
┌──────────────┐        XMPP/WS, Jingle, Colibri2        ┌──────────────┐
│  RN / Web     │◄──────────────────────────────────────►│  xmpp        │
│  Jitsi SDK    │                                        │  (or Prosody)│
│               │◄────────── Jingle/Colibri ────────────►│  focus       │
│               │                                        └──────┬───────┘
│               │            WebRTC / SRTP                        │ Colibri2
│               │◄───────────────────────────────────────────────►│
└──────────────┘                                                ▼
                                                          ┌──────────────┐
                                                          │  bridge      │
                                                          │  SFU         │
                                                          └──────┬───────┘
                                                                 │
                                                          ┌──────▼───────┐
                                                          │  recorder    │
                                                          │  (optional)  │
                                                          └──────────────┘
```

### 3.2 Live

```
 Host RN / Desktop
   │  WHIP or native MoQ (phase 3/5)
   ▼
┌──────────────────────────────────────────────────────────────┐
│ Origin region                                                │
│  ┌────────────┐   ┌────────────┐   ┌────────────┐            │
│  │  ingest    │──►│ transcode  │──►│  archive   │──► S3      │
│  └─────┬──────┘   │ JIT ladder │   └────────────┘            │
│        │          └─────┬──────┘                             │
│        └────────────────┴──────────►┌────────────┐            │
│                                      │ core relay │            │
│                                      └──────┬─────┘            │
└─────────────────────────────────────────────┼────────────────┘
                                              │ cluster
                    ┌─────────────────────────┼─────────────────────────┐
                    ▼                         ▼                         ▼
              ┌───────────┐             ┌───────────┐             ┌───────────┐
              │ edge EU   │             │ edge US   │             │ edge APAC │
              │ relay     │             │ relay     │             │ relay     │
              └─────┬─────┘             └─────┬─────┘             └─────┬─────┘
                    │ MoQ/WebTransport        │                       │
                    ▼                         ▼                       ▼
               1M viewers                1M viewers                1M viewers
                    │
                    └── LL-HLS fallback via CDN
```

### 3.3 Control and chat

```
App ──REST/gRPC──► live-control ──► Postgres (broadcasts, users, policies)
  │                     │
  │                     ├──► Redis (live state, viewer counts, tokens)
  │                     └──► object store (thumbnails, archives)
  │
  └──WebSocket──────► chat service ──► Redis/NATS (fan-out, presence)
```

## 4. Module map

| Module | Responsibility | Depends on |
|---|---|---|
| `proto` | Shared XMPP/Jingle/Colibri models; live API types | none |
| `xmpp` | XMPP server, MUC, components | `proto`, `shared` |
| `focus` | Conference focus, Jingle, Colibri2 client | `proto`, `xmpp-client`, `shared` |
| `bridge` | SFU, RTP/SRTP, projection, BWE | `proto`, `net`, `codec` |
| `recorder` | Meeting RTP recorder, muxer, compositor | `bridge` tap, `codec`, `storage` |
| `live-control` | Broadcast lifecycle, tokens, viewer state | `auth`, `storage` |
| `live-ingest` | WHIP, MoQ ingest, SRT/RTMP gateway | `net`, `codec`, `auth` |
| `live-transcode` | JIT ladder, audio mix, codec probe | `codec`, `net` |
| `live-relay` | Core/edge relay, cache, cluster | `net`, `auth` |
| `live-hls` | HLS/CMAF export; LL-HLS via Xiu `hls`; CDN integration | `live-relay` |
| `live-archive` | Object-store recording and VOD | `storage`, `live-relay` |
| `live-studio` | Guest studio, compositor, program encoder | `bridge`/`live-ingest`, `codec` |
| `chat` | Chat, reactions, presence, moderation | `auth`, `storage` |
| `auth` | JWT, mTLS, grants, token minting | `shared` |
| `storage` | Postgres, Redis, S3 abstractions | external |
| `net` | UDP/QUIC/io_uring primitives, sockets | OS |
| `codec` | AV1/HEVC/H.264/Opus/AAC wrappers, probes | FFmpeg/SVT/GPU |
| `shared` | Config, errors, telemetry, IDs, time | none |
| `apps/*` | Thin binaries assembling modules | all |

## 5. Media path contracts

### 5.1 Meets

- `bridge::Transport` owns ICE/DTLS/SRTP. No other module touches the transport crate.
- `bridge::RtpPipeline` owns packet parsing, rewriting, projection, and send.
- `bridge::Allocator` owns LastN, constraints, and BWE consumption.
- `bridge::Conference` owns room state and immutable routing snapshots.
- `recorder` taps plaintext RTP after decrypt through a bounded, lossy tap. It must not backpressure the bridge.

### 5.2 Live

- `live-ingest::Ingest` accepts a publisher and produces a `Broadcast` with `Track`s.
- `live-transcode::Ladder` subscribes to a source and produces derivative tracks.
- `live-relay::Relay` routes `Broadcast`/`Track`/`Group` objects; it never parses codecs.
- `live-hls::Export` reads a broadcast and serves HLS/CMAF. LL-HLS partial segments are a separate packager (Xiu `hls` or an extension to `moq-hls`).
- `live-archive::Producer` writes tracks to object storage; `Consumer` serves them back.
- `live-control::Broadcast` owns lifecycle and tokens; it does not touch media.

## 6. Interface sketch

```rust
// Shared live types.
pub struct BroadcastId(pub Ulid);
pub struct TrackId { pub broadcast: BroadcastId, pub name: String }
pub struct Group { pub seq: u64, pub start: Timestamp, pub frames: Vec<Frame> }
pub struct Frame { pub ts: Timestamp, pub payload: Bytes, pub keyframe: bool }

// Ingest.
#[async_trait]
pub trait Ingest {
    async fn run(&mut self, token: IngestToken) -> Result<Publication>;
}

// Relay.
#[async_trait]
pub trait Relay {
    async fn publish(&self, broadcast: Broadcast) -> Result<()>;
    async fn subscribe(&self, track: TrackId) -> Result<Subscription>;
}

// Transcode.
#[async_trait]
pub trait Ladder {
    async fn run(&mut self, source: Subscription, output: Broadcast) -> Result<()>;
}

// Archive.
#[async_trait]
pub trait Archive {
    async fn record(&self, broadcast: Broadcast) -> Result<RecordingId>;
    async fn open(&self, id: RecordingId) -> Result<Broadcast>;
}
```

The traits are boundaries for testing and for swapping implementations. They are not a license to allocate per packet. Hot paths use concrete types.

## 7. Data stores

| Store | Data | TTL |
|---|---|---|
| Postgres | Users, broadcasts, policies, recordings metadata | permanent |
| Redis | Live sessions, viewer counts, tokens, chat presence, rate limits | seconds to hours |
| Object store | Live archives, meeting recordings, thumbnails, HLS segments | policy |
| Relay RAM cache | Latest groups per track, per edge | seconds to minutes |

## 8. Failure domains

| Failure | Behavior |
|---|---|
| Ingest disconnect | The publisher reconnects with a new identity. Broadcast restarts; viewers re-request. |
| Transcode worker dies | The ladder restarts from the last keyframe; viewers switch to the source rendition meanwhile. |
| Core relay dies | Edge relays fail over to the standby core; subscriptions resume from the last missing frame. |
| Edge relay dies | Clients reconnect to another edge through DNS/anycast; MoQ identity resumes. |
| Control plane dies | Existing media keeps flowing; new broadcasts and tokens fail until recovery. |
| Chat service dies | Media continues; chat degrades; clients show a banner. |
| Archive dies | Live continues; replay is delayed; a repair job re-records from relay cache if retained. |
| Storage dies | Live continues; archive/recording fails; alert. |

## 9. Deployment roles

| Role | Runtime | Scaling |
|---|---|---|
| `meets-signaling` | `focus` + Prosody or `xmpp` | CPU/connection |
| `meets-bridge` | `bridge` | CPU/UDP; one per 25-100 endpoints |
| `live-origin` | ingest + transcode + archive + core relay | per broadcast; GPU |
| `live-edge` | edge relay + HLS export | per region; QUIC connections |
| `live-control` | REST/gRPC | stateless |
| `live-chat` | WebSocket | sharded by room |
| `recorder` | per meeting or pool | CPU/GPU |

## 10. Build and run modes

One binary, `jitsi-rust`, with subcommands:

```
jitsi-rust meets-bridge     --config bridge.toml
jitsi-rust meets-focus      --config focus.toml
jitsi-rust live-origin      --config origin.toml
jitsi-rust live-edge        --config edge.toml
jitsi-rust live-control     --config control.toml
jitsi-rust live-chat        --config chat.toml
jitsi-rust recorder         --config recorder.toml
```

Each role can also ship as its own binary for deployment. The unified binary keeps the build and test surface small.

## 11. Acceptance gates

- A diagram test: every module in the map has an owner and a document.
- An integration test: stock web client + RN client complete a meeting through `focus` + `bridge` + Prosody.
- An integration test: RN host publishes, RN viewer watches via MoQ, and the same broadcast plays via LL-HLS.
- A failure test: kill each role and verify the documented behavior.

## 12. Open decisions

1. Is `xmpp` in-process with `focus`, or separate services?
2. Is the live origin one process or separate ingest/transcode/archive processes?
3. Is the edge relay a fork of `moq-relay` or a wrapper around it?
4. Is LL-HLS exported at the edge, the core, or a separate packager?
5. Is the chat service a separate deployment from live control?
