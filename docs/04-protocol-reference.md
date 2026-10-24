# 04 — Protocol Reference

| Field | Value |
|---|---|
| Document | 04-protocol-reference |
| Status | Approved |
| Date | 2026-10-25 (M0.9 doc-update pass; corrections cite analysis records) |
| Applies to | The Rust `protocol` crate; interop testing |

## 1. Purpose

This document is the complete wire inventory. It lists every protocol element that crosses a network boundary in a Jitsi deployment. The Rust `protocol` crate implements these models. Conformance tests (document 06) verify each entry.

## 2. Standard protocols

| Protocol | Reference | Used by | Notes |
|---|---|---|---|
| XMPP core/IM | RFC 6120, RFC 6121 | All signaling | Clients, focus, bridges (brewery MUC) |
| XMPP over WebSocket | RFC 7395 | Clients | Primary transport |
| BOSH | XEP-0124, XEP-0206 | Clients (legacy) | Fallback transport |
| Stream management | XEP-0198 | Clients, focus | Session resume |
| Ping | XEP-0199 | Clients, servers | Liveness |
| MUC | XEP-0045 | All | Rooms, roles, affiliations |
| Service discovery | XEP-0030 | All | disco#info, disco#items |
| Entity capabilities | XEP-0115 | Clients, focus | Feature hashing |
| External services | XEP-0215 | Clients | TURN/STUN credentials |
| Jingle | XEP-0166 | Clients, focus, P2P | Session management |
| RTP over Jingle | XEP-0167 | Clients, focus | Payload types, header extensions |
| ICE-UDP transport | XEP-0176 | Clients, focus | Candidates |
| DTLS-SRTP fingerprints | XEP-0320 | Clients, focus | `fingerprint` elements |
| Source-specific media | XEP-0339 (ssma) | Clients, focus | `source`, `ssrc-group`, `rid` |
| SCTP datachannel transport | draft jingle dtls-sctp | Clients | `sctpmap` |
| COIN | XEP-0298 | None | Conference info. Zero consumers in the analyzed corpus (jicofo, jigasi, jitsi-videobridge, lib-jitsi-meet); dropped (`decision: drop` across all 10 `extensions/coin/` records, e.g. `analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/coin/COINPacketExtension.md`). Do not port. |
| Rayo | XEP-0327 | SIP dial-out | `dial`, `ref`, `hangup`. jigasi answers the dial IQ (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.md`); the jitsi-meet prosody filter `mod_filter_iq_rayo` gates it (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_filter_iq_rayo.md`). |
| Message moderation | XEP-0425 + XEP-0424, XEP-0308 | Chat moderation | Fasten, retract, correct. Two wire generations are live (see section 3, message-moderation row). |
| RTMP/RTMPS | Adobe RTMP (not XMPP) | Jibri egress | `rtmp://`/`rtmps://` streaming URLs are a network touchpoint: scheme `rtmp|rtmps` after lowercase, optional port, YouTube ingest hosts require a stream-key path segment (`analysis/records/jibri/src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.md` facts 2-6). The Rust `recorder` crate validates these URLs; the `protocol` crate carries the URL shape only. |
| Component protocol | XEP-0114 | Optional | Internal components |
| Misc standard XEPs | XEP-0203 delay (`urn:xmpp:delay`), XEP-0334 hints (`urn:xmpp:hints`), XEP-0308 message-correct (`urn:xmpp:message-correct:0`), XEP-0297 forward (`urn:xmpp:forward:0`), XEP-0422 occupant-id (`urn:xmpp:occupant-id:0`), XEP-0424 retract, XEP-0377 abuse reporting (`urn:xmpp:reporting:1`), `jabber:iq:version` | Prosody plugins, jigasi | Used inside plugin flows: mod_fmuc delay; mod_muc_message_moderation correct/hints; moderation retract + occupant-id. (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_fmuc.md`, `.../mod_muc_message_moderation.md` touchpoints.) |

Dropped upstream packages with zero consumers (records say `decision: drop`; do not port): `extensions/thumbnail/` (XEP-0261, `analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/thumbnail/`), `extensions/vcardavatar/` (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/vcardavatar/`), `extensions/condesc/` (Jingle congestion control, `analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/condesc/`), and the colibri1 JSON-over-WebSocket `packet` flow superseded by colibri2 (see section 6). Wave-26 bulk normalization: STATE.md batch 103.

## 3. Jitsi custom IQs

Source of truth: `jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/` and `.../kotlin/...`.

| Element | Namespace | Direction | Purpose |
|---|---|---|---|
| `<conference>` | `http://jitsi.org/protocol/focus` | client → focus | Conference request. Attributes: `room`, `ready`, `focusjid`, `session-id`, `machine-uid`, `identity`, `vnode`, `token`. Children: `<property name value>`. |
| `<mute>` | `http://jitsi.org/jitmeet/audio` / `.../video` / `.../desktop` | client ↔ focus | Mute control. Attributes `jid`, `actor`. Child text `true`/`false`. |
| `<conference-modify>` / `<conference-modified>` | `jitsi:colibri2` | focus ↔ bridge | The only bridge control dialect. |
| `<jibri>` | `http://jitsi.org/protocol/jibri` | client → focus → jibri | Recording control. Attributes: `action`, `status`, `recording_mode`, `room`, `streamid`, `session_id`, `failure_reason`, `should_retry`. |
| `<health-check/>` | health namespace | focus → bridge | Bridge liveness. |
| `<login-url>` / logout IQs | login-url family | client ↔ focus | External JWT / Shibboleth flow. |
| `<clientrequirements>` + `<missing-feature>` | clientrequirements | focus → client | Minimum client version enforcement. |
| `<visitors>` | `jitsi:visitors` | client ↔ focus ↔ component | Visitor promotion/deny. Attributes: `room`, `focusjid` (component → client only; the Smack model has no slot for it and a Smack round-trip drops it — the Rust model must keep it, `analysis/records/jitsi-xmpp-extensions/src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.md` fact 7, `analysis/records/jitsi-meet/resources/prosody-plugins/mod_visitors_component.md` fact 5). Children: connect-vnode, disconnect-vnode, broadcast, promotion-response. |
| graceful/forceful shutdown IQs | colibri family | focus → bridge | Drain and shutdown. |
| message-moderation | `urn:xmpp:message-moderate:0` and `:1` | moderator → room | XEP-0425 retraction. v0.2: `apply-to@urn:xmpp:fasten:0` wrapping `moderated@urn:xmpp:message-moderate:0`; v0.3: `moderate@urn:xmpp:message-moderate:1` wrapping `retract@urn:xmpp:message-retract:1`. Both generations parse and emit (`analysis/records/docker-jitsi-meet/prosody/rootfs/prosody-plugins/mod_muc_moderation.md` facts 6, 8, 12). |
| `<jingle-info>` | jingleinfo | server → client | Legacy STUN fallback. Dropped: zero consumers in the corpus (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/jingleinfo/`; STATE.md batch 103). Do not port. |
| Rayo `dial`/`ref`/`hangup` | XEP-0327 | focus ↔ jigasi | SIP call control. |
| `<input-evt>` | inputevt | client ↔ focus | Remote control. Dropped: zero consumers in the corpus (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/inputevt/`; STATE.md batch 103). Do not port. |
| `colibri-stats` | `http://jitsi.org/protocol/colibri` (ColibriStatsExtension) | bridge → MUC/brewery presence; also IQ | v1 stats extension: name/value pairs and maps. Carries the version stat in brewery presence (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.md`; `analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.md`). |
| graceful-shutdown / force-shutdown | `http://jitsi.org/protocol/colibri` | focus → bridge | Element names of the shutdown row above (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIQ.md`, `.../ForcefulShutdownIQ.md`). |
| `<health-check/>` | `http://jitsi.org/protocol/healthcheck` | focus → bridge | Bridge liveness (namespace fixed from the earlier "health namespace"; `analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/health/` records). |
| `<clientrequirements>` + `<missing-feature>` | `jitsi:client-requirements` | focus → client | Minimum client version enforcement (`analysis/records/jitsi-xmpp-extensions/src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.md`, `.../MissingFeatureExtension.md`). |
| `<session-invalid>` / `<bridgeNotAvailable>` | `http://jitsi.org/protocol/focus` | focus → client | Conference IQ error payloads (`analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.md`; `analysis/records/lib-jitsi-meet/modules/xmpp/ChatRoom.md`). |
| `<conference-properties>` | `http://jitsi.org/protocol/focus` | focus → client presence | Audio/video/feature room properties broadcast (`analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.md`). |
| jibri presence/status payloads | `http://jitsi.org/protocol/jibri` (+ `/call_state`) | jibri → focus/client | `jibri-recording-status` (recordingXMLUtils), `recording-params` (JibriSession), `busy-status` (JibriBusyStatusPacketExt), `sip-call-state` (SipCallState). (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/jibri/` records; `analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.md`.) |
| `ssrc-info` | `http://jitsi.org/jitmeet` | client presence | SSRC ownership keyed by owner JID; the focus and bridge read it for source-name signaling (`analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.md`). |
| `client-version` | `http://jitsi.org/jitmeet` and `http://jitsi.org/protocol/focus` | client presence | App/os/version triple (`analysis/records/jitsi-xmpp-extensions/src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/ClientVersionPacketExtension.md`). |
| jigasi presence payloads | `jabber:client` / `http://jitsi.org/protocol/jigasi` | jigasi presence | `transcription-status` (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.md`), `transcription-request`/`requestingTranscription` (`.../TranscriptionRequestExtension.md`), `transcription-language`, `translation-language`, `audio-translation` errors (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_audio_translation_component.md`), raise-hand (`analysis/records/jigasi/src/main/java/org/jitsi/jigasi/xmpp/extensions/RaiseHandExtension.md`), jigasi initiator extension (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_filter_iq_rayo.md`). |
| `av-moderation` | `http://jitsi.org/protocol/av-moderation` | client ↔ component ↔ focus | AV moderation enable/disable with actor/disabled children (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_room_metadata_component.md`; `analysis/records/jicofo/jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.md`). |
| traceparent | `jitsi:opentelemetry` | jicofo ↔ jigasi / jibri | W3C trace context carried on IQs (`analysis/records/jicofo/jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.md`; colibri2's `<trace-parent>` in section 4 is the bridge-side form). |
| Jingle jitsi extensions | `urn:xmpp:jingle:1` payloads | focus ↔ client / jigasi | `session-info` with `<bridge-session>` (`urn:xmpp:jingle:apps:rtp:info:1`): ICE-restart request and `restart` attribute; `unmute` in the same info namespace; `source-frame-height` (namespace `jitsi`) in content-modify; `remote-candidate` (`urn:xmpp:jingle:transports:ice-udp:1`); `transfer`/`transferred` (`urn:xmpp:jingle:transfer:0`) for jigasi call transfer. (`analysis/records/lib-jitsi-meet/modules/xmpp/JingleSessionPC.md` facts 6-7, 10; `analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/jingle/RemoteCandidatePacketExtension.md`.) |

## 4. Colibri2 element reference

Namespace `jitsi:colibri2`. Root element `conference-modify` with attributes: `meeting-id`, `create`, `expire`, `name`, `rtcstats-enabled`.

| Child element | Present in | Contents |
|---|---|---|
| `<endpoint>` | modify | Attributes: `id`, `create`, `expire` (inherited from the shared entity), plus `stats-id`, `muc-role`, `diarize`. `diarize` is tri-state (absent ≠ false). `ice-controlling` is NOT an endpoint attribute — it lives on `<transport>`. Visitor state is not an endpoint attribute: it travels as `muc-role='visitor'` plus vnode routing. (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.md` facts 2, 3, 8; stale row corrected per its fact 9.) |
| `<transport>` | endpoint | Wrapper attributes: `ice-controlling`, `use-unique-port`, `ice-restart`. Inner ICE-UDP child (`urn:xmpp:jingle:transports:ice-udp:1`): `ufrag`, `pwd`, `ice-generation` (restart-round tag; jitsi extension, not in XEP-0166; absent = generation -1), `<candidate>` list, DTLS `<fingerprint>`, `rtcp-mux`. WebSocket advertisement element (attributes `url`, `active`), namespace `http://jitsi.org/protocol/colibri` (v1 element, reused in v2 transport). Relay transports advertise `colibri-relay-ws` URLs (section 6). (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.md` facts 1, 5; `analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.md` for `ice-generation`.) |
| `<sctp>` | endpoint | One SCTP connection toggle. |
| `<media>` | endpoint | Per media type: payload types, RTP header extensions, `extmap-allow-mixed`. Carries `media-source` children for source description (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.md`). |
| `<sources>` | endpoint | `<ssrc>`, groups: FID (RTX), SIM (simulcast), FEC. Source names. |
| `<force-mute>` | endpoint, per media | Initial muted state. |
| `<initial-last-n>` | endpoint | Initial LastN value. |
| `<connect>` / `<connects>` | conference | Teleconnection wiring (transcriber, recorder). JSON-serializable. |
| `<capability>` | endpoint | Feature negotiation (source-name, SSRC rewriting, MID demux). |
| `<relay>` | conference | Bridge-to-bridge media creation. Max one per IQ. |
| `<error>` | result | `bad_request`, `conflict`, `item_not_found`, `feature_not_implemented`. |
| `<trace-parent>` | modify | OpenTelemetry trace context. |

Create responses include feedback sources with IDs `jvb-a0` (audio) and `jvb-v0` (video).

## 5. Presence extensions

Carried in MUC presence by clients and the focus. Source: `jitsi-xmpp-extensions`, package `jitsimeet`.

| Element | Purpose |
|---|---|
| `audiomuted`, `videomuted` | Current mute state |
| `startmuted` | Join policy for the sender |
| `stats-id` | Stable stats identifier |
| `region` | Datacenter region |
| `identity` | Identity label from JWT context |
| `email`, `avatar-id`, `avatar-url` | User profile |
| `features` / `feature` | Client feature list |
| `codec-list` | Preferred codecs |
| `ice-state`, `bridge-session` | Transport state reporting |
| `json-message` (`http://jitsi.org/jitmeet`) | Envelope for speakerstats, polls, lobby notices, AV moderation, room metadata payloads |
| `componentversions` | Version advertisement by focus and bridge |
| `reservation-error` | Reservation failure propagation |
| `jitsi_participant_<name>` dotted property family | Generic participant property: `setLocalParticipantProperty(name)` emits a direct presence child whose element name is `jitsi_participant_` + name (dots preserved in the element name). There is no wrapping `jitsi-participant-metadata` container element on the wire — the records use that phrase as a label for this family. Known members: `jitsi_participant_e2ee.enabled` (text `true`/`false`), `jitsi_participant_e2ee.idKey.curve25519`, `jitsi_participant_e2ee.idKey.ed25519` (base64 text), `jitsi_participant_codecList`, `jitsi_participant_codecType`, `jitsi_participant_diarize`, `jitsi_participant_raisedHand`, `jitsi_participant_region`, `jitsi_participant_requestingTranscription`, `jitsi_participant_transcription_language`, `jitsi_participant_translation_language`. (`analysis/records/lib-jitsi-meet/modules/e2ee/OlmAdapter.md` fact 2 + `analysis/records/lib-jitsi-meet/modules/e2ee/OlmAdapter-notes.md` presence note; `lib-jitsi-meet:JitsiConference.ts:4621-4639` via that record; `analysis/records/jicofo/jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.md` for codecType/diarize reads.) |
| `jitsi_participant_codecList` | Ordered video codec preference list, namespace `jabber:client`, comma-separated text. The extension getter/setter lowercase the text; the client-side reader (`SignalingLayerImpl.ts:298`) does not — an uppercase sender value keeps its case on the client while the focus sees lowercase. The Rust parser must preserve raw text and lowercase only in the typed accessor. (`analysis/records/jitsi-xmpp-extensions/src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecList.md` facts 1-2, 4.) |
| `SourceInfo` | Per-source presence state (`muted`, `videoType`) carried in the metadata family; parsed by `SignalingLayerImpl`. (`analysis/records/lib-jitsi-meet/JitsiParticipant.md` fact 2.) |
| `speakerstats`, `faceLandmarks` | `http://jitsi.org/jitmeet` groupchat messages to the speakerstats component: `room`, `silence`, landmark attributes (`analysis/records/lib-jitsi-meet/modules/xmpp/xmpp.md` fact 14; `analysis/records/jitsi-meet/resources/prosody-plugins/mod_speakerstats_component.md`). |
| `userinfo` | `http://jitsi.org/jitmeet/userinfo` presence child with a `robot` boolean attribute (SIP gateway / recorder marker) (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/jitsimeet/UserInfoPacketExt.md`). |
| `flip_device` | MUC presence child handled by `mod_muc_flip` (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_flip.md`). |
| `permissions` (self-presence) | `http://jitsi.org/jitmeet` child in the focus's own presence carrying room permission flags (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_room_metadata_component.md`). |
| `room-metadata` | `http://jitsi.org/jitmeet` json-message payload family (`room_metadata`) published by the metadata component (`analysis/records/jitsi-meet/resources/prosody-plugins/mod_room_metadata_component.md`). |
| `startmuted` | `http://jitsi.org/jitmeet/start-muted` namespace (audio/video start-muted policy) |
| `nick` | XEP-0172, `http://jabber.org/protocol/nick` — jigasi and moderation flows |
| `occupant-id` | `urn:xmpp:occupant-id:0` — stable per-occupant id; message moderation copies it (see section 3) |

## 6. Bridge channel catalog

Transport: colibri WebSocket (primary) or SCTP data channel (protocol string `http://jitsi.org/protocols/colibri`). Messages are JSON with field `colibriClass`.

The complete catalog is 19 message classes tagged by the `colibriClass` field (`analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.md` fact 1; subtype table at `BridgeChannelMessage.kt:46-70`). Wire strings differ from the Kotlin class names for several types; both are given.

Inbound (client to bridge):

| colibriClass | Class | Notes |
|---|---|---|
| `ClientHello` | ClientHelloMessage | |
| `ReceiverVideoConstraints` | ReceiverVideoConstraintsMessage | all fields optional/nullable: lastN, selectedSources, onStageSources, defaultConstraints, constraints, assumedBandwidthBps (record fact 7) |
| `LastNChangedEvent` | LastNMessage | wire string is not the class name |
| `VideoTypeMessage` | VideoTypeMessage | deprecated in favor of SourceVideoTypeMessage but still parsed (record fact 8) |
| `SourceVideoTypeMessage` | SourceVideoTypeMessage | |
| `ReceiverAudioSubscription` | ReceiverAudioSubscriptionMessage | legacy `mode`/`list` form translated to `all`/`include`/`exclude` at parse time (record fact 6) |
| `EndpointMessage` | EndpointMessage | unknown fields pass through (record fact 3) |
| `EndpointStats` | EndpointStats | same pass-through envelope |

Outbound (bridge to client): `ServerHello` (ServerHelloMessage), `ForwardedSources` (ForwardedSourcesMessage), `SenderSourceConstraints` (SenderSourceConstraintsMessage), `ConnectionStats`, `DominantSpeakerEndpointChangeEvent` (class DominantSpeakerMessage), `EndpointConnectivityStatusChangeEvent` (class EndpointConnectionStatusMessage; boolean `active` serializes as a JSON string, record fact 4), `EndpointMessage`, `EndpointStats`, `VideoSourcesMap`, `AudioSourcesMap` (mapping fields `source`, `owner`, `ssrc`, `rtx` video-only, optional `mid`), `SyntheticSourceSendingChangeEvent` (flat sourceName/sending/timestamp).

Relay channel (bridge to bridge): `AddReceiver`, `RemoveReceiver` (AddReceiverMessage/RemoveReceiverMessage; fields `bridgeId`, `endpointId`).

WebSocket URL schemes (`analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.md` facts 1-6; source `ColibriWebSocketService.kt:60-95`):

- Endpoint: `{ws\|wss}://{domain}/colibri-ws/{server-id}/{conf-id}/{endpoint-id}?pwd={password}`
- Relay: `{ws\|wss}://{domain}/colibri-relay-ws/{server-id}/{conf-id}/{relay-id}?pwd={password}` — built only when relays are enabled; one servlet serves both path trees and distinguishes them by prefix.

The `pwd` query parameter is a random 24-character alphanumeric URL-safe string generated with `SecureRandom` at endpoint/relay creation and constant for that endpoint's or relay's lifetime. It is NOT the ICE pwd — both owners state this in their field docs. It never rotates, because the peer re-dials the same advertised URL on every reconnect. (`analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.md` facts 1-3.) See `doc/web-sockets.md` and document 02, section 7.

## 7. Media security profiles

| Item | Value |
|---|---|
| SRTP profiles | `SRTP_AES128_CM_HMAC_SHA1_80`, `SRTP_AES128_CM_HMAC_SHA1_32`, `SRTP_NULL_HMAC_SHA1_32`, `SRTP_NULL_HMAC_SHA1_80`, `AEAD_AES_128_GCM`, `AEAD_AES_256_GCM` |
| DTLS role | From Jingle `setup`: `actpass` / `active` / `passive` |
| Replay protection | Disabled by the bridge (see R-mx-001) |
| SCTP over DTLS | Port 5000, one stream |
| Keying material export | Standard DTLS exporter, client and server keys sequential |

## 8. Client capability strings

Clients advertise these feature strings through XEP-0115 (source: lib-jitsi-meet caps). The server must not require them, but conformance tests exercise them.

| Feature string | Meaning |
|---|---|
| `http://jitsi.org/json-encoded-sources` | Multi-stream source signaling via JSON in Jingle |
| `urn:ietf:rfc:4588` | RTX support |
| `http://jitsi.org/opus-red` | Opus RED support |
| `http://jabber.org/protocol/rtp-mid` | MID extension |
| `https://jitsi.org/meet/e2ee` | E2EE capability (browser only today) |
| `https://jitsi.org/protocol/colibri` | Bridge channel support |
| `urn:ietf:rfc:5761` | RTCP mux |
| `urn:ietf:params:rtp-hdrext:toffset`, `ssrc-audio-level`, `abs-send-time`, `transport-cc` | Header extensions |
| `ssrc-rewriting-1`, `rtp-mid-demux`, `source-name`, `client-requirements-1` | Bridge/focus capabilities |

## 9. Signaling envelope examples

### 9.1 Conference request

```xml
<iq type='set' to='focus.domain'>
  <conference xmlns='http://jitsi.org/protocol/focus'
              room='room@conference.domain'
              machine-uid='...'>
    <property name='startAudioMuted' value='10'/>
    <property name='startVideoMuted' value='0'/>
  </conference>
</iq>
```

### 9.2 Colibri2 create

```xml
<iq type='set' to='jvb@auth.internal-muc.domain/jvb-1'>
  <conference-modify xmlns='jitsi:colibri2'
                     meeting-id='...' create='true' name='room@conference.domain'>
    <endpoint id='ep-1' create='true' stats-id='Alice'>
      <transport xmlns='jitsi:colibri2' ice-controlling='true'>
        <transport xmlns='urn:xmpp:jingle:transports:ice-udp:1' ufrag='...' pwd='...'>
          <candidate .../>
          <fingerprint xmlns='urn:xmpp:jingle:apps:dtls:0' hash='sha-256' setup='actpass'>...</fingerprint>
        </transport>
      </transport>
      <media .../>
      <sources .../>
    </endpoint>
  </conference-modify>
</iq>
```

Attribute placement follows the records: `ice-controlling` is a wrapper attribute of the colibri2 `<transport>` (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.md` fact 1), while `ufrag`/`pwd`/`ice-generation` belong to the inner ICE-UDP transport element (`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.md`). The `jitsi-xmpp-extensions` source files are the authority. The analysis system (document 08) extracts exact schemas from them.

### 9.3 Jitsi extension examples (M0.9 additions)

ICE restart generation tag on a client `transport-info` (jitsi extension, not in XEP-0166; the client signals its new credentials tagged `ice-generation`, and the bridge accepts only a newer generation than last seen):

```xml
<iq type='set' from='...' to='...'>
  <jingle xmlns='urn:xmpp:jingle:1' action='transport-info' sid='...'>
    <content name='...'>
      <transport xmlns='urn:xmpp:jingle:transports:ice-udp:1'
                 ufrag='...' pwd='...' ice-generation='2'>
        <candidate .../>
      </transport>
    </content>
  </jingle>
</iq>
```

(`analysis/records/lib-jitsi-meet/modules/xmpp/JingleSessionPC.md` fact 7 and Rust-design obligation; `analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.md` facts 17-18.)

E2EE identity-key presence from the `jitsi_participant_` dotted property family (no container element; dotted element names carry dots):

```xml
<presence to='room@conference.domain/nick'>
  <jitsi_participant_e2ee.enabled>true</jitsi_participant_e2ee.enabled>
  <jitsi_participant_e2ee.idKey.curve25519>BASE64</jitsi_participant_e2ee.idKey.curve25519>
  <jitsi_participant_e2ee.idKey.ed25519>BASE64</jitsi_participant_e2ee.idKey.ed25519>
</presence>
```

(`analysis/records/lib-jitsi-meet/modules/e2ee/OlmAdapter.md` fact 2; `analysis/records/lib-jitsi-meet/modules/e2ee/OlmAdapter-notes.md` presence note.)

Visitor promotion response — component to client, `set` with `room` + `focusjid` + `promotion-response` (the Rust model must keep `focusjid`; Smack drops it):

```xml
<iq type='set' from='visitors.domain' to='...'>
  <visitors xmlns='jitsi:visitors'
            room='room@conference.domain'
            focusjid='focus.domain'>
    <promotion-response id='uuid' allow='true'/>
  </visitors>
</iq>
```

(`analysis/records/jitsi-meet/resources/prosody-plugins/mod_visitors_component.md` fact 5; `analysis/records/jitsi-xmpp-extensions/src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.md` fact 7.)

Message moderation — v0.2 fasten shape and v0.3 moderate shape (both must parse and emit):

```xml
<!-- v0.2: apply-to@urn:xmpp:fasten:0 wrapping moderated@urn:xmpp:message-moderate:0 -->
<message to='room@conference.domain' type='groupchat'>
  <apply-to xmlns='urn:xmpp:fasten:0' id='stanza-id'>
    <moderated xmlns='urn:xmpp:message-moderate:0' by='moderator-nick'>
      <retract xmlns='urn:xmpp:message-retract:0'/>
      <reason>why</reason>
    </moderated>
  </apply-to>
</message>

<!-- v0.3: moderate@urn:xmpp:message-moderate:1 wrapping retract@urn:xmpp:message-retract:1 -->
<message to='room@conference.domain' type='groupchat'>
  <moderate xmlns='urn:xmpp:message-moderate:1' id='stanza-id'>
    <retract xmlns='urn:xmpp:message-retract:1'>
      <reason>why</reason>
    </retract>
  </moderate>
</message>
```

(`analysis/records/docker-jitsi-meet/prosody/rootfs/prosody-plugins/mod_muc_moderation.md` facts 6, 8, 12.)

Rayo dial IQ (focus ↔ jigasi SIP call control):

```xml
<iq type='set' from='focus.domain' to='jigasi.domain' id='dial-1'>
  <dial xmlns='urn:xmpp:rayo:1'
        from='...' to='sip:number@host' timeout='60'>
    <header name='Jitsi-Conference-Room' value='room@conference.domain'/>
  </dial>
</iq>
```

(`analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.md`; namespaces `urn:xmpp:rayo:1` per the record's touchpoints.)

RTMP streaming URL touchpoint (jibri egress, not XMPP): scheme `rtmp` or `rtmps` after lowercasing, optional port, host allow-list, YouTube ingest hosts (`a.rtmp.youtube.com`, `b.rtmp.youtube.com`) require a stream-key final path segment (`analysis/records/jibri/src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.md` facts 2-6).

## 10. Requirements

| ID | Requirement |
|---|---|
| R-pr-001 | The `protocol` crate must model every element in sections 3 to 6 with parse and serialize. |
| R-pr-002 | Conformance tests must round-trip every model against captured stanzas from upstream components. |
| R-pr-003 | Unknown children and attributes must not break parsing (forward compatibility). |
| R-pr-004 | The `visitors` element model must keep the `focusjid` attribute, which the upstream Smack model drops on round-trip (section 3). |

Coverage note (M0.9): sections 3 to 6 name every XMPP wire element, namespace, and `colibriClass` string from `analysis/indexes/protocol-index.json`. The index additionally aggregates non-element touchpoints — HTTP routes, JSON payload shapes, Prosody event names, config keys — which are specified in documents 02 (media plane) and 03 (control plane) instead. COIN and condesc elements appear in section 2 only as dropped packages. Every correction above cites the analysis record that proved it.

## Sources

- `jitsi-xmpp-extensions` repository, `master`, 2026-10-15.
- `jitsi-videobridge/doc/web-sockets.md`, `datachannel-communication.md`, `rest-colibri2.md`.
- `jicofo` IQ handlers (see document 03, section 2.1).
- `lib-jitsi-meet:modules/xmpp/` (client half).
- `jitsi-meet:config.js` (client defaults).
