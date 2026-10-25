---
id: jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt
lang: kt
loc: 129
kind: source
priority: 1
target: recorder
subsystem: recorder.status
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/Events.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
---
## Purpose

The single owner of jibri's overall status: a busy status plus health aggregated from per-component health entries. It publishes a `JibriStatus` whenever busy or health changes (jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt:64-128). It also defines the data types `ComponentHealthDetails`, `OverallHealth`, `JibriStatus`, `JibriFailure`, and `JibriSessionStatus` (lines 29-62).

## In the system

`Main` creates the one instance and wires three consumers: the webhook client, the metrics gauge, and a 1-minute webhook refresh reading `overallStatus` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:57, 80-92). `JibriManager` publishes `ComponentBusyStatus`/`ComponentHealthStatus` events that `Main` forwards here (Main.kt:59-73). `XmppApi` subscribes and translates updates into MUC presence ([jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]:152, 214); `HttpApi` reads `overallStatus` for the health endpoint ([jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]:98). The class extends `StatusPublisher<JibriStatus>` ([jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]), whose handlers run synchronously on the publishing thread.

## Behavior notes

1. `ComponentHealthDetails` pairs a health status with an optional detail; `OverallHealth` is the folded status plus a per-component detail map; `JibriStatus` is busy status plus overall health (JibriStatusManager.kt:29-49).
2. `JibriFailure` and `JibriSessionStatus` are session-level reporting types: a `JibriIq.FailureReason` or `JibriError`, plus sessionId/status/sipAddress/failure/shouldRetry for session-status updates (JibriStatusManager.kt:51-62). They are data carriers consumed by the API layer.
3. Sub-component health lives in a `ConcurrentHashMap` keyed by component name (JibriStatusManager.kt:72).
4. Overall health is computed by folding all entries with `ComponentHealthStatus.and`, starting from HEALTHY (JibriStatusManager.kt:78-83; truth table in [jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt]).
5. `busyStatus` is a Kotlin observable property starting at IDLE: on a real change it logs and publishes the new overall status (JibriStatusManager.kt:105-110).
6. `updateHealth(componentName, status, detail)` is `@Synchronized`; it stores the entry and publishes only if the folded overall status actually changed (JibriStatusManager.kt:115-128).
7. Publish-on-change only: identical re-updates (same busy value, or a health update that does not move the fold) publish nothing (facts 5-6).
8. Race: `overallStatus` reads busy and health fields without a lock, and `busyStatus` publishes outside `updateHealth`'s monitor, so a reader can see a busy/health pair assembled across two updates. Upstream accepts this; no consumer re-assembles them transactionally. Unverified whether any consumer would misbehave on a torn pair.

## Rust design

One `JibriStatusManager` behind `Arc`, with a `tokio::sync::Mutex`-free design: an `RwLock<Inner>` where `Inner { busy: ComponentBusyStatus, components: HashMap<String, ComponentHealthDetails> }`. `update_health` takes the write lock, recomputes the fold, and emits `JibriStatus` on a `tokio::sync::broadcast` channel only on change (fact 7 preserved; facts 4-6 logic unchanged). Subscribers (webhook, metrics, XmppApi tasks) hold receivers. `overall_status()` takes a read lock, which also fixes fact 8's torn read. `JibriStatus`, `OverallHealth`, `ComponentHealthDetails`, `JibriSessionStatus` port as plain structs; `JibriFailure` becomes an enum (`FailureReason` | `JibriError`) per the error record. The XMPP `JibriIq` types stay in `crates/protocol` (R-fc-006).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): allocations per update: one status struct plus map snapshot (`toMap`, JibriStatusManager.kt:92) per publish; copies: the snapshot; locks: one per `updateHealth`, none per read; syscalls: none; 10x scale: the component map is a handful of entries, so nothing breaks first. Technique: replace copy-per-publish with `Arc`-shared immutable snapshot on the broadcast channel.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Publish an `Arc<JibriStatus>` snapshot instead of cloning the details map per publish (JibriStatusManager.kt:88-94) | Removes a map clone per status change; cheap even in join storms | low | Every subscriber shares one immutable snapshot; checklist item 2 |

## Tests and fixtures

No upstream test targets this class (checked `src/test`; only XmppApiTest/HttpApiTest/JibriManagerTest touch it indirectly). Written reason per docs/11 3.1: port the behavior as a small unit test over update/publish semantics — initial IDLE, change-only publishing (facts 5-7), fold property (fact 4), and the webhook/metrics consumers' assertions live in their records' tests. Fixtures: none.

## Open questions

1. Fact 8: confirm no consumer needs a transactional busy+health pair (the XMPP presence build reads `overallStatus` once, XmppApi.kt:152). Resolve during the XmppApi port. blocked: deferred by design — resolve the xmppapi port

## 