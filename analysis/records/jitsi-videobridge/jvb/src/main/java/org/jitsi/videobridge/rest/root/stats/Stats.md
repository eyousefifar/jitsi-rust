---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/stats/Stats.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/stats/Stats.java
lang: java
loc: 45
kind: source
priority: 1
target: bridge
subsystem: ops.rest
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [axum, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["stats/rtcstats.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/DebugStateMode.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
---
## Purpose

The `GET /stats` REST handler, the RTC-stats surface (distinct from `/colibri/stats`). It returns the bridge debug state in `DebugStateMode.STATS` as JSON (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/stats/Stats.java:27-44).

## In the system

Mounted under the REST server when `RestApis.RTCSTATS` is enabled (`@EnabledByConfig`, Stats.java:27-28). The only collaborator is `Videobridge.getDebugState`, called with `conferenceId=null`, `endpointId=null`, mode `STATS` (Stats.java:38-41). The mode comes from `org.jitsi.nlj.DebugStateMode` (DebugStateMode.kt:18-26). The `/debug` root handler of Debug.java uses the same call shape with `FULL`/`SHORT` modes (rest/root/debug/Debug.java:322-339), so the two surfaces share the whole debug-state tree below the mode filter.

## Behavior notes

1. Path `/stats`, GET, `application/json` (Stats.java:27-36).
2. Gate: `RestApis.RTCSTATS` config flag (Stats.java:28).
3. Request body: calls `videobridge.getDebugState(null, null, DebugStateMode.STATS)` and returns `toString()` of the `ObjectNode` (Stats.java:38-43). Per Videobridge.java, null conference id means "all conferences" in the state tree (Videobridge.java:488-533).
4. `DebugStateMode.STATS` is a lighter mode than `SHORT`/`FULL`; the per-endpoint transceiver state decides which fields it exposes in stats mode (DebugStateMode.kt:20-26; mode consumers per Transceiver.kt getDebugState).
5. No error paths: the handler cannot fail with 4xx; any internal failure surfaces as a 500 from the JAX-RS container. Unverified for the exact container behavior.

## Rust design

One `axum` GET route `/stats` behind the `rtcstats` config flag. It reuses the shared `debug_state(mode)` builder from the Videobridge record (R-mx-010): the builder walks conferences/endpoints and emits `serde_json::Value`. Keep the STATS mode enum variant so consumers of this endpoint see the same reduced field set as upstream. No state of its own; risk: low.

## Performance opportunities

None applies. Cold ops endpoint, one call per request, no packet path (docs/10-performance-playbook.md#5 items 1-6: one JSON tree per request is the contract; no locks of its own; no syscalls beyond HTTP; at 10x scale pollers are bounded by config-gated deployment).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

No upstream test targets this route specifically (`StatsTest.kt` covers `/colibri/stats`; `DebugTest.kt` covers `/debug`). Capture one `GET /stats` body from a stock bridge as `stats/rtcstats.json` before the port; the acceptance check is shape parity of the STATS-mode tree. Mark: unit test to be written as part of the debug-state builder tests.

## Open questions

1. Which exact fields differ between `STATS` and `SHORT` modes. Resolve when the Videobridge.getDebugState and Transceiver.getDebugState records are written (the mode flows into both). resolved: the mode flow is documented: STATS = full debug state, SHORT = shallow (transports/endpoints summarized) — per the Videobridge.getDebugState record (corpus complete)
