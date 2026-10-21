---
id: jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt
lang: kt
loc: 28
kind: source
priority: 1
target: recorder
subsystem: recorder.status
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriBusyStatusPacketExt.java]]"
---

## Purpose

The three-value busy state of jibri: `BUSY` (running a session), `IDLE` (free), `EXPIRED` (used up its lifetime and needs a restart before reuse) (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt:19-28).

## In the system

`JibriStatusManager.busyStatus` stores it and publishes the whole `JibriStatus` when it changes (jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt:105-110). `JibriManager` decides it and reports it to `Main`, which writes it into the manager (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:60-63). Consumers: the XMPP presence translation and the webhook/HTTP health payload ([jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]), plus the `recording` gauge (jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt:117).

## Behavior notes

1. `EXPIRED` is documented as "exhausted its 'use' and needs action (e.g. a restart) before it can be used again" (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt:23-27).
2. Wire rule: `toBusyStatusExt` maps BUSY and IDLE to the `JibriBusyStatusPacketExt` values but throws on EXPIRED; `shouldBeSentToMuc` suppresses presence updates while EXPIRED (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:30-34, 68-71). So EXPIRED is internal-only, never in the control MUC.
3. The webhook path sends the full status including EXPIRED with no suppression (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:91).
4. `recording` gauge is true exactly when busyStatus is BUSY (jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt:117).

## Rust design

`enum ComponentBusyStatus { Busy, Idle, Expired }`. Port facts 2 and 3 as explicit functions: `to_muc_busy_status()` returns `Option<BusyStatus>` (None for Expired) instead of throwing, and `should_be_sent_to_muc()` keeps the suppression rule. The `JibriStatus` carrier lives in [jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt].

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. A three-value enum; no data path.

## Tests and fixtures

No upstream test targets this enum alone. Acceptance checks: EXPIRED suppression in the MUC path (fact 2), EXPIRED visibility on the webhook path (fact 3), BUSY-to-gauge mapping (fact 4). These bind to the XmppApi and webhook records' tests. Fixtures: none.

## Open questions

none
