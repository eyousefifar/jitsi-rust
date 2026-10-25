---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/Resolution.kt
lang: kt
loc: 33
kind: source
priority: 1
target: recorder
subsystem: recorder.util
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]]"
---
## Purpose

A width-height pair in pixels with a canonical `"WIDTHxHEIGHT"` string form. The class doc names the three places the string appears: the config file, an xrandr mode name, and an ffmpeg argument (jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt:18-21).

## In the system

Producers: config parsing (`RecordingParams`, `Screen`) and xrandr output parsing (`Xrandr.currentResolution`). Consumers: `Xrandr.setResolution` passes `toString()` as the xrandr `--mode` value (jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt:60-78), and `FfmpegCapturer.withResolution` substitutes `toString()` for the `-s`/`-video_size` argument value (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:65-66, 123-133). Selenium checks compare tile sizes against a `Resolution` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt, grep).

## Behavior notes

1. `toString` is exactly `"${width}x$height"` — no spaces (jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt:22-23). This string is the xrandr mode name, so it must match the Modeline in the X server config (Xrandr.kt:32-34, 69).
2. `parse` matches the whole trimmed string against `(\d{1,5})x(\d{1,5})` using `matchEntire`; any deviation, extra text, or more than 5 digits per side returns null (Resolution.kt:26-31).
3. Width and height are plain `Int`; parse accepts up to 99999 per side (Resolution.kt:26-31).
4. `parse` accepts leading zeros (`007x576` matches); `toInt` normalizes them (Resolution.kt:29-31).
5. Equality is data-class equality on the numeric fields, not on strings; `Xrandr.setResolution` uses it to skip a redundant mode set and to verify the applied result (Xrandr.kt:61, 71-77).

## Rust design

- `struct Resolution { width: u32, height: u32 }` with `Display` producing `"{width}x{height}"` (fact 1) and `PartialEq` derived (fact 5). `u32` covers the 99999 bound with margin.
- `fn parse(s: &str) -> Option<Resolution>`: trim, then a hand-rolled split on `'x'` with both halves required to be 1-5 ASCII digits. This matches `matchEntire` exactly (facts 2-4) and avoids pulling `regex` into the recorder crate for one pattern. A `regex`-based version is acceptable if it anchors with `^...$` and checks digit-count bounds explicitly, since `\d{1,5}` inside `^(\d{1,5})x(\d{1,5})$` allows `007x576` like upstream.
- Used by the config and subprocess modules; `Copy` so it can move freely.

## Performance opportunities

None applies. One tiny struct, parsed once per session and once per xrandr query.

## Tests and fixtures

No direct upstream test file exists; `XrandrTest.kt` and `FfmpegCapturerTest.kt` cover the consumers (worklist items for those records). Reason `tests_to_port` is empty: add a small table test pinning facts 1-5 (`"1920x1080"` round-trips, `"1920 x 1080"` is rejected by the ffmpeg path but tolerated by xrandr's own looser regex, `"123456x768"` returns None, `"007x576"` parses to 7x576).

## Open questions

1. The Xrandr mode-name path and the `Resolution.parse` path use different patterns (`Xrandr`'s `CURRENT_REGEX` is a loose `find`, Resolution's is strict `matchEntire`) (Xrandr.kt:88; Resolution.kt:26). Confirm when porting `Xrandr` that no config value relies on the loose form. Resolve by reading the config schema tests; currently unverified. blocked: reading the config schema tests; currently unverified — not answerable statically in this pass

## 