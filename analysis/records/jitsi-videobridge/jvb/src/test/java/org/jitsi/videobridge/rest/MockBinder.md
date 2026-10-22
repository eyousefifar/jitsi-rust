---
id: jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/rest/MockBinder.java
repo: jitsi-videobridge
path: jvb/src/test/java/org/jitsi/videobridge/rest/MockBinder.java
lang: java
loc: 43
kind: test
priority: 2
target: bridge
subsystem: control.rest
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.md]]"
---

## Purpose

Jersey/HK2 `AbstractBinder` that binds one concrete instance to one type for REST resource tests (`MockBinder(T, Class<U>)`).

## In the system

Supports the JerseyTest-based REST tests (MucClientTest, StatsTest, DebugTest) by injecting mock singletons into the Jersey service locator.

## Behavior notes

1. `configure()` performs a single `bind(classToBind).to(classToBindTo)` registration (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/rest/MockBinder.java:27-43).
2. It carries no test assertions; it is dependency-injection plumbing specific to HK2 (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/rest/MockBinder.java:39-41).

## Rust design

Drop. Jersey/HK2 injection has no Rust counterpart: the axum-based REST port wires mock trait objects directly into the router, so no binder analog is needed. The REST test records (MucClientTest, StatsTest, DebugTest) define construction instead.

## Performance opportunities

none applies — DI plumbing, not executable logic.

## Tests and fixtures

Nothing to port; the REST test records cover the injection points this class served.

## Open questions

none
