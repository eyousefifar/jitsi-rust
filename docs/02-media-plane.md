# 02 — Media Plane Architecture

| Field | Value |
|---|---|
| Document | 02-media-plane |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | The Rust `bridge` crate design |

## 1. Purpose

This document describes the media plane of `jitsi-videobridge`. It follows one UDP packet from the socket to the outgoing socket. It inventories every wire protocol. It defines what the Rust `bridge` crate must implement. Requirement IDs use the prefix `R-mx-`.

## 2. Component map

| Subsystem | Upstream location | Role |
|---|---|---|
| ICE / sockets | `jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/` + library `ice4j` | One UDP port serves all endpoints. STUN demuxes from media. |
| DTLS | `jitsi-media-transform:.../nlj/dtls/` (BouncyCastle) | Handshake per endpoint. Produces SRTP keying material. |
| SRTP/SRTCP | `jitsi-media-transform:.../nlj/srtp/` + library `jitsi-srtp` (C/OpenSSL JNI) | Encrypt and decrypt media per endpoint. |
| RTP model | `jitsi-videobridge:rtp/` module | Zero-copy-ish packet model. Parsing and building. |
| Transform pipeline | `jitsi-media-transform:.../nlj/transform/`, `RtpReceiverImpl.kt`, `RtpSenderImpl.kt` | Ordered node chain per endpoint. |
| Codec knowledge | `jitsi-media-transform:.../nlj/codec/` (vp8, vp9, av1) | Parse picture IDs, temporal/spatial layers, dependency descriptors. |
| Congestion control | `jitsi-videobridge:.../cc/` + `nlj/rtp/bandwidthestimation{,2}/` | Bandwidth estimation and allocation. |
| Projection / rewriting | `jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java` | Per-source projection. SSRC, sequence number, timestamp rewriting. |
| SCTP data channels | `jitsi-videobridge:.../dcsctp/` + library `dcsctp4j` | Legacy client bridge channel over DTLS. |
| Colibri WebSocket | `jitsi-videobridge:.../websocket/` | Primary client bridge channel. |
| Colibri2 control | `jitsi-videobridge:.../colibri2/Colibri2ConferenceHandler.kt` | XMPP IQ dialect from the focus. |
| REST / stats / health | `jitsi-videobridge:.../rest/`, `stats/`, `health/` | Operations surface. |
| Relays (bridge-to-bridge) | `jitsi-videobridge:.../relay/`, `doc/relay.md` | ICE + DTLS/SRTP between bridges. Requires colibri WebSockets. |

## 3. Wire protocol inventory

### 3.1 ICE and sockets

1. The bridge serves one UDP port. Default is 10000 (`videobridge.ice.udp.port`).
2. One listener demultiplexes STUN packets and media packets.
3. ice4j pushes buffers to the application through a callback (`IceTransport.kt` uses `component.setBufferCallback`).
4. STUN binding requests perform consent freshness.
5. The bridge supports STUN mapping harvesters for public-IP discovery.
6. ICE restarts use new credentials in a Colibri2 endpoint update.
7. Optional unique-port mode gives each endpoint its own port. We do not port it first.

### 3.2 DTLS-SRTP

1. The DTLS role comes from the Jingle `setup` attribute. `active` means the bridge is the DTLS server.
2. BouncyCastle performs the handshake. The chosen SRTP profile and the exporter keying material configure SRTP.
3. Supported profiles (`SrtpUtil.kt`): `SRTP_AES128_CM_HMAC_SHA1_80`, `SRTP_AES128_CM_HMAC_SHA1_32`, `SRTP_NULL_HMAC_SHA1_32`, `SRTP_NULL_HMAC_SHA1_80`, `AEAD_AES_128_GCM`, `AEAD_AES_256_GCM`.
4. The bridge disables SRTP replay checking. Plain retransmissions (duplicate sequence numbers) must decrypt. [R-mx-001] The Rust SRTP layer must not reject duplicate sequence numbers.
5. A `cryptex` flag exists for the E2EE extension mechanism. We record it; parity comes late.

### 3.3 SCTP over DTLS

1. The SCTP association runs over the DTLS channel. Default port is 5000.
2. The bridge limits the association to one stream (`max-channels = 1`).
3. The SCTP channel carries the legacy client bridge channel (JSON). The colibri WebSocket is the primary channel today.
4. `dcsctp4j` wraps Google's `dcsctp` C++ library with JNI.

### 3.4 RTP and RTCP

| Feature | Upstream evidence |
|---|---|
| Header extensions: abs-send-time, transport-cc, MID, audio-level, extmap-allow-mixed | `nlj/rtp/` (TccGeneratorNode, MidStamper, AudioLevelReader, HeaderExtEncoder) |
| RED (audio redundancy) | `AudioRedHandler`, `RedAudioRtpPacket` |
| RTX (retransmission streams) | `RtxHandler`, `RetransmissionSender`, `RetransmissionRequester` |
| NACK | `PacketCacher` + `RetransmissionRequesterNode` |
| RTCP RR and SR generation | `RtcpRrGenerator`, `RtcpSrUpdater` |
| REMB | `RembHandler`, `RemoteBandwidthEstimator` |
| transport-cc feedback | `TccSeqNumTagger`, `TccGeneratorNode` |
| PLI and FIR keyframe requests | `KeyframeRequester.kt` |
| Padding and garbage probes | `ProbingDataSender` |
| SSRC / sequence / timestamp / picture-id rewriting | `ResumableStreamRewriter.kt`, projection contexts |

### 3.5 Codec awareness (parse only; no transcode)

| Codec | Parsed fields | Why |
|---|---|---|
| VP8 | picture ID, temporal layer index (TL0PICIDX) | Layer switching and rewrite continuity |
| VP9 | picture indices, scalable structure | SVC forwarding |
| AV1 | dependency descriptors (DD) | SVC forwarding |
| H264 | generic | Passage |
| Opus | audio levels, RED wrapping | Speech activity and redundancy |

The bridge never decodes or encodes video. [R-mx-002] The Rust bridge must stay codec-parse-only. This is a design constraint, not a limitation.

Codec preference signaling (`jitsi_participant_codecList` presence element, docs/04 section 5): the extension setter/getter lowercase the comma-separated text, but the client-side reader (`SignalingLayerImpl.ts:298`) does not — an uppercase sender value keeps its case on the client while the focus sees lowercase. The Rust parser must preserve raw text and lowercase only in the typed accessor, so both views stay byte-compatible (`analysis/records/jitsi-xmpp-extensions/src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecList.md` facts 1, 2, 4).

## 4. Data path narrative

### 4.1 Inbound path

```
UDP socket (port 10000, single port)
   |  ice4j demux: STUN vs media
   v
Endpoint.dataReceived
   |-- DTLS records --> DtlsTransport queue --> DtlsStack (handshake)
   |                                        \--> post-handshake app data (SCTP)
   v
Transceiver.handleIncomingPacket (per endpoint)
   v
Receive pipeline (RtpReceiverImpl), nodes in order:
   PacketStreamStatsNode
   RtpParser
   AudioLevelReader (pre-decrypt)
   VideoMuteNode
   SrtpDecryptNode
   TccGeneratorNode        (transport-cc feedback toward sender)
   RemoteBandwidthEstimator (REMB toward sender)
   stats / pcap tap
   PaddingTermination
   RtxHandler (untwine RTX)
   DuplicateTermination
   RetransmissionRequesterNode (generate NACKs)
   DiscardableDiscarder
   VideoParser (VP8 / VP9 / AV1-DD)
   VideoQualityLayerLookup
   --> Endpoint.handleIncomingPacket (stamps endpoint id)
   --> Conference.handleIncomingPacket (routing)
```

### 4.2 RTCP inbound

RTCP goes through SRTCP decryption, compound parsing, and RTCP termination. REMB, NACK, and PLI become internal events. The bridge does not forward RTCP from endpoint to endpoint. It generates its own RTCP per endpoint.

### 4.3 Allocation (who receives what)

1. Each endpoint publishes its wishes through the bridge channel: `ReceiverVideoConstraintsMessage`. It sets `lastN`, `selectedSources`, `onStageSources`, and resolution constraints.
2. `BandwidthAllocator` turns wishes into a decision per receiving endpoint.
3. It orders sources by selection and speech activity.
4. It applies LastN with zeroed constraints.
5. It runs a greedy improve loop inside the available bandwidth. The budget comes from the BWE when `trustBwe` is on.
6. The stage view improves to "preferred" height (360p) first. Higher frame rates come only after all sources reach the stage view.
7. One source may oversend (the strongest speaker).

### 4.4 Projection (what the receiver sees)

1. `AdaptiveSourceProjection` (one per source, per receiver) decides accept or drop per packet.
2. Codec contexts (VP8, VP9, AV1-DD) decide layer acceptance.
3. On accept, the context rewrites SSRC, sequence number, timestamp, picture ID, or AV1 frame data.
4. `ResumableStreamRewriter` keeps continuity across encoding switches. The old context hands its RTP state to the new context.
5. `doc/svc.md` gives the invariant: a switch must be transparent to the receiver. The SFU rewrites picture IDs to stay continuous. In SVC mode the SFU assigns egress sequence numbers per packet and leaves gaps for lost packets.
6. If the target layer needs a keyframe, `KeyframeRequester` sends a PLI (FIR is the fallback). Rate limits and a keyframe-cost budget apply per receiver and per source.

### 4.5 Outbound path

```
Send pipeline (RtpSenderImpl), nodes in order:
   AudioRedHandler
   strip un-negotiated extensions
   PacketCacher (retransmit cache)
   abs-send-time stamp
   MidStamper
   stats
   TccSeqNumTagger
   HeaderExtEncoder
   SrtpEncryptNode (last)
   --> Endpoint.doSendSrtp --> ICE component send
Retransmission branch rejoins at abs-send-time.
Probing sends cached packets, padding, or garbage.
```

## 5. Bandwidth estimation

1. The bridge estimates bandwidth per sending endpoint (receive direction from the endpoint's view).
2. Engine selection is a config choice: `GoogleCc` (older estimator + REMB) or `GoogleCc2`.
3. `GoogleCc2` is a port of the libwebrtc GoogCC stack: `DelayBasedBwe`, `TrendlineEstimator`, `AimdRateControl`, `LossBasedBweV2`, `SendSideBandwidthEstimation`, `ProbeController`, `CongestionWindowPushbackController`.
4. The bridge also sends REMB toward senders (receive-side estimation for legacy senders).
5. The allocator consumes the estimate with a 15 percent change threshold to avoid oscillation.

[R-mx-003] The Rust bridge must implement the transport-cc feedback generation and at least one delay-based estimator. [R-mx-004] The estimator must feed the allocator through the same threshold semantics.

## 6. Conference routing model

1. The bridge holds conferences. A conference holds endpoints.
2. Each endpoint has a `Transceiver` (receive pipeline + send pipeline) and one ICE/DTLS transport.
3. RTP packets carry the sender SSRC. The bridge maps SSRC to source and source to endpoints (`MediaSourceDesc`, `RtpEncodingDesc`, `RtpLayerDesc`).
4. Visitors (relay-only endpoints) drop everything except PLI/FIR. Visitor routing state is not an XMPP attribute of the endpoint: it travels as `muc-role='visitor'` plus vnode routing, and the component-to-client `visitors` IQ carries a `focusjid` attribute that the upstream Smack model drops on round-trip — the Rust model must keep it (`analysis/records/jitsi-xmpp-extensions/src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.md` fact 7; `analysis/records/jitsi-meet/resources/prosody-plugins/mod_visitors_component.md` fact 5).
5. Audio levels feed speech activity at the conference level. The speech activity path must not block (`conference.levelChanged`).

## 7. Bridge channel (client to bridge)

Transport options:

1. Colibri WebSocket. URL pattern: `{ws|wss}://{host}/colibri-ws/{server-id}/{conf-id}/{endpoint-id}?pwd={password}`; relays use `/colibri-relay-ws/...` with the same shape. The path carries conference/endpoint/relay IDs (not the ICE ufrag), and the `pwd` query parameter is a random 24-character URL-safe string constant for the endpoint's lifetime, independent of ICE credentials (`analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.md` facts 1-6; `.../ColibriWebSocketPassword.md` facts 1-3). `doc/web-sockets.md` documents it.
2. SCTP data channel over DTLS. Protocol string `http://jitsi.org/protocols/colibri`.

Message catalog (JSON, field `colibriClass`):

| Direction | Message | Purpose |
|---|---|---|
| in | `ClientHello` | Channel open |
| in | `ReceiverVideoConstraintsMessage` | lastN, selected sources, constraints |
| in | `LastNMessage` | lastN change |
| in | `VideoTypeMessage`, `SourceVideoTypeMessage` | local/remote video type (desktop vs camera) |
| in | `ReceiverAudioSubscriptionMessage` | audio wanted/unwanted |
| in | `EndpointMessage` | App-level relay; bridge adds `from` |
| in | `EndpointStats` | Client stats; forwarded to interested endpoints |
| out | `ServerHello` | Channel open ack |
| out | `ForwardedSourcesMessage` | Sources the bridge forwards now |
| out | `SenderSourceConstraintsMessage` | Target bitrate/height for a sender |
| out | `ConnectionStats` | Bridge transport stats |
| out | `DominantSpeakerEndpointChangeEvent` | Speaker change (from lib-jitsi-meet catalog) |
| out | `EndpointConnectivityStatusChangeEvent` | ICE state broadcast |
| out | `VideoSourcesMap`, `AudioSourcesMap` | SSRC to source-name maps |
| out | `SyntheticSourceSendingChangeEvent` | Synthetic stage view stream state |

Source: `EndpointMessageTransport.java` and `doc/datachannel-communication.md`; the out-catalog additions come from the lib-jitsi-meet `BridgeChannel.ts` receiver list.

[R-mx-005] The Rust bridge must implement the WebSocket transport first. SCTP transport is a parity item for full compatibility.

## 8. Colibri2 control (focus to bridge)

1. The bridge joins a "brewery" MUC. The focus discovers bridges there (`doc/muc.md`).
2. The focus sends one IQ type: `conference-modify` (namespace `jitsi:colibri2`). The bridge answers `conference-modified`.
3. IQ contents: `create` flag, `expire` flag, `endpoint` elements, `relay` elements.
4. An endpoint create carries: `transport` (ICE ufrag/pwd, candidates, DTLS fingerprint), `media` (payload types, header extensions, extmap-allow-mixed), `sources` (SSRCs, FID/FEC/SIM groups, source names), capabilities, and an optional SCTP connection.
5. Endpoint update applies diffs. Endpoint expire removes. `iceRestart` rotates credentials.
6. Relay elements create bridge-to-bridge media. They require WebSockets or SCTP.
7. Create responses include feedback sources `jvb-a0` and `jvb-v0`.
8. Error codes: `bad_request`, `conflict`, `item_not_found`, `feature_not_implemented`.
9. The conference auto-expires when endpoints and relays reach zero.

A REST mirror exists (`POST /colibri/v2/conferences`, `PATCH .../{id}`), disabled by default. Document 04 gives the full element inventory.

## 9. Threading model

1. Upstream uses Java thread pools, not coroutines: `CPU_POOL` for packet work, `IO_POOL` for socket reads, one `SCHEDULED_POOL` for timers and stats.
2. Each endpoint transceiver has its own ordered packet queue (`PacketInfoQueue`).
3. Buffers come from a pool. Handlers own buffers explicitly. The code leaves headroom bytes at the packet start.
4. [R-mx-006] The Rust design must keep per-endpoint ordered processing on the hot path. `tokio` tasks with bounded `mpsc` channels per endpoint match this model. CPU-heavy node work must not block the reactor; use a small dedicated worker pool if profiling shows contention.

## 10. Requirements summary

| ID | Requirement |
|---|---|
| R-mx-001 | SRTP decryption must accept duplicate sequence numbers (no replay check). |
| R-mx-002 | The bridge must not decode or encode media. Parse only. |
| R-mx-003 | The bridge must generate transport-cc feedback and run a delay-based estimator. |
| R-mx-004 | Allocation must consume BWE with the 15 percent threshold semantics. |
| R-mx-005 | The bridge must expose the colibri WebSocket channel with the documented URL and auth scheme. |
| R-mx-006 | Hot-path processing must stay ordered per endpoint. |
| R-mx-007 | The bridge must implement the full projection and rewriting rules of `doc/svc.md` for VP8, VP9, and AV1. |
| R-mx-008 | The bridge must implement the single-port UDP demux model. |
| R-mx-009 | The bridge must implement the Colibri2 `conference-modify` dialect with the error codes of section 8. |
| R-mx-010 | The bridge must serve `/colibri/stats`, `/metrics`, and `/about/health`. |

## Sources

- `jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/` (Endpoint.kt, Main.kt, transport/, cc/, colibri2/, websocket/, rest/)
- `jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/` (Conference.java, EndpointMessageTransport.java, cc/AdaptiveSourceProjection.java)
- `jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/` (Transceiver.kt, RtpReceiverImpl.kt, RtpSenderImpl.kt, dtls/, srtp/SrtpUtil.kt, rtcp/KeyframeRequester.kt, codec/)
- `jitsi-videobridge:jvb/src/main/resources/reference.conf`
- `jitsi-videobridge/doc/`: allocation.md, svc.md, relay.md, web-sockets.md, datachannel-communication.md, muc.md, rest-colibri2.md, statistics.md
- `jitsi-videobridge:rtp/` module (packet model)
- `jitsi-srtp`, `ice4j`, `dcsctp4j` repositories
