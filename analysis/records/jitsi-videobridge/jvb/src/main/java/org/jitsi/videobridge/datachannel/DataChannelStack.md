---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java
lang: java
loc: 181
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: adapt
risk: medium
requirements: [R-mx-005, R-mx-006]
touchpoints: [SCTP datachannel transport]
rust_crates: [bytes, tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/RemotelyOpenedDataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelPacket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/sctp/SctpConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
---
## Purpose

Per-endpoint router for the SCTP data-channel surface: parses every incoming SCTP user message, answers remote DCEP opens, routes later messages to the channel registered for their sid, and owns the sid-to-channel map. Also the factory for locally opened channels.

## In the system

`Endpoint` and `Relay` each construct one; the `DataChannelDataSender` closure wraps `DcSctpTransport.send` and maps `SendStatus` to 0/-1 (Endpoint.kt:153-165; Relay.kt:182-192). Inbound `DataChannelPacket`s arrive on `incomingDataChannelMessagesQueue`, which calls `onIncomingDataChannelPacket` on the IO pool (Endpoint.kt:236-251; Relay.kt:339-353). The stack-event listener hands the remote channel to the message transport (Endpoint.kt:1288-1291; Relay.kt:1201-1204).

## Behavior notes

1. The map is a plain `HashMap<Integer, DataChannel>` keyed by sid; `createDataChannel` inserts under `synchronized(dataChannels)` (DataChannelStack.java:40, 134-143).
2. Every inbound packet is parsed by PPID via `DataChannelProtocolMessageParser` before routing (DataChannelStack.java:58-62).
3. A remote open that would exceed `SctpConfig.config.getMaxChannels()` is dropped, counted in `VideobridgeMetrics.rejectedDataChannels`, and never acked (DataChannelStack.java:65-70). This is the only consumer of `maxChannels` (SctpConfig.kt:27).
4. Remote opens create a `RemotelyOpenedDataChannel` (which acks in its constructor), insert by sid, then fire `onDataChannelOpenedRemotely`; a duplicate open on an existing sid silently overwrites the map entry (DataChannelStack.java:74-83).
5. Non-open messages route to the channel for their sid; an unknown sid logs an error and drops (DataChannelStack.java:86-94).
6. Upstream thread-safety TODO: the read path (map get, size check at lines 65, 87) runs unsynchronized on the IO pool while `createDataChannel` synchronizes — safe today only because Endpoint queues all inbound messages on one queue (DataChannelStack.java:36, 58-95).

## Rust design

Adapt: the map, the parser dispatch, and the max-channels gate become state in the endpoint's ordered datachannel task (one task per endpoint; no `Mutex`, R-mx-006). Preserve facts 3-5 exactly: the limit is enforced only on remote opens, rejection is silent to the peer (no error message), and the counter increments. Fact 6 disappears by construction. The sender trait keeps the `Result`-as-int contract of fact-free caller mapping (`SendStatus` to 0/-1 in Endpoint.kt:157-162).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Skip the UTF-16 round trip: keep message bytes as `&[u8]` until the JSON layer parses | One String allocation and one UTF-8 decode removed per control message | low | Checklist item 1: one allocation per message, on the bridge-channel path at 100+ endpoints (docs/10#2 S6) |

## Tests and fixtures

No upstream unit tests (no datachannel tests exist under `jvb/src/test`). Fixture: SCTP-over-DTLS capture showing open, ack, string message, and an over-limit open (`dtls/`).

## Open questions

1. Confirm the intended `maxChannels` default value and whether stock clients ever open more than one channel. resolved (half): the shipped default is `videobridge.sctp.max-channels = 1` (jitsi-videobridge:jvb/src/main/resources/reference.conf:251); whether any stock client opens more than one channel needs a client datachannel capture — blocked on that capture for the second half.
