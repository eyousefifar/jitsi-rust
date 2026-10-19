---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/HealthCheckListener.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/HealthCheckListener.kt
lang: kt
loc: 26
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-010]
touchpoints: ["healthcheck IQ (http://jitsi.org/protocol/healthcheck)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
---

## Purpose

`HealthCheckListener` is the three-method callback interface between `JvbDoctor` and the bridge registry: `healthCheckPassed`, `healthCheckFailed`, `healthCheckTimedOut`, each taking a bridge JID (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/HealthCheckListener.kt:22-26).

## In the system

`JvbDoctor` holds one instance and calls it with health-check outcomes (jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java:65, 251-278, 378-393). `BridgeSelector` is the only production implementation (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt:42, 124-150).

## Behavior notes

1. The interface defines exactly three callbacks keyed by bridge JID, with no return values (HealthCheckListener.kt:22-26).
2. The semantic split is load-bearing: `failed` triggers conference moves in the selector, `timedOut` does not (BridgeSelector.kt:128-150). See the [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]] record facts 4-5.

## Rust design

Not a trait. Model the three outcomes as one enum `HealthCheckOutcome { Passed, Failed, TimedOut }` sent as a message `(Jid, HealthCheckOutcome)` from the doctor task to the selector actor. This keeps the ordering and the failed/timed-out asymmetry explicit at the type level.

## Performance opportunities

None applies: a type definition with no data path (docs/10-performance-playbook.md#5). One message per health check per bridge.

## Tests and fixtures

No upstream test targets an interface. Coverage comes from the doctor and selector tests. No fixtures.

## Open questions

none
