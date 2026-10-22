---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/shutdown/Shutdown.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/shutdown/Shutdown.java
lang: java
loc: 79
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum, serde]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
---

## Purpose

`POST /colibri/shutdown` with body `{"graceful-shutdown": bool}` to initiate graceful or immediate shutdown of the bridge (Shutdown.java:30-53, 62-77).

## In the system

Gated by `@EnabledByConfig(RestApis.SHUTDOWN)`; delegates to `Videobridge.shutdown(graceful)` (Videobridge.java:421-425), which engages the `ShutdownManager`. Graceful mode also blocks new conferences (`getOrCreateConference`, Videobridge.java:393-397).

## Behavior notes

1. `ShutdownJson` binds one required field `graceful-shutdown`; the comment at Shutdown.java:64-68 explains the Jackson quirk (required works only with the constructor annotation). 200 on success, 500 on failure or missing field.
2. The endpoint returns before the bridge actually exits; the shutdown manager drains conferences first (Shutdown.java:38-44, delegate call).

## Rust design

One axum handler with a `#[serde(rename = "graceful-shutdown")]` required bool, calling `bridge.shutdown(graceful)`. Missing field -> 500 to match upstream's failure mode. Decision: `port` as-is.

## Performance opportunities

none applies.

## Tests and fixtures

No dedicated upstream test file exists; that is the written reason for empty `tests_to_port`. One manual check pins the contract: POST with `{"graceful-shutdown": true}` returns 200 and flips `getShutdownState`. No fixtures.

## Open questions

none
