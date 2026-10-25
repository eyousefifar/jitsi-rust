---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/OpenChannelMessage.java
lang: java
loc: 115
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
perf_items: 0
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessage.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolMessageParser.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannel.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
---
## Purpose

The DCEP DATA_CHANNEL_OPEN message: the richest wire message in the package. The bridge parses it for remote opens (endpoint channel) and serializes it for local opens (relay client role). Its layout is RFC 8832 section 5.1 with Jitsi's colibri protocol string.

## In the system

Parsed from the parser's 0x3 case (DataChannelProtocolMessageParser.java:54-56); constructed by `DataChannel.open` (DataChannel.java:66-71) and by `Relay` in CLIENT role with `RELIABLE`/priority 0 (Relay.kt:1208-1215).

## Behavior notes

1. Wire layout, all big-endian: type(1)=0x3, channelType(1), priority(2), reliability(4), labelLength(2), protocolLength(2), label bytes, protocol bytes — parse at OpenChannelMessage.java:51-79, serialize at 99-114.
2. Serialize clamps label and protocol to 0xFFFF bytes each, silently truncating (OpenChannelMessage.java:88-90, 107-109).
3. Parse reads label and protocol with `new String(bytes)` — the platform default charset, while serialize always writes UTF-8 (OpenChannelMessage.java:65, 75 vs 106-109): non-ASCII labels from UTF-8 senders can decode differently than they were encoded.
4. Parse performs no bounds or length validation; a truncated or lying-length buffer throws `IndexOutOfBoundsException` from `buf.get`, and no caller catches it (OpenChannelMessage.java:51-76; DataChannelStack.java:58-95 has no try/catch).
5. A zero label length yields a `null` label, not an empty string (OpenChannelMessage.java:57-66); the ack path never echoes the label back, so null propagates only into the channel object.
6. `channelType` is read with signed `buf.get` (values 0x80+ decode negative) and stored in an `int` (OpenChannelMessage.java:52) — comparisons against the unsigned constants in `DataChannelProtocolConstants` would need masking; nothing in the bridge compares them.

## Rust design

Port: `OpenChannel { channel_type: u8, priority: u16, reliability: u32, label: Option<String>, protocol: Option<String> }` with `parse(&[u8]) -> Result<_, ParseError>` and `write(&mut BytesMut)`. Reproduce the exact layout of fact 1 including field order and endianness. Fix fact 3 by decoding UTF-8 explicitly (protocol string in the fixture is ASCII; UTF-8 everywhere is the compatible choice for libwebrtc senders). Fix fact 4 with length checks returning errors — a malformed open must not panic the endpoint task. Keep facts 2, 5, 6 as-is.

## Performance opportunities

None applies: one message per channel open.

## Tests and fixtures

No upstream tests exist; `tests_to_port` is empty for that reason. Required Rust tests: golden open bytes from the `dtls/` capture (stock-client open with colibri protocol string), round trip with long labels (clamp at 0xFFFF), zero-length label, truncated buffer error, and each channel-type byte.

## Open questions

1. Whether the ack the peer expects depends on the parsed priority/reliability (str0m may enforce RFC 8832 channel types). resolved: str0m parses priority and reliability_parameter off the wire (`OpenChannel{priority, reliability_parameter}`, reference/str0m/src/sctp/dcep.rs:51-76) and models the RFC 8832 channel type as `ChannelConfig.reliability` (reference/str0m/src/sctp/mod.rs:190-204), with ack/confirm handled inside the channel state machine (`Channel::confirm`, reference/str0m/src/channel.rs:231) — the port neither builds acks by hand nor enforces priority semantics beyond str0m's Reliability mapping.
