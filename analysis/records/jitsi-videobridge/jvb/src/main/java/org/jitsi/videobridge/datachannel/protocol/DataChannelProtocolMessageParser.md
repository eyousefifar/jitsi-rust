---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java
lang: java
loc: 78
kind: source
priority: 2
target: bridge
subsystem: control.bridgechannel
status: done
decision: port
risk: medium
requirements: [R-mx-005]
touchpoints: [SCTP datachannel transport]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelAckMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelStringMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelBinaryMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
---
## Purpose

The single entry point that turns an inbound SCTP user message (payload + PPID) into a typed `DataChannelMessage`. This dispatch is the wire-visible contract: PPID chooses payload class, first byte chooses DCEP message.

## In the system

One caller: `DataChannelStack.onIncomingDataChannelPacket`, which passes the raw `byte[]` and the PPID it got from the `DataChannelPacket` (DataChannelStack.java:58-62; Endpoint.kt:240-247).

## Behavior notes

1. Dispatch is by PPID first: 50 routes to DCEP parsing, 51 to a UTF-8 string message, 53 to a binary message; any other PPID logs a warning and returns null (DataChannelProtocolMessageParser.java:44-77). Inside PPID 50, the first byte (masked `& 0xFF`, so unsigned) selects the message: 0x2 constructs an empty `OpenChannelAckMessage`, 0x3 delegates to `OpenChannelMessage.parse`, anything else warns and returns null (DataChannelProtocolMessageParser.java:36-62).
2. The API takes `byte[]` despite an upstream TODO to switch to `ByteBuffer` (DataChannelProtocolMessageParser.java:41-44); `DataChannelStack` feeds it `data.array()` of the wrapped buffer (DataChannelStack.java:61).
3. A null parse result (fact 1) flows on: `instanceof` fails in the stack, the sid lookup runs, and if a channel exists the null message reaches `DataChannel.onIncomingMsg`'s trailing `messageListener.onDataChannelMessage(null)` (DataChannelStack.java:87-93; DataChannel.java:131). `EndpointMessageTransport` null-guards with `instanceof` first, but still counts the message in `dataChannelMessagesReceived` (EndpointMessageTransport.java:230-238).

## Rust design

Port: `fn parse(ppid: u32, payload: &[u8]) -> Result<DataChannelMessage, ParseError>` with the exact dispatch of fact 1. Do not reproduce fact 3: Rust returns an error, the caller logs and drops, and the received counter counts only parsed messages — this diverges from upstream's counter only for malformed input, which stock clients do not send.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Zero-copy: return borrowed views (`&[u8]`/`&str`) instead of eager UTF-8 decode | One String allocation and one copy removed per inbound control message | low | Checklist item 1: one alloc per message on the bridge-channel path at 100+ endpoints (docs/10#2 S6) |

## Tests and fixtures

No upstream tests exist (`tests_to_port` empty for that reason). Rust unit tests: golden bytes for open/ack (from the `dtls/` capture), PPID 51/53 round trips, unknown-PPID and unknown-type error paths, and truncated-buffer behavior per [[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java]] fact 4.

## Open questions

1. Do stock clients ever send PPIDs other than 50/51/53 on this stream? blocked: needs a libwebrtc datachannel capture under analysis/fixtures/ — none exists; statically, the bridge's own handler only treats 50/51/53 (per this record's facts) and dcsctp4j exposes the others raw, so unexpected PPIDs would be ignored either way.
