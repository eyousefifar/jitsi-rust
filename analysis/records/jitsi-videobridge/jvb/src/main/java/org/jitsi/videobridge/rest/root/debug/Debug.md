---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java
lang: java
loc: 431
kind: source
priority: 1
target: bridge
subsystem: ops.rest
status: done
decision: port
risk: medium
requirements: [R-mx-010]
touchpoints: []
rust_crates: [axum, serde_json, tracing]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/debug/DebugTest.kt"]
fixtures_needed: ["debug/bridge-debug-short.json", "debug/ice-stats.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/DebugFeatures.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/EndpointDebugFeatures.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceStatistics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
---
## Purpose

The `/debug` REST root: feature toggles, per-conference/endpoint/relay debug state, and per-feature stat dumps. Upstream warns that using it may disrupt conferences or deadlock, and disables it by default (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java:46-57).

## In the system

Mounted when `RestApis.DEBUG` is enabled (`@EnabledByConfig`, Debug.java:55-56). Injections: `Videobridge` and `HealthCheckService` (Debug.java:59-64). Consumers of its toggles are process-wide singletons in jitsi-media-transform (`Node`, `StatsKeepingNode`, `ByteBufferPool`, `QueueStatistics`) and per-entity objects on `Endpoint` and `Relay` (`setFeature`/`isFeatureEnabled`, Debug.java:272-316, 170, 201, 232, 263). Its stat getters surface `IceStatistics`, `ConferencePacketStats`, `VideobridgeMetrics`, `XmppConnection`, and friends (Debug.java:370-411); the IceStatistics record names this file as its only consumer. The toggle vocabulary lives in `DebugFeatures`/`EndpointDebugFeatures` (sibling records).

## Behavior notes

1. Feature set/get: `POST` and `GET /debug/features/jvb/{feature}/{enabled}` both apply the toggle (two routes for the same action, Debug.java:76-96). The state getter is `GET /debug/features/jvb/{feature}` (Debug.java:103-145).
2. JVB feature switch maps each `DebugFeatures` value to a global static: payload verification, node stats, pool stats/bookkeeping, queue stats/timing, node tracing (Debug.java:272-316). `TRANSIT_STATS`, `TASK_POOL_STATS` set nothing (TODO, Debug.java:304-311); `TOSSED_PACKET_STATS` has no setter and always reports true (Debug.java:138-140).
3. Unknown feature names 404 via the enum `fromString` throwing in JAX-RS (Debug.java:141-143; DebugFeatures.java:62-66).
4. Endpoint feature routes: `POST/GET /debug/features/endpoint/{confId}/{epId}/{feature}/{enabled}`; unknown conference or endpoint 404s; `IllegalStateException` from `endpoint.setFeature` becomes HTTP 403 with the message (Debug.java:147-207). Relay routes mirror this for `conference.getRelay(rId)` (Debug.java:209-269).
5. `GET /debug?full=false|true` returns the bridge debug tree with mode `SHORT` or `FULL` over all conferences, plus a `health` object from `HealthCheckService` (`success`, `hardFailure`, `responseCode`, `message`) (Debug.java:320-339).
6. `GET /debug/{confId}` and `GET /debug/{confId}/{epId}` return the same tree scoped to one conference or one endpoint, default `full=true` (Debug.java:341-368). All three call `videobridge.getDebugState(confId, epId, mode)` (Debug.java:324, 348, 363).
7. `GET /debug/stats/jvb/{feature}` dumps one feature's stats JSON: node stats, pool stats, queue stats, transit stats, task-pool stats, XMPP delay stats, payload verification, ICE stats (`IceStatistics.getStats().toJson()`), conference packet stats, and tossed-packet energy (Debug.java:370-411). Unknown names 404 (Debug.java:407-409).
8. Deprecated `GET /debug/stats/{feature_name:.+}` answers 302 to `/debug/stats/jvb/{name}` (Debug.java:421-430).
9. IceStatistics facts: the `ice-stats` getter is the only reader of the RTT histograms (Debug.java:398-400).

## Rust design

One `axum` router behind the `debug` flag (default off, R-xs-001), with routes mirroring facts 1-8. Global toggles become `AtomicBool`s/atomics in a `debug_flags` module of the bridge crate; media-pipeline nodes read them through the same handles so the toggle semantics (immediate, process-wide) match. Per-entity state reads go through the same conference/endpoint maps the control plane uses; hold no extra locks - the port reads under the existing entity lookup and clones small state trees to JSON (upstream's deadlock warning comes from reading live pipeline state; the port keeps that caveat in docs, since parity of the warning is acceptable). Status codes: 200/404/403/501 per facts 2-4. The deprecated 302 route is ported as-is for tool parity.

## Performance opportunities

Cold path; toggles flip process-wide booleans at most a few times per incident (docs/10-performance-playbook.md#5: one request, one JSON tree; no per-packet work).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Snapshot-and-release debug-state reads (clone the state tree, render JSON outside entity locks) | No debug request can stall the media path | low | Checklist item 3: upstream's documented deadlock risk (Debug.java:49-51) is exactly a lock-order bug; snapshotting removes the class of failure |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/debug/DebugTest.kt` (255 loc): config gating of all resources (line 91), JVB feature enable/disable plus 404s (107-134), endpoint feature set/get with 404/invalid cases (143-196), relay feature cases (198-252). Fixtures: `debug/bridge-debug-short.json` (a real `GET /debug?full=false` body) and `debug/ice-stats.json` (the `ice-stats` dump) to pin JSON shapes. risk: medium, so both fixtures are required before the port passes.

## Open questions

1. `TRANSIT_STATS`/`TASK_POOL_STATS` setters are TODO upstream (Debug.java:304-311); decide whether the port keeps them as no-ops or implements them. resolved: keep no-ops for parity — upstream has no implementation to copy, so implementing them would invent behavior; revisit only if the metrics team requests it.
