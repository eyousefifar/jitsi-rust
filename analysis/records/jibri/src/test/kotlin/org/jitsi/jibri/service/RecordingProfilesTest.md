---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt
lang: kt
loc: 127
kind: test
priority: 2
target: recorder
subsystem: recorder.service
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]]"
---

## Purpose

Pins `RecordingProfiles.resolve`: how client-requested tile layouts (`tileResolution`, `tileCount`, `maxFullResolutionParticipants` strings) map to a `RecordingProfile`, and which requests are refused with `BadRequestException`.

## In the system

`RecordingProfiles`, `TileCanvas`, `RecordingProfile`, and `RequestedRecordingParams` live in [[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]; `StartRequestValidator` calls `resolve` (see its record). The spec uses one canvas: `TileCanvas(Resolution(1280, 720), 2, Resolution(2582, 748))` (jibri:src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt:30-31).

## Behavior notes

1. `null` or all-empty params resolve to `null` (the default recording) (jibri:src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt:33-40).
2. `"1280x720"/"2"/"3"` resolves to `RecordingProfile(canvas=2582x748, tile=1280x720, tiles=2, maxFull=3)` with `useTileView=true` and url params `config.disableTileEnlargement=true`, `config.maxFullResolutionParticipants=3` (jibri:src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt:42-63).
3. Refusals: no canvas for the layout; only one of the two tile params; malformed values (`720p`, `two`, `three`); `maxFull` outside `-1..25`. `-1` is accepted and means the limit is off (jibri:src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt:65-102).
4. With `tileLayoutsEnabled=false`, layouts are refused but `maxFull` alone still works (jibri:src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt:116-126).

## Rust design

Port into `crates/recorder::service` tests as a table of `(input strings, expected outcome)` cases; refusals return `Err(BadRequest)` instead of throwing. Keep the canvas triple and the two `config.*` url-param strings as constants.

## Performance opportunities

None applies. Runs once per start request on string inputs.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::service` test module. No fixtures; the refusal matrix above is the vector set.

## Open questions

none.
