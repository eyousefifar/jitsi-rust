---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt
lang: kt
loc: 79
kind: test
priority: 2
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-mx-006, R-ar-010]
touchpoints: [DTLS]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsRole.kt]]"
---

## Purpose

Tests `DtlsStack` role application: first-time `actAsServer`/`actAsClient` install the role, a repeated application must be a no-op returning false and keep the same role object, and a genuine change replaces the role.

## In the system

Acceptance check for the `DtlsStack`/`DtlsRole` records. The class comment states the invariant: peers re-signal the `setup` attribute on unrelated transport updates, so re-applying the current role must not discard the role that negotiated the connection (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt:25-28).

## Behavior notes

1. First `actAsServer()` returns true and the role is a `DtlsServer`; first `actAsClient()` returns true and the role is a `DtlsClient` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt:36-44).
2. Applying the same role again returns false and keeps the identical role instance (reference equality) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt:47-61).
3. Applying the opposite role returns true and replaces the role object (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt:64-77).

## Rust design

`decision: port`. Target `crates/bridge::transport::dtls::role_tests` behind the `DtlsStack` port. Model the role as `enum DtlsRole { Client(DtlsClient), Server(DtlsServer) }`; the reference-equality assertion becomes an enum-variant identity check plus a test-visible "replaced" counter, since a Rust no-op update naturally keeps the negotiated handshake state. Facts 1-3 are the contract; run with a quiet logger as upstream does.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Now listed in the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]] record's `tests_to_port`. Vector extracts: the six-call sequence server/client/again/again/change/change with expected boolean returns. No fixtures.

## Open questions

none
