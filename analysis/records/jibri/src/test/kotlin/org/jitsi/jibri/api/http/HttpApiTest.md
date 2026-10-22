---
id: jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt
lang: kt
loc: 232
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum, serde_json, tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri-http/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
---

## Purpose

HTTP-level tests of the external API through the ktor test application: the `/health` JSON shape and the `startService` request parsing, including YouTube stream-key normalization.

## In the system

Acceptance check of the `HttpApi` port. Mocks `JibriManager`, `JibriStatusManager`, and `WebhookClient`; mounts only `HttpApi.apiModule()` in the test app (jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt:61-66, 222-231).

## Behavior notes

1. `GET /jibri/api/v1.0/health` returns 200 with the `JibriHealth` JSON; when the environment context is null the `environmentContext` field is absent entirely, not null (jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt:68-97).
2. When busy with a context, the body contains `environmentContext` and round-trips to the expected `JibriHealth` (jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt:98-119).
3. `POST /jibri/api/v1.0/startService` with `sinkType: FILE` parses the request and passes `usageTimeoutMinutes = 0` to `startFileRecording` (jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt:121-155).
4. A bare `youTubeStreamKey` (`abcd-1234-efgh-5678`) is normalized to the full YouTube RTMP URL; a full `rtmp://` URL passes through unmodified (jibri:src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt:156-219).

## Rust design

Port as `crates/recorder::api::http::tests` using an `axum` test client over the same router the server mounts. The request JSON is the wire fixture: camelCase `sessionId`, `callParams.callUrlInfo{baseUrl,callName}`, `callLoginParams{domain,username,password}`, `sinkType`, `youTubeStreamKey`. Serialize it with `serde_json` and assert the captured `StartService` params. Save the two request bodies under `jibri-http/` for the health golden of the source record.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::api::http::tests`. Fixture `jibri-http/`: the two `startService` bodies of facts 3-4 (file vs bare-key vs full-URL) plus one `/health` body without `environmentContext`. The streaming request bodies are the vector extracts worth keeping verbatim.

## Open questions

none
