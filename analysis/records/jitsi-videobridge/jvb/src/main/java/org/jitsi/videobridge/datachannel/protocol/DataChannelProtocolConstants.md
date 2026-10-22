---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java
lang: java
loc: 61
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: port
risk: low
requirements: [R-mx-005]
touchpoints: [SCTP datachannel transport]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelAckMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
---

## Purpose

The wire alphabet of the Jitsi data-channel establishment protocol: message types, channel types, SCTP PPIDs, and the colibri protocol string. Every byte the bridge emits or accepts on the DCEP stream is named here.

## In the system

Consumed by the parser (dispatch), `OpenChannelMessage`/`OpenChannelAckMessage` (serialization), `DataChannel` (PPIDs on send), and `Relay` (channel type for the locally opened channel) (Relay.kt:1208-1210).

## Behavior notes

1. `PROTOCOL_STRING = "http://jitsi.org/protocols/colibri"` — the value Jitsi writes into the DCEP open's protocol field (DataChannelProtocolConstants.java:21-25). This string is how a stock client recognizes a Jitsi bridge channel (docs/04-protocol-reference.md, transport line at 99).
2. Message types: `MSG_TYPE_CHANNEL_OPEN = 0x3`, `MSG_TYPE_CHANNEL_ACK = 0x2` (DataChannelProtocolConstants.java:31-32); these match RFC 8832 DATA_CHANNEL_OPEN/ACK.
3. Channel types: 0x00 reliable, 0x80 reliable-unordered, 0x01/0x81 rexmit partial, 0x02/0x82 timed partial — bit 0x80 is the unordered flag (DataChannelProtocolConstants.java:38-43).
4. PPIDs: DCEP = 50, string = 51, binary = 53 (DataChannelProtocolConstants.java:45-60); the DCEP PPID cites draft-ietf-rtcweb-data-protocol-08 section 8.1.

## Rust design

Port: these become `const` items (or enum discriminants for the message types) in `crates/bridge`'s datachannel module. Values must stay byte-identical; the protocol string is a compatibility surface, not a constant to rename.

## Performance opportunities

None applies: compile-time constants.

## Tests and fixtures

No upstream tests exist; `tests_to_port` is empty for that reason, not by omission. The values are verified by the `dtls/` SCTP capture (open/ack bytes) plus round-trip unit tests written in Rust.

## Open questions

none
