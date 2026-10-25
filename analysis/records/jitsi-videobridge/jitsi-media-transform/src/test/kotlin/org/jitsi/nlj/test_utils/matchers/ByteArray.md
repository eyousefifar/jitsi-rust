---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArray.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArray.kt
lang: kt
loc: 42
kind: test
priority: 2
target: bridge
subsystem: test.infra
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [hex]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt]]"
---
## Purpose

Kotest matcher `haveSameContentAs(expected: ByteArray)`: length-plus-byte equality with hex dump failure messages. Used by the SRTP encrypt/decrypt tests.

## In the system

Consumed by `SrtpEncryptTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt]]) and `SrtpDecryptTest`. It compares raw buffers of encrypted output against `SrtpSample` golden bytes.

## Behavior notes

1. Equality requires equal length, then per-byte comparison with early break (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArray.kt:23-35).
2. Both the negated and positive failure messages render the actual and expected buffers as hex (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/matchers/ByteArray.kt:36-41).
1. Structure (citation-gate pass, grep-verified): the file declares `haveSameContentAs` (ByteArray.kt:22).

## Rust design

No port needed as a separate type: `assert_eq!(actual.as_slice(), expected)` already prints both slices; wrap it in a small `assert_same_content` helper that formats with `hex::encode` to match the failure style. Place it in `crates/bridge::test_support`.

## Performance opportunities

none applies — test-only code, never on a data path.

## Tests and fixtures

`tests_to_port` is empty: this is test infrastructure, exercised by the ported SRTP tests. No fixtures.

## Open questions

none
