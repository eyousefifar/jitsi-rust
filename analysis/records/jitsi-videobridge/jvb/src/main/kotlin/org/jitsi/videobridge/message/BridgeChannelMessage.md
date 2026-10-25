---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt
lang: kt
loc: 609
kind: source
priority: 1
target: bridge
subsystem: control.bridgechannel
status: done
decision: port
risk: high
requirements: [R-mx-005]
touchpoints: ["ClientHello", "ServerHello", "EndpointMessage", "EndpointStats", "LastNMessage", "DominantSpeakerEndpointChangeEvent", "EndpointConnectivityStatusChangeEvent", "ForwardedSources", "VideoSourcesMap", "AudioSourcesMap", "SenderSourceConstraints", "AddReceiver", "RemoveReceiver", "ReceiverVideoConstraints", "SourceVideoTypeMessage", "ConnectionStats", "VideoTypeMessage", "ReceiverAudioSubscription", "SyntheticSourceSendingChangeEvent"]
rust_crates: [serde, serde_json, tracing]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt"]
fixtures_needed: ["colibri-ws/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpointMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
---
## Purpose

The complete bridge-channel message dialect: 19 JSON message types tagged by the required `colibriClass` field, exchanged between client and bridge over the colibri WebSocket or SCTP data channel, and between two bridges over a relay (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt:39-45). Also defines `MessageHandler`, the exhaustive visitor over those types (lines 105-165). The client side of the same dialect is cataloged by [[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]].

## In the system

`AbstractEndpointMessageTransport` and `EndpointMessageTransport` implement `MessageHandler` for the endpoint channel; `RelayMessageTransport` implements it for the relay channel (grep: only SsrcCache.kt, Endpoint.kt, AbstractEndpointMessageTransport.kt, RelayMessageTransport.kt, Relay.kt import this package outside itself). `parse` is the single entry point from transport bytes; `toJson` is the single exit. The sealed hierarchy makes the visitor exhaustive at compile time (lines 111-134).

## Behavior notes

1. The discriminator is `colibriClass`, mapped with Jackson's `@JsonTypeInfo(Id.NAME)` plus an explicit 19-entry subtype table (BridgeChannelMessage.kt:46-70). The mapper enables case-insensitive enums and strict duplicate-key detection (lines 93-96).
2. Serialization is cached per message instance via `ResettableLazy`; any mutating setter calls `resetJsonCache` (lines 72-84, 204-208, 500-511). Hot messages override `createJson` with hand-rolled strings: `ServerHello` (184-185), `EndpointConnectionStatus` (312), `SenderSourceConstraints` (427-428), `AddReceiver` (447-449), `RemoveReceiver` (467).
3. `EndpointMessage` and `EndpointStats` are pass-through envelopes: all unknown fields are captured into `otherFields` (`@JsonAnySetter`/`@JsonAnyGetter`) and re-emitted, except `colibriClass` itself (201-229, 240-262). `to` blank means broadcast (217).
4. `EndpointConnectionStatusMessage` encodes its boolean as a JSON string (`"active":"true"`) — a quirk the client depends on (306-307).
5. `VideoSourceMapping`/`AudioSourceMapping` carry `source`, `owner`, `ssrc`, `rtx` (video only), optional `mid` (336-350, 367-377). `mid` is omitted when null — only present with mid-demux endpoints (348-349).
6. `ReceiverAudioSubscriptionMessage` keeps a legacy wire form: `mode`/`list` is translated to `all`/`include`/`exclude` at parse time, with `Include` => all=false + include, `Exclude` => all=true + exclude; unknown modes throw (536-571).
7. `ReceiverVideoConstraintsMessage` fields are all optional and nullable: lastN, selectedSources, onStageSources, defaultConstraints, constraints, assumedBandwidthBps (474-485).
8. `VideoTypeMessage` is deprecated in favor of `SourceVideoTypeMessage` but still parsed (590-609); removing it would break old clients.
9. `SyntheticSourceSendingChangeEvent` is flat (sourceName, sending, timestamp); its timestamp wraps at 2^32 and a sending run spans `[start, stop)` in the source's media clock (393-409).
10. `DominantSpeakerMessage` has two constructors; the list form puts the dominant speaker first and the rest as `previousSpeakers` (278-295).

## Rust design

One `enum BridgeChannelMessage` with `#[serde(tag = "colibriClass")]`, unit-like variants for empty messages and struct variants for the rest — the sealed hierarchy maps one-to-one. Wire-critical details to preserve: the `active` field serializes as a string (fact 4); `EndpointMessage`/`EndpointStats` capture unknown fields into a `serde_json::Map` (`flatten`), preserving them on re-emit (fact 3); `VideoTypeMessage` stays as a deprecated variant; duplicate JSON keys must be rejected (add a duplicate-key check in the decoder or accept serde's last-wins and note the deviation in review). Case-insensitive enums (fact 1) needs a custom deserializer for `VideoType`. The JSON cache becomes unnecessary: the Rust port serializes on send into a pooled buffer (see SsrcCache for the resend path). `MessageHandler` becomes a trait with one method per variant and a default no-op, exhaustively matched.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `serde_json` to a reusable `BytesMut` with `simd-json` behind a feature flag for parse | Removes per-message allocator churn; parse cost drops on busy channels | low | Checklist 1-2: every control message is parsed and serialized once; docs/10#2 S6 names this file's consumer path. Not per-packet, so S6 explicitly scopes it moderate |
| Drop the serialize cache; serialize once per send | Removes `ResettableLazy` bookkeeping and stale-cache hazard | low | Upstream caches because Jackson is slow (fact 2); a typed Rust serializer is cheap enough to run per send, and the cache is a correctness hazard (mutation without reset) |

None of S1-S5, S7-S9 apply: no media, no timers, no sockets here.

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt` (round-trips and parse cases). Fixture set `colibri-ws/`: one golden JSON per `colibriClass`, including the legacy `ReceiverAudioSubscription` `mode`/`list` form, the string-encoded `active`, an `EndpointMessage` with unknown pass-through fields, and a duplicate-key rejection case. These are the wire-compatibility gate for R-mx-005.

## Open questions

1. Jackson's `STRICT_DUPLICATE_DETECTION` rejects duplicate keys (fact 1). serde_json keeps the last. Decide whether to add a duplicate-key guard for parity; since only malformed input is affected. blocked: product decision at the bridge-channel fixture review — parity demands a duplicate-key guard (reject instead of last-wins), but it adds a pre-pass over every parsed message; only malformed input is affected, so the fixture review must weigh it.
2. Whether lib-jitsi-meet validates `SyntheticSourceSendingChangeEvent.timestamp` range 0..0xFFFFFFFF at parse time; the comment claims it does (BridgeChannelMessage.kt:404-405). resolved: verified — lib-jitsi-meet checks `Number.isInteger(obj.timestamp) && obj.timestamp >= 0 && obj.timestamp <= 0xFFFFFFFF` and logs-and-drops malformed messages (reference/lib-jitsi-meet/modules/RTC/BridgeChannel.ts:408-424), so the Rust port must reject out-of-range values (u32 by construction), not clamp; see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/BridgeChannel.md if present for the transport side.
