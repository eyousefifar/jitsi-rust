---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt
lang: kt
loc: 35
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["conference-modified@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt"
fixtures_needed: ["colibri2/"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
---

## Purpose

The value type returned by a successful Colibri2 allocation: what the focus learned about one endpoint's resources on one bridge (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt:21-35). It is the output half of `ColibriSessionManager.allocate` (ColibriSessionManager.kt:49-50).

## In the system

Constructed in exactly one place: `ColibriV2SessionManager.handleResponse`, after parsing the `conference-modified` IQ result (ColibriV2SessionManager.kt:838-844). Its fields come from: the session's cached `feedbackSources` (set from the create response at ColibriV2SessionManager.kt:826-828), the parsed endpoint transport, and the bridge/session metadata. The consumer is the allocation path in `ParticipantInviteRunnable` / conference code that builds the Jingle offer from the transport and sources (docs/03-control-plane.md#3 steps 7, 9-10). See [jicofo:.../colibri/Colibri2Session.kt] record facts 16-17 for the wire origin of `sources` and transport.

## Behavior notes

1. `sources` is a `ConferenceSourceMap`: the sources the bridge advertises (owner `jvb`), parsed from the create response and reused for every later allocation on that session (ColibriAllocation.kt:24-26; ColibriV2SessionManager.kt:826-828, 838-839).
2. `transport` is the bridge-side `IceUdpTransportPacketExtension`: ICE candidates, DTLS fingerprint, and the colibri WebSocket advertisement carried inside it (ColibriAllocation.kt:27-28; docs/04-protocol-reference.md `conference-modify` element table, `<transport>`).
3. `region` is the bridge's region, possibly null (ColibriAllocation.kt:29-30).
4. `bridgeSessionId` identifies the Colibri2 session; nullable (ColibriAllocation.kt:31-32).
5. `sctpPort` is the SCTP port advertised by the bridge when datachannel-over-SCTP is used; null otherwise. The manager errors when SCTP was requested but the port is absent (ColibriAllocation.kt:33-34; ColibriV2SessionManager.kt:831-835).

## Rust design

A plain `ColibriAllocation` struct in `crates/focus`, no trait, no ownership of sessions. Fields: `sources: ConferenceSourceMap`, `transport: IceUdpTransport` (a `crates/protocol` jingle type), `region: Option<String>`, `bridge_session_id: Option<String>`, `sctp_port: Option<u16>`. Built by the response handler exactly at the point upstream builds it ([jicofo:.../colibri/ColibriV2SessionManager.kt] record). Types come from `crates/protocol` (jingle transport, colibri2 sources) per docs/07 section 3. The SCTP-requested-but-missing check stays in the manager, not the struct (fact 5). `ConferenceSourceMap` should be `Arc`-shared rather than deep-copied if fan-out to many participants shows copies in profiles.

## Performance opportunities

None applies. One instance per participant allocation; construction is field moves out of the parsed response (checklist item 1: zero extra allocations by design).

## Tests and fixtures

Covered by `ColibriV2SessionManagerTest.kt` (allocation assertions on all five fields). Fixtures from the shared `colibri2/` set ([jicofo:.../colibri/Colibri2Session.kt] record): a `conference-modified` response with transport and SCTP, and one without SCTP for the error path.

## Open questions

none
