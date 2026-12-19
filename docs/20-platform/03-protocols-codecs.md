# 03 — Protocol and Codec Decisions

| Field | Value |
|---|---|
| Document | 20-platform/03-protocols-codecs |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | Meets, live ingest, transcode, distribution, RN client |

## 1. Purpose

This document records the protocol and codec decisions. It explains why each choice is right for the product, and what to reject. Agents must not invent a new media protocol.

## 2. Meets protocol

Meets keep the Jitsi wire surface:

- XMPP over WebSocket or BOSH.
- Jingle for session negotiation.
- Colibri2 for bridge control.
- WebRTC for media: ICE, DTLS-SRTP, RTP/RTCP, SCTP data channels.
- TURN for NAT traversal.

Reason: stock Jitsi clients must work. The Jitsi stack is mature, and the RN SDK already speaks it.

Rules:

1. No wire change for meets.
2. No custom media protocol for meets.
3. TURN stays external (`coturn`) or becomes an embedded TURN module later. Do not rewrite it early.
4. The bridge may optimize internals freely as long as the wire and behavior stay compatible.

## 3. Live protocol

### 3.1 Decision

Use **MoQ (Media over QUIC)** as the primary live protocol.

- Ingest: **WHIP** (RFC 9725) first; native MoQ ingest second; **SRT** fallback.
- Distribution: **MoQ over QUIC/WebTransport**.
- Compatibility fallback: **HLS/CMAF** exported from the same broadcast. True **LL-HLS** (partial segments, blocking reload, preload hints) needs Xiu's `hls` crate or an extension to `moq-hls`; see `19-open-source-research.md`.
- External encoder gateway: **RTMP** ingest only, never the primary path.
- Control/chat: **WebSocket + REST** first; **MoQ JSON** optional later.

### 3.2 Why MoQ

MoQ matches the product design:

- One publisher, many subscribers.
- A relay caches and fans out immutable objects.
- One upstream subscription serves thousands of downstream viewers.
- Sub-second latency and CDN scale at the same time.
- The relay does not parse media, so it is cheap and codec-agnostic.
- It supports audio-only and video-only subscriptions, which matters for a 1M podcast audience.
- It supports priorities and subgroups, so a congested viewer can drop enhancement layers before the base layer.
- It runs over QUIC, which has no TCP head-of-line blocking and supports connection migration.
- It has a Rust implementation (`moq-dev/moq`) with relay, transcode, archive, HLS, WebRTC, SRT, RTMP, and FFI bindings.

MoQ data model:

- **Broadcast**: a discoverable collection of tracks.
- **Track**: a named stream, split into groups.
- **Group**: an independently decodable chunk, usually a GOP.
- **Frame/Object**: a timed payload.
- **Relay**: caches and forwards objects without parsing them.
- **Subgroup**: a priority lane inside a group; lower IDs are higher priority.

### 3.3 Why not the alternatives

| Option | Verdict | Reason |
|---|---|---|
| WebRTC SFU for 1M viewers | Reject for mass delivery | Per-viewer ICE/DTLS/SRTP state and encryption; no commodity CDN; cost grows linearly with viewers. |
| RTMP for distribution | Reject | TCP head-of-line blocking; stateful connections; not CDN-friendly; legacy. |
| WebSocket binary framing | Reject for media | TCP head-of-line blocking; no CDN cache; fine for control/chat. |
| Raw QUIC custom protocol | Reject | MoQ already standardizes pub/sub, caching, priorities, and relays. Do not invent. |
| LL-HLS only | Accept as fallback | Mature and CDN-friendly, but 2-5 s latency and stateful playlist workarounds. |
| SRT for distribution | Reject | Designed for contribution, not browser/native fan-out. Keep for ingest fallback. |
| HLS/DASH only | Fallback only | Scale is proven; latency is too high for the interactive tier. |

### 3.4 MoQ maturity risk

MoQ is young. Cloudflare runs a global MoQ relay network in tech preview; multi-vendor production is still arriving. The platform must ship dual-stack:

1. MoQ for RN/native clients and low-latency web.
2. LL-HLS for compatibility and as a CDN fallback.
3. Both are produced from the same broadcast and archive.

A viewer must be able to fall back automatically:

- Try MoQ/WebTransport.
- On failure, use LL-HLS.
- On failure, show a retry with backoff.

### 3.5 Ingest decision

| Ingest | Use | Notes |
|---|---|---|
| WHIP | Phase 3 primary | RFC 9725; browser/RN WebRTC; one HTTP POST + PATCH trickle; no RTMP. |
| Native MoQ | Phase 5 primary | `moq-video` capture/encode + `moq-ffi`; H.264/H.265 today, AV1 encode is a phase-5 module; no ICE/TURN. |
| SRT | Fallback | Reliable UDP; good on lossy networks; requires a native module or desktop encoder. |
| RTMP | Gateway only | OBS/external encoders; terminate at the edge and convert to MoQ. |
| RTSP | Gateway only | Cameras and hardware encoders. |
| HLS import | Gateway only | Ingest an existing HLS stream; not for low latency. |

## 4. Codec policy

### 4.1 Video

Priority order:

1. **AV1** — best compression. 30-50% fewer bits than H.264, roughly 20-30% fewer than HEVC at equal quality. Royalty-free. Best for the 1M audience because egress dominates cost.
2. **HEVC/H.265** — very good compression, hardware on Apple and many Android devices. Licensing is a concern; keep it as a fallback, not the only tier.
3. **H.264** — universal decode, hardware everywhere, highest bitrate. The safety net.
4. **VP9/VP8** — WebRTC compatibility for stock Jitsi clients. Not a primary live codec.

Telegram lessons:

- `tgcalls` uses AV1 via **SVT-AV1**, caps AV1 at **30 fps**, and falls back to **H.265/H.264** when the AV1 encoder fails.
- It gates AV1 sending by device power state.
- Group calls use H.264 simulcast in the test harness; AV1 is used for screen sharing and capable paths.
- It supports H.264, H.265, VP8, VP9, AV1, AAC, MP3, Opus.

Current library envelope:

- `moq-video` encodes **H.264 and H.265** only. Its design note leaves AV1 encode out because no hardware AV1 encoder is wired and `rav1e` is too slow for real-time.
- `moq-transcode` outputs H.264/H.265 rungs and can decode AV1 sources.
- Therefore AV1 is the **target** codec, not the launch codec. P3/P4 ship H.264/H.265; P5 adds AV1 encode via NVENC AV1 or SVT-AV1.

Adopt these rules:

1. **AV1 is the preferred live codec** when the client can encode/decode it and the device is not power/thermal limited.
2. **30 fps cap for AV1** on mobile and battery-powered devices.
3. **Automatic fallback** to HEVC, then H.264, on encoder failure or unsupported decoder.
4. **Power/thermal gate**: pause AV1 when the device is in low-power mode or thermally throttled; resume on keyframe.
5. **Hardware first**: NVENC, VideoToolbox, Media Foundation, MediaCodec. Software SVT-AV1 only on the server or when quality outweighs CPU.
6. **No codec without a fallback rung.** Every broadcast publishes at least one H.264 rendition for compatibility.

### 4.2 Rendition ladder

For a 1080p30 podcast:

| Rung | Codec | Resolution | FPS | Bitrate (target) |
|---|---|---|---|---|
| 0 | AV1 | 1080p | 30 | 2.5-4.0 Mbps |
| 1 | AV1 | 720p | 30 | 1.2-2.0 Mbps |
| 2 | AV1 | 480p | 30 | 0.5-0.9 Mbps |
| 3 | AV1 | 360p | 30 | 0.25-0.45 Mbps |
| 4 | Opus | audio | — | 64-128 kbps |
| Fallback | H.264 | 720p/480p | 30 | 1.5-2.5 / 0.6-1.0 Mbps |

Phase note: the AV1 rungs are the P5 target. For P3/P4, publish H.264/H.265 rungs and keep the AV1 rung in the catalog only when an AV1 encoder is active.

Rules:

- Use **JIT transcode**: encode a rung only when a viewer requests it.
- One decode per source; all rungs share it.
- Group boundaries align across rungs (same GOP).
- The top rung may be the source itself (no transcode) if codec and resolution match.
- The ladder is per broadcast, not per viewer. The player selects a rung.
- Audio is a separate track; audio-only viewers do not subscribe to video.

### 4.3 Audio

- **Opus** is the primary codec: 48 kHz, 20 ms frames, stereo for podcasts, mono for speech.
- Use in-band FEC and DTX where appropriate. Do not enable DTX for music.
- Bitrate: 64 kbps mono speech, 96-128 kbps stereo podcast, 128-192 kbps music.
- **AAC-LC** is the HLS fallback. Use HE-AAC for low-bitrate audio if the CDN/player matrix supports it.
- For meetings, stock Jitsi uses Opus; keep it.
- Audio mixing for a guest studio must be sample-accurate and avoid clipping. Use a proper mixer with per-participant gain and a limiter.

### 4.4 Codec capability detection

The client reports:

- Supported decode codecs and profiles.
- Hardware decode availability.
- Hardware encode availability.
- Power state and thermal state.
- Max resolution and frame rate.
- Screen size and HDR support.

The server uses this to choose:

- The ingest codec for the host (AV1 if hardware/power, else HEVC, else H.264).
- The ladder rungs offered to each viewer.
- The fallback track when a decoder fails.

Do not use the user agent as the only signal. Use capability probing and a cached device profile.

## 5. Protocol mapping

### 5.1 Meets

```
Client ── XMPP/WS ──► xmpp / Prosody
Client ── Jingle ───► focus
Client ── Colibri2 ─► focus ──► bridge
Client ── WebRTC ───► bridge
Client ── colibri WS ► bridge
```

### 5.2 Live

```
Host ── WHIP/MoQ ──► ingest
Ingest ── MoQ ─────► origin relay
Origin relay ──────► transcode (JIT)
Transcode ── MoQ ──► origin relay
Origin relay ──────► archive (S3)
Origin relay ──────► core relay cluster
Core relay ────────► edge relay cluster
Edge relay ────────► viewers (MoQ/WebTransport)
Edge relay ────────► LL-HLS export ──► CDN ──► viewers
```

## 6. Protocol invariants

1. No media over TCP for live distribution.
2. No RTMP for the primary live path.
3. No per-viewer SFU encryption for mass delivery.
4. No media parsing in the relay.
5. No blocking calls on the media path.
6. No unbounded queues.
7. No codec without a fallback.
8. No protocol change that breaks stock Jitsi clients.
9. No custom cryptography. Use TLS 1.3, QUIC, DTLS-SRTP, and standard SRTP.
10. No unauthenticated ingest or playback.

## 7. Implementation tasks

### Protocol

- [ ] Define the live control API and token claims.
- [ ] Define the MoQ broadcast naming scheme: `live/<broadcast-id>/<track>`.
- [ ] Define the hang catalog fields: codecs, renditions, sync interval, timeline.
- [ ] Define the LL-HLS export naming and token scheme.
- [ ] Define the WHIP endpoint and auth flow.
- [ ] Define the SRT/RTMP gateway contract.

### Codec

- [ ] Implement capability probing for RN (AV1/HEVC/H.264 encode/decode, hardware, power).
- [ ] Implement encoder selection with fallback and power gating.
- [ ] Implement the AV1 30 fps cap and keyframe-on-resume.
- [ ] Implement the server JIT ladder with group alignment.
- [ ] Implement Opus/AAC audio paths and the mixer.
- [ ] Implement codec conformance fixtures for AV1, HEVC, H.264, Opus, AAC.

## 8. Acceptance gates

- A stock Jitsi client completes a meeting with no protocol change.
- P3/P4: an RN host publishes H.264 or H.265; an RN viewer decodes it; an old viewer falls back to H.264.
- P5: an RN host publishes AV1; an RN viewer decodes AV1; an old viewer falls back to H.264.
- A viewer with only H.264 support watches the same broadcast.
- An audio-only viewer consumes less than 1/10 of the video bitrate.
- A MoQ viewer and an HLS viewer watch the same broadcast with less than 2 s difference in content time.
- A power-limited device switches from AV1 to HEVC/H.264 without a visible stall.
- A failed AV1 encoder falls back within one keyframe interval.

## 9. Open decisions

1. Is AV1 required at launch, or is HEVC/H.264 acceptable for v1?
2. Is HEVC licensing acceptable for the product?
3. Is 4K required for podcasts, or is 1080p30 enough?
4. Is 60 fps required for screen sharing or gaming content?
5. Is Opus-in-HLS required, or is AAC-only acceptable for the HLS fallback?
6. Is MoQ native ingest required at launch, or is WHIP enough?
7. Is SRT ingest required for hardware encoders at launch?
