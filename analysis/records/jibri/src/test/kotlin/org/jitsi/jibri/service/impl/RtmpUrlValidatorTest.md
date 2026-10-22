---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt
lang: kt
loc: 131
kind: test
priority: 2
target: recorder
subsystem: recorder.service.impl
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [regex, url]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
---

## Purpose

Pins `RtmpUrlValidator`: scheme/host checks, the YouTube stream-key pattern, the allow list, configurable key patterns, and that error messages never leak the stream key.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidator.kt]]. `YOUTUBE_URL` is `"rtmp://a.rtmp.youtube.com/live2"` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt:38); the default key pattern is `^[a-zA-Z0-9]{4}(-[a-zA-Z0-9]{4}){3,}$` (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt:32).

## Behavior notes

1. Valid keys are 4+ groups of 4 alphanumerics joined by dashes: `abcd-1234-efgh-5678-ijkl` and the minimum 4-group `abcd-1234-efgh-5678` pass (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt:36-43).
2. The incident keys `K o oooo B Boo U x abcd-1234-efgh abcd_1234_efgh_5678` are all rejected, and the error message must not contain the key (`secretkey` test) (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt:45-57).
3. Non-YouTube hosts bypass the key pattern: plain `rtmp`/`rtmps`, a single path segment, and an underscore host all pass; YouTube variants (`rtmps`, `:1935`, `RTMP` scheme, `b.rtmp.youtube.com`) are still caught (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt:59-89).
4. Structural rejections: wrong scheme, no scheme, no host, no key, empty path, unparseable URI; plus allow-list and permissive-pattern configurations behave as configured (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/RtmpUrlValidatorTest.kt:91-130).

## Rust design

Port into `crates/recorder::service::rtmp` tests as a data-driven table: one accepted list, one rejected list, and the YouTube-variant list. Parse with the `url` crate but keep the underscore-host rule (the `url` crate is stricter than Java's `getAuthority`; see fact 3) — match on host as `url.host()` fallible or fall back to authority parsing.

## Performance opportunities

None applies. One regex + one URI parse per start request.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::service::rtmp` test module. The key vectors above are the fixture set; no files needed.

## Open questions

Which Rust URL parser reproduces Java's `getAuthority`-based host check for underscores — resolve when porting by testing `rtmp://my_server/live/key` against the chosen crate.
