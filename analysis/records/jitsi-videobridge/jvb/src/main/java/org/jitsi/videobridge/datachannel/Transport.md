---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/Transport.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/Transport.java
lang: java
loc: 65
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: drop
risk: low
requirements: [R-mx-005]
touchpoints: [SCTP datachannel transport]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
---

## Purpose

An abstraction interface for a data-channel-capable transport: a data callback, connect/disconnect events, and a `send(data, ordered, sid, ppid)` method. Its own Javadoc says "This needs documentation".

## In the system

Dead code. No class in `jvb/src` implements or imports it; the live sender abstraction is `DataChannelStack.DataChannelDataSender` (DataChannelStack.java:174-180), wired to `DcSctpTransport.send` in Endpoint.kt:153-165. A grep of `jvb/src` for `datachannel.Transport` and `Transport.DataChannel` returns only this file. Its shape mirrors the pre-dcsctp `SctpTransport` era.

## Behavior notes

1. Declares three nested contracts: `DataChannelDataCallback.dataChannelPacketReceived(ByteBuffer, sid, ppid)`, `DataChannelTransportEventHandler.transportConnected/Disconnected()`, and `Transport.send(ByteBuffer, boolean ordered, int sid, int ppid)` (Transport.java:26-65).
2. The `ordered` flag in `send` has no equivalent in the live path — `DataChannelDataSender.send` omits it (Transport.java:58; DataChannelStack.java:179).

## Rust design

Drop: the interface is unreferenced upstream, and its role (transport behind the datachannel stack) is already covered by `DataChannelStack.DataChannelDataSender` plus str0m's association ownership (docs/07-rust-port-architecture.md#3.1). No wire behavior is lost: nothing on the wire depends on this type.

## Performance opportunities

None applies: dead code.

## Tests and fixtures

None exist and none are needed; dropping changes no behavior.

## Open questions

none
