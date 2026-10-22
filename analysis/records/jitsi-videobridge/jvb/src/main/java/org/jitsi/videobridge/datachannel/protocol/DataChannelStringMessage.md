---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelStringMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelStringMessage.java
lang: java
loc: 57
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: adapt
risk: low
requirements: [R-mx-005]
touchpoints: [SCTP datachannel transport, colibri websocket JSON]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri-ws/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
---

## Purpose

A PPID-51 string payload. This is the carrier of every bridge-channel JSON message that rides SCTP instead of the WebSocket: both message transports converge here.

## In the system

Produced by the parser for inbound PPID 51 (DataChannelProtocolMessageParser.java:64-66) and by `DataChannel.sendString` for outbound (DataChannel.java:152-153). Consumed by `EndpointMessageTransport.onDataChannelMessage` and `RelayMessageTransport.onDataChannelMessage`, which read `.data` and run the JSON catalog (EndpointMessageTransport.java:235-238; RelayMessageTransport.kt:237-238).

## Behavior notes

1. Inbound parse decodes the full payload as UTF-8 into a `String` (DataChannelStringMessage.java:43-47).
2. Outbound `getBuffer` re-encodes UTF-8 into a fresh byte array (DataChannelStringMessage.java:53-56) — so one send does decode-then-encode with no wire-visible change for valid UTF-8.
3. The field is `public final String data` — consumers read it directly with no accessor (DataChannelStringMessage.java:27).

## Rust design

Adapt: enum variant `String(Bytes)` holding the raw payload; UTF-8 validation is deferred to the JSON layer's `str::from_utf8`, removing fact 2's round trip. Outbound `sendString` serializes the JSON straight into the SCTP message buffer.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep bytes, validate UTF-8 once at JSON parse | Removes one allocation + one copy per message | low | Checklist item 1: every colibri control message takes this path when WebSocket is unavailable (docs/10#2 S6) |

## Tests and fixtures

No upstream tests. UTF-8 round trip covered by parser unit tests; the JSON content it carries is the `colibri-ws/` fixture set (same catalog on both transports).

## Open questions

none
