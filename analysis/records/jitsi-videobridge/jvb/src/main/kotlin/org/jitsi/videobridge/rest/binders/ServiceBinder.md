---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/binders/ServiceBinder.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/rest/binders/ServiceBinder.kt
lang: kt
loc: 34
kind: source
priority: 1
target: bridge
subsystem: control.rest
status: done
decision: drop
risk: low
requirements: [R-mx-010]
touchpoints: ["colibri REST"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
---

## Purpose

HK2 dependency-injection binder for the Jersey REST application: it publishes `Videobridge`, `XmppConnection`, and `HealthCheckService` as injectable singletons (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/binders/ServiceBinder.kt:24-33).

## In the system

`Application` registers it when building the Jersey resource config (rest/root/Application.java:43-49); `Main` passes the already-constructed instances (Main.kt:105-110, 125-127). REST resources under `rest/root` fetch these by type injection.

## Behavior notes

1. Three bindings, instances by type, no scopes or qualifiers (ServiceBinder.kt:29-33).
2. This is DI plumbing only; it holds no state and enforces no invariants.

## Rust design

Decision: drop. Rust has no Jersey/HK2; the admin HTTP server owns its state directly. The equivalent is an `AppState { videobridge, xmpp_connection, health }` struct captured by route handlers (axum/actix state). Nothing observable changes; the three bindings become three struct fields. The one behavior worth keeping is construction order: the binder proves the REST layer receives the same `XmppConnection` instance `Main` started (Main.kt:105), so the Rust server must share one `Arc` handle, not a copy.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Startup wiring only |

## Tests and fixtures

none; DI wiring has no upstream test. The acceptance check is that the REST handlers see live state (covered by the stats/health endpoint fixtures of R-mx-010).

## Open questions

none.
