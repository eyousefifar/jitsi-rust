# 04 — Protocol Reference

| Field | Value |
|---|---|
| Document | 04-protocol-reference |
| Status | Approved |
| Date | 2026-10-15 |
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
| COIN | XEP-0298 | Rare | Conference info |
| Rayo | XEP-0327 | SIP dial-out | `dial`, `ref`, `hangup` |
| Message moderation | XEP-0425 + XEP-0424, XEP-0308 | Chat moderation | Fasten, retract, correct |
| Component protocol | XEP-0114 | Optional | Internal components |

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
| `<visitors>` | `jitsi:visitors` | client ↔ focus ↔ component | Visitor promotion/deny. Children: connect-vnode, disconnect-vnode, broadcast. |
| graceful/forceful shutdown IQs | colibri family | focus → bridge | Drain and shutdown. |
| `<jingle-info>` | jingleinfo | server → client | Legacy STUN fallback. |
| Rayo `dial`/`ref`/`hangup` | XEP-0327 | focus ↔ jigasi | SIP call control. |
| `<input-evt>` | inputevt | client ↔ focus | Remote control. |

## 4. Colibri2 element reference

Namespace `jitsi:colibri2`. Root element `conference-modify` with attributes: `meeting-id`, `create`, `expire`, `name`, `rtcstats-enabled`.

| Child element | Present in | Contents |
|---|---|---|
| `<endpoint>` | modify | Attributes: `id`, `create`, `expire`, `ice-controlling`, `stats-id`, `visitor`, `ready`. |
| `<transport>` | endpoint | ICE: `ufrag`, `pwd`, `ice-controlling`, `<candidate>` list. DTLS: `<fingerprint>`. WebSocket advertisement element (URL, active flag). Namespace of the advertisement element: `http://jitsi.org/protocol/colibri` (v1 element, reused in v2 transport). |
| `<sctp>` | endpoint | One SCTP connection toggle. |
| `<media>` | endpoint | Per media type: payload types, RTP header extensions, `extmap-allow-mixed`. |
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

## 6. Bridge channel catalog

Transport: colibri WebSocket (primary) or SCTP data channel (protocol string `http://jitsi.org/protocols/colibri`). Messages are JSON with field `colibriClass`.

Inbound (client to bridge): `ClientHello`, `ReceiverVideoConstraintsMessage`, `LastNMessage`, `VideoTypeMessage`, `SourceVideoTypeMessage`, `ReceiverAudioSubscriptionMessage`, `EndpointMessage`, `EndpointStats`.

Outbound (bridge to client): `ServerHello`, `ForwardedSourcesMessage`, `SenderSourceConstraintsMessage`, `ConnectionStats`, `DominantSpeakerEndpointChangeEvent`, `EndpointConnectivityStatusChangeEvent`, `EndpointMessage`, `EndpointStats`, `VideoSourcesMap`, `AudioSourcesMap`, `SyntheticSourceSendingChangeEvent`.

WebSocket URL scheme: `wss://host/colibri-ws/{server-id}/{conf-id}/{endpoint-id}/{colibri}?pwd={password}`. The password equals the ICE pwd. See `doc/web-sockets.md` and document 02, section 7.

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
    <endpoint id='ep-1' create='true' ice-controlling='true' stats-id='Alice'>
      <transport xmlns='jitsi:colibri2' ufrag='...' pwd='...' ice-controlling='true'>
        <candidate .../>
        <fingerprint xmlns='urn:xmpp:jingle:apps:dtls:0' hash='sha-256' setup='actpass'>...</fingerprint>
      </transport>
      <media .../>
      <sources .../>
    </endpoint>
  </conference-modify>
</iq>
```

Mark the exact attribute placement inside `<transport>` as `unverified` at the XML-attribute level. The `jitsi-xmpp-extensions` source files are the authority. The analysis system (document 08) extracts exact schemas from them.

## 10. Requirements

| ID | Requirement |
|---|---|
| R-pr-001 | The `protocol` crate must model every element in sections 3 to 6 with parse and serialize. |
| R-pr-002 | Conformance tests must round-trip every model against captured stanzas from upstream components. |
| R-pr-003 | Unknown children and attributes must not break parsing (forward compatibility). |

## Sources

- `jitsi-xmpp-extensions` repository, `master`, 2026-10-15.
- `jitsi-videobridge/doc/web-sockets.md`, `datachannel-communication.md`, `rest-colibri2.md`.
- `jicofo` IQ handlers (see document 03, section 2.1).
- `lib-jitsi-meet:modules/xmpp/` (client half).
- `jitsi-meet:config.js` (client defaults).
