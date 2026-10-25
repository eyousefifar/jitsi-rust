---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java
lang: java
loc: 155
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: adapt
risk: medium
requirements: [R-mx-005]
touchpoints: [SCTP datachannel transport]
rust_crates: [bytes, tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/RemotelyOpenedDataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelAckMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelStringMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
---
## Purpose

One WebRTC data channel: its negotiated parameters (channel type, priority, reliability, sid, label) plus the ready/ack state machine. It sends the DCEP open, tracks the ack, and forwards inbound messages to a listener. There is no per-channel thread; all sends go through the stack's sender callback.

## In the system

Constructed by `DataChannelStack.createDataChannel` (local side) and by the stack for remote opens as the `RemotelyOpenedDataChannel` subclass (DataChannelStack.java:74-83, 134-143). Consumers hold a `WeakReference<DataChannel>`: `EndpointMessageTransport` and `RelayMessageTransport` call `isReady`/`sendString` and register the open/message listeners (EndpointMessageTransport.java:443-458; RelayMessageTransport.kt:395-406). Listeners are wired after `OnConnected` (Endpoint.kt:1288-1292).

## Behavior notes

1. Constructor stores the five parameters; `ready` starts false (DataChannel.java:49-62).
2. `open()` sends a DCEP `OpenChannelMessage` with the colibri protocol string on the channel's sid with PPID 50; a negative send result only logs an error, no retry (DataChannel.java:64-78).
3. An inbound `OpenChannelAckMessage` sets `ready = true` and fires `onDataChannelOpened` once per received ack — no guard against a second ack (DataChannel.java:112-118).
4. String and binary inbound messages are debug-logged (binary as hex) and then always forwarded to `messageListener.onDataChannelMessage`; the forward happens even for unknown message classes (DataChannel.java:119-131).
5. `sendString` sends with PPID 51; there is no send path for binary messages in this class (DataChannel.java:146-154).

## Rust design

Adapt: keep the wire behavior, drop the class shape. The sid-keyed channel map, ready flag, and listener fields collapse into per-endpoint state in the endpoint task (one owning task, no locks, R-mx-006). `open`/ack become events over str0m's data-channel API; verify str0m exposes channel open/ack and the colibri protocol string (see [[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java]] fact 1). Fact 3's missing idempotence guard: keep upstream behavior, but an assert is safe because clients ack once.

## Performance opportunities

None applies (docs/10-performance-playbook.md#5): one buffer plus one object per `open`/`sendString`; opens are rare and sends are per-control-message, not per-packet. No locks here.

## Tests and fixtures

No upstream unit tests for this class (grep of `jvb/src/test` finds no datachannel tests). Port needs a fixture: a recorded SCTP-over-DTLS capture with DCEP open/ack and a string message exchange with a stock client (`dtls/`), gating the wire-visible ack semantics.

## Open questions

1. Does str0m's channel API deliver the peer's protocol string and let us set it on locally opened channels? resolved: yes to both — str0m parses the DCEP protocol field off the wire (`OpenChannel.protocol`, reference/str0m/src/sctp/dcep.rs:34, 66-76) and `ChannelConfig.protocol` ("Defaults to \"\"", reference/str0m/src/sctp/mod.rs:190-204) is settable on locally opened channels (`new_channel(config)`, reference/str0m/src/channel.rs:198).
