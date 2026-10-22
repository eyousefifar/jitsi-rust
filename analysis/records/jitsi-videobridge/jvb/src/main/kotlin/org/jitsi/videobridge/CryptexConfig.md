---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/CryptexConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/CryptexConfig.kt
lang: kt
loc: 31
kind: source
priority: 1
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-mx-005]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/CryptexConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt]]"
---

## Purpose

Config gates for Cryptex (E2EE key encapsulation over the media transport): `videobridge.cryptex.endpoint` and `videobridge.cryptex.relay` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/CryptexConfig.kt:23-28).

## In the system

`Endpoint` seeds its `DtlsTransport.cryptex` flag and gates Cryptex negotiation with `CryptexConfig.endpoint` (Endpoint.kt:187-189, 797); `Relay` does the same with `CryptexConfig.relay` (relay/Relay.kt:224-226, 531). The flag flows into DTLS/SCTP handling (DtlsTransport, DcSctpHandler records).

## Behavior notes

1. Two independent booleans, one for local endpoints and one for relays, both from `videobridge.cryptex.*` in `JitsiConfig.newConfig` (CryptexConfig.kt:23-28).
2. No defaults in the file; absence is a metaconfig error at first access (CryptexConfig.kt:23-28, unverified for the exact error surface).
3. The value is captured once per endpoint/relay construction into the transport (Endpoint.kt:187-189), so runtime config changes do not affect existing entities.

## Rust design

Two booleans on the bridge config (`cryptex_endpoint`, `cryptex_relay`), copied into the transport at construction. The cryptex feature itself is DtlsTransport/DcSctpHandler scope; this record only owns the keys and the copy-once semantics.

## Performance opportunities

None applies. Read-once config (docs/10-performance-playbook.md#5 items 1-6).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

No upstream test. Cover key parsing in config tests; cryptex negotiation behavior is gated by the DtlsTransport record's tests.

## Open questions

none
