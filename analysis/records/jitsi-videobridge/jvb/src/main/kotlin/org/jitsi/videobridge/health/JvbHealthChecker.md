---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt
lang: kt
loc: 83
kind: source
priority: 1
target: bridge
subsystem: control.lifecycle
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: ["health-check IQ"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/config/HealthConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
---
## Purpose

The bridge's liveness probe. It runs the generic periodic `HealthChecker` (jicoco) with a bridge-specific check: valid harvest addresses, optional STUN discovery, and a bound single port (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt:44-58). The result backs the XMPP `health-check` IQ, the REST `/about/health` endpoint, and the `healthy` Prometheus boolean (lines 73-82).

## In the system

`Videobridge` owns the instance, starts it on `start()`, and answers `HealthCheckIQ` from `getResult()` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:86, 123, 129, 574-585). `Main.kt` reads it after constructing the videobridge (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:117). Its two data sources are [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]] (`healthy`, `singlePortHarvesters`) and ice4j `MappingCandidateHarvesters`. The upstream TODO at JvbHealthChecker.kt:55 defers "check XmppConnection configured and connected" — [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]] is the future dependency.

## Behavior notes

1. The generic engine is configured with four `HealthConfig` values: interval, timeout, max-check-duration, sticky-failures; the check function is `checkAndUpdateMetric` (JvbHealthChecker.kt:29-35).
2. Every check result, success or failure, is mirrored into the `healthy` gauge (JvbHealthChecker.kt:40-42, 77-82).
3. Check order is fixed: valid-address gate (config-gated), then STUN-failure gate (config-gated), then single-port health (always) (JvbHealthChecker.kt:44-53). Failure messages are literal strings that appear in health-check IQ error responses (Videobridge.java:574-585), so they are wire-visible.
4. "Valid address" means one harvesters' local address or one STUN-mapped mask address that is neither site-local, link-local, nor loopback (JvbHealthChecker.kt:60-71).
5. Sticky failures is passed through to the engine; when set, one failure keeps the bridge unhealthy until a later success, per the jicoco engine (JvbHealthChecker.kt:33). Exact engine semantics are upstream jicoco, not this tree: unverified beyond this call site.
6. An upstream TODO notes the XMPP connection is not yet part of the check (JvbHealthChecker.kt:55).

## Rust design

One health task per bridge: `tokio::time::interval` ticking `health.interval`, running the three checks with a `health.timeout` wrap (the upstream engine wraps each check; replicate with `tokio::time::timeout`). State: an `AtomicBool` gauge exposed as the `healthy` metric and an `ArcSwap<Result-like>` snapshot for the IQ/REST paths so `result` never blocks on a check (matches the upstream `result` accessor, JvbHealthChecker.kt:73-74). Port the three gates and their exact failure strings; keep `require_stun` and `require_valid_address` config gates. Sticky failures is a small state machine: latch the failure bit until the next success when configured. The ice4j `MappingCandidateHarvesters` STUN-failure flag maps to the ice crate's mapping-discovery status; see [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]] for the Rust-side owner.

## Performance opportunities

none applies. The check runs at health.interval (minutes-scale); no packet path. Checklist items 1-6 do not engage.

## Tests and fixtures

No upstream unit test targets this class (checked `jvb/src/test/.../health/`, only `config/HealthConfigTest.kt` exists). Acceptance: a unit test with a fake harvesters handle covering the three failure branches and the exact message strings, plus one integration assertion that the `health-check` IQ maps success to a result IQ and failure to `internal_server_error` (Videobridge.java:574-585). `requirements` R-mx-010 (`/about/health`) gets its coverage here.

## Open questions

1. Whether the jicoco `HealthChecker` engine treats a check that exceeds `max-check-duration` as a failure, and how `sticky-failures` interacts with timeouts. Resolve by reading jicoco when it enters the corpus (not currently cloned): unverified. blocked: jicoco HealthChecker engine semantics (max-check-duration, sticky-failures) not under reference/ — clone jicoco before the health port
2. The deferred XMPP-connection check (JvbHealthChecker.kt:55): decide in the Rust port whether to implement it and whether stock deployments depend on it. Resolve with deployment docs of upstream `jitsi-videobridge` (`doc/`), second pass. blocked: deployment decision: implement the deferred XMPP-connection check or not (product call at the xmpp crate gate)
