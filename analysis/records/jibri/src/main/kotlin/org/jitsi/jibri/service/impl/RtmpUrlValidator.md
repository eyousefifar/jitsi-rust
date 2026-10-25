---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.kt
lang: kt
loc: 88
kind: source
priority: 1
target: recorder
subsystem: service.validation
status: done
decision: port
risk: low
requirements: []
touchpoints: [RTMP]
rust_crates: [regex, url, thiserror]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt]]"
---
## Purpose

Rejects a streaming request's RTMP URL while the Jibri is still idle, so a request that can never succeed does not consume the instance (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.kt:25-28). It throws `BadRequestException` with a client-facing message (line 34-35).

## In the system

`StartRequestValidator` owns one instance and calls `validate(params.rtmpUrl)` for every `StreamingParams` (jibri:.../service/StartRequestValidator.kt:33, 36-37). `JibriManager.startStreaming` runs that validation before it marks busy or prepares the screen (jibri:.../JibriManager.kt:214-218). The exception becomes an HTTP 400 or a request error in the API layers. Config: allow-list of regexes at `jibri.streaming.rtmp-allow-list` and the YouTube key pattern at `jibri.streaming.youtube-stream-key-pattern` (RtmpUrlValidator.kt:78-86).

## Behavior notes

1. The URL must parse as a URI, else "The RTMP URL is not a valid URI" (RtmpUrlValidator.kt:37-41).
2. The scheme must be `rtmp` or `rtmps` after lowercasing (lines 43-46).
3. `URI.host` is null for hostnames with underscores, so the validator falls back to the raw authority; a missing host is rejected (lines 47-52).
4. The path must contain at least one non-empty segment, treated as the stream key; an application segment is not required (lines 54-59).
5. The full URL must match at least one allow-list pattern (lines 61-63).
6. For YouTube ingest hosts `a.rtmp.youtube.com` / `b.rtmp.youtube.com`, matched by host before the port and case-insensitively, the last path segment must match the configured stream-key pattern (lines 65-72, 76). This covers any client-supplied scheme, port, or case.
7. Checks run in that order, so the first failure decides the error message.

## Rust design

`struct RtmpUrlValidator { allow_list: Vec<Regex>, youtube_stream_key: Regex }` in `crates/recorder/src/service`, constructed from the config crate with the same keys (docs/07-rust-port-architecture.md#3.2). `fn validate(&self, rtmp_url: &str) -> Result<(), BadRequest>`; `BadRequest` maps to the HTTP 400 and IQ error paths. Use the `url` crate plus a pre-colon host extraction to keep the underscore-host fallback (fact 3); document that `url` normalizes some inputs `java.net.URI` rejects, and pin the exact accept/reject set with the ported tests. The YouTube host set is a `const` (fact 6).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One validation per start request, not per stream; checklist items 1-5 measure per-packet costs, which this file never touches |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt` (131 loc, in the worklist as its own todo item). It covers the message-per-failure matrix, underscore hosts, and the YouTube host/port/case variants. No wire fixture needed; the tests are the acceptance gate.

## Open questions

1. Whether `url`-crate parsing differs from `java.net.URI` on inputs the tests do not cover (for example uppercase schemes with ports). Resolve by running the ported test matrix and recording deltas. blocked: running the ported test matrix and recording deltas — not answerable statically in this pass

## 