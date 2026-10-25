---
id: jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/PjsuaFileHandler.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/PjsuaFileHandler.kt
lang: kt
loc: 21
kind: source
priority: 1
target: recorder
subsystem: recorder.sip.pjsua
status: done
decision: replace
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing-appender]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/util/FfmpegFileHandler.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/util/BrowserFileHandler.kt]]"
---
## Purpose

An empty subclass of `java.util.logging.FileHandler` (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/PjsuaFileHandler.kt:21). Its only job is to be a named handler class that the logging configuration can address, giving pjsua output its own rotating log file.

## In the system

No Kotlin code instantiates it. `lib/logging.properties` wires it by class name: level FINE, pattern `/var/log/jitsi/jibri/pjsua.%g.txt`, `JitsiLogFormatter`, 10 files, 10 MB each (jibri:lib/logging.properties:15-19). It is one of three siblings: `FfmpegFileHandler` and `BrowserFileHandler` follow the same recipe in the same file (jibri:lib/logging.properties:9-13, 21-25).

## Behavior notes

1. The class adds no code; all behavior is the inherited `FileHandler` rotation: `%g` generation suffix, `count = 10` files, `limit = 10000000` bytes per file (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/PjsuaFileHandler.kt:21; jibri:lib/logging.properties:16-19).
2. The handler is created by the `java.util.logging` config reader, not by application code, so its lifecycle belongs to the logging subsystem (jibri:lib/logging.properties:15).
3. Note: `PjsuaClient` does not attach a per-process output logger to its `JibriSubprocess` (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:59), so which records reach this file depends on logger-name plumbing outside this repo path. Unverified which logger feeds it in practice.

## Rust design

Replace. Reason: Rust has no `java.util.logging`, so named handler subclasses have no meaning. The behavior to preserve is operational, not code: pjsua output goes to a dedicated rotating file at the same path pattern, 10 x 10 MB, in the recorder's logging setup. Implement with `tracing-appender` rolling files (or the `flexi_logger` equivalent) driven by config, and drop the class itself. The three sibling handlers collapse into three config entries of one rolling-file mechanism; per-component file separation is the observable behavior to keep.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Logging config, not a data path.

## Tests and fixtures

No upstream test. Acceptance: the recorder's pjsua log file exists, rotates at the configured size, and holds the child's output lines (see [jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt] for who reads those lines).

## Open questions

1. Fact 3: confirm which logger name pjsua lines carry, because `PjsuaClient` passes no `processOutputLogger`. Resolve when porting `PjsuaClient` ([jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]). blocked: deferred by design — resolve porting `pjsuaclient` ([jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/pjsuaclient

## 