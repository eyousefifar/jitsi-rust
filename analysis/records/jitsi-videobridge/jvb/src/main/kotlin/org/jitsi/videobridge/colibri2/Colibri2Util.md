---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt
lang: kt
kind: source
loc: 60
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-mx-009]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2UtilTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/IqProcessingException.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Error.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
---

## Purpose

Five factory functions that build Colibri2 error IQs. Each pairs an XMPP stanza condition with a machine-readable `Colibri2Error` reason extension. The reasons are the contract jicofo's `Colibri2Session` switches on ([R-mx-009], docs/02-media-plane.md#8 item 8, docs/04-protocol-reference.md#4 `<error>` row).

## In the system

`Videobridge.java` uses three of them at IQ dispatch: conference lookup (`createConferenceNotFoundError`, `createConferenceAlreadyExistsError`) and shutdown rejection (`createGracefulShutdownErrorResponse`) (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:316-324, 352-362). `Colibri2ConferenceHandler` uses `createConferenceNotFoundError`, `createEndpointNotFoundError`, and `createFeatureNotImplementedError` in its catch blocks (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:123-142). `ColibriQueue.kt:104` and `Conference.java:585` fail expired conferences with `createConferenceNotFoundError`.

## Behavior notes

1. Reason/condition pairs: `conference_already_exists` -> `conflict`; `conference_not_found` -> `item_not_found`; `graceful_shutdown` -> `service_unavailable`; `feature_not_implemented` -> `feature_not_implemented` (Colibri2Util.kt:24-43, 55-60).
2. `createEndpointNotFoundError` is `item_not_found` carrying two extensions: the `unknown_endpoint` reason and an `<endpoint>` with only the id set, so the focus can identify which endpoint failed (Colibri2Util.kt:45-53).
3. Every factory embeds a human-readable message string; jicofo logs it but never parses it (Colibri2Util.kt:27, 34, 41, 52, 58; unverified for jicofo parsing).

## Rust design

A small module in `crates/protocol` colibri2 error types: one `fn error_iq(reason: Colibri2ErrorReason, condition, message)` plus thin constructors. The `Colibri2ErrorReason` enum values must serialize to the exact wire strings of fact 1. The unknown-endpoint error carries `endpoint_id: Option<String>` rendered as the child `<endpoint id=...>`. Message strings can change freely; the reason and condition cannot ([R-mx-009]).

## Performance opportunities

None applies. This file runs once per failed control message, never on the packet path (docs/10-performance-playbook.md#5 items 1-6).

## Tests and fixtures

Port `Colibri2UtilTest.kt`: it round-trips each error IQ through the Smack parser and asserts the parsed `Colibri2Error` reason. The Rust port replays the same check against serialized XML.

## Open questions

none
