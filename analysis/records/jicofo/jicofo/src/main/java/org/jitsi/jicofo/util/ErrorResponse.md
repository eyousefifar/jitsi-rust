---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/util/ErrorResponse.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/util/ErrorResponse.java
lang: java
loc: 41
kind: source
priority: 2
target: focus
subsystem: control.iq
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: []
rust_crates: [xmpp-rs]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java]]"
---

## Purpose

One static helper that builds an error response IQ from a request IQ, a `StanzaError.Condition`, and human-readable text (jicofo:jicofo/src/main/java/org/jitsi/jicofo/util/ErrorResponse.java:23-41).

## In the system

Called by every IQ producer in the focus: `AbstractIqHandler`, `JingleIqRequestHandler`, `JingleSession`, `BaseJibri`, `JibriRecorder`, `JibriSipGateway`, `MuteIqHandler`, `JigasiIqHandler`, `ConferenceIqHandler`, `AuthenticationIqHandler`, and `ErrorFactory` (grep of `ErrorResponse.create`).

## Behavior notes

1. `create` wraps `IQ.createErrorResponse(request, StanzaError.from(condition, text).build())`: the reply carries the request's ID and from/to swap done by Smack (ErrorResponse.java:34-40).
2. The class is `public` (ErrorResponse.java:23; the reviewer's grep shows `public class` and `static public create`); it is internal glue, not API (ErrorResponse.java:23).

## Rust design

One free function in the focus XMPP layer: `fn error_response(request: &Iq, condition: ErrorCondition, text: Option<&str>) -> Iq`, built on `xmpp-rs` stanza types (docs/07 names xmpp-rs). It preserves the request id and swaps from/to like Smack does. Callers keep their per-namespace condition choices; the function only shapes the reply.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | One allocation per error reply; error paths are rare by definition (docs/10-performance-playbook.md#5 item 1). |

## Tests and fixtures

No upstream test; the behavior is Smack's `IQ.createErrorResponse` semantics. decision: port with this written reason — acceptance is a unit test asserting id preservation and from/to swap on the xmpp-rs reply, added once with the IQ layer port.

## Open questions

none
