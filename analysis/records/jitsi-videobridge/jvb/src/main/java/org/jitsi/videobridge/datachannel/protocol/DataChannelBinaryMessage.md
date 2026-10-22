---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelBinaryMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelBinaryMessage.java
lang: java
loc: 45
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
---

## Purpose

A PPID-53 binary payload. The bridge accepts it, logs it, and forwards it to the message listener; it never originates one.

## In the system

Produced only by the parser (DataChannelProtocolMessageParser.java:68-70). `DataChannel.onIncomingMsg` hex-logs it at debug level (DataChannel.java:124-129). The message transports that receive it only act on `DataChannelStringMessage` (EndpointMessageTransport.java:235-238), so binary input is effectively counted and dropped.

## Behavior notes

1. The constructor stores the caller's `byte[]` by reference — no copy on parse (DataChannelBinaryMessage.java:32-35).
2. `getBuffer` wraps the same array, so send would also be copy-free (DataChannelBinaryMessage.java:40-44).
3. There is no binary send API anywhere in the datachannel package; the type exists for the receive side only (grep of `jvb/src/main/java/org/jitsi/videobridge/datachannel/` shows no constructor call outside the parser).

## Rust design

Adapt: enum variant `Binary(Bytes)`. Upstream behavior to keep: log-and-forward on receive, never send (fact 3). In Rust, log at debug with the byte count, not the hex dump, unless debugging — the hex conversion allocates per message for output nobody reads at info level.

## Performance opportunities

None applies: rare on this stream (stock clients send JSON strings to the bridge), and the receive path allocates nothing beyond the enum.

## Tests and fixtures

None exist upstream; a PPID-53 receive case belongs in the parser unit tests.

## Open questions

none
