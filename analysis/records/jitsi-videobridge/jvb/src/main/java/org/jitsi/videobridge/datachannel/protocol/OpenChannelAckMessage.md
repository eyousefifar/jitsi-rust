---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelAckMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelAckMessage.java
lang: java
loc: 31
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
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/RemotelyOpenedDataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
---

## Purpose

The DCEP ACK: a one-byte message (type 0x2) that completes the open/ack handshake. The bridge sends it to accept a remote open and waits for it to mark a locally opened channel ready.

## In the system

Sent by `RemotelyOpenedDataChannel` on remote opens (RemotelyOpenedDataChannel.java:49-55). Received on PPID 50 and recognized by the parser's first-byte dispatch (DataChannelProtocolMessageParser.java:51-53); `DataChannel.onIncomingMsg` treats an instance as the ready signal (DataChannel.java:114-118).

## Behavior notes

1. The wire form is exactly one byte, `0x02`, with no payload, channel id, or parameters (constructor passes `MSG_TYPE_CHANNEL_ACK` to the 1-byte header base; OpenChannelAckMessage.java:27-30, DataChannelProtocolMessage.java:33, 64-67).
2. Serialization allocates a 1-byte buffer per ack; the ack is sent once per remote open (fact 1; DataChannelProtocolMessage.java:56-62).

## Rust design

Adapt: the unit variant `Ack` of the message enum; serialization writes the single `0x02` byte. This is the exact byte stock clients compare after sending their open — keep it fixed ([R-mx-005]).

## Performance opportunities

None applies: one byte per channel lifetime.

## Tests and fixtures

No upstream tests. The golden byte (0x02 on PPID 50) comes from the `dtls/` SCTP capture; assert it in the parser round-trip tests.

## Open questions

none
