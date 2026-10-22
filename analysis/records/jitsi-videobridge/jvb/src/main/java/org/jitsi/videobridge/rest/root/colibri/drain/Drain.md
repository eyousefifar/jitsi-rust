---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/drain/Drain.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/drain/Drain.java
lang: java
loc: 75
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
---

## Purpose

REST control of bridge drain mode: `POST /colibri/drain/enable`, `POST /colibri/drain/disable`, and `GET /colibri/drain` returning `{"drain": bool}` (Drain.java:30-74).

## In the system

Gated by `@EnabledByConfig(RestApis.DRAIN)`; injects the `Videobridge` and calls `setDrainMode`/`getDrainMode` (Videobridge.java:436-449). Drain is also reported in the debug state (Videobridge.java:495).

## Behavior notes

1. Enable/disable return 200 on success and 500 on any throwable (40-51). GET returns the JSON one-liner without a content-type surprise (`@Produces(APPLICATION_JSON)`, 67-74).
2. Drain state is a plain boolean mirrored into a metric; it does not itself move conferences — bridge selection stops picking a drained bridge (Videobridge.java:427-449).

## Rust design

Three axum handlers over the bridge handle: two POSTs and one GET returning `{"drain": true|false}` with identical key casing. Decision: `port` as-is.

## Performance opportunities

none applies.

## Tests and fixtures

One test: enable -> GET shows true -> disable -> GET shows false. No fixtures.

## Open questions

none
