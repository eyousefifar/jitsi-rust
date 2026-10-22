---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/RemotelyOpenedDataChannel.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/RemotelyOpenedDataChannel.java
lang: java
loc: 56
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelAckMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java]]"
---

## Purpose

The `DataChannel` variant for channels the remote side opened: it marks itself ready at once and answers the DCEP open with an ack. It adds no other behavior.

## In the system

Constructed only by `DataChannelStack.onIncomingDataChannelPacket` when an `OpenChannelMessage` arrives (DataChannelStack.java:74-83). The stack-event listener then hands the instance to the message transport, which registers the real listeners afterwards (Endpoint.kt:1288-1291).

## Behavior notes

1. The constructor sets `ready = true` immediately — the bridge treats a remotely opened channel as usable without waiting for any ack (RemotelyOpenedDataChannel.java:42).
2. The constructor sends an `OpenChannelAckMessage` on the channel's sid with PPID 50 before any listener is attached (RemotelyOpenedDataChannel.java:43, 49-55).
3. The ack send ignores its return value; a failed ack send is silent (RemotelyOpenedDataChannel.java:53-54, compare DataChannel.java:74-77 which logs).
4. The remote channel type, priority, and reliability from the open are stored but never enforced — every later message is sent reliably regardless (RemotelyOpenedDataChannel.java:29-56; no partial-reliability handling exists in the class or its callers).

## Rust design

Adapt: folds into the datachannel-open event handler of the endpoint task: on remote open, register sid, mark ready, emit the 1-byte ack (fact 2). Keep fact 3's silent-failure semantics — do not tear down the channel because an ack send failed. Fact 4 becomes a documented limitation, matching upstream.

## Performance opportunities

None applies: one 1-byte message per channel open, not per packet.

## Tests and fixtures

No upstream tests. The ack byte is covered by the same `dtls/` SCTP capture as the stack record.

## Open questions

none
