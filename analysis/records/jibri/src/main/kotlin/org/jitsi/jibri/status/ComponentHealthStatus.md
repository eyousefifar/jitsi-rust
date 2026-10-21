---
id: jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt
lang: kt
loc: 41
kind: source
priority: 1
target: recorder
subsystem: recorder.status
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthStatusPacketExt.java]]"
---

## Purpose

Two-value health model: `HEALTHY` or `UNHEALTHY`, used at every level of jibri (sub-components and the whole instance) (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt:20-26).

## In the system

`JibriStatusManager` folds every sub-component's status with `and()` to compute overall health (jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt:78-83). `Main` feeds `JibriManager` health in as one sub-component named "JibriManager" (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:64-67). The result reaches the wire through the `HealthStatusPacketExt` translation and the HTTP health endpoint ([jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]).

## Behavior notes

1. `and` is logical AND with UNHEALTHY dominant: only HEALTHY.and(HEALTHY) is HEALTHY (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt:28-40).
2. Because the fold starts from HEALTHY (JibriStatusManager.kt:80), one unhealthy component makes the whole instance unhealthy.
3. The XMPP translation maps HEALTHY/UNHEALTHY one-to-one to `HealthStatusPacketExt.Health`; no third state exists (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:39-42).
4. The doc comment states the intent: represent health "at multiple levels" with one enum (ComponentHealthStatus.kt:21-23).

## Rust design

`enum ComponentHealthStatus { Healthy, Unhealthy }` with `impl BitAnd` (UNHEALTHY dominant) or a plain `fn and`. Derive `Copy`, `Eq`. Keep the fold-over-components shape in the status manager record; this type stays trivial. The one-wire-value mapping (fact 3) belongs to the XmppApi record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. A two-value enum with one comparison.

## Tests and fixtures

No upstream test targets this file. Acceptance checks: the four-row `and` truth table (fact 1), and the fold property "any UNHEALTHY component yields overall UNHEALTHY" (fact 2), which the status manager record pins. Fixtures: none.

## Open questions

none
