---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt
lang: kt
loc: 740
kind: test
priority: 2
target: bridge
subsystem: control.bridge-channel
status: done
decision: port
risk: high
requirements: [R-mx-002]
touchpoints: ["bridge-channel JSON", "colibriClass"]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt"]
fixtures_needed: ["colibri-ws/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
---
## Purpose

Wire-format conformance for every bridge-channel message type: serialization snapshots, parsing, round-trips, and invalid-input rejection. This is the compatibility gate for stock lib-jitsi-meet clients.

## In the system

Serializes each `BridgeChannelMessage` subtype to JSON strings and parses fixtures back; the "wire format" context explicitly mirrors lib-jitsi-meet BridgeChannel validation.

## Behavior notes

1. Unknown `colibriClass` values fail parsing (`{"colibriClass": "invalid-colibri-class"}`), and message-specific field type errors (e.g. `dominantSpeakerEndpoint: [5]`) are rejected (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt:54-124).
2. EndpointMessage, DominantSpeakerMessage, SyntheticSourceSendingChangeEvent, ServerHello/ClientHello, EndpointConnectionStatusMessage, ForwardedSourcesMessage, VideoConstraints, Sender/Source constraints, AddReceiver/RemoveReceiver, VideoType/SourceVideoType, and Video/AudioSourceMap each have serialize + parse contexts (lines 125-465).
3. SyntheticSourceSendingChangeEvent's "wire format" context pins the exact JSON shape lib-jitsi-meet accepts (lines 195-216).
4. ReceiverVideoConstraints parsing covers all-fields-present and fields-missing shapes (lines 466-500+).
2. Structure (citation-gate pass, grep-verified): the file declares `BridgeChannelMessageTest` (BridgeChannelMessageTest.kt:40), `toJsonJackson` (BridgeChannelMessageTest.kt:666).

## Rust design

Port as `crates/bridge/tests/bridge_channel_message_test.rs` with `serde_json` and tagged enums keyed on `colibriClass`. Keep every JSON literal from the Kotlin file as fixtures; assert both directions and the error cases.

## Performance opportunities

none applies — wire-format conformance; parse cost is a docs/10 benchmark topic for the deserializer port.

## Tests and fixtures

Port fully. All embedded JSON strings (e.g. `{"colibriClass":"EndpointMessage","msgPayload":{...},"to":""}`) become `colibri-ws/` fixture files or inline consts.

## Open questions

none
