---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt
lang: kt
loc: 122
kind: test
priority: 2
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-ar-010]
touchpoints: [DTLS]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt]]"
---

## Purpose

Config-validation tests for `DtlsConfig`: cipher-suite name resolution and the local/accepted fingerprint hash-function whitelists, including every invalid-input class that must fail startup.

## In the system

Acceptance check for the `DtlsConfig` record. Each case swaps config via `withNewConfig` and reads `DtlsConfig.config`, exercising the lazy fail-closed getters (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt:28-120).

## Behavior notes

1. A valid cipher-suite list maps IANA names to BouncyCastle suite constants in order; an unknown name, an empty list, or a wrong-typed value throws `ConfigException` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt:28-67).
2. Fingerprint hash functions normalize capitalization to the canonical lowercase form: "SHA-512"/"sHa-384" read back as "sha-512"/"sha-384" (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt:68-91).
3. `sha-257` (unknown) and `md5` (forbidden) throw for the local function; the accepted set rejects an unknown entry, an empty list, and `sha-1`/`md5` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt:92-120).

## Rust design

`decision: port`. Target `crates/bridge::transport::dtls_config::tests` behind the `DtlsConfig` port in `bridge::transport`. Port the allowed-value tables (suites: ECDHE-ECDSA and ECDHE-RSA AES-128-GCM-SHA256; hashes: sha-512/sha-384/sha-256) and the error cases as table tests over a parsed-config constructor that returns `Result`. Startup must fail on any invalid value, matching facts 1 and 3.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the source record's `tests_to_port`. Vector extracts: the two valid HOCON snippets (lines 30-35, 70-73), the mixed-case set (lines 82-84), and the six invalid inputs (lines 47-51, 58, 63, 94, 99, 106-117). No fixtures.

## Open questions

none
