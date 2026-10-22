---
id: jibri:src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt
lang: kt
loc: 83
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum, tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt]]"
---

## Purpose

HTTP-level tests of the internal API: each of the three POST endpoints returns 200 and invokes exactly its own handler.

## In the system

Acceptance check of the `InternalHttpApi` port. Builds the API with three counting closures as handlers and mounts `internalApiModule` via `testApplication` (jibri:src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt:30-38, 73-82).

## Behavior notes

1. `POST /jibri/api/internal/v1.0/gracefulShutdown` returns 200, calls the graceful-shutdown handler exactly once, and leaves the other two counters at zero (jibri:src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt:43-51).
2. `POST /jibri/api/internal/v1.0/notifyConfigChanged` returns 200 and calls only the config-changed handler (jibri:src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt:53-61).
3. `POST /jibri/api/internal/v1.0/shutdown` returns 200 and calls only the shutdown handler (jibri:src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt:63-71).

## Rust design

Port as `crates/recorder::api::http::internal::tests`. Handlers become `mpsc` senders or `Arc<AtomicUsize>` counters behind the same three routes; the axum test client posts to each path and asserts one 200 plus the counter matrix. Route strings are the pinned contract — keep them byte-identical for deployment compat.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::api::http::internal::tests`. The three route paths and the 1/0/0 counter matrix are the whole content; no fixtures.

## Open questions

none
