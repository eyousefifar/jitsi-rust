---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt
lang: kt
loc: 104
kind: source
priority: 1
target: recorder
subsystem: recorder.capture
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tokio, tracing, regex]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]]"
---
## Purpose

`Xrandr` changes the resolution of the X screen that Chrome draws on and ffmpeg captures, by shelling out to the `xrandr` binary. The X server is shared across sessions, so a session sets its resolution before Chrome starts and restores the default after it ends (jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt:25-34).

## In the system

`Screen` owns one `Xrandr` for display ":0" and calls `setResolution` in `prepare` and `restore` (Screen.kt:40, 61, 74; flow documented in [jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]). A resolution only works if the X server config lists it as a Modeline in the Screen "Modes" (Xrandr.kt:31-34). `runCommand` is injected for tests (Xrandr.kt:38).

## Behavior notes

1. `currentResolution` runs `xrandr --display <d> --current` and parses `current <w> x <h>`; parse failure or command failure yields null (Xrandr.kt:43-48, 80-88).
2. `connectedOutput` returns the first output name on a line matching `^(\S+)\s+connected`, or null (Xrandr.kt:50-51, 89).
3. `query()` swallows any command failure: it logs and returns null instead of throwing (Xrandr.kt:80-85).
4. `setResolution` is a no-op when the screen already shows the requested resolution (Xrandr.kt:61-64). It throws when no connected output is found (Xrandr.kt:66-67).
5. `setResolution` verifies after running `xrandr --display <d> --output <o> --mode <r>` and throws `XrandrException` with the Modeline remediation text if the screen did not change; the comment explains: check rather than trust the exit status, because a recording at the wrong size fails silently later (Xrandr.kt:53-77).
6. `runAndReadOutput` merges stderr into stdout, reads the full output, then waits up to 10 seconds for exit; a timeout destroys the process and throws (Xrandr.kt:93-104). The output read precedes the wait, so a child that never closes stdout would block `readText` past the timeout (Xrandr.kt:95-97).
7. `Resolution` is a width/height pair with `toString` `WxH` ([jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]; used as the `--mode` argument at Xrandr.kt:69).

## Rust design

`struct Xrandr { display: String, run_command: Box<dyn Fn(...) -> BoxFuture<String>> }`, keeping the injectable command hook for tests. `set_resolution` is an async fn: `tokio::process::Command::arg("xrandr")...output()` with `tokio::time::timeout(Duration::from_secs(10), ...)` around the whole call, which closes fact 6's unbounded read while preserving the timeout error. Parse with the same two regexes (`regex` crate). Error type `XrandrError` keeps the upstream messages (facts 4-5) because operators act on the Modeline hint. Cancel-safety: the timeout drops the future; kill the child explicitly to avoid zombies.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Two or three subprocess spawns per session during prepare/restore only. Checklist item 5: at 10x session rate, xrandr cost is inherent to the design and off the media path |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt` (XrandrTest.kt:52-104): parse current resolution, find connected output, command failure returns null, the assembled `--output/--mode` command line, already-set no-op, and the mismatch failure with its remediation message. All tests inject a fake `runCommand`; the port does the same, so no fixtures are needed.

## Open questions

1. Whether the deployment tooling that writes the X server Modelines (docker-jitsi-meet jibri entrypoint) enumerates specific resolutions the port must support; resolve by checking docker-jitsi-meet when porting `Screen`. blocked: checking docker-jitsi-meet when porting `screen` — not answerable statically in this pass

## 