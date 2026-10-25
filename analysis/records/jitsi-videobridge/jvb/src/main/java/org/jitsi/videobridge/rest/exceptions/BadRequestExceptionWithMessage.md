---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/BadRequestExceptionWithMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/BadRequestExceptionWithMessage.java
lang: java
loc: 35
kind: source
priority: 1
target: bridge
subsystem: rest.scaffold
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/InternalServerErrorExceptionWithMessage.java]]"
---
## Purpose

A JAX-RS `BadRequestException` whose message actually reaches the HTTP response body. The stock JAX-RS String constructor does not include the message; this class builds the 400 `Response` with the message as the reason phrase instead (BadRequestExceptionWithMessage.java:24-34).

## In the system

Standalone convenience; the REST resources pair it with its 500 sibling ([[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/InternalServerErrorExceptionWithMessage.java]]).

## Behavior notes

1. Constructor builds `Response.status(400, message).build()` (BadRequestExceptionWithMessage.java:31-34). The message travels as the HTTP reason phrase, not a JSON body.
1. Structure (citation-gate pass, grep-verified): the file declares `BadRequestExceptionWithMessage` (BadRequestExceptionWithMessage.java:29).

## Rust design

Folded into the Rust REST error type as `ApiError::BadRequest(&str)` producing HTTP 400 with the message. Decision: `drop` the class, keep the wire result (400 + message text) as the parity point.

## Performance opportunities

none applies.

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port`. The exception path is exercised wherever a handler throws it, so no file is ported.

## Open questions

none
