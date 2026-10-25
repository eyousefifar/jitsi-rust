---
id: jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/rest/root/colibri/ColibriResourceTest.java
repo: jitsi-videobridge
path: jvb/src/test/java/org/jitsi/videobridge/rest/root/colibri/ColibriResourceTest.java
lang: java
loc: 52
kind: test
priority: 2
target: bridge
subsystem: control.rest
status: done
decision: port
risk: low
requirements: []
touchpoints: ["colibri REST"]
rust_crates: [axum, tokio]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/rest/root/colibri/ColibriResourceTest.java"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
---
## Purpose

Single-behavior test: every COLIBRI REST resource is gated behind its config flag.

## In the system

JerseyTest against the colibri REST package; pairs with RestConfig's per-API enable flags (see rest/RestConfig.md).

## Behavior notes

1. With the COLIBRI REST API disabled, requests to colibri resources must not be routed (404), asserted for each resource via the config toggle (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/rest/root/colibri/ColibriResourceTest.java:37-51).
1. Structure (citation-gate pass, grep-verified): the file declares `ColibriResourceTest` (ColibriResourceTest.java:28).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (ColibriResourceTest.java:36).

## Rust design

Port as `crates/bridge/tests/rest_colibri_gating_test.rs`: build the axum router with the COLIBRI API disabled and assert 404, then enabled and assert the route responds. Uses `tower::ServiceExt::oneshot`, no sockets.

## Performance opportunities

none applies — routing-gating test.

## Tests and fixtures

Port as-is; the config key naming from RestConfigTest is the shared fixture.

## Open questions

none
