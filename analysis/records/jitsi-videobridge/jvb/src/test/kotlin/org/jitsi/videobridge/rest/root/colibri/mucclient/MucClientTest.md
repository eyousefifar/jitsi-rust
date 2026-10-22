---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt
lang: kt
loc: 128
kind: test
priority: 2
target: bridge
subsystem: control.rest
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["colibri REST", "muc-client"]
rust_crates: [axum, tower, serde_json, mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
---

## Purpose

JerseyTest suite for the `/colibri/muc-client` API: add, remove, list MUC clients and validation failures.

## In the system

POST/DELETE/GET against `$baseUrl/add|remove|list` with a captured `MucClientConfig` (a `Capture` slot verifies what the handler received).

## Behavior notes

1. `POST /colibri/muc-client/add` with a valid JSON config returns 200 and the handler receives id "id" (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt:53-70).
2. Invalid config (missing required field, e.g. no hostname) returns 400 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt:74-89).
3. Remove mirrors add: 200 on success with the captured id, 400 on failure (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt:93-115).
4. `GET /colibri/muc-client/list` returns the JSON array of ids, e.g. `["id1"]` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/mucclient/MucClientTest.kt:119-126).

## Rust design

Port as `crates/bridge/tests/rest_muc_client_test.rs` with an axum router + `tower::ServiceExt::oneshot`; capture configs via an mpsc channel instead of HK2. JSON config fixture: {id, muc_jids "jid1, jid2", muc_nickname, password, username, hostname}.

## Performance opportunities

none applies — API contract test.

## Tests and fixtures

Port as-is; the JSON config keys above and status codes are the vectors.

## Open questions

none
