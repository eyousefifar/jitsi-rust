---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/annotations/EnabledByConfig.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/annotations/EnabledByConfig.java
lang: java
loc: 34
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/filters/ConfigFilter.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
---

## Purpose

A runtime, inheritable, class-level annotation carrying one `RestApis` value (EnabledByConfig.java:28-34). It marks a REST resource as toggleable by configuration.

## In the system

Consumed by `ConfigFilter`, which returns 404 when the mapped `RestConfig` flag is off (ConfigFilter.java:37-48). Applied to 8 resources: colibri debug/drain/muc-client/shutdown/stats, rest debug, colibri/v2/conferences, and stats (grep-verified); `Application` registers health/version/prometheus by direct config checks instead (Application.java:54-65).

## Behavior notes

1. The annotation holds exactly one value, the `RestApis` enum entry; retention RUNTIME and target TYPE (EnabledByConfig.java:28-34).

## Rust design

Trivially replaced: the Rust REST router registers a resource or does not, based on the same config flag at startup. Decision: `drop` the annotation mechanism; keep the per-API enable flags (`RestApis.kt`) and their defaults as the parity surface, because operators' config files target those names.

## Performance opportunities

none applies — startup metadata only.

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port`. The enable/disable behavior is covered by the ConfigFilter record's test.

## Open questions

none
