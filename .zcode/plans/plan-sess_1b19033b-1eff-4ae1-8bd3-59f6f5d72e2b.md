# Jitsi → Rust: Full-Stack Port — Research & Documentation Phase

## Confirmed direction
- **Docs**: ASD-STE100 Simplified Technical English (short sentences ≤25 words, active voice, controlled vocabulary). A writing guide adapts STE to software research docs.
- **Scope**: full Rust replacement of the *entire* server stack — videobridge (SFU), jicofo (focus), and Prosody + its ~25 Jitsi Lua plugins (XMPP server, MUC, JWT auth, lobby, breakouts, AV moderation, polls, speaker stats, room metadata, visitors, reservations).
- **Feature target**: full parity with upstream (incl. recording/jibri and SIP/jigasi equivalents), defined as a conformance matrix.
- **Clients**: stock Jitsi client stack (wire-compatible servers), with a documented Nitro Modules (JSI) acceleration design for your React Native apps.
- **Topology (your P2P question)**: hybrid, as upstream — P2P Jingle directly between the two endpoints for 1:1 calls (server relays signaling only; TURN handles NAT), SFU via the Rust bridge for 3+ (5s `backToP2PDelay` hysteresis, quality-latch fallback to SFU when P2P lands on a TCP relay). This is what stock clients already implement, so honoring it is required for compatibility.
- **Key research fact**: there is no Rust anywhere upstream (`jitsi-media-transform` is Kotlin). The port is from scratch; wire protocols are fully mapped from source and are testable against stock clients.

## Rust stack shape (target; detailed in doc 07)
Cargo workspace: `protocol` (XMPP extension models: ConferenceIq, Colibri2, Jingle, jibri, visitors…), `xmpp` (server: c2s over WebSocket RFC 7395 + BOSH, SASL + JWT auth, MUC XEP-0045 with a hook system, disco/caps, XEP-0215 TURN creds, internal components), `focus` (jicofo equivalent), `bridge` (SFU: ICE → DTLS-SRTP → RTP/RTCP pipelines, RED/RTX/NACK/REMB/transport-cc, GoogCC bandwidth estimation, AdaptiveSourceProjection for VP8/VP9/AV1, allocation/LastN, SCTP datachannels, colibri WebSocket, Colibri2 control, REST/stats), plus `recorder` and `sip-gateway` services and shared config/telemetry crates.
Core dependency decision documented via matrix: **str0m** (sans-IO, production-proven at Lookback, no TURN client) vs **webrtc-rs** (W3C-shaped, pre-1.0, has TURN/ICE) for the media core; tokio + axum + quick-xml/xmpp-rs for the rest. TURN (coturn) stays as an external service initially.
**De-risking strategy**: `protocol` + `bridge` + `focus` are built first and validated against a Prosody reference deployment; the Rust XMPP server is built in parallel and swapped in once MUC + module parity is proven with golden-stanza conformance tests. Prosody serves as the test oracle only — the end state is fully Rust.

## What I will execute now (after approval)
1. **Scaffold** `/home/sixpath/Codes/jitsi-rust`: `git init`; directories `docs/`, `analysis/`, `reference/`, `tools/`.
2. **Shallow-clone** 9 reference repos into `reference/` (depth 1): jitsi-videobridge, jicofo, jitsi-meet, lib-jitsi-meet, jitsi-xmpp-extensions, jitsi-srtp, ice4j, dcsctp4j, docker-jitsi-meet.
3. **Write the 9 research documents** (ASD-STE100), grounded in the cloned sources with file-path citations, using the completed research:
   - `00-writing-guide.md` — STE rules adapted for this project + doc conventions
   - `01-ecosystem-overview.md` — component map, repos, licenses, sizes, roles
   - `02-media-plane.md` — packet data path end to end, protocol profiles, simulcast/SVC projection, BWE (GoogCC), threading model
   - `03-control-plane.md` — jicofo internals, Prosody vhost topology + full module inventory, 18-step conference lifecycle, Rust XMPP-server requirements checklist
   - `04-protocol-reference.md` — complete wire inventory: XEPs, all custom IQs/namespaces, colibri WebSocket message catalog, ICE/DTLS-SRTP profiles, SCTP datachannel, bridge-channel JSON
   - `05-client-integration-rn.md` — server-facing config/endpoint list, client lib options, Nitro Modules acceleration design, E2EE limits on RN
   - `06-topology.md` — P2P vs SFU vs hybrid analysis with the decision rules from lib-jitsi-meet source + full-parity conformance matrix
   - `07-rust-port-architecture.md` — workspace/crate layout, dependency decision matrices, roadmap M0–M9, risk register
   - `08-file-analysis-system.md` — the design for your "traverse and think on each file" system: per-repo manifest schema, per-file analysis record schema (purpose, protocol touchpoints, port decision port/adapt/drop/replace, risk, test vectors), dependency-first traversal order, LLM-pipeline design
4. **Scaffold `tools/`**: a read-only inventory script generating per-file manifests (path, language, LOC, imports) from the clones into `analysis/manifests/` — the first concrete piece of the traversal system.
5. **Commit** everything with a clean initial history.

## Roadmap after this phase (expanded in doc 07)
M0 research/docs (now) → M1 workspace + `protocol` crate → M2 media transport core (ICE/DTLS/SRTP round-trip vs stock client) → M3 SFU forwarding (simulcast, allocation) → M4 `focus` end-to-end with stock web/RN SDK clients on Prosody → M5 Rust XMPP server core (c2s, MUC, WS/BOSH, SASL+JWT) → M6 meet features (lobby, breakouts, AV moderation, polls, chat/file-sharing) → M7 recording + SIP services → M8 visitors + multi-bridge relays → M9 Nitro RN SDK + production hardening (benchmark target: match upstream ~100–250 active participants/bridge).

## Top risks (documented, mitigated)
SVC projection/SSRC-rewriting fidelity (port `doc/svc.md` rules exactly; golden tests); GoogCC port; xmpp-rs maturity for server-side MUC (fall back to custom quick-xml layer); webrtc-rs pre-1.0 vs str0m choice (matrix in doc 07); large interop surface (conformance matrix + staged client testing); dcsctp behaviors (webrtc-rs sctp vs custom).