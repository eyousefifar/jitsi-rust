---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt
lang: kt
loc: 153
kind: source
priority: 1
target: recorder
subsystem: recorder.service
status: done
decision: port
risk: medium
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [serde, tracing]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]]"
---
## Purpose

Models recording parameters as they arrive in a start request, and resolves them into the `RecordingProfile` the session uses or refuses the request. The philosophy: refuse rather than record something else, because a silently wrong-size recording is worse than no recording (jibri:.../service/RecordingParams.kt:85-90).

## In the system

`JibriManager` holds one `RecordingProfiles` built with `tileLayoutsEnabled = screen.xrandrEnabled` (jibri:.../JibriManager.kt:119), and `StartRequestValidator` holds a default one (jibri:.../service/StartRequestValidator.kt:34). `resolve` runs during request validation (JibriManager.kt:177, 214) and again to build the service params (JibriManager.kt:184, 218 — a repeat of a lookup which cannot fail, per the comment). `RecordingProfile.urlParams` and `createTileSizeCheck` feed `FileRecordingJibriService`/`StreamingJibriService` URL construction and the tile-size check (FileRecordingJibriService.kt:125-127, 193-194). The canvas list comes from `ScreenConfig.tileCanvases` (jibri:.../service/Screen.kt:96-99).

## Behavior notes

1. `RequestedRecordingParams` holds three optional strings as they arrived: tileResolution, tileCount, maxFullResolutionParticipants; `isEmpty` means "default recording" (RecordingParams.kt:30-40). Nothing is parsed or checked here (doc comment, lines 23-29).
2. `resolve(null)` or `resolve(empty)` returns null, meaning the default profile (lines 96-99).
3. `maxFullResolutionParticipants` parses as an int or throws BadRequest; a non-number must never read as "not requested" (lines 101-108, 148-153). Accepted range is -1..25; -1 turns the client limit off, the upper bound caps decode load (lines 101-107, 139-145).
4. Exactly one of tileResolution/tileCount is a BadRequest; both must travel together (lines 110-115).
5. A tile layout needs xrandr; when disabled the request is refused (lines 116-118).
6. tileCount parses as int; tileResolution must match `WIDTHxHEIGHT` (Resolution.parse, jibri:.../util/Resolution.kt:26-29); the canvas is looked up in the configured `tileCanvases` list, and an unknown pair is refused with the supported list in the message (lines 120-129).
7. The canvas list is human-verified config, not computed: the client decides tile layout and canvas (lines 79-83; Screen.kt:91-95).
8. `urlParams` always adds `config.disableTileEnlargement=true` for tile views, because a non-16:9 tile crops video and would break the requested size; it is deliberately not a request parameter. `maxFullResolutionParticipants` is added when set (lines 58-65).
9. `useTileView` is true exactly when tileCount is set (lines 53-55); `createTileSizeCheck` returns null unless both tile fields are set (lines 72-76).

## Rust design

In `crates/recorder`: `RequestedRecordingParams` as a serde `Deserialize` struct of `Option<String>` fields (unknown fields ignored, matching upstream's wire tolerance); `RecordingProfile` a plain struct with `Resolution` values; `resolve(requested: Option<&RequestedRecordingParams>) -> Result<Option<RecordingProfile>, BadRequest>` keeping facts 2-9 in order. `TileCanvas` and the canvases list come from config (`config` crate; docs/07#3.2). The port makes the parse order explicit with early errors so the BadRequest messages stay identical — jicofo surfaces them to users. `url_params()` returns `Vec<String>` in the same order (fact 8 order is observable in the join URL).

## Performance opportunities

None applies. Pure validation arithmetic, run twice per start request at most (JibriManager.kt:177, 184). Checklist items 1-5 (docs/10#5) are all trivially satisfied; nothing sits on a data path.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/RecordingProfilesTest.kt`; it covers the default profile, paired tile fields, range checks, canvas lookup, and refusal messages. No fixtures needed. This is the second risk gate for the tile-layout feature (the first is the Screen/canvas config).

## Open questions

1. Which tile canvases ship in the default `reference.conf` and whether the Rust default list must match it. Resolve by reading `jibri:src/main/resources/reference.conf:48` and the Docker defaults when porting config. Currently unverified for the full list. blocked: reading `jibri:src/main/resources/reference — not answerable statically in this pass

## 