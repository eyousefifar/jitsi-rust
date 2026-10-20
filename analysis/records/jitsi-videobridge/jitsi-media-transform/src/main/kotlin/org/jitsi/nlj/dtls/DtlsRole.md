---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsRole.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsRole.kt
lang: kt
loc: 32
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: replace
risk: low
requirements: [R-ar-010]
touchpoints: [DTLS-SRTP fingerprints]
rust_crates: [str0m]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt]]"
---

## Purpose

One-method interface that abstracts the DTLS role. `start()` runs the handshake for that role, blocks until it completes, and returns the negotiated transport. Client means connect; server means accept.

## In the system

`DtlsStack.role` is typed as `DtlsRole?` and is filled by `actAsClient`/`actAsServer`; `DtlsStack.start()` calls `role?.start()` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt:100, 128-163, 181-184). `DtlsTransport.describe` pattern-matches the concrete class to pick the signaled `setup` value (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:204-209). The two implementations are `DtlsClient` and `DtlsServer` (DtlsClient.kt:36; DtlsServer.kt:36).

## Behavior notes

1. `start()` blocks until the connection is established or throws; it returns a `DTLSTransport` used for application-data send/receive afterwards (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsRole.kt:21-31).
2. One handshake per role instance. A second `start` is not part of the contract. `unverified`

## Rust design

`decision: replace` because str0m drives its own handshake (docs/07-rust-port-architecture.md#3.1). The interface collapses to a `DtlsRole { Client, Server }` enum in `bridge::transport::dtls` — the same enum shape `SrtpUtil` already uses for `TlsRole` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt:24-27). Blocking-until-established becomes a state the endpoint task polls inside the str0m event loop; no thread blocks.

## Performance opportunities

None applies. No data path, no per-packet work (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test. Role semantics are covered by `DtlsStackRoleTest` against `DtlsStack` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt:30-66); port it per the DtlsStack record.

## Open questions

none
