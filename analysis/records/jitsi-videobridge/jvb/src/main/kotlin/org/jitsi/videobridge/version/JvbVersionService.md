---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/version/JvbVersionService.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/version/JvbVersionService.kt
lang: kt
loc: 62
kind: source
priority: 2
target: bridge
subsystem: control.bootstrap
status: done
decision: port
risk: low
requirements: []
touchpoints: ["version IQ"]
rust_crates: []
perf_items: 0
tests_to_port:
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/version/JvbVersionServiceTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/version/JvbVersionServiceTest.kt]]"
---
## Purpose

Provides the bridge version: parses the JAR implementation version string
("major.minor-build") into a `Version`, with fallback 2.1 when absent or malformed.

## In the system

`Main` logs it and hands it to the MUC presence publisher
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:82,110,151). The stats
shim reports it (VideobridgeStatisticsShim.kt:239); the Exporter includes it (Exporter.kt:301).

## Behavior notes

1. The version string comes from the JAR manifest, read lazily once
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/version/JvbVersionService.kt:26-32).
2. Regex `(\d*)\.(\d*)-(.*)` yields major, minor, build; missing groups (or a null input,
   matched against "") fall back to major 2, minor 1, null build via `groupOrNull`, which
   swallows match failures (JvbVersionService.kt:36-53,58-62).

## Rust design

Port as a `VersionService` over `env!("CARGO_PKG_VERSION")` or a build-injected string,
parsed by the same rule. Keep the 2.1 fallback so version IQ responses stay identical.

## Performance opportunities

none applies — parsed once per process.

## Tests and fixtures

Port `JvbVersionServiceTest.kt` (well-formed, partial, null strings). Fixture: none.

## Open questions

- What version string the Rust bridge should report for wire parity with a released JVB.
  Decide at M1 with the release plan.
