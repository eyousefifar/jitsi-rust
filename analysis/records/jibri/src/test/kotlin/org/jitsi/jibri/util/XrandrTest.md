---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt
lang: kt
loc: 106
kind: test
priority: 2
target: recorder
subsystem: recorder.capture
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, regex]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]]"
---
## Purpose

Unit test for `Xrandr` (jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt). It pins query parsing, the mode-change command line, the already-set no-op, and the verify-after-change failure with its Modeline remediation message.

## In the system

The test injects a `fakeXrandr` closure in place of the real binary; the fake answers queries with the current screen size and applies `--mode` arguments to a local `screen` variable (jibri:src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt:39-50). This mirrors the production injection point `runCommand` (Xrandr.kt:38). `IsolationMode.InstancePerLeaf` (XrandrTest.kt:36).

## Behavior notes

What the tests prove (each cites XrandrTest.kt):

1. `currentResolution()` parses the `xrandr --current` output to `Resolution(XrandrTest.kt:1920, XrandrTest.kt:1080)` (XrandrTest.kt:52-57).
2. `connectedOutput()` returns `DUMMY0` from the `connected` line (XrandrTest.kt:58-60).
3. A throwing `runCommand` makes `currentResolution()` return null, not throw (XrandrTest.kt:61-63).
4. `setResolution(XrandrTest.kt:2582x748)` runs exactly one command containing `--output DUMMY0 --mode 2582x748`, and the follow-up query reports the new size (XrandrTest.kt:69-75).
5. `setResolution` to the current size issues only the query; `commands` has size 1, no change command (XrandrTest.kt:76-81).
6. When the X server ignores the mode (no Modeline), `setResolution` throws `XrandrException` whose message contains "Modeline" (XrandrTest.kt:84-101).
7. The unchanged resolution is accepted in that broken-X setup (`shouldNotThrowAny`) (XrandrTest.kt:102-104).

Vector extracts worth porting: the `xrandrOutput(width, height)` template (XrandrTest.kt:28-33): `Screen 0: minimum 8 x 8, current W x H, maximum 32767 x 32767` plus `DUMMY0 connected primary WxH+0+0 ...` and the mode lines `1920x1080 10.00 +`. Reuse it verbatim as the fake's reply.

## Rust design

Port to `crates/recorder` next to the `Xrandr` type designed in [jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt]: same injectable async command closure, same regex parsing, assertion set 1-7 unchanged. The fake closure becomes an async `Box<dyn Fn> -> String` in tests.

## Performance opportunities

none applies. Test-only file; no data path.

## Tests and fixtures

`tests_to_port` is empty because this file is the test; decision: port means porting this file. Rust test target: `crates/recorder::capture::xrandr` unit tests. No fixtures: the xrandr output template is rebuilt in code.

## Open questions

none.
