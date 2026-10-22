---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelMessage.java
lang: java
loc: 30
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: adapt
risk: low
requirements: [R-mx-005]
touchpoints: [SCTP datachannel transport]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelStringMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelBinaryMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java]]"
---

## Purpose

Abstract base of all data-channel messages (DCEP setup messages, string payloads, binary payloads). It defines one method: `getBuffer()`, the serialized form used for sending.

## In the system

Type hierarchy root only. The parser returns this type (DataChannelProtocolMessageParser.java:44-77); `DataChannel.onIncomingMsg` switches on the concrete class (DataChannel.java:112-132).

## Behavior notes

1. The single contract is `ByteBuffer getBuffer()` (DataChannelMessage.java:24-30), so inbound payloads and outbound serializations share one type — a string message carries its decoded `String` and re-encodes on send (DataChannelStringMessage.java:53-56), while a binary message wraps its array without a copy (DataChannelBinaryMessage.java:40-44).
2. There is no common header, length, or type accessor on the base class; every wire detail lives in the subclasses (DataChannelMessage.java:24-30).

## Rust design

Adapt: becomes a Rust `enum DataChannelMessage { Open(OpenChannel), Ack, String(String), Binary(Bytes) }`. Serialization belongs to a `to_bytes()` on the enum, not to stored payloads; inbound string payloads stay as bytes until the JSON layer parses them (removes the eager UTF-8 decode of the Java parser).

## Performance opportunities

None applies: a 6-line abstract class with no data path of its own.

## Tests and fixtures

None exist upstream; the enum's round-trip tests are defined by the parser and OpenChannelMessage records.

## Open questions

none
