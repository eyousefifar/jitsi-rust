---
id: jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/OutputParser.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/OutputParser.kt
lang: kt
loc: 30
kind: source
priority: 1
target: recorder
subsystem: recorder.sip.pjsua
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
---
## Purpose

A two-value `PjsuaStatus` enum (`HEALTHY`, `EXITED`) and one extension function `ProcessWrapper.getPjsuaStatus()` that pairs the alive state with the process' most recent output line (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/OutputParser.kt:21-30).

## In the system

Nothing calls it. A repo-wide grep finds only the definition (OutputParser.kt:26); no production or test caller exists. The live pjsua status path bypasses this file: `ProcessStatePublisher` pushes `ProcessState` updates, and `PjsuaClient` classifies exit codes instead (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:73-92). The name collides in role with the ffmpeg classifier ([jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]), which is used and ported separately.

## Behavior notes

1. `getPjsuaStatus` reads `isAlive` to pick HEALTHY or EXITED, and `getMostRecentLine()` for the detail (OutputParser.kt:27-29). Both come from `ProcessWrapper` (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt:75-76, 146).
2. The function is dead code upstream: zero callers in `src/main` and `src/test` (grep, 2026-10-21).
3. The alive check races the tail read: a process that exited between the two reads returns EXITED with a line from its last moments. Unverified relevance, since no caller exists.

## Rust design

Drop. Reason: the function and enum have no callers, so porting them adds unused surface. The real pjsua supervision contract is the exit-code table in `PjsuaClient` (0 finished, 2 remote busy, else premature exit; jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:75-86) plus `ProcessState` from [jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]. The Rust recorder implements that contract; if a later pass needs a text-line classifier for pjsua, revive this as a small function over the supervisor's line channel.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Dead code; nothing runs.

## Tests and fixtures

No upstream test exists. Nothing to port; the dropping decision needs no fixture.

## Open questions

1. Confirm the drop with the SIP-gateway design pass: if `crates/sip` wants a `latest_line()` helper, source it from `ProcessWrapper`, not this file. blocked: port design decision (record the choice at implementation time)

## 