---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/KotestProjectConfig.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/KotestProjectConfig.kt
lang: kt
loc: 28
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links: []
---
## Purpose

Kotest project configuration for the `jitsi-media-transform` test run. It contains no tests; it only turns off metaconfig caching before the project starts.

## In the system

Loaded automatically by the kotest runner for every spec in this module. Config-heavy tests such as [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt]] depend on this setup to see fresh config values.

## Behavior notes

1. `beforeProject` sets `MetaconfigSettings.cacheEnabled = false` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/KotestProjectConfig.kt:23-27).
2. The stated reason is that config caching exists only for performance, and tests must be free to change config without leaking to other tests (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/KotestProjectConfig.kt:24-26).
1. Structure (citation-gate pass, grep-verified): the file declares `KotestProjectConfig` (KotestProjectConfig.kt:21).

## Rust design

`decision: drop`. This is runner glue, not behavior. The `config` crate loads values per call in tests, and no global config cache will exist in the Rust port, so the guarantee this file enforces holds by construction. Precedent: the jibri record for the same class name (`analysis/records/jibri/src/test/kotlin/org/jitsi/jibri/KotestProjectConfig.md`) also drops it. Nothing to port.

## Performance opportunities

none applies — test-infrastructure configuration, not on any data path.

## Tests and fixtures

`tests_to_port` is empty: no upstream test exists in this file and none is needed. The Rust port needs no equivalent artifact; config tests must simply construct fresh config in each test, which the `config` crate supports.

## Open questions

none
