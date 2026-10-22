---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt
lang: kt
loc: 354
kind: source
priority: 2
target: focus
subsystem: control.rest
status: done
decision: port
risk: medium
requirements: [R-fc-010, R-fc-003]
touchpoints: ["REST /about/version", "REST /about/health", "REST /metrics", "REST /conference-request/v1", "REST /rtcstats", "REST /move-endpoints", "REST /debug", "REST /pin", "REST /stats"]
rust_crates: [axum, tokio, serde_json, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/RestConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/exception/Exceptions.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppCapsStats.kt]]"
---

## Purpose

The jicofo REST surface: one ktor (Netty) server with eight route groups, each individually gated by `RestConfig` flags (Application.kt:85-108).

## In the system

Constructed by `JicofoServices` only when `RestConfig.config.enabled`; it receives the health checker, `ConferenceIqHandler`, the `ConferenceStore`, the `LoadRedistributor`, and two JSON-producing lambdas (JicofoServices.kt:141-154).

## Behavior notes

1. Routes: `/about/version` + `/about/health`, `/metrics` (Prometheus, gated), `/conference-request/v1` (OPTIONS+POST, gated), `/rtcstats`, `/move-endpoints/{move-endpoint,move-endpoints,move-fraction}` (gated), `/debug/{,conferences,conferences-full,conference/{id},xmpp-caps}` (gated), `/pin/{GET,POST,POST remove}` (gated), `/stats` (Application.kt:97-332).
2. `/conference-request/v1` decodes a `ConferenceRequest` JSON body, extracts a Bearer-or-raw token from the `Authorization` header (Application.kt:348-354), converts it to a `ConferenceIq`, and runs it through the same `handleConferenceIq` path as XMPP (Application.kt:157-173).
3. The IQ error mapping for the REST mirror: `not_authorized` -> 403 Forbidden, `not_acceptable` -> 400 "invalid-session", anything else -> 400 with the error string; a non-`ConferenceIq` response is an internal error (Application.kt:175-184).
4. `/rtcstats` walks all conferences, filters to `includeInStatistics() && isRtcStatsEnabled`, and keys the state by `meetingId` (Application.kt:190-203).
5. `move-fraction` defaults `fraction` to 0.1 and `numEndpoints` to 1 when query params are missing (Application.kt:225, 235).
6. Move exceptions translate inside the handler: bridge/conference-not-found -> `NotFound`, parameter errors -> `BadRequest` (Application.kt:338-346).
7. `/pin` POST takes `{conferenceId, jvbVersion, durationMinutes}`; remove takes `{conferenceId}`; both parse an `EntityBareJid` and fail with BadRequest on a bad JID (Application.kt:284-324).
8. Jackson handles content negotiation; JSON responses are written as text with `ContentType.Application.Json` (Application.kt:88-90, 334-336).

## Rust design

`axum` router in `crates/focus::rest`, built from a `RestConfig` struct; route groups behind builder functions so gating matches lines 112, 152, 205, 244, 288. Keep route paths, query parameter names, defaults (0.1, 1), the error-condition mapping, and the JSON key names exactly: docker/nginx and dashboards target them (parity surface, R-fc-010). `ConferenceRequest` decode reuses the protocol-crate types.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Control-plane HTTP; per-request cost is irrelevant next to the focus state machine. |

## Tests and fixtures

No upstream test. Port tests: each route returns its shape with flags on/off; the three IQ-error mappings; move-exception mapping. Fixture: a recorded `conference-request/v1` request/response pair in `focus-iq/` (same JSON the client sends over XMPP `conference` IQ).

## Open questions

- `ConferenceStore.pinConference` semantics (what a pinned JVB version does to selection) belong to the ConferenceStore record (unverified here).
