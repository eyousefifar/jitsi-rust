---
id: jigasi:src/main/java/org/jitsi/jigasi/health/Health.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/health/Health.java
lang: java
loc: 138
kind: source
priority: 1
target: sip
subsystem: health
status: done
decision: port
risk: low
requirements: [R-fc-010]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/SipHealthPeriodicChecker.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
---
## Purpose

Static façade for jigasi health. It owns the lifecycle of the SIP periodic checker and answers "is jigasi healthy" from cached state only; it never performs a check inline (Health.java:102-136).

## In the system

`JigasiBundleActivator` calls `Health.start()` after the gateways initialize and `Health.stop()` on shutdown (JigasiBundleActivator.java:321, 333). The REST health endpoint `GET /about/health` calls `Health.check()` (HandlerImpl.java:364). The actual SIP call probe lives in `SipHealthPeriodicChecker` (its record).

## Behavior notes

1. `start()` scans the available gateways for the one `SipGateway`; without one, no checker ever starts (Health.java:51-58).
2. If the SIP gateway is ready, `SipHealthPeriodicChecker.create` runs; a null return (no `HEALTH_CHECK_SIP_URI` configured) leaves no checker (60-70; checker record fact 1). If not ready, a one-shot `GatewayListener.onReady` retries `start()` (72-86).
3. `check()` order of failures: `CallManager.isHealthy()` first ("CallManager is not healthy."), then the cached SIP result; with a SIP gateway but no checker it is "GW not ready."; with zero gateways "No gateways configured." (110-136).
4. The transcription gateway is deliberately never health-checked and counts as always healthy (134-135).
5. `stop()` only deregisters the checker from the static executor; the executor thread itself never shuts down (93-100, 33-34).

## Rust design

A `Health` module in `crates/sip`: `struct HealthState` holding `has_sip_gw`, `checker: Option<CheckerHandle>`; `start()` becomes a task subscribed to the gateway `Ready` broadcast (from the `SipGateway` actor), spawning the checker task when ready and configured. `check() -> Result<(), HealthError>` is a read of the shared state with the same failure order and message strings (fact 3) because the REST endpoint surfaces them verbatim. The static executor (fact 5) becomes the checker's own task lifetime. Safe change: all state transitions already serialize through the single static `sipChecker` field.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One cached-state read per REST probe; checklist items 1-5 do not apply at this rate |

## Tests and fixtures

No upstream test. Port-level tests: failure-order assertions for the three messages (fact 3), no-checker-without-SIP-URI (fact 2), transcription gateway ignored (fact 4). No fixtures; the checker call behavior is covered in the `SipHealthPeriodicChecker` record.

## Open questions

1. Whether `CallManager.isHealthy()` can block (it is called inline in `check()`, Health.java:113) is decided in the `CallManager` record; the Rust port must keep `check()` non-blocking regardless. blocked: port design decision (record the choice at implementation time)

## 