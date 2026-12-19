# 14 — Calls, Meets, and One-to-Many Live

| Field | Value |
|---|---|
| Document | 14-calls-meets-and-live |
| Status | Review |
| Date | 2026-12-09 |
| Applies to | Product scope; `bridge`, `focus`, `xmpp`; the RN client; a future `live` service |

## 1. Purpose

This document separates two products:

1. **Calls and meets** — one-to-one calls and small group meetings. This is the jitsi-rust port.
2. **One-to-many live** — one broadcaster, many viewers, with chat and reactions. This is a different media product.

The document compares architectures, recommends one, and lists the decisions needed before planning.

## 2. The key distinction

Calls and meets are **symmetric or small-N**. Every participant may send media. The SFU forwards selected streams to selected receivers. Latency is interactive. The audience is tens, not millions.

Live is **asymmetric**. One (or a few) senders produce media. Many receivers consume it. The receivers do not send media. The hard problem is not per-packet forwarding; it is **egress cost and scale**.

| Dimension | Calls / meets | One-to-many live |
|---|---|---|
| Senders | All participants | One host, optionally a few guests |
| Receivers | All participants | Many viewers |
| Latency target | < 300 ms | 1-5 s (broadcast) or < 1 s (interactive) |
| Media path | WebRTC SFU | Ingest -> package -> CDN |
| Cost driver | CPU per forwarded packet | Egress per viewer-hour |
| Interactivity | Full duplex | Chat, reactions, guest invites |
| Scale unit | Participants per bridge | Viewers per origin / CDN |
| Failure mode | Glitch, freeze | Rebuffer, drift, chat flood |

The same SFU cannot be the economic delivery path for Instagram-scale live. It can be the **first mile** and the **interactive tier**. Mass delivery needs HTTP-based packaging and a CDN.

## 3. Traffic and economics (estimates)

Assume a 720p live stream at 1.5 Mbps.

| Audience | Egress | WebRTC SFU implication | HLS/CDN implication |
|---|---|---|---|
| 100 | 150 Mbps | Easy; one bridge | Easy; one origin |
| 1,000 | 1.5 Gbps | Feasible; CPU for per-viewer SRTP | Easy; CDN |
| 10,000 | 15 Gbps | Many bridges/relays; expensive CPU | Normal CDN load |
| 100,000 | 150 Gbps | Not viable as a single deployment | CDN scale |
| 1,000,000 | 1.5 Tbps | Not viable | CDN + multiple origins |

The numbers are estimates, but the shape is correct: WebRTC SFU cost grows with viewers because every viewer needs its own SRTP encryption and send path. HLS/CDN cost grows with bits, but the origin encodes once and the CDN handles fan-out.

This is why Instagram Live, YouTube Live, Twitch, and similar products use ingest plus HTTP delivery, not a WebRTC SFU for the audience.

## 4. Architecture options

### Option A — Pure WebRTC SFU for viewers

Host publishes to the bridge. The bridge forwards to every viewer over WebRTC.

- **Latency:** best, typically 100-500 ms.
- **Interactivity:** full; viewers can be promoted to guests.
- **Scale:** hundreds to low thousands per deployment; cost grows linearly with viewers.
- **Complexity:** lowest for us because it reuses the bridge.
- **Best for:** small live rooms, watch parties, interactive webinars, VIP tiers.

Jitsi's **visitors** feature is the parity-aligned version of this: visitors are receive-only and can be promoted. It is designed for large meetings, not mass broadcast. It still consumes bridge egress.

### Option B — Ingest plus HLS/LL-HLS plus CDN

Host ingests over RTMP, SRT, or WHIP. A media service transcodes or repackages to HLS/LL-HLS. A CDN delivers to viewers.

- **Latency:** 2-5 s with LL-HLS; 6-30 s with standard HLS.
- **Interactivity:** chat and reactions only; guest invites need a separate WebRTC path.
- **Scale:** very high; this is the Instagram Live model.
- **Complexity:** new media pipeline, packaging, CDN, storage, ABR ladder.
- **Best for:** public live, large audiences, replay.

### Option C — Hybrid (recommended)

Host and guests use WebRTC through the SFU. The SFU taps the plaintext RTP after decrypt and feeds an egress service. The egress service packages LL-HLS and publishes to a CDN. Viewers watch LL-HLS. A small interactive tier can watch over WebRTC.

- **Latency:** sub-second for guests/VIP; 2-5 s for the mass audience.
- **Interactivity:** guests and co-hosts work; chat and reactions for all.
- **Scale:** high; the SFU only carries the host/guests and the interactive tier.
- **Complexity:** medium-high; two delivery paths, one control plane.
- **Best for:** Instagram Live-style product with guest invites and large audiences.

This is the architecture used by many webinar and live products: panelists on WebRTC, audience on HLS.

### Option D — External live provider first

Use Mux, Cloudflare Stream, LiveKit, Agora, or a similar provider for the live path. Keep jitsi-rust for calls and meets.

- **Latency/scale:** provider-dependent.
- **Complexity:** lowest; no media pipeline to build.
- **Cost:** per-minute or per-GB, but no capex or ops.
- **Best for:** validating the live product before owning the pipeline.

## 5. Recommendation

1. **Calls and meets:** continue the jitsi-rust plan. This is the core.
2. **Live MVP:** build **Option A** (WebRTC SFU, receive-only viewer role) for small audiences. It reuses the bridge, ships fast, and proves the product loop: start live, viewers join, chat, reactions, end live.
3. **Live at scale:** add **Option C** (WHIP ingest -> egress -> LL-HLS -> CDN). Keep WebRTC for the host, guests, and an interactive tier. Do not route the mass audience through the SFU.
4. **If speed to market matters more than ownership:** start with **Option D** for the live path and keep the in-house pipeline for phase 3.

Do not use **Jibri** as the live origin. Jibri is a Chrome plus ffmpeg recorder. It is useful for "stream this meeting to YouTube/RTMP." It is not a scalable, low-latency, multi-tenant live service.

## 6. What this means for jitsi-rust

### Build now (calls/meets)

- `bridge`: ICE/DTLS/SRTP, forwarding, projection, LastN, BWE, colibri WS.
- `focus`: conference lifecycle, Jingle, Colibri2, roles, mute.
- `xmpp`: later; Prosody first.
- `protocol`: generic XML tree plus typed Colibri2/Jingle subset.
- RN: stock SDK plus Nitro for measured hot paths.

### Design hooks for live (do not build yet)

- **Receive-only endpoint role** in the bridge. A viewer sends no media. This is close to the visitors model.
- **Egress tap**: after SRTP decrypt, a copy of the plaintext RTP can be sent to an egress service without decoding.
- **Per-source broadcast flag**: the focus marks a source as "live origin."
- **Large fan-out path**: if WebRTC viewers are supported, allow many receive-only endpoints with LastN=1 and audio-only fallback.
- **Separate live control API**: REST/WebSocket for create/end/join/chat. Do not force live viewers through XMPP/Jingle if they are HLS viewers.
- **Auth model**: JWT roles for broadcaster, guest, viewer, moderator.

### Defer

- Transcoding and ABR ladder.
- LL-HLS packaging and CDN integration.
- VOD/replay storage.
- Discovery, notifications, recommendations.
- Monetization, gifts, ads.
- Mass chat fan-out.

## 7. RN client implications

### Calls and meets

- Keep the stock Jitsi client stack.
- Nitro modules for measured hot paths: colibri JSON, stats, XML tokenizer.
- 1:1 uses P2P plus TURN. The server does not carry media.

### Live broadcaster

- **First mile:** WebRTC (WHIP) if possible. It reuses `react-native-webrtc`, keeps one stack, and gives sub-second ingest.
- **Alternative:** RTMP via a native module. More reliable on poor networks, higher latency, extra native code per platform.
- **Codec:** prefer H.264 for broadcast. HLS support is universal; VP8/VP9 may force a transcode. Let the host send H.264 when the live mode starts.
- **Simulcast:** send multiple layers if the SFU will serve an interactive tier. For HLS-only, one high layer is enough.

### Live viewer

- **Mass audience:** `react-native-video` with LL-HLS. Lower cost, easier scaling, battery-friendly.
- **Interactive tier:** WebRTC via `react-native-webrtc`. Higher cost, lower latency.
- **Chat/reactions:** WebSocket or HTTP, not XMPP MUC. Live chat is high-volume and needs its own rate limits and moderation.

### Product surfaces to plan

- Start live, title, visibility, thumbnail.
- Viewer join, count, chat, reactions.
- Guest invite/accept/remove.
- Moderation: mute, ban, delete message, report.
- End live, replay, notifications.
- Network adaptation: bitrate, resolution, audio-only fallback.

## 8. Live control plane

Keep live control separate from the Jitsi conference control.

| Concern | Recommendation |
|---|---|
| Create/end broadcast | REST |
| Join/viewer token | REST + JWT |
| Chat/reactions | WebSocket |
| Viewer count | Approximate, Redis or in-memory per node |
| Moderation | REST + WebSocket events |
| Guest promotion | REST/WebSocket -> SFU endpoint create |
| Replay | Object storage + CDN |
| Notifications | Push service, not XMPP |

A live viewer should not need an XMPP connection unless they are in the interactive WebRTC tier. This keeps the mass path simple and cheap.

## 9. Security, moderation, and legal

Live adds concerns that calls/meets do not:

- **Auth and tokens:** broadcaster, guest, viewer, moderator. Short expiry. Signed playback URLs.
- **Abuse:** chat rate limits, banned words, report, viewer bans, host controls.
- **Content:** recording consent, copyright/DMCA process, age gating if required.
- **Privacy:** public vs unlisted vs private; geo restrictions if required.
- **Infrastructure:** DDoS protection at the CDN, ingest token rotation, origin shielding.
- **Cost abuse:** per-account limits, concurrent live limits, egress quotas.

Plan these before launch, not after.

## 10. SLOs and benchmarks

Calls/meets:

- Join time p95.
- Media setup time p95.
- Forwarding latency p99.
- Packet loss concealment and BWE response.
- CPU per 100 endpoints.
- Allocations per forwarded packet.

Live:

- Glass-to-glass latency p95 (WebRTC tier vs HLS tier).
- Join/start time p95.
- Rebuffer ratio and startup time.
- Viewers per origin and per CDN edge.
- Cost per 1,000 viewer-hours.
- Chat messages per second and delivery latency.
- Ingest stability under packet loss.

Do not use "participants per bridge" as the live metric. Use "cost per viewer-hour at a defined latency."

## 11. Phased plan

### Phase 1 — Calls and meets (current plan)

- Transport spike, bridge forwarding, minimal focus, RN integration.
- Exit: stock web and RN clients run 1:1 and 6-participant meetings.

### Phase 2 — Live MVP (WebRTC, small audience)

- Receive-only viewer role in the bridge.
- Live control service: create/end/join, chat, reactions, viewer count.
- RN broadcaster and viewer screens over WebRTC.
- Exit: one host, up to ~500 viewers, sub-second latency, chat works.

### Phase 3 — Live at scale (hybrid)

- WHIP ingest to the SFU or a dedicated ingest service.
- Egress tap -> LL-HLS packager -> CDN.
- ABR ladder, H.264 preference, audio-only fallback.
- Guest invites over WebRTC; mass audience over LL-HLS.
- Exit: one host plus guests, 10k+ viewers, 2-5 s latency, stable cost per viewer-hour.

### Phase 4 — Product breadth

- Replay/VOD, discovery, notifications, moderation tools, analytics, monetization if needed.

## 12. Decisions needed

1. **Audience size for live v1:** 100, 1,000, 10,000, or 1,000,000?
2. **Latency target:** sub-second interactive, 2-5 s, or 10-30 s?
3. **Guest/co-host support:** solo broadcast only, or Live Rooms-style guests?
4. **Viewer interactivity:** chat/reactions only, or can viewers join the video?
5. **Replay/VOD:** required at launch?
6. **Build vs buy:** own the live pipeline, or use an external provider first?
7. **Codec policy:** is H.264 acceptable for live to avoid transcoding?
8. **RN broadcaster:** WebRTC/WHIP only, or is RTMP required?
9. **Monetization/ads/gifts:** in scope for v1?
10. **Moderation/legal:** what is required at launch?

## 13. Recommended default if there is no answer yet

- Live v1: WebRTC SFU, one host, up to 500 viewers, chat and reactions, sub-second latency.
- Live v2: WHIP ingest, LL-HLS plus CDN, 10k+ viewers, 2-5 s latency, guests on WebRTC.
- Calls/meets: unchanged; build the bridge and focus first.
- Live control: separate REST/WebSocket service; do not put mass viewers on XMPP.

## 14. Sources

- `docs/05-client-integration-rn.md`, `docs/06-topology.md`, `docs/07-rust-port-architecture.md`, `docs/09-rustdesk-transport-lessons.md`, `docs/10-performance-playbook.md`, `docs/13-port-review-and-execution-plan.md`.
- `analysis/records/jitsi-videobridge/.../visitors/`, `.../relay/`, `.../jibri/` records.
- `reference/jibri/`, `reference/jitsi-meet/resources/prosody-plugins/mod_visitors*`.
- Public product architecture of Instagram Live, YouTube Live, Twitch, and typical webinar platforms (HLS/LL-HLS plus CDN). Numbers in section 3 are estimates.
