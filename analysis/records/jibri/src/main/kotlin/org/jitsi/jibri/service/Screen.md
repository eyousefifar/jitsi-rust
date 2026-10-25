---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/Screen.kt
lang: kt
loc: 109
kind: source
priority: 1
target: recorder
subsystem: recorder.capture
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tokio, tracing, config]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt", "src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"

---
## Purpose

Controls the resolution of the X screen which Chrome draws on and ffmpeg captures. `prepare` sets the resolution before a session starts; `restore` puts the default back after it ends (jibri:.../service/Screen.kt:27-38, 55-78).

## In the system

`JibriManager` owns one `Screen` (jibri:.../JibriManager.kt:117). `prepareScreen` wraps `prepare`: an `XrandrException` publishes `ComponentHealthStatus.UNHEALTHY` and rethrows, because a broken screen setup fails every later session too (JibriManager.kt:130-136). It runs before service construction for file recording, streaming, and SIP (JibriManager.kt:187, 219, 239); `restore` runs in `stopService` (JibriManager.kt:330). `RecordingProfiles` refuses tile layouts when xrandr is disabled, so a session never asks for a canvas then (RecordingParams.kt:116-118).

## Behavior notes

1. Why every session: the X server outlives sessions, so a crashed session can leave a wrong resolution; a default session starting on that screen would capture the wrong area (Screen.kt:29-34).
2. `prepare(null)` with xrandr enabled sets the default resolution; `prepare(canvas)` sets the tile canvas (lines 60-62). With xrandr disabled it checks the canvas is null and returns null, meaning ffmpeg uses its own configured resolution (lines 56-59).
3. `prepare` must run before Chrome starts, because Chrome reads the screen size at startup (lines 46-49; JibriManager.kt:185-187).
4. `xrandr.setResolution` verifies the screen actually has the resolution afterwards and throws `XrandrException` otherwise; it refuses when no connected output is found (jibri:.../util/Xrandr.kt:56-73).
5. `restore` swallows and logs failures: a restore failure must not fail the session which just ended, and the next session sets the resolution again (Screen.kt:69-78).
6. Config: `jibri.screen.xrandr-enabled` (default false, reference.conf:36), `jibri.screen.default-resolution` (defaults to the ffmpeg resolution, reference.conf:39), and `jibri.screen.tile-canvases` (reference.conf:48). A canvas works only if the X server has a matching Modeline in its Screen modes (Screen.kt:91-95).
7. Resolution strings are `WIDTHxHEIGHT` everywhere: config, xrandr mode name, ffmpeg argument (jibri:.../util/Resolution.kt:17-29).

## Rust design

`struct Screen { enabled: bool, default_resolution: Resolution, canvases: Vec<TileCanvas> }` in `crates/recorder/src/capture`. `prepare(&self, canvas: Option<Resolution>) -> Result<Option<Resolution>, XrandrError>` shells out to `xrandr` via `tokio::process::Command` (same binary, same arguments, same post-condition check as fact 4) and `restore` logs only. The X server dependency stays: stock Chrome in the recorder container still needs an X display. `ScreenConfig` maps to the `config` crate with the same keys and defaults (fact 6). The port keeps the exact UNHEALTHY-on-prepare-failure contract in the manager.

## Performance opportunities

None applies. Two `xrandr` process spawns per session at most (prepare plus restore); nothing on a data path (docs/10#5 items 1-5).

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt` (prepare/restore semantics with a fake xrandr) and `src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt` (output parsing and the verification throw). The Rust tests use a fake xrandr script as the fixture.

## Open questions

1. The exact `xrandr` invocation arguments and modeline handling live in `Xrandr.kt`, outside this record's scope; confirm they are ported when writing that record. Currently unverified here. resolved: see analysis/records/jibri/src/main/kotlin/org/jitsi/jibri/util/Xrandr.md (corpus complete)

## 