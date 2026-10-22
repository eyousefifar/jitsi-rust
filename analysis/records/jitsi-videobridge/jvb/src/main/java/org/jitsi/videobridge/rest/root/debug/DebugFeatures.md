---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/DebugFeatures.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/DebugFeatures.java
lang: java
loc: 67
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/EndpointDebugFeatures.java]]"
---

## Purpose

The enum of bridge-wide debug features for the `/debug` REST API. It defines the wire-visible feature names in URLs and the lowercase-hyphen to uppercase-underscore mapping (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/DebugFeatures.java:23-66).

## In the system

Used only by `rest/root/debug/Debug.java` as the `{feature}` path parameter type (Debug.java:78-80, 105, 373). The name strings are the URL vocabulary: `payload-verification`, `node-stats`, `pool-stats`, `pool-bookkeeping`, `queue-stats`, `queue-timing-stats`, `transit-stats`, `task-pool-stats`, `node-tracing`, `ice-stats`, `xmpp-delay-stats`, `tossed-packet-stats`, `conference-packet-stats` (DebugFeatures.java:25-37). The per-endpoint counterpart is `EndpointDebugFeatures`.

## Behavior notes

1. Thirteen constants, each with a lowercase-hyphen `value` (DebugFeatures.java:25-37).
2. `getValue` returns the stored string (DebugFeatures.java:46-49).
3. `fromString` uppercases and replaces hyphens with underscores, then calls `valueOf`; an unknown name throws `IllegalArgumentException`, which JAX-RS converts to 404 (DebugFeatures.java:62-66; Debug.java:141-143). This mapping rule is why `ICE_STATS("ice-stats")` resolves from the URL form.

## Rust design

`enum DebugFeatures` with `#[derive(Serialize, Deserialize)]` plus a custom deserializer that applies the same normalize rule (uppercase, `-` to `_`), returning 404 on unknown names. Keep the exact thirteen names; tools scripts them. Where the Debug record needs the switch, match on this enum. Trivial port.

## Performance opportunities

None applies. Enum dispatch on a cold REST path (docs/10-performance-playbook.md#5 items 1-6: no allocations beyond the URL string, no copies, no locks, no syscalls).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

No dedicated upstream test; `DebugTest.kt` exercises valid and invalid feature names (lines 107-134, 125-134 for 404 cases). Cover the round-trip (name string to enum and back) and the unknown-name rejection in the Debug route tests. No fixture needed.

## Open questions

none
