# 18 — ADR Index and Glossary

| Field | Value |
|---|---|
| Document | 20-platform/18-adr-index-glossary |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | All modules |

## 1. ADR index

| ADR | Decision | Status | Owner | Doc |
|---|---|---|---|---|
| ADR-001 | Meets use WebRTC/Jingle/Colibri2, wire-compatible with stock Jitsi | Accepted | Architecture | 03 |
| ADR-002 | Live uses MoQ over QUIC as the primary distribution protocol | Accepted | Architecture | 03, 08 |
| ADR-003 | Live keeps LL-HLS as a compatibility fallback | Accepted | Architecture | 08 |
| ADR-004 | Live ingest is WHIP first, native MoQ second, SRT fallback, RTMP gateway only | Accepted | Architecture | 06 |
| ADR-005 | AV1 is the target live codec; HEVC/H.264 ship first; AV1 encode added in P5 | Accepted | Codec | 03, 07, 19 |
| ADR-006 | Opus is the primary audio codec; AAC for HLS fallback | Accepted | Codec | 03 |
| ADR-007 | The live relay never parses media; JIT transcode handles the ladder | Accepted | Architecture | 07, 08 |
| ADR-008 | Mass live delivery uses edge relays/CDN, not the SFU | Accepted | Architecture | 08 |
| ADR-009 | Media runtime is thread-per-core and batched (io_uring where possible) | Accepted | Performance | 13 |
| ADR-010 | Control plane uses `tokio`; media path does not | Accepted | Performance | 12, 13 |
| ADR-011 | Meeting recording is native RTP tap first, compositor second | Accepted | Recorder | 11 |
| ADR-012 | Live archive uses `moq-archive`; replay uses the same broadcast model | Accepted | Recorder | 11 |
| ADR-013 | Chat is a separate service, not XMPP for mass viewers | Accepted | Chat | 10 |
| ADR-014 | RN live uses a Nitro module over `moq-ffi`/`libmoq` | Proposed | RN | 05, 12 |
| ADR-015 | `str0m` is the WebRTC core; SRTP gaps are handled by `libsrtp` behind a trait | Proposed | Bridge | 04, 19 |
| ADR-016 | Single-port UDP demux starts in Mode A, moves to Mode B if needed | Proposed | Bridge | 04 |
| ADR-017 | `mimalloc` is the default allocator; benchmark vs jemalloc | Proposed | Performance | 13 |
| ADR-018 | `aws-lc-rs` is the default crypto backend; benchmark vs ring | Proposed | Performance | 13 |
| ADR-019 | Deploy media on bare metal/VMs; control on Kubernetes | Proposed | Infra | 15 |
| ADR-020 | Use managed CDN/MoQ for the first launch; self-host core/edge later | Proposed | Infra | 08, 15 |
| ADR-021 | SRTP uses `libsrtp` for six profiles and replay-off | Proposed | Bridge | 04, 19 |
| ADR-022 | AV1 encode is a P5 module; H.264/H.265 ship first | Accepted | Codec | 03, 07, 19 |
| ADR-023 | HLS and LL-HLS are separate packagers | Proposed | Distribution | 08, 19 |
| ADR-024 | Live uses the `moq-dev/moq` stack as the backbone | Accepted | Architecture | 03, 08, 19 |
| ADR-025 | Use Xiu crates for SRT/RTMP/LL-HLS gateways | Proposed | Distribution | 19 |
| ADR-026 | Spike `mediasoup` Rust as the SFU alternative | Proposed | Bridge | 04, 19 |

## 2. ADR template

```
# ADR-NNN — Title

Status: Proposed | Accepted | Superseded | Rejected
Date:
Owner:
Context:
Decision:
Consequences:
Alternatives:
References:
```

## 3. Glossary

| Term | Meaning |
|---|---|
| AV1 | Royalty-free video codec with high compression efficiency. |
| BWE | Bandwidth estimation. |
| Broadcast | A MoQ collection of tracks, usually one live stream. |
| CMAF | Common Media Application Format; fragmented MP4 used by HLS/DASH. |
| Colibri2 | Jitsi bridge control protocol over XMPP. |
| DVR | Seek-back window during a live broadcast. |
| Edge relay | A relay near viewers that caches and fans out. |
| Focus | The Jitsi conference controller (jicofo equivalent). |
| GOP | Group of pictures; an independently decodable video chunk. |
| Group (MoQ) | An independently decodable chunk of a track. |
| HEVC/H.265 | High-efficiency video codec; hardware on many devices; licensing. |
| HLS | HTTP Live Streaming. |
| Jingle | XMPP session negotiation for WebRTC. |
| JIT transcode | Encode a rendition only when a viewer requests it. |
| LL-HLS | Low-latency HLS; 2-5 s latency. |
| Meets | Calls and group meetings. |
| MoQ | Media over QUIC; pub/sub media over QUIC/WebTransport. |
| MoQ relay | A server that caches and forwards MoQ objects without parsing media. |
| Opus | Low-latency audio codec used by WebRTC. |
| P2P | Peer-to-peer media; used for 1:1 calls. |
| QUIC | UDP-based transport with TLS 1.3, streams, and no TCP HOL. |
| Rung | One rendition in the transcode ladder. |
| SFU | Selective Forwarding Unit; forwards RTP streams. |
| SRT | Secure Reliable Transport; UDP ingest protocol. |
| Subgroup | A priority lane within a MoQ group. |
| Track | A named MoQ stream, e.g., video-1080p-av1. |
| WebTransport | Browser API for QUIC streams and datagrams. |
| WHIP | WebRTC HTTP Ingestion Protocol (RFC 9725). |
| WHEP | WebRTC HTTP Egress Protocol. |

## 4. Naming

- Crate names: `jitsi-<role>` or `<role>`; avoid generic names.
- IDs: `BroadcastId`, `TrackId`, `EndpointId`, `ConferenceId`.
- Time: `Timestamp` in media clock, `Instant` for system time; never mix.
- Errors: `Error` per crate; no global error enum.

## 5. Open ADRs to write

1. Media core: `str0m` vs custom SRTP.
2. Protocol model: generic tree vs codegen.
3. RN integration: fork vs patch vs shim.
4. Single-port demux mode.
5. Managed vs self-hosted MoQ/CDN.
6. Chat transport: WebSocket vs MoQ JSON.
7. Recording default: per-track vs program.
8. GPU vendor and reference hardware.
9. AV1 launch policy.
10. Retention and deletion policy.
