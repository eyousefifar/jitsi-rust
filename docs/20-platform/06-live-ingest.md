# 06 — Live Ingest

| Field | Value |
|---|---|
| Document | 20-platform/06-live-ingest |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `live-ingest`, RN host app, `live-origin` |

## 1. Purpose

This document defines how the host stream enters the platform. It covers WHIP, native MoQ ingest, SRT and RTMP gateways, authentication, reconnection, and redundancy.

## 2. Ingest options

| Ingest | Phase | Direction | Use |
|---|---|---|---|
| WHIP | 3 | WebRTC over HTTP | RN and browser hosts; fast integration |
| Native MoQ | 5 | MoQ over QUIC | Best performance; no ICE/TURN; native module |
| SRT | 4 | UDP | Hardware encoders, unreliable networks |
| RTMP | 4 | TCP | OBS and external encoders; gateway only |
| RTSP | later | TCP/UDP | Cameras; gateway only |

## 3. WHIP ingest

WHIP is RFC 9725. It is a single HTTP POST with an SDP offer; the answer returns the resource URL. ICE trickle uses PATCH. DELETE ends the session.

### 3.1 Flow

```
POST /whip/v1/live/{broadcast-id}
Authorization: Bearer <ingest-token>
Content-Type: application/sdp

<offer>
  ↓
201 Created
Location: /whip/v1/live/{broadcast-id}/{session-id}
<answer>
  ↓
PATCH /whip/v1/live/{broadcast-id}/{session-id}
<ICE candidate>
  ↓
DELETE /whip/v1/live/{broadcast-id}/{session-id}
```

### 3.2 Server requirements

- Accept one audio track and one video track.
- Negotiate Opus, AV1, HEVC, H.264, VP8, VP9.
- Support trickle ICE and ICE restart.
- Bind one UDP media port per shard; advertise the public address.
- Use `str0m` for ICE/DTLS/SRTP.
- Map the WHIP session to one publisher identity and one broadcast.
- A reconnect with the same broadcast ID replaces the stale session.
- Reject a second publisher unless the broadcast is configured for takeover.
- Enforce auth before SDP processing.
- Limit the SDP size and the number of candidates.

### 3.3 Media handling

- Decrypt SRTP once.
- Repacketize into MoQ groups/frames.
- Do not decode on ingest.
- Preserve codec payloads byte-for-byte.
- Derive group boundaries from keyframes (RTP marker + codec keyframe detection).
- Timestamp normalization: use RTP timestamps and a clock, or the hang catalog clock.
- Detect codec from the payload type and SDP.

### 3.4 Publisher identity

- Each WHIP session gets a new publisher identity.
- A reconnect while the old session lingers replaces it at the first keyframe.
- The broadcast ID is stable; the publisher identity changes.
- Viewers follow the broadcast, not the session.

## 4. Native MoQ ingest

Native MoQ removes WebRTC from the first mile:

- The host capture stack uses `moq-video` (AVFoundation, Camera2/MediaCodec, Media Foundation, V4L2).
- Encode uses hardware first, then software.
- Publish uses `moq-net`/`hang` over QUIC.
- No SDP, ICE, TURN, DTLS-SRTP.
- The host dials the nearest relay over QUIC; NAT traversal is outbound, so no TURN.
- The RN app uses a Nitro module over `moq-ffi` / `libmoq`.

### 4.1 Why it is faster

- One protocol from ingest to edge.
- No SDP/ICE setup.
- No SRTP double encryption at ingest and distribution.
- Native capture and encode on the device.
- Codec and bitrate control are direct.
- The publisher can pause unused renditions.

### 4.2 Native module contract

```
open(url, token) -> Session
publishCamera(config) -> Track
publishScreen(config) -> Track
setBitrate(track, bps)
setCodec(track, codec)
setPowerState(low)
close()
```

The module emits:

```
connected
disconnected
track.stats
encode.error
thermal.warning
```

### 4.3 Phase plan

- Phase 3: WHIP to validate the product.
- Phase 5: native MoQ ingest for RN performance and codec control.
- Keep WHIP as a fallback and for browser hosts.

## 5. SRT ingest

SRT is a reliable UDP protocol with ARQ and encryption. It is good for lossy networks and hardware encoders.

- Terminate SRT in a gateway.
- Demux MPEG-TS.
- Extract H.264/HEVC/AV1 and AAC/Opus.
- Republish into MoQ.
- Preserve timestamps and keyframes.
- Support latency configuration; default 120-200 ms.
- Do not transcode unless the codec is incompatible with the ladder.

## 6. RTMP gateway

RTMP is supported only for external encoders such as OBS.

- Terminate RTMP in a gateway.
- Accept H.264 + AAC (the common OBS pair).
- Republish into MoQ.
- Transcode to AV1 only if the ladder requires it; prefer passing H.264 through.
- Do not use RTMP for viewers.
- Close the session cleanly on `deleteStream`.

## 7. Authentication and authorization

- Ingest token: short-lived JWT with `broadcast_id`, `role=host`, `can_publish=true`.
- Token is bound to the broadcast and the user.
- One active publisher per broadcast unless takeover is enabled.
- A takeover token can replace a stale publisher.
- Rate limit connection attempts per user and per IP.
- Reject unknown broadcast IDs before allocating media state.

## 8. Reconnection and redundancy

### 8.1 Reconnect

- The client retries with exponential backoff and jitter.
- The new session uses a new publisher identity.
- The broadcast continues; viewers may see a short gap.
- The archive records a gap marker.

### 8.2 Redundant ingest

For high-value broadcasts:

- The host publishes to two ingest regions, or a backup encoder publishes the same program.
- The origin uses one identity per publisher; a takeover is a new epoch.
- Edge relays fail over from the primary to the backup at the first missing group.
- The control plane exposes "primary" and "backup" ingest URLs.

### 8.3 Failure behavior

| Failure | Behavior |
|---|---|
| Ingest node dies | Client reconnects to another ingest; broadcast restarts. |
| Network blip | WHIP ICE restart or MoQ reconnect; resume from keyframe. |
| Codec failure | Encoder falls back AV1 → HEVC → H.264. |
| Auth expiry | The session continues until the token's media grant expires; reconnect requires a new token. |
| Duplicate publisher | Reject unless takeover; log and alert. |

## 9. Ingest pipeline

```
Socket / HTTP
  → auth
  → ICE/DTLS/SRTP (WHIP) or QUIC (MoQ)
  → depacketize
  → keyframe/group detection
  → hang catalog
  → MoQ publish
  → origin relay
```

Rules:

- No decode on ingest.
- No transcode on ingest unless the codec is unsupported by the ladder.
- No unbounded queue.
- Drop late frames before dropping audio.
- Keep the last keyframe for a fast join.
- Publish the catalog before the first frame or at the first keyframe.

## 10. Module layout

```
crates/live-ingest/
  src/
    lib.rs
    whip.rs
    moq.rs
    srt.rs
    rtmp.rs
    auth.rs
    depacketize.rs
    group.rs
    publisher.rs
    stats.rs
```

## 11. Tests

- WHIP publish from a browser and from RN.
- WHIP ICE restart.
- WHIP duplicate publisher rejection and takeover.
- Native MoQ publish from a test client.
- SRT and RTMP gateway with ffmpeg.
- Codec pass-through: AV1, HEVC, H.264, Opus, AAC.
- Network loss and reconnect.
- Auth: expired, wrong broadcast, wrong role.
- 100 concurrent ingests per origin.

## 12. Acceptance gates

- A stock RN host publishes over WHIP and viewers receive.
- A native MoQ host publishes with AV1 and viewers receive.
- A reconnect resumes within 2 s.
- A duplicate publisher is rejected; a takeover succeeds.
- SRT and RTMP gateways publish into the same broadcast model.
- No decode or transcode on the ingest path.

## 13. Open decisions

1. Is WHIP enough for launch, or is native MoQ required?
2. Is SRT required for hardware encoders at launch?
3. Is RTMP required for OBS at launch?
4. Is redundant ingest required for all broadcasts or only paid/high-value ones?
5. Is one active publisher per broadcast enough?
