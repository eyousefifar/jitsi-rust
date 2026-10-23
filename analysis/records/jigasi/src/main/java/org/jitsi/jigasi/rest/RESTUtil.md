---
id: jigasi:src/main/java/org/jitsi/jigasi/rest/RESTUtil.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/rest/RESTUtil.java
lang: java
loc: 60
kind: source
priority: 1
target: sip
subsystem: sip.rest
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/jigasi/rest/RESTUtilTests.java"]
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJSONHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/rest/RESTUtilTests.java]]"
---
## Purpose

`RESTUtil` holds the JSON content-type constants and the one regex that decides whether a request body counts as JSON (jigasi:src/main/java/org/jitsi/jigasi/rest/RESTUtil.java:30-59). The matcher is the wire rule behind the 415 response of the MUC configuration endpoints.

## In the system

`AbstractJSONHandler.beginResponse` sends `JSON_CONTENT_TYPE_WITH_CHARSET` on every response (jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJSONHandler.java:115-125). `HandlerImpl.doHandleConfigureMucRequest` gates POST bodies with `isJSONContentType` (jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java:409-413).

## Behavior notes

1. Constants: `application/json` and `application/json;charset=UTF-8` (RESTUtil.java:30-36).
2. The accepted set is narrow by design: optional single leading space, `application/json`, then nothing, trailing space, or `;charset=UTF-8` with optional surrounding space (RESTUtil.java:41-43). Other charsets fail; `application/json;x=y` fails; `charset=UTF-88` fails.
3. Null content type returns false (RESTUtil.java:57-59).

## Rust design

A `sip::rest::content_type` module: the two constants plus `is_json_content_type(&Option<str>) -> bool` implemented as the same narrow acceptance set (fact 2), not as a general MIME parser. Writing it as an explicit match on the four accepted suffix shapes keeps the 415 behavior identical for odd-but-accepted inputs like `" application/json;"`. Regex optional; a hand match is clearer and dependency-free.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One regex match per mutating request. Checklist (docs/10#5): no measurable path. |

## Tests and fixtures

Port `RESTUtilTests` wholesale: it pins every accepted and rejected shape including `bapplication/json`, `application/jsonx`, and `charset=UTF-88` (jigasi:src/test/java/org/jitsi/jigasi/rest/RESTUtilTests.java:29-96). Map its asserts one-to-one into a Rust table test. No fixtures.

## Open questions

none
