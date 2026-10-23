---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/UlimitCheck.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/util/UlimitCheck.java
lang: java
loc: 113
kind: source
priority: 2
target: bridge
subsystem: control.bootstrap
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
---
## Purpose

Prints the process open-files and thread ulimits at startup, and warns when they are too
low to serve a large bridge. Diagnostic only; it changes no behavior.

## In the system

`Main` calls `UlimitCheck.printUlimits()` once at startup, after config load and before
ICE init (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:84).
Nothing else references the class.

## Behavior notes

1. `printUlimits` runs `bash -c "ulimit -n| -Hn| -u| -Hu"` as four subprocesses and reads
   their combined output (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/UlimitCheck.java:42-62,81-87).
2. An unparseable value maps to `Integer.MAX_VALUE`, so garbage never triggers the warning
   (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/UlimitCheck.java:64-74).
3. It warns when the soft file limit is <= 4096 or the soft thread limit is <= 2048; the
   comment says these thresholds come from a loaded 8-core production host, not a spec
   (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/UlimitCheck.java:96-105).

## Rust design

`decision: adapt`. The port reads `getrlimit(RLIMIT_NOFILE)` via `nix::sys::resource`
instead of spawning `bash`; `ulimit -u` has no portable equivalent, so it reports
`RLIMIT_NPROC` or skips the line. Keep the thresholds and log text.

## Performance opportunities

none applies — runs once per process start, no data path.

## Tests and fixtures

No upstream test; `tests_to_port` empty. Decision `adapt` reason: nothing left to unit
test; the startup smoke test checks the log line (see the Main record).

## Open questions

- Whether deployment docs should set systemd `LimitNOFILE` explicitly. Resolve when
  writing the deployment guide; this code only warns.
