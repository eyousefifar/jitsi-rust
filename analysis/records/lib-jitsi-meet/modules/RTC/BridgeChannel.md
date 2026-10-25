---
id: lib-jitsi-meet:modules/RTC/BridgeChannel.ts
repo: lib-jitsi-meet
path: modules/RTC/BridgeChannel.ts
lang: ts
loc: 509
kind: source
priority: 0
target: client
subsystem: client.colibri
status: done
decision: adapt
risk: high
requirements: [R-cl-001, R-cl-002]
touchpoints: ["colibri websocket JSON", "EndpointStats", "EndpointMessage", "LastNChangedEvent", "ReceiverVideoConstraints", "ReceiverAudioSubscription", "SourceVideoTypeMessage", "DominantSpeakerEndpointChangeEvent", "EndpointConnectivityStatusChangeEvent", "ForwardedSources", "ServerHello", "VideoSourcesMap", "AudioSourcesMap", "SenderSourceConstraints"]
rust_crates: [nitro-modules]
perf_items: 2
tests_to_port: []
fixtures_needed: ["colibri-ws/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
---
## Purpose

`BridgeChannel` is the client side of the Colibri control channel to the videobridge. It carries JSON messages tagged with `colibriClass` (docs/04-protocol-reference.md#99). It runs in one of two modes over one transport: an `RTCDataChannel` created with subprotocol `http://jitsi.org/protocols/colibri`, or a WebSocket (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:88-104).

## In the system

`RTC.initializeBridgeChannel` constructs it with either a peer connection or a WebSocket url, never both (lib-jitsi-meet:modules/RTC/RTC.js, constructor guard at BridgeChannel.ts:50-54). `JitsiConference._setBridgeChannel` makes the mode choice from the Jingle offer (lib-jitsi-meet:JitsiConference.ts:1734-1773). Consumers of its emitted `RTCEvents` are `JitsiConferenceEventManager.setupRTCListeners` (dominant speaker, forwarded sources, source maps, endpoint messages; lib-jitsi-meet:JitsiConferenceEventManager.ts:531-643) and `ReceiveVideoController` (bridge BWE). The server counterpart is the bridge WebSocket endpoint (`ColibriWebSocket.java`) and the SCTP data channel handler; the message-set definition is `BridgeChannelMessage.kt` (jvb/src/main/kotlin/org/jitsi/videobridge/message/) — the colibri2 REST/IQ JSON serializer is a different, unrelated path.

## Behavior notes

1. Data channel mode: the client creates the channel named `JVB data channel` with protocol `http://jitsi.org/protocols/colibri` (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:89-93). WebSocket mode enables connection retries; data channel mode never retries (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:100-104, 469-479).
2. Retry ladder: start at 1 s, double up to a 60 s cap; skip a cycle while a socket is still connecting; stop when open (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:126-151). Retries re-arm only after the next successful open (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:179-182).
3. Graceful-close detection: a close is graceful when the client closed it, or when the code is 1001 and the local participant is alone (the bridge closes the channel for a lone participant); any other close in WebSocket mode triggers retries (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:457-470). The comment notes Cloudflare also uses 1001 (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:457-460).
4. `DATA_CHANNEL_CLOSED` fires only on the first failure, guarded by the previous `_connected` state (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:472-478).
5. Outgoing message set (all JSON with `colibriClass`): `EndpointStats` (BridgeChannel.ts:225-230), `EndpointMessage` with `msgPayload` and `to` (BridgeChannel.ts:241-247), `LastNChangedEvent` (BridgeChannel.ts:253-260), `ReceiverAudioSubscription` with `all`, `exclude`, `include` defaulting to `true`/`[]`/`[]` (BridgeChannel.ts:268-281), `ReceiverVideoConstraints` spread flat into the object (BridgeChannel.ts:288-294), `SourceVideoTypeMessage` (BridgeChannel.ts:303-310).
6. Incoming message dispatch by `colibriClass`: `ConnectionStats` (downlink BWE), `DominantSpeakerEndpointChangeEvent` (with `previousSpeakers` default `[]` and `silence`), `EndpointConnectivityStatusChangeEvent` (`active` arrives as the string `'true'`), `EndpointMessage` (drops a missing or non-object `msgPayload`), `EndpointStats`, `ForwardedSources`, `SenderSourceConstraints` (requires string `sourceName` and number `maxHeight`), `ServerHello` (logged only), `SyntheticSourceSendingChangeEvent` (validates `sourceName`, boolean `sending`, and an integer RTP timestamp in 0..2^32-1), `VideoSourcesMap`, `AudioSourcesMap` (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:348-435).
7. Unknown `colibriClass` values are re-emitted as the dynamic event name `rtc.datachannel.<colibriClass>` instead of being dropped (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:436-444). This is the forward-compatibility hook.
8. `_send` throws `Error('No opened channel')` when the channel is not open (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:499-505). Callers in `RTC` catch or propagate (unverified; check `RTC.js` send paths). — blocker: needs live observation or the referenced external source
9. WebSocket `onerror` logs nothing for WebSocket mode because the event carries no failure detail and holds a reference that hangs mobile (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:326-332).
10. `close()` is idempotent and marks `_closedFromClient`, so a later `onclose` counts as graceful (lib-jitsi-meet:modules/RTC/BridgeChannel.ts:197-208, 461-462).

## Rust design

No port for the stock client. The Nitro `colibri-channel` module (docs/05-client-integration-rn.md#5.3) reimplements this contract in native Rust:

- One enum `ColibriClientMessage` and one enum `ColibriServerMessage` with exactly the fields of facts 5-6. The JSI boundary passes typed structs; the JS fallback path serializes the same enums with `serde_json` so wire bytes stay identical ([R-cl-001], [R-cl-002]).
- Retry state machine from facts 1-4: `RetryState { attempt, timer }` with exponential backoff capped at 60 s, a `connecting` guard, and the 1001-plus-alone graceful rule that needs the participant count from the conference.
- Keep fact 7's unknown-class forwarding as `ColibriServerMessage::Unknown { class: String, raw: Value }` so new bridge messages survive a version skew.
- The strict validation of facts 6 (`SenderSourceConstraints`, `SyntheticSourceSendingChangeEvent`, `EndpointMessage`) becomes typed parsing with explicit drop-and-log on failure, matching upstream's tolerance for malformed input.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Nitro native decode: replace `safeJsonParse` plus the switch on the JS thread with typed decode over JSI (docs/10-performance-playbook.md#3 C2) | Removes per-message JS allocation and parse; visible under active-speaker churn and source-map storms | medium | Checklist items 1-3: every control message allocates a JS object today (BridgeChannel.ts:334-346); at 100 endpoints, connectivity and stats events are per-endpoint. JS fallback keeps R-cl-002. |
| Skip `JSON.stringify` on send for fixed-shape messages by building the JSON string in native (docs/10-performance-playbook.md#3 C2) | Halves the serialize/parse work per outgoing control message | low | Checklist item 2: one copy from struct to wire instead of object-then-string. Sender messages are small; gain is modest. |

Section 2 techniques do not apply (no media packets here). M6 (permessage-deflate) is a server-side choice; messages here are small, so measure first (docs/10-performance-playbook.md#4 M6). What breaks first at 10x scale: the single-threaded JS parse loop on `EndpointStats` floods from large conferences.

## Tests and fixtures

Upstream has no dedicated `BridgeChannel.spec.ts` (unverified). Required fixtures, new set `colibri-ws/`: one sample JSON per `colibriClass` of facts 5-6 captured from a stock bridge (or built from `jitsi-videobridge` message classes), a malformed `EndpointMessage` without `msgPayload`, an invalid `SyntheticSourceSendingChangeEvent` with an out-of-range timestamp, a close frame 1001 with one participant (graceful), and a close frame 1006 with three participants (retry). These fixtures also gate the bridge-side serializer work. — blocker: needs the referenced upstream source (not under reference/)

## Open questions

1. Resolved: `RTC.js` replays cached receiver state on channel open with per-send try/catch, throws endpoint-message failures to the API caller, and silently drops stats when closed (lib-jitsi-meet:modules/RTC/RTC.js:198-227, 720-747).
2. Exact server-side close semantics for the lone-participant 1001 close (which bridge component sends it). Resolve with the `ColibriWebSocket.java` record. resolved: see analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.md (corpus complete)
