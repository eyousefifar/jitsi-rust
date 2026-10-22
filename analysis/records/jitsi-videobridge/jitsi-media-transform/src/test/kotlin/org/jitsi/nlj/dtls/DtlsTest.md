---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt
lang: kt
loc: 126
kind: test
priority: 2
target: bridge
subsystem: media.transport
status: done
decision: port
risk: medium
requirements: [R-mx-008, R-ar-010]
touchpoints: [DTLS]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt]]"
---

## Purpose

End-to-end in-memory DTLS handshake test: a `DtlsStack` server and client wired to each other's send/receive handlers must complete the handshake with fingerprint verification, exchange application data both ways, and keep their negotiated roles afterward.

## In the system

Acceptance check for the whole dtls package. It cross-wires `outgoingDataHandler` of each stack into the other's `processIncomingProtocolData` and sets `remoteFingerprints` from the peer's local fingerprint (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:46-85).

## Behavior notes

1. Each stack advertises a local fingerprint and hash function; the peer trusts exactly that fingerprint (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:50-55).
2. Client sends "Hello, world" after `start()` returns on both sides; the server completes `serverReceivedData` with it, and the server replies "Goodbye, world" which the client receives — both within a 5 s deadline (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:97-114).
3. After the handshake, re-applying `actAsServer`/`actAsClient` returns false and keeps the identical role instance — the same invariant as the dedicated role test (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:116-124).
4. An optional `PcapWriter` hook observes DTLS datagrams in both directions when enabled (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:36,48,60,82).

## Rust design

`decision: port`. Target `crates/bridge::transport::dtls::handshake_tests`, driven through str0m's sans-IO DTLS (docs/07-rust-port-architecture.md#3.1, R-ar-010) with two stacks connected by a loop of `poll_datagram`/`handle_receive`. Use `tokio::time::timeout` for the 5 s deadlines. This is the top-level DTLS acceptance test; the loopback wiring (no sockets, no ICE) must be preserved.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Listed in the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]] record's `tests_to_port`. Vector extracts: the literal payloads "Hello, world"/"Goodbye, world", the 5 s deadline, and the fingerprint hand-off pattern. No fixtures; the handshake is self-generated.

## Open questions

Whether str0m exposes per-stack fingerprint verification with the same trust-on-first-connection shape; if not, the Rust test verifies via the bridge's own fingerprint check (would be resolved by writing the `bridge::transport::dtls` skeleton).
