---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/EndpointDebugFeatures.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/EndpointDebugFeatures.java
lang: java
loc: 52
kind: source
priority: 1
target: bridge
subsystem: ops.rest
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/DebugFeatures.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt]]"
---

## Purpose

The enum of per-endpoint (and per-relay) debug features: `pcap-dump` and `sctp-pcap-dump` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/EndpointDebugFeatures.java:19-22). It is the `{feature}` parameter type of the endpoint and relay feature routes.

## In the system

Used only by `rest/root/debug/Debug.java` (Debug.java:152, 182, 214, 247). The feature values flow into the feature switches at Endpoint.kt:586-601 and Relay.kt:585+ and the `Relay` equivalents (Debug.java:170, 201, 232, 263). `pcap-dump` toggles the transceiver's `ToggleablePcapWriter`; `sctp-pcap-dump` toggles the SCTP pipeline's writer (AbstractEndpoint.kt feature switch; ToggleablePcapWriter record names the consumer side).

## Behavior notes

1. Two constants with lowercase-hyphen values: `pcap-dump`, `sctp-pcap-dump` (EndpointDebugFeatures.java:21-22).
2. `getValue` returns the string (EndpointDebugFeatures.java:31-34).
3. `fromString` applies the same normalize rule as `DebugFeatures` (uppercase, hyphens to underscores) and throws on unknown names, surfacing as 404 (EndpointDebugFeatures.java:47-51; Debug.java:189-196 invalid-feature test cases).
4. The same enum serves relays; a relay rejects features it does not implement with `IllegalStateException`, which Debug maps to HTTP 403 (Debug.java:230-239).

## Rust design

`enum EndpointDebugFeatures { PcapDump, SctpPcapDump }` with the same custom deserializer rule as `DebugFeatures`. The set/get handlers live on the `AbstractEndpoint`-equivalent trait so endpoints and relays share the signature; relays return a typed `UnsupportedFeature` error that maps to 403 (fact 4). Trivial port.

## Performance opportunities

None applies. Cold REST path, enum dispatch only (docs/10-performance-playbook.md#5 items 1-6).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

Covered by `DebugTest.kt` endpoint/relay feature cases (lines 143-252), including invalid feature names. No extra fixture; the pcap-dump behavior itself is gated by the ToggleablePcapWriter record's tests.

## Open questions

none
