---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt
lang: kt
loc: 169
kind: source
priority: 1
target: bridge
subsystem: control.conference
status: done
decision: port
risk: low
requirements: []
touchpoints: ["EndpointConnectionStatusMessage"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
---

## Purpose

Per-conference liveness watcher. A scheduled task polls every non-visitor local endpoint's `lastIncomingActivity` and broadcasts `EndpointConnectionStatusMessage(active/inactive)` when an endpoint crosses the inactivity limit or reconnects (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt:69-71, 121-138).

## In the system

`Conference` constructs it on the scheduled pool, starts it in the constructor, stops it at conference expire, and calls `endpointConnected(id)` when a local endpoint's message transport connects (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:232, 361-362, 760, 1234). The activity source is `Endpoint.lastIncomingActivity` (Endpoint.kt:880-882). The counters are surfaced by the stats shim (VideobridgeStatisticsShim.kt:236-237). Wire message: `EndpointConnectionStatusMessage` in [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]].

## Behavior notes

1. One fixed-delay task per conference, period `videobridge.ep-connection-status.check-interval`; `start()` is idempotent via compare-and-set, `stop()` cancels without interrupting (EndpointConnectionStatusMonitor.kt:52-67).
2. Visitor endpoints are never monitored (EndpointConnectionStatusMonitor.kt:70).
3. Never-activity case: if the endpoint has produced no activity at all and is older than `firstTransferTimeout`, it becomes inactive exactly once (EndpointConnectionStatusMonitor.kt:80-97). Younger endpoints are skipped (line 100).
4. Active case: inactivity over `maxInactivityLimit` flips active to inactive; any newer activity flips back (EndpointConnectionStatusMonitor.kt:102-118). Each flip increments `endpoints_disconnected` or `endpoints_reconnected` (lines 110, 115).
5. The inactive set is deliberately never pruned on endpoint expiry, so a recreated endpoint (ICE restart or bridge move to a `RelayedEndpoint`) gets a fresh "active" broadcast; the comment states the rationale (EndpointConnectionStatusMonitor.kt:41-48).
6. Status changes broadcast to the whole conference including relays; the message also goes to the subject endpoint itself for debugging (EndpointConnectionStatusMonitor.kt:126-137).
7. `endpointConnected` is the catch-up path: a newly connected endpoint gets one "inactive" message per currently-inactive known endpoint, filtered to ids still present locally (EndpointConnectionStatusMonitor.kt:144-154).
8. All mutations of `inactiveEndpointIds` synchronize on the set; the poll task itself runs on the scheduled pool (EndpointConnectionStatusMonitor.kt:87, 105, 145).

## Rust design

A per-conference `tokio::time::interval` task started with the conference and aborted at expire. State: `HashSet<String>` of inactive ids behind the task's single ownership — the only external touchpoint, `endpointConnected`, sends a request over the same channel instead of taking a lock, so the set needs no `Mutex` and stays ordered with the poll loop. Config values come from the `EndpointConnectionStatusConfig` port (first-transfer-timeout, max-inactivity-limit, check-interval). Broadcast goes through the conference broadcast path; the create-only-on-transition rule (facts 3-4) and the never-prune rule (fact 5) are ported verbatim because the client UI depends on the exact message sequence. Clock injection (constructor `clock`) is preserved as a `Clock`-like trait for tests, mirroring the upstream `FakeScheduledExecutorService` style.

## Performance opportunities

none applies. One timer tick per conference over at most a few hundred endpoints; no per-packet or per-message work. Checklist items 1-6 do not engage: zero allocations per packet (no packet path), zero copies, one lock region per tick, one timer. At 10x scale the linear scan over local endpoints stays trivial.

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt`. It uses a fake executor and a fake clock to cover: transition messages on inactivity, reconnect, the never-prune-on-expiry semantics, the `endpointConnected` catch-up, and visitor exclusion. No wire fixtures needed; the message JSON shape is covered by `BridgeChannelMessageTest.kt`.

## Open questions

none.
