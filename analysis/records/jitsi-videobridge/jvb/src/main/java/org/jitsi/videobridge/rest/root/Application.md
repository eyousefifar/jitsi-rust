---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java
lang: java
loc: 67
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
status: done
decision: replace
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [axum, tower]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/filters/ConfigFilter.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/annotations/EnabledByConfig.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/prometheus/Prometheus.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/binders/ServiceBinder.kt]]"
---
## Purpose

The JAX-RS application definition: it binds `Videobridge`, `XmppConnection`, and the health checker into the REST runtime, registers the config filter, scans the `org.jitsi.videobridge.rest.root` package for resources, and mounts the health, version, and prometheus endpoints by config flag (Application.java:33-66).

## In the system

Constructed by the bridge bootstrap. The package scan picks up every `@Path` class under `rest.root` (stats, debug, colibri/* resources); the three explicitly registered endpoints live in jicoco (`org.jitsi.rest.Health`, `org.jitsi.rest.Version`) and in this repo (`Prometheus`). `ServiceBinder` supplies the injectables ([jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/binders/ServiceBinder.kt]).

## Behavior notes

1. Registration order and gating: `ConfigFilter` always on; the `rest.root` package always scanned (Application.java:42-52); health, version, and prometheus only when their `RestApis` flags are on (Application.java:54-65). Package-scanned resources gate themselves via `@EnabledByConfig` + `ConfigFilter`.

## Rust design

The axum router in `crates/bridge` `apps/` layer: `Router::new()` composed per flag at startup — health (`/about/health`), version, `/metrics`, then the bridge-local routes (debug, stats, colibri v1/v2, drain, muc-client, shutdown). Disabled groups are simply not mounted; a catch-all returns 404. Decision: `replace` (Jersey/Kotlin -> axum), keeping paths, methods, and enable-flag semantics identical.

## Performance opportunities

none applies — static router construction at startup.

## Tests and fixtures

One integration test: with default flags, `GET /about/health` returns 200 and `GET /metrics` honors the prometheus flag; with prometheus disabled it 404s. No fixtures.

## Open questions

1. jicoco's `Health`/`Version` resource shapes (paths `/about/*`) are outside `reference/`. Resolve by capturing one response each as fixtures before the REST crate is written. blocked: jicoco Health/Version resources not under reference/ — capture one response each as fixtures when the REST crate starts
