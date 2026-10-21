---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleStats.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleStats.kt
lang: kt
loc: 68
kind: source
priority: 1
target: focus
subsystem: control.metrics
status: done
decision: port
risk: low
requirements: []
touchpoints: ["Jingle (XEP-0166)"]
rust_crates: [metrics, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---

## Purpose

Static per-action Jingle stanza counters. It counts every Jingle IQ received and sent, keyed by `JingleAction`, and exports the counts as JSON for the `/stats` HTTP interface.

## In the system

A companion-object singleton with no instances. Callers: `JingleSession.processIq` counts every received Jingle IQ (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:142, 149), and its send helpers count `session-terminate` (246), generic sends (275), `source-remove` (303), `transport-info` (334), `source-add` (342), and `session-initiate` (373). `JicofoServices.getStats` merges `JingleStats.toJson()` into the `/stats` output (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:205-220).

## Behavior notes

1. Per-action counters live in two `ConcurrentHashMap`s keyed by `JingleAction` (jicofo:.../JingleStats.kt:33-34). Each counter is registered lazily on first increment via `computeIfAbsent` (lines 38-44, 48-54).
2. Metric names are `jingle_<action>_received` and `jingle_<action>_sent`, with the action name lowercased (lines 40, 50).
3. `toJson()` returns `{"sent": {<action>: count}, "received": {<action>: count}}` (lines 57-66). Actions never seen do not appear, because their counters are never registered.
4. Counters are `CounterMetric` instances registered in `JicofoMetricsContainer`, so they also flow into the periodic metrics updater (lines 39-43; JicofoServices.kt:208).

## Rust design

One `JingleStats` struct in the `focus` crate, held as `Arc` in the XMPP service state. Store `HashMap<JingleAction, AtomicU64>` for sent and received, pre-populated for all `JingleAction` variants at startup. `snapshot()` returns a `serde_json::Value` with the same `sent`/`received` shape and lowercased action keys. Registration into the global metrics registry (the `metrics` crate) happens once at startup, not lazily.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pre-register counters for every `JingleAction` at startup; increment becomes a plain `fetch_add` | Removes the map lookup (`computeIfAbsent`) and lock traffic per stanza | low | Checklist item 1: one map operation per control message becomes zero; Jingle IQs burst during joins (docs/10 gate M5) |

Section 2/3 packet-path and client techniques do not apply: this file only touches counters, never media.

## Tests and fixtures

No upstream unit test targets this class. Decision to port with no tests: the observable behavior is the `/stats` JSON shape; assert it in the focus crate integration test that exercises the stats endpoint (same harness as `JicofoServices.getStats`). A `Jingle (XEP-0166)` fixture set already covers the IQ flow that feeds the counters.

## Open questions

none
