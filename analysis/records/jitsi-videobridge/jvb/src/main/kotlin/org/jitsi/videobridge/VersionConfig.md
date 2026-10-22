---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VersionConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/VersionConfig.kt
lang: kt
kind: source
loc: 34
priority: 1
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: []
touchpoints: ["ServerHello"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
---

## Purpose

Holds two version-visibility settings: `videobridge.version.announce` (whether to tell clients the bridge version in the `ServerHello` bridge-channel message) and the optional `videobridge.version.release` identifier appended to statistics.

## In the system

`EndpointMessageTransport.createServerHello` builds a `ServerHelloMessage` with the version string only when `announceVersion` is true (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java:351-359). `RelayMessageTransport` does the same on the relay side (relay/RelayMessageTransport.kt:326). `VideobridgeStatisticsShim` appends `release` to the stats `bridge_version` field when set (stats/VideobridgeStatisticsShim.kt:240).

## Behavior notes

1. `announceVersion` reads `videobridge.version.announce`, default `false` (VersionConfig.kt:25; reference.conf:393-395).
2. `release` reads `videobridge.version.release` through `optionalconfig`, so an absent key yields null instead of a config error (VersionConfig.kt:28; reference.conf:397-402).
3. The `announceVersion()` function is a plain accessor kept for Java callers (VersionConfig.kt:26).
4. The reference.conf comment warns that multiple bridges in one deployment must share the same version and release identifier (reference.conf:399-400).

## Rust design

Two fields in the bridge config struct: `announce_version: bool` (default false) and `release: Option<String>`. The port serializes `ServerHello` and the stats fields from these, keeping the wire shape identical. Trivial.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Two constants; no data path (docs/10-performance-playbook.md#5) |

## Tests and fixtures

No upstream test targets this file (worklist has no `test_of` entry; unverified beyond the worklist). The `ServerHello` wire behavior gets coverage from the `EndpointMessageTransport` and bridge-channel-message tests and the `colibri-ws/` fixtures. No dedicated fixture needed here.

## Open questions

- None.
