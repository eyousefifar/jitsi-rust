---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/debug/Debug.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/debug/Debug.java
lang: java
loc: 57
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
---

## Purpose

A compatibility shim: `/colibri/debug/*` answers 301 to the same path under `/debug/*`, preserving the `full` query parameter (Debug.java:27-56). The real handler is `rest/root/debug/Debug.java`.

## In the system

Mounted by the package scan with `@EnabledByConfig(RestApis.COLIBRI)` (30-31); gated at request time by `ConfigFilter`.

## Behavior notes

1. Both GET and POST of any subpath redirect (Debug.java:34-45). Target is `baseUri + "debug/" + path`, with `?full=` re-appended only when it was present (Debug.java:48-55).

## Rust design

Two axum routes returning a permanent-redirect response with the same target construction. Decision: `port` as-is; operators and dashboards may still hit the old URL.

## Performance opportunities

none applies.

## Tests and fixtures

No dedicated upstream test file exists; that is the written reason for empty `tests_to_port`. One manual check pins the redirect: `GET /colibri/debug/conf/id?full=true` yields 301 to `/debug/conf/id?full=true`. No fixtures.

## Open questions

none
