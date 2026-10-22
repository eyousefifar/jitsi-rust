---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/config/HealthConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/health/config/HealthConfig.kt
lang: kt
loc: 56
kind: source
priority: 1
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/health/config/HealthConfigTest.kt"]
fixtures_needed: ["config/health.yaml"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]"
---

## Purpose

Config holder for the health checker: interval, timeout, max-check-duration, sticky-failures, require-stun, require-valid-address (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/config/HealthConfig.kt:24-51). Pure `metaconfig` delegation, one singleton.

## In the system

The only consumer is `JvbHealthChecker` (JvbHealthChecker.kt:30-33, 45, 48), via the `config` companion. Types and defaults come from `jvb/src/main/resources/reference.conf` under `videobridge.health.*`. Legacy keys (`org.jitsi.videobridge.health.*`) are read first for INTERVAL, TIMEOUT, and STICKY_FAILURES (HealthConfig.kt:25-42).

## Behavior notes

1. Three keys keep a legacy fallback (`org.jitsi.videobridge.health.INTERVAL/TIMEOUT/STICKY_FAILURES`, legacy values are millisecond `Long`s); three keys are new-config only (`max-check-duration`, `require-stun`, `require-valid-address`) (HealthConfig.kt:25-50).
2. Legacy `Long` values convert as milliseconds to `Duration` (HealthConfig.kt:27, 33).
3. Access failures throw from `metaconfig` at first use; the singleton is eager (`@JvmField val config`, HealthConfig.kt:52-55).

## Rust design

A `HealthConfig` struct deserialized from the bridge's layered config (figment/config-rs style over `reference.conf`-equivalent defaults, env, and file), keeping the exact key names `videobridge.health.interval|timeout|max-check-duration|sticky-failures|require-stun|require-valid-address` so existing deployments port unchanged. The legacy `org.jitsi.videobridge.health.*` aliases stay as fallback keys in the same loader. Resolve once at startup into plain fields; no runtime re-read.

## Performance opportunities

none applies. Config is read once at startup; it sits on no data path.

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/health/config/HealthConfigTest.kt` (defaults and override precedence). Fixture `config/health.yaml`: one file exercising each key plus a legacy-alias case.

## Open questions

none.
