---
id: jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJSONHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/rest/AbstractJSONHandler.java
lang: java
loc: 315
kind: source
priority: 1
target: sip
subsystem: sip.rest
status: done
decision: adapt
risk: low
requirements: [R-fc-010]
touchpoints: []
rust_crates: [axum, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/rest-json/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/RESTUtil.java]]"
---
## Purpose

`AbstractJSONHandler` is the base Jetty servlet for jigasi's JSON REST surface. It routes `/about/health` and `/about/version`, sets the JSON content type and a wide-open CORS header on every response, and maps a 404 fallback for unmatched targets (jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJSONHandler.java:233-293).

## In the system

`HandlerImpl` is the only concrete subclass; `RESTBundleActivator` mounts it at `/*` on the REST Jetty (jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java:121-124; jigasi:src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java:76-78). The jibri sibling pattern is [jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt].

## Behavior notes

1. `service()` dispatches to `handleJSON` and sets 404 when nothing handled the target and the status is still 0/200 (AbstractJSONHandler.java:233-248).
2. Every response gets `Content-Type: application/json;charset=UTF-8` (via `RESTUtil.JSON_CONTENT_TYPE_WITH_CHARSET`) and `Access-Control-Allow-Origin: *` (AbstractJSONHandler.java:115-140).
3. `GET /about/health` is a placeholder here; subclasses override `doGetHealthJSON` (AbstractJSONHandler.java:147-153; HandlerImpl.java:192-209).
4. `GET /about/version` returns `{name, version, os}` from the OSGi `VersionService`; 503 when the service is missing; non-GET gets 405 (AbstractJSONHandler.java:159-196, 298-314).
5. `getHttpStatusCodeForResultIq` maps XMPP stanza errors to HTTP: `not_authorized` -> 401, `service_unavailable` -> 503, anything else -> 500 (AbstractJSONHandler.java:75-92). Note it dereferences `responseIQ.getError()` without a null check, so a result IQ with no error would NPE (`unverified` whether any jigasi caller passes error-less IQs; grep finds no caller in `reference/jigasi`).
6. `getService`/`getBundleContext` are OSGi plumbing; the servlet reaches into registered services directly (AbstractJSONHandler.java:206-227).

## Rust design

Adapt, not port: this is servlet-framework scaffolding. In the `sip` crate it becomes a small `axum` router extension — `sip::rest::common` provides the shared response layer (`application/json;charset=UTF-8`, `Access-Control-Allow-Origin: *` on every handler, fact 2), the `/about/version` handler backed by a `Version` const, and the error enum for fact 5 (`{Unauthorized, ServiceUnavailable, Internal}` -> 401/503/500). Route matching (facts 1, 3, 4) is axum's job; the 404 fallback is axum's default fallback. The CORS header stays `*` for wire parity: upstream serves it unconditionally (fact 2).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Static version JSON serialized once at startup | One allocation per version request instead of building a `JSONObject` per hit | low | Checklist item 1: the version body never changes (fact 4); axum makes this a constant handler anyway |

Checklist (docs/10#5): request rates here are scrape/health-check driven, per-message allocation is trivial, no locks, no syscalls beyond the socket. At 10x (many scrapers) nothing in this file breaks first. No packet-path technique applies.

## Tests and fixtures

No upstream test for this class. Fixture `sip/rest-json/`: one `/about/version` response capture to pin the exact `{name, version, os}` shape and the CORS header set (fact 2), shared with the `HandlerImpl` fixture set.

## Open questions

1. `getHttpStatusCodeForResultIq` has no caller in `reference/jigasi` (fact 5). It is likely dead code inherited from videobridge's REST layer. Confirm during review; if dead, the Rust side keeps only the 401/503/500 enum as documentation. blocked: not answerable from the corpus; needs port-time verification

## 