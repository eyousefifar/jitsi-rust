---
id: jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt
lang: kt
loc: 106
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum, tokio]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
---

## Purpose

`InternalHttpApi` serves `/jibri/api/internal/v1.0` on a private port: `gracefulShutdown`, `notifyConfigChanged`, and `shutdown` (jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt:49-75). The orchestrator (docker entrypoint, autoscaler) uses it to stop jibri.

## In the system

`Main` constructs it with the three handler closures and mounts it on the internal Jetty server before anything else starts (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:130-136). The docker shutdown path notifies the autoscaler sidecar hook (docker-jitsi-meet:jibri/rootfs/opt/jitsi/shutdown.sh:5) and delegates to an inner script that is not in reference/; which component curls this endpoint is `unverified`.

## Behavior notes

1. `POST gracefulShutdown` schedules the graceful handler: exit when idle (jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt:55-58; jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:115-122).
2. `POST notifyConfigChanged` schedules the config-changed handler: exit when idle (jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt:63-66; jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:107-114).
3. `POST shutdown` schedules the forced handler: stop the service now, exit 255 (jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt:71-74; jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:123-128).
4. `respondOkAndRun` answers 200 first and runs the handler afterward, launched in a child scope with a `CompletableDeferred` latch (jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt:90-106). The comment documents this as best-effort ordering, not a guarantee (jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt:50-54).
5. Port/host come from `jibri.api.http.internal-api-port`/`internal-api-host`; the bare `internal_http_port` CLI value is soft-deprecated (jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt:78-87).

## Rust design

An axum router with three POST routes calling the handlers as `tokio::spawn`ed closures after `axum::response` is queued, keeping fact 4's respond-then-run shape (the handler may block on `executeWhenIdle`, which must not delay the 200). Handlers come from `Main` as `mpsc` senders into the manager task. Port/host from the same config keys (fact 5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Run handlers via `tokio::spawn` after responding (same as upstream's latch) | The shutdown POST returns before the blocking stop starts | low | Checklist item 3: keep the potentially seconds-long service stop off the HTTP response path |

No other item applies: three routes, one call per process lifetime (docs/10#5).

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt` (jibri:src/test/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApiTest.kt covers the three routes). Add the assertion that the 200 arrives before the handler runs (fact 4). No fixtures needed.

## Open questions

none.
