---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelPacket.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelPacket.java
lang: java
loc: 59
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: adapt
risk: low
requirements: [R-mx-005, R-mx-006]
touchpoints: [SCTP datachannel transport]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
---

## Purpose

A jitsi-rtp `Packet` subtype that carries one SCTP user message plus its sid and PPID. It is the vehicle that moves a datachannel message off the SCTP callback into the ordered queue.

## In the system

Constructed in `Endpoint`/`Relay` `OnMessageReceived` straight from a `DcSctpMessage` and pushed to `incomingDataChannelMessagesQueue` (Endpoint.kt:1262-1274; Relay.kt:1176-1187); consumed by `DataChannelStack.onIncomingDataChannelPacket` (Endpoint.kt:240-249).

## Behavior notes

1. The class adds only `sid` and `ppid` to `Packet`; the byte constructor stores buffer, offset, and length as given (DataChannelPacket.java:26-40).
2. The `DcSctpMessage` constructor uses the payload array with offset 0 and full length, taking `streamID` and `pppid` from the message (DataChannelPacket.java:42-47); the messages come from the dcsctp socket owned by `DcSctpTransport` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt). These payloads are the SCTP library's own allocations, not pool buffers — callers must not return them to a pool (Endpoint.kt:234-235).
3. `clone()` deep-copies the byte array (`getBuffer().clone()`) (DataChannelPacket.java:52-58).
4. The queue hop exists because `OnMessageReceived` runs while the SCTP socket lock is held; processing inline deadlocks when two endpoints exchange datachannel messages (Endpoint.kt:1266-1270).

## Rust design

Adapt: replaced by a small struct `(sid: u16, ppid: u32, payload: bytes::Bytes)` handed to the endpoint's ordered mpsc channel. `Bytes::clone` gives fact 3's copy semantics at refcount cost. Fact 4 is preserved by design: the SCTP callback only clones and enqueues (R-mx-006).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Bytes` payload instead of `byte[]` clone on fan-out | Zero-copy clone per forwarded message | low | Checklist item 2: upstream's `clone()` copies the full payload (fact 3); refcounted bytes remove it |

## Tests and fixtures

No upstream tests. The sid/ppid extraction is exercised by the `dtls/` SCTP capture used by the stack record.

## Open questions

none
