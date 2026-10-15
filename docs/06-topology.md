# 06 — Topology Analysis and Conformance Matrix

| Field | Value |
|---|---|
| Document | 06-topology |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | Product architecture; milestone planning |

## 1. Purpose

This document answers the topology question: peer-to-peer, server-relayed, or both. It gives the decision rules that stock clients implement. It defines the full-parity conformance matrix. It defines the test strategy.

## 2. The three topologies

### 2.1 Full mesh (P2P for everyone)

Every participant sends media to every other participant directly.

- Upload cost per participant grows with N minus 1 send streams.
- At N = 4 to 5, mobile uplinks saturate. Simulcast multiplies the cost.
- The server only relays signaling. Server bandwidth cost stays near zero.

Verdict: only for 1:1. Upstream agrees.

### 2.2 SFU (everyone sends to the server)

Every participant sends one upload to the bridge. The bridge sends each receiver a selected stream set.

- Upload per participant is constant (one stream, with simulcast layers).
- Download per participant is bounded by LastN and constraints.
- Server bandwidth and CPU grow with N. This is the scaling unit.
- Enable rate: 3 or more participants.

### 2.3 Hybrid (upstream design, our design)

1:1 calls run P2P. Three or more participants switch to the SFU. The bridge connection stays ready as fallback even during P2P.

## 3. Decision rules (from lib-jitsi-meet source)

Source: `lib-jitsi-meet:JitsiConference.ts` (`_maybeStartOrStopP2P`, `_shouldBeInP2PMode`).

| Rule | Value |
|---|---|
| Enter P2P | Peer count is exactly 1, no bot peer (jigasi), no visitors, `p2p.enabled` is true |
| Offer direction | The endpoint with the greater ID initiates (`myId > peersId`) |
| Exit to SFU | Peer count reaches 2 (third participant joins) |
| Re-entry delay | `p2p.backToP2PDelay`, default 5 seconds, to stop ping-pong |
| Quality latch | If the P2P path lands on a TCP TURN relay while the JVB path is cheaper, the client latches off P2P (`_fallbackFromP2P`) |
| Signaling in P2P | Jingle directly between the two clients through the MUC. The focus is not involved. The bridge is not involved. |
| TURN in P2P | Applies. Dynamic credentials come from XEP-0215. |

[R-tp-001] The Rust stack must preserve these rules. Stock clients make the decision. Our servers must not break the P2P signaling path (MUC message routing) and must not break the SFU path.

## 4. Why hybrid is the answer

1. One-to-one calls get the lowest latency and the best privacy without server media cost.
2. Group calls get constant client upload and server-side quality control (LastN, constraints, BWE).
3. Stock clients implement exactly this split. Any other split breaks them.
4. The bridge is also the anchor for recording, SIP, and visitors. The SFU path must exist at full quality for these features anyway.

So: both, with upstream's switch rules. This is the confirmed project decision.

## 5. Conformance matrix (full parity)

Feature list with the milestone that delivers it. M numbers come from document 07. "M" = milestone, "S" = stretch.

| # | Feature | Wire touchpoints | Milestone |
|---|---|---|---|
| 1 | Join, audio/video send-receive | XMPP WS, MUC, conference IQ, Jingle, ICE/DTLS/SRTP | M3-M4 |
| 2 | P2P 1:1 calls | MUC relay of Jingle; TURN | M4 (server untouched; verify only) |
| 3 | Simulcast receive and forward | SSMA sources, projection, rewriting | M3 |
| 4 | SVC (VP9, AV1) forwarding | codec parsers, DD projection | M3 |
| 5 | Congestion control (transport-cc, BWE allocation) | RTCP feedback, colibri constraints | M3 |
| 6 | LastN, resolution constraints | colibri WS messages | M3 |
| 7 | Mute (audio/video/desktop), force-mute | mute IQs, colibri2 force-mute | M4 |
| 8 | Screenshare (desktop source) | source signaling, video type messages | M4 |
| 9 | Chat, file sharing | MUC messages, filesharing component | M5 |
| 10 | JWT auth | Prosody auth semantics; claims to focus | M5 |
| 11 | Lobby | lobby MUC, 407 gating | M6 |
| 12 | AV moderation + start muted | avmoderation component, metadata | M6 |
| 13 | Polls | polls component | M6 |
| 14 | Speaker stats, room metadata | components | M6 |
| 15 | Breakout rooms | breakout component | M6 |
| 16 | XMPP server replaces Prosody fully | everything above re-tested | M5-M6 |
| 17 | Recording (file + stream) | jibri IQ, hidden participant, colibri connects | M7 |
| 18 | SIP gateway (dial in/out) | jigasi equivalents, Rayo | M7 |
| 19 | Visitors (large meetings) | visitors component, vnodes, relays | M8 |
| 20 | Multi-bridge: relays, cascades, load balancing | colibri2 relays, brewery strategies | M8 |
| 21 | Reservations API | mod_reservations HTTP semantics | M6 |
| 22 | Operations: stats, metrics, health, drain, shutdown | REST endpoints, stats MUC push | M3+ |
| 23 | E2EE pass-through | cryptex flag, SFU untouched | M8 (record only before) |
| 24 | RN Nitro client modules | client side; no server change | M9 |

Definition of full parity: features 1 to 23 work with stock clients (web app and RN SDK) against a servers-only jitsi-rust deployment. Feature 24 is a client-side workstream that runs in parallel from M4.

## 6. Test strategy

### 6.1 Golden conformance tests

1. Capture real stanzas and colibri messages from an upstream deployment (docker-jitsi-meet).
2. Store them as fixtures in `analysis/fixtures/`.
3. The Rust `protocol` crate must parse and re-serialize each fixture with stable canonical form.
4. The Rust servers must answer fixture requests with byte-comparable semantics.

### 6.2 Live interop tests

1. Run the stock web app against jitsi-rust servers.
2. Scenarios per feature row: join, media up, mute, screenshare, P2P switch, lobby, recording.
3. Automate with a headless browser and the RN SDK test app.

### 6.3 Media quality gates

1. Loopback video test pattern through the bridge. Verify forwarding, simulcast switching, and keyframe behavior.
2. Packet-loss injection. Verify NACK, RTX, FEC passthrough, and BWE response.
3. Benchmarks at M9: participants per bridge, CPU, memory, and bitrate overhead versus upstream numbers.

## Sources

- `lib-jitsi-meet:JitsiConference.ts` (P2P decision logic)
- `jitsi.org/blog/p2p4121` (P2P design note)
- `jitsi-videobridge/doc/svc.md`, `allocation.md`
- `jitsi-meet:config.js` (p2p defaults)
