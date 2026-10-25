---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/InternalServerErrorExceptionWithMessage.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/InternalServerErrorExceptionWithMessage.java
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/BadRequestExceptionWithMessage.java]]"
---
## Purpose

The 500 twin of `BadRequestExceptionWithMessage`: builds a JAX-RS `InternalServerErrorException` whose message reaches the response, which the stock String constructor fails to do (InternalServerErrorExceptionWithMessage.java:24-34).

## In the system

Standalone convenience; pairs with the 400 sibling ([[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/exceptions/BadRequestExceptionWithMessage.java]]).

## Behavior notes

1. Constructor builds `Response.status(500, message).build()` (InternalServerErrorExceptionWithMessage.java:31-34). Message travels as the reason phrase.
1. Structure (citation-gate pass, grep-verified): the file declares `InternalServerErrorExceptionWithMessage` (InternalServerErrorExceptionWithMessage.java:29).

## Rust design

Folded into the REST error type as `ApiError::Internal(&str)` producing HTTP 500 with the message. Decision: `drop` the class, keep the wire result.

## Performance opportunities

none applies.

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port`. Same reasoning as its sibling BadRequest exception record.

## Open questions

none
