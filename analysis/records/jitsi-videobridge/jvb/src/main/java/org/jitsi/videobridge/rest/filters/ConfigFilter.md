---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/filters/ConfigFilter.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/filters/ConfigFilter.java
lang: java
loc: 49
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
status: done
decision: drop
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [axum]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/annotations/EnabledByConfig.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
---

## Purpose

A JAX-RS container request filter that answers 404 for any resource class carrying `@EnabledByConfig` whose configured `RestApis` flag is false (ConfigFilter.java:27-48).

## In the system

Registered globally by `Application` (Application.java:50). It is the runtime gate behind the annotation; resources it gates include the colibri debug redirect, drain, muc-client, and shutdown endpoints.

## Behavior notes

1. The filter reads `resourceInfo.getResourceClass()`, checks the annotation, and throws `NotFoundException` when `RestConfig.config.isEnabled(value)` is false (ConfigFilter.java:37-48). The check runs per request, so toggling config requires a restart only because the config object is static.

## Rust design

In the Rust router the decision moves to registration time: each API group is mounted only when its flag is on (same as `Application` does for health/version/prometheus). Decision: `drop` the per-request filter; the observable behavior — disabled APIs return 404 — is preserved at routing time and is cheaper. Keep the flag names in `RestApis.kt` as the config parity surface.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Check enable flags at router construction, not per request | Removes reflection + config read per request | low | Checklist 3: the flag never changes at runtime upstream either (docs/10#2) |

## Tests and fixtures

One Rust router test: with `colibri` disabled, `GET /colibri/drain` returns 404; with it enabled, the route exists. No fixtures.

## Open questions

none
