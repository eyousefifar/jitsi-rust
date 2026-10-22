---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeExpireThreadConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeExpireThreadConfig.kt
lang: kt
kind: source
loc: 37
priority: 1
target: bridge
subsystem: control.config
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/VideobridgeExpireThread.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeExpireThreadConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---

## Purpose

Holds the entity-expiration timing: `videobridge.entity-expiration.timeout` (how long an idle entity lives) and `check-interval` (how often the expire thread runs). The interval keeps a legacy ice4j-property fallback.

## In the system

`VideobridgeExpireThread.start()` reads `interval` and schedules its periodic `expire` sweep with it (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/VideobridgeExpireThread.java:87-93). `Endpoint` reads `inactivityTimeout` when it checks its own activity for expiration (Endpoint.kt:977). Docs 02 section 8 item 9 names the auto-expire rule this config drives.

## Behavior notes

1. `inactivityTimeout` reads `videobridge.entity-expiration.timeout`, default 1 minute (VideobridgeExpireThreadConfig.kt:25; reference.conf:2-4).
2. `interval` first tries legacy property `org.jitsi.videobridge.EXPIRE_CHECK_SLEEP_SEC` converted from seconds, then falls back to `videobridge.entity-expiration.check-interval` (VideobridgeExpireThreadConfig.kt:27-31). The new-config default equals the timeout through substitution `check-interval = ${videobridge.entity-expiration.timeout}` (reference.conf:7).
3. Both are delegates on a singleton instance; one read per process (VideobridgeExpireThreadConfig.kt:33-36).

## Rust design

Two `Duration` fields on the bridge config struct: `entity_expiration_timeout` and `entity_expiration_check_interval`, both default 60 s. The port drops the legacy `EXPIRE_CHECK_SLEEP_SEC` fallback: new deployments use the new keys, and the legacy key was an ice4j-era migration path. This is safe because the fallback only fires when the new key is absent. The expire sweep becomes a `tokio::time::interval` task over the conference map (docs/07 section 4 item 5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Two constants driving one periodic timer; no data path (docs/10-performance-playbook.md#5) |

## Tests and fixtures

No upstream test targets this file (worklist has no `test_of` entry; unverified beyond the worklist). The port test asserts the 60 s defaults and the timeout-substitution default of `check-interval`. No fixture.

## Open questions

- None.
