---
id: jigasi:src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java
lang: java
loc: 80
kind: source
priority: 1
target: sip
subsystem: sip.rest
status: done
decision: replace
risk: low
requirements: [R-fc-010]
touchpoints: []
rust_crates: [axum]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
---
## Purpose

`RESTBundleActivator` starts the REST API Jetty server: it is a thin `AbstractJettyBundleActivator` subclass with the `org.jitsi.jigasi.rest` config prefix that mounts `HandlerImpl` at `/*` (jigasi:src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java:62-79).

## In the system

`Main` wires it after `JigasiBundleActivator` and before the transcript server (jigasi:src/main/java/org/jitsi/jigasi/Main.java:336). All server mechanics (port gate, TLS, `/metrics`) come from the base class [jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java].

## Behavior notes

1. Config prefix `org.jitsi.jigasi.rest` is used for both legacy and new property names (RESTBundleActivator.java:42-49, 62-65). Port key `org.jitsi.jigasi.rest.jetty.port` is documented in the class javadoc with default 8788 (RESTBundleActivator.java:27-32); the actual default lives in jicoco's `JettyBundleActivatorConfig` — `unverified`.
2. `HandlerImpl` is constructed with `ENABLE_REST_SHUTDOWN` (key `org.jitsi.jigasi.ENABLE_REST_SHUTDOWN`, default false) and mounted at `/*` (RESTBundleActivator.java:56-58, 76-78).
3. The class javadoc says the REST API serves over HTTP on port 8788 by default (RESTBundleActivator.java:28-31).

## Rust design

Replace. There is no OSGi bundle to activate; the Rust `sip` startup assembles one axum router per configured server. This record's content survives as: the config keys of facts 1-2 (`org.jitsi.jigasi.rest.jetty.port` and friends, `org.jitsi.jigasi.ENABLE_REST_SHUTDOWN`) must keep their names for deployment parity, and the REST router must include `/metrics` (from the base class) plus the `HandlerImpl` routes at root. This is the docs/11 section 3.1 rule 3 reason for `replace` instead of `port`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Startup wiring only. Checklist (docs/10#5): no per-message path exists in this file. |

## Tests and fixtures

None upstream and none needed for a replaced activator. The config-key names (facts 1-2) are covered by the `sip` config parse tests from the `AbstractJettyBundleActivator` and `HandlerImpl` records.

## Open questions

1. Default port and host key names inside `JettyBundleActivatorConfig` are `unverified` (fact 1). Resolve from jicoco source before freezing the `sip` config schema. blocked: not answerable from the corpus; needs port-time verification

## 