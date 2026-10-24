---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt
lang: kt
loc: 194
kind: source
priority: 1
target: focus
subsystem: control.jibri
status: done
decision: port
risk: medium
requirements: [R-fc-006, R-fc-009]
touchpoints: ["jibri-status (http://jitsi.org/protocol/jibri)"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt"
fixtures_needed: ["brewery/"]
links:
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetectorMetrics.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt]]"
---
## Purpose

The brewery consumer for jibri instances (docs/03-control-plane.md#2.1 row "Jibri brewery", R-fc-006). It joins the jibri brewery MUC, tracks each instance's availability from `jibri-status` presence, and selects an idle, healthy, not-recently-failed instance for new [jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]s.

## In the system

Two instances are created by `JicofoServices`, one per configured brewery JID, with `isSip` selecting the logging type; both call `init()` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:102, 114). It extends [jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java] with element `jibri-status` (JibriDetector.kt:48-54; BaseBrewery.md documents the shared presence machinery). Consumers: `JibriSession.startInternal` calls `selectJibri` and `instanceFailed` (JibriSession.java:323, 354); `JibriDetectorMetrics.updateMetrics` reads the counts (JibriDetectorMetrics.kt:47-60).

## Behavior notes

1. `selectJibri` (jicofo:.../JibriDetector.kt:70-82) filters instances that report available and were not selected within `SELECT_TIMEOUT` (200 ms), picks the one with the oldest `lastFailed`, and returns its JID only if that failure is older than `FAILURE_TIMEOUT` (1 minute) — or it never failed. Selection stamps `lastSelected` (77).
2. `instanceFailed` (lines 89-94) stamps `lastFailed`; the failed instance is skipped for `FAILURE_TIMEOUT` and then prioritized by failure age (fact 1).
3. `onInstanceStatusChanged` creates a `JibriInstance` on first sight and updates `reportsAvailable`; a new available presence resets any failure state, because jibri does not periodically advertise presence — it only sends changes (lines 99-120).
4. `notifyInstanceOffline` removes the instance and fires `instanceOffline` on an async event emitter (lines 122-128, 130-131). `JibriSession` listens for its selected instance going away (see [jicofo:.../JibriSession.java] record).
5. The event emitter uses a dedicated single-thread executor (lines 162-164, upstream TODO to share it).
6. `jibriInstances` is a `ConcurrentHashMap` keyed by full JID (line 97); the brewery callbacks arrive from Smack threads.
7. `debugState` merges the brewery instance list (`health_status`, `busy_status`) with this class's selection state (`reports_available`, `last_failed`, `last_selected`) (lines 133-149).

## Rust design

A `JibriDetector` task built on the shared `Brewery` port from [jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java]: one task owns the room, this struct receives `InstanceStatus`/`InstanceOffline` events and keeps `HashMap<Jid, JibriInstance>` with `reports_available`, `last_failed: Option<Instant>`, `last_selected: Instant`. `select_jibri` is a plain function on that state, called from `JibriSession`'s start path. The single-thread event executor (fact 5) disappears: events arrive on the detector's own `mpsc` consumer, preserving per-detector ordering.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Selection is an O(n) scan over the instance map; keep it but store per-instance state in one struct (no map lookups per field) | Negligible CPU; removes the `ConcurrentHashMap` access pattern | low | Checklist item 3: the concurrent map exists only because Smack calls back from arbitrary threads; the actor port removes the need |

No packet-path technique applies. What breaks first at 10x scale: nothing — brewery sizes are tens of instances.

## Tests and fixtures

Port `JibriDetectorTest` (tests_to_port): it drives presence processing with fake members and covers add-instance, status update, and selection (also named as the brewery-path test in the BaseBrewery record). Fixture `brewery/`: a `jibri-status` presence (available and busy variants), an offline member presence, and the expected `selectJibri` outcomes across the `SELECT_TIMEOUT`/`FAILURE_TIMEOUT` boundaries. The fixture gates risk: medium.

## Open questions

1. Whether `JibriSession` retries on `instanceOffline` mid-session through this detector or only through its own failure path; resolve when tracing `JibriSession` offline handling in the port. resolved: JibriSession handles instanceOffline itself (JibriSession.java:1013); the detector only manages idle-jibri selection — see the JibriSession record
