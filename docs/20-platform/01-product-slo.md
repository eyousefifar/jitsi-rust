# 01 — Product, Scale, and SLOs

| Field | Value |
|---|---|
| Document | 20-platform/01-product-slo |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | Product, architecture, capacity, all modules |

## 1. Product modes

### M1 — One-to-one call

Two people, full duplex audio and video. The clients negotiate P2P over Jingle. TURN is available. The server carries signaling only. The SFU is the fallback when P2P fails.

### M2 — Group meeting

Three to a few hundred participants. Every participant may send audio and video. The SFU forwards selected streams. The focus owns the conference. Chat, mute, screen share, lobby, and recording are available.

### M3 — Live podcast (solo)

One host. The host camera and microphone are the program. The audience is receive-only. The target is 1,000,000 concurrent viewers.

### M4 — Live podcast with guests

One host plus one or two guests. Guests are interactive participants in a small studio. The audience receives a composed program: host and guests in a controlled layout, mixed audio, overlays, captions.

### M5 — Meeting recording and replay

A meeting is recorded from the server. The recording is available as a replay. Optional live stream to an external RTMP/WHIP destination.

### M6 — Live replay and VOD

A live broadcast is archived. The replay is available immediately after the broadcast ends, and optionally as a DVR window during the broadcast.

## 2. Scale targets

| Dimension | MVP | Target | Stretch |
|---|---|---|---|
| Concurrent live viewers | 10,000 | 1,000,000 | 10,000,000 |
| Concurrent meetings | 1,000 | 10,000 | 100,000 |
| Participants per meeting | 6 | 100 | 250 |
| Participants per bridge | 25 | 100 | 250 |
| Live host + guests | 1 | 3 | 5 |
| Live latency, MoQ tier | < 1 s | 300-500 ms | 200 ms |
| Live latency, LL-HLS tier | < 5 s | 3-4 s | 2 s |
| Meeting join time p95 | 2 s | 1 s | 500 ms |
| Recording start p95 | 10 s | 5 s | 2 s |

The 1M target is a design requirement, not a launch requirement. The architecture must reach it by adding edge capacity, not by redesigning the protocol.

## 3. SLOs

### 3.1 Meets

| Metric | Target | Measurement |
|---|---|---|
| Join success | 99.9% | Client event + server log |
| Join time p95 | < 1 s | Client timestamp, conference IQ to media |
| Media setup p95 | < 2 s | Jingle offer to first RTP |
| Forwarding latency p99 | < 10 ms added | Synthetic RTP loopback |
| Packet loss concealment | No visible stall at 3% loss | Chaos test |
| CPU per 100 endpoints | < 1 core per 25 endpoints | Bridge benchmark |
| Allocations per forwarded packet | 0 steady state | Allocation counter |
| Meeting recording gaps | 0 frames lost at 1% loss | Recorder test |

### 3.2 Live

| Metric | Target | Measurement |
|---|---|---|
| Start live p95 | < 2 s | Control API to first viewer frame |
| Viewer join p95 | < 1 s | Player connect to first frame |
| Glass-to-glass p95, MoQ | < 1 s | Encoded timestamp to display |
| Glass-to-glass p95, LL-HLS | < 5 s | Segment timestamp to display |
| Rebuffer ratio | < 1% of watch time | Player telemetry |
| Delivery success | 99.9% of sessions | Edge logs |
| Concurrent viewers | 1,000,000 | Load test at 10% scale, extrapolate |
| Chat delivery p95 | < 500 ms | Chat service |
| Viewer count error | < 1% | Sampled reconciliation |
| Recording availability | < 30 s after end | Archive test |

### 3.3 Cost

Cost is a first-class SLO for live. The dominant cost is egress. Define:

- **Cost per 1,000 viewer-hours** at the target bitrate mix.
- **Bytes per viewer-hour** at AV1, HEVC, H.264, and audio-only.
- **Transcode cost per broadcast-hour** on GPU.
- **Storage cost per recorded hour**.

Egress math, at 1 Mbps average per viewer:

| Viewers | Bitrate | Egress | Per hour |
|---|---|---|---|
| 10,000 | 1 Mbps | 10 Gbps | 4.5 TB |
| 100,000 | 1 Mbps | 100 Gbps | 45 TB |
| 1,000,000 | 1 Mbps | 1 Tbps | 450 TB |
| 1,000,000 | 0.5 Mbps AV1 | 500 Gbps | 225 TB |
| 1,000,000 | 64 kbps audio-only | 64 Gbps | 28.8 TB |

At $0.005/GB, 450 TB/hour is about $2,250/hour. At $0.01/GB, about $4,500/hour. These are estimates; verify with the CDN contract. The architecture must make the low-bitrate tiers easy: audio-only, 360p, AV1, and ABR.

## 4. User journeys

### 4.1 One-to-one

1. Both clients authenticate over XMPP.
2. Both join the same MUC.
3. The clients decide P2P and exchange Jingle through the MUC.
4. ICE succeeds directly or through TURN.
5. Media flows peer-to-peer.
6. If P2P fails or a third participant joins, the focus moves the call to the SFU.

### 4.2 Group meeting

1. Client requests the conference from the focus.
2. Focus joins the MUC, selects a bridge, creates the conference on the bridge.
3. Focus sends a Jingle offer; client answers.
4. Bridge forwards selected streams; colibri WebSocket controls LastN and constraints.
5. Chat, mute, screen share, lobby, and recording use the Jitsi flows.

### 4.3 Solo live

1. Host creates a live broadcast in the app.
2. Control plane mints an ingest token and a broadcast ID.
3. Host publishes one program stream over WHIP (phase 3) or native MoQ (phase 5).
4. Origin accepts the stream, starts the JIT transcode ladder, and announces the broadcast.
5. Edge relays pull from the core and cache the latest groups.
6. Viewers connect to the nearest edge over MoQ, or to LL-HLS as fallback.
7. Chat and reactions flow over the chat service.
8. Archive records the broadcast for replay.

### 4.4 Live with guests

1. Host creates a studio meeting (Jitsi) for one or two guests.
2. Guests join the studio as normal meeting participants.
3. The studio compositor builds the program: layout, audio mix, overlays.
4. The program is encoded and published to the live origin.
5. The audience path is identical to solo live.

Client-side compositing is optional for desktop hosts with a production app. The default for RN is server-side compositing.

### 4.5 Meeting recording

1. A moderator starts recording.
2. The recorder joins as a hidden endpoint or taps the bridge.
3. It records per-participant tracks and an audio mix.
4. It writes a manifest and fragments to object storage.
5. A compositor optionally produces a single program MP4.
6. The replay is available through the app.

## 5. Constraints

1. Meets must remain wire-compatible with stock Jitsi clients.
2. Live may use a new client protocol, but it must use standards: WHIP, QUIC/WebTransport, MoQ, HLS.
3. No RTMP for the primary live path. RTMP is an external-encoder gateway only.
4. No custom WebSocket binary framing for media. WebSocket is for control and chat.
5. No per-viewer SFU encryption at 1M scale. Mass delivery must be via relay/CDN.
6. No server-side decode/encode unless it is part of the program compositor or the JIT ladder.
7. No Chrome/Jibri in the primary recording path. Jibri remains a fallback.
8. No dependency on a single CDN. The edge layer must be replaceable.
9. No codec that cannot fall back. AV1 needs HEVC/H.264 fallback.
10. No feature without a load test.

## 6. Non-goals (for now)

- Monetization, ads, gifts, subscriptions.
- DRM and content protection.
- Legal compliance workflows beyond basic abuse controls.
- Public discovery, recommendations, and social graph.
- Multi-language captions and translation at launch.
- SIP gateway and telephony in the live path.
- End-to-end encryption for live. It is a later option; the relay is codec-agnostic.
- End-to-end encryption on React Native for meets. Not available today.

## 7. Capacity model (first order)

### 7.1 Live origin

- Ingest: 1 stream at 4-8 Mbps.
- Transcode: 1 decode + 4 encodes per active source. One GPU can run several 1080p30 ladders. Verify with the chosen GPU.
- Archive: 1 write stream at the mezzanine bitrate.
- Announce: one broadcast, a few tracks.

### 7.2 Live edge

- Each viewer: one QUIC connection, a few subscriptions, a small cache window.
- Each edge relay: N viewers, one upstream subscription per track per region.
- The relay cache holds the latest groups, not the whole stream. Set the DVR window by policy.
- Edge CPU: QUIC packet processing + fan-out. No media parsing, no transcoding.
- Memory: per-connection state plus cache. Measure at 10k, 100k, and 1M connections.

### 7.3 Meets bridge

- 100 endpoints, each with audio and 3-layer simulcast video.
- Forwarding fan-out: LastN 20 at 720p30, rest 360p15.
- CPU dominated by SRTP and packet handling.
- Use 4-8 cores per 100 endpoints as a starting hypothesis; measure.

## 8. Acceptance gates

- P1 gate: stock web and RN clients complete 1:1 and a 6-participant meeting with audio/video/screen share.
- P2 gate: a 6-participant meeting is recorded and replayed with no visible gaps.
- P3 gate: one host, 10,000 simulated viewers, MoQ sub-second tier, chat, archive, replay.
- P4 gate: one host plus two guests, server-composited program, 100,000 simulated viewers.
- P5 gate: 1,000,000 simulated viewers across at least three edge regions, with LL-HLS fallback.
- Every gate includes a cost report and a p99 latency report.

## 9. Open decisions

1. Is the 1M target concurrent viewers per broadcast, or total across the platform?
2. Is the launch market one region or global?
3. Is LL-HLS required at launch, or is MoQ-only acceptable for the RN app?
4. Is a desktop production app allowed for hosts, or must RN be the only host client?
5. Is 1080p30 the top rendition, or is 4K required for podcasts?
6. Is audio-only a first-class tier at launch?
7. Is the live archive public, unlisted, or private by default?
8. Is DVR (seek back during live) required at launch?
