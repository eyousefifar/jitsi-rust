---
id: jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java
repo: jicofo
path: jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java
lang: java
loc: 398
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: medium
requirements: [R-fc-006, R-fc-010]
touchpoints: ["healthcheck IQ (http://jitsi.org/protocol/healthcheck)", "stats presence (http://jitsi.org/protocol/colibri)"]
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["healthcheck/"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/HealthCheckListener.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---
## Purpose

`JvbDoctor` runs periodic health checks against every known bridge (docs/03-control-plane.md#3, step 5: "Health pings run every 10 seconds by default"). It implements `BridgeSelector.EventHandler`, so it learns about bridges from the selector, and it reports results back through `HealthCheckListener`. Two check modes exist: an explicit IQ ping, or presence-based inference (jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java:41-77).

## In the system

`JicofoServices` constructs it only when `jicofo.bridge.health-checks.enabled` is true, passes the `BridgeSelector` as the `HealthCheckListener`, and registers the doctor as a selector event handler (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:80-87). The selector fires `bridgeAdded`/`bridgeRemoved` per brewery presence event (see [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]] record). IQ mode sends on the service XMPP connection (JvbDoctor.java:79-82); presence mode reads `Bridge.isHealthy` and `timeSinceLastPresence`.

## Behavior notes

1. `bridgeAdded` schedules one periodic task per bridge on the shared scheduled pool, fixed delay = `health-checks.interval`; each firing submits the actual check to the IO pool (JvbDoctor.java:116-134, 149-157). The task type is `HealthCheckPresenceTask` when `use-presence` is true, else `HealthCheckTask` (JvbDoctor.java:124-126).
2. IQ mode builds a `get` IQ with element `healthcheck`, namespace `http://jitsi.org/protocol/healthcheck`, addressed to the bridge JID (JvbDoctor.java:183-189; jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java:31-41).
3. IQ mode skips the check when the XMPP connection is down (warn, no state change) (JvbDoctor.java:200-206).
4. On timeout (`sendIqAndGetResponse` returns null) with `retry-delay > 0`, the task sleeps `secondChanceDelay` and sends one retry (JvbDoctor.java:217-240). `sendIqAndGetResponse` blocks a thread on `nextResult()` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt:69-78).
5. Result handling runs under `synchronized(JvbDoctor.this)`: still-null response → `healthCheckTimedOut`; `result` → `healthCheckPassed`; `error` with `internal-server-error` or `service-unavailable` → `healthCheckFailed`; any other error condition is logged only (JvbDoctor.java:242-287).
6. Presence mode: `timeSinceLastPresence > presence-timeout` → `healthCheckTimedOut`; `!isHealthy` → `healthCheckFailed`; else `healthCheckPassed`. It sends no stanza (JvbDoctor.java:348-396).
7. A check aborts when its bridge is no longer in the `tasks` map (cancelled) (JvbDoctor.java:321-332). `bridgeRemoved` cancels the scheduled and inner futures; `bridgeFailedHealthCheck` and `bridgeIsShuttingDown` are no-ops (the doctor is the event source) (JvbDoctor.java:84-139, 166-173).
8. Defaults: interval 10 s (reference.conf:73), retry-delay defaults to half the interval (reference.conf:76-77), use-presence false (reference.conf:80), presence-timeout 45 s (reference.conf:83). All under `jicofo.bridge.health-checks` (jicofo:jicofo-selector/src/main/resources/reference.conf:70-83).
9. The listener callbacks drive `Bridge.isOperational`; failed vs timed-out have different consequences in the selector (see [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]] record, facts 6-7). The separation exists to tolerate intermittent jicofo-bridge network failures, per the rationale comment at jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt:135-150.

## Rust design

One `JvbDoctor` actor per focus instance. It owns a `HashMap<Jid, JoinHandle>` of per-bridge check loops. A `tokio::time::interval` with the upstream fixed-delay semantics drives each loop. The IQ variant sends through the shared XMPP connection handle and awaits a `oneshot` result; the second chance becomes `tokio::time::sleep` instead of `Thread.sleep` (fact 4). Presence variant stays a pure state read. Results go to the selector through an mpsc channel or a direct method on the selector actor; the `synchronized` block becomes selector-actor message ordering, so results stay serialized without a lock.

Keep the three-state reporting (passed/failed/timed-out) exactly: the selector's different handling of failed vs timed-out is wire-visible through conference moves. Trace logging via `tracing`. Config from the `config` crate (docs/07-rust-port-architecture.md#3.2); strategy selection is static at startup here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace per-bridge scheduled-pool + IO-pool threads and `Thread.sleep` retry with one tokio task per bridge and async sleep | No pinned threads per bridge; retry waits cost nothing | low | docs/10-performance-playbook.md#5 item 3: blocking waits and per-item thread ops move off the path; at 10x bridges the IO pool is the first bottleneck |
| One timer wheel / shared interval ticker for all bridges instead of N scheduled tasks | Fewer wakeups; uniform check bursts | low | docs/10 section 2 S7 pattern applied to control plane; per-bridge checks can share a tick and batch |

Checklist items 1-2 (allocations, copies): not applicable, no data path. Item 4: one IQ round trip per check is the minimum syscall-visible cost. Item 5: at 10x scale, concurrent in-flight health IQs stay bounded by bridge count; nothing breaks first in this file. S1-S9 do not apply (control plane).

## Tests and fixtures

No dedicated upstream test exists for `JvbDoctor` in the jicofo tree (unverified for historical versions). Port coverage must come from a new Rust test against a fake XMPP connection: pass, error(internal-server-error), timeout-then-retry-pass, timeout-then-timeout, presence mode healthy/unhealthy/stale. Fixture `healthcheck/`: one `healthcheck` IQ get and one `result`; one `error` with `internal-server-error`.

## Open questions

1. The Smack `nextResult()` reply timeout that makes `sendIqAndGetResponse` return null is not set in this file. Resolve by grepping jicofo/jicoco for the collector timeout; the Rust await timeout must match. Currently unverified. resolved: sendIqAndGetResponse uses the connection replyTimeout = 15 s (Util.kt:70-76; reference.conf:157) — the Rust await timeout must be the same configured value
