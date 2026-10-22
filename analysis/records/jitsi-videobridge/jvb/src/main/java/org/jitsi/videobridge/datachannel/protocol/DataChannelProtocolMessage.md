---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessage.java
lang: java
loc: 68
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelAckMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelMessage.java]]"
---

## Purpose

Base class for DCEP setup messages (draft-ietf-rtcweb-data-protocol-08 section 5). It fixes the one common wire element: a 1-byte message-type header, and bounds label and protocol lengths at 0xFFFF.

## In the system

`OpenChannelMessage` and `OpenChannelAckMessage` extend it; only those two concrete types exist (their records). Serialization runs through `getBuffer()` (DataChannelProtocolMessage.java:56-62).

## Behavior notes

1. Header size is 1 byte; `serialize` writes the message type as one byte (DataChannelProtocolMessage.java:33, 64-67).
2. `MAX_LABEL_LENGTH` and `MAX_PROTOCOL_LENGTH` are both 0xFFFF (package-private, so usable only inside the protocol package) (DataChannelProtocolMessage.java:34-35).
3. `getBuffer()` allocates a fresh `ByteBuffer` of exactly `getSizeBytes()` and serializes into it — one allocation per sent message (DataChannelProtocolMessage.java:56-62).

## Rust design

Adapt: the header is the `#[repr(u8)]` discriminant of the message enum; the 0xFFFF caps move into the OPEN serializer as clamp constants. Allocation per send (fact 3) becomes a caller-provided `BytesMut` or a small stack buffer — DCEP messages are at most 12 + 2*0xFFFF bytes but in practice under 100.

## Performance opportunities

None applies: setup messages are sent once per channel, never per packet.

## Tests and fixtures

None exist upstream; covered through the OpenChannelMessage round-trip tests.

## Open questions

none
