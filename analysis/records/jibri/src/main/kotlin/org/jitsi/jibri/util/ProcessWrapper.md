---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt
lang: kt
loc: 147
kind: source
priority: 1
target: recorder
subsystem: recorder.subprocess
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tokio, nix]
perf_items: 2
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/ProcessWrapperTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessFactory.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/OutputParser.kt]]"
---
## Purpose

Wraps a child process with the behaviors jibri needs: merged output streams, an independent-reader tee over stdout, a last-line tail, and a graceful stop that sends SIGINT. It is the supervision primitive under ffmpeg and the SIP gateway.

## In the system

Constructed only through `ProcessFactory` (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessFactory.kt:22-26). `JibriSubprocess` owns the lifecycle (jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:42-49, 90-109). Output branches are consumed by the subprocess logger task (JibriSubprocess.kt:58), `LoggingUtils.OutputLogger` (jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt:35-48), and the pjsua status extension (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/OutputParser.kt:26). `ProcessStatePublisher` holds one for liveness checks (ProcessStatePublisher.kt:36).

## Behavior notes

1. It wraps, not subclasses, `Process`, because the JVM implementation is platform-dependent (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt:27-35).
2. The default starter uses `ProcessBuilder` with `redirectErrorStream(true)` — stderr is merged into stdout — and copies the given environment into the child's (ProcessWrapper.kt:40-46).
3. The default stopper runs an external `kill -s SIGINT <pid>` (ProcessWrapper.kt:47-51; the SIGINT literal is line 49). This is the verified source of the signal-2 contract: ffmpeg's `Exiting ... signal 2` line classifies as FINISHED (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt:96-102; OutputParser.md fact 4). It is SIGINT, not `Process.destroy()`'s SIGTERM.
4. `start()` starts the process, builds the `Tee` over the merged stdout, and builds a `Tail` over one tee branch (ProcessWrapper.kt:89-93).
5. `stop()` sends the stop signal only. It deliberately does not stop the tee or tail so they drain to EOF and close cleanly (ProcessWrapper.kt:99-105, comment 100-103).
6. `stopAndWaitFor(timeout)` combines stop and a bounded wait, returning false on any throwable (ProcessWrapper.kt:113-119). `destroyForcibly` delegates to `Process.destroyForcibly` (SIGKILL on Linux) and `destroyForciblyAndWaitFor` bounds the wait the same way (ProcessWrapper.kt:121-135). The escalation order SIGINT, 10 s, SIGKILL is chosen by `JibriSubprocess.stop` (JibriSubprocess.kt:94-101).
7. `getOutput()` returns a new, independent tee branch per call; each reader sees every line without affecting others (ProcessWrapper.kt:137-144; Tee at jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt). `getMostRecentLine()` reads the tail's volatile last line (ProcessWrapper.kt:146; Tail.kt:34).
8. `isAlive` and `exitValue` delegate to the process; `exitValue` throws `IllegalThreadStateException` while the process still runs, which `JibriSubprocess.stop` catches and logs (ProcessWrapper.kt:75-84; JibriSubprocess.kt:104-108).
9. The wrapper is not synchronized; each instance is confined to its owning `JibriSubprocess` (no shared access in the tree; unverified beyond a grep of callers).

## Rust design

One `Subprocess` type in the recorder's subprocess module, over `tokio::process::Child`:

- Spawn with stdout and stderr piped; pump both pipes through two reader tasks into one `mpsc` line channel. This reproduces `redirectErrorStream(true)`; line interleaving between the two pipes is nondeterministic in both implementations, so the change is safe.
- Graceful stop: `nix::sys::signal::kill(pid, SIGINT)` — a direct syscall, replacing the fork/exec of `kill` (fact 3). Force stop: SIGKILL after the grace timeout, per fact 6.
- Line distribution: one pump task owns the pipes and publishes each line on a `tokio::sync::broadcast` channel; each `getOutput`-equivalent consumer subscribes (fact 7). The tail role is a `last_line` field in the pump task, read out through a `watch` channel. This collapses Tee.kt and Tail.kt into the pump; those records absorb this design.
- `stop()` sends SIGINT and returns; the pump drains to EOF (fact 5). `wait()` yields the exit code, replacing `exitValue`'s throwing accessor with `Result` (fact 8).
- The wrapper stays a plain struct owned by one task; no locking (fact 9).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): not a per-packet path. Allocations: one String per output line, irreducible. Copies: upstream's Tee copies each line per branch reader; the broadcast port copies per subscriber too, but readers drop-if-slow can be capped. Locks: none in the port. Syscalls: one read per line, plus one full process spawn per stop upstream — removable. At 10x scale: many concurrent subprocesses each hold a pump task; task count is bounded by recording count. Section 2/3/4 techniques do not apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Send SIGINT by syscall instead of spawning a `kill` child process (ProcessWrapper.kt:47-51) | Removes one fork/exec plus process reaping per stop; stops are on the recording teardown path | low | Checklist item 4: the external `kill` buys nothing on Linux; `kill(2)` reaches the same target with the same signal (fact 3 verified) |
| Single pump task with broadcast subscribers instead of Tee's thread-and-copy per branch | One reader thread per subprocess instead of one per branch; no blocking reads parked per branch | low | Checklist items 1 and 3: upstream parks one pooled thread per tee branch (Tee.kt) and one per tail (Tail.kt:53-59); one task serves all readers |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/ProcessWrapperTest.kt` wholesale (205 lines; worklist item `jibri:src/test/kotlin/org/jitsi/jibri/util/ProcessWrapperTest.kt`). It pins start/stop lifecycle, SIGINT-based graceful stop, escalation to destroyForcibly, and output tee behavior. No wire fixture needed: a real `/bin/sleep`-style child in the Rust test replaces the JVM mock process. Fixture-free acceptance is acceptable for risk: medium because the process-control semantics are covered by the ported test, not by wire data.

## Open questions

1. Upstream's default stopper shells out to `kill`, so a missing `kill` binary would fail the stop; the syscall port removes that failure mode. Confirm no test depends on the external-binary behavior when porting `ProcessWrapperTest.kt`. Currently unverified. resolved: see analysis/records/jibri/src/test/kotlin/org/jitsi/jibri/util/ProcessWrapperTest.md (corpus complete)
2. Whether any consumer opens more than two tee branches concurrently (pump, output logger, pjsua parser) is unverified; grep found at most two per subprocess. Re-check when porting the SIP gateway. blocked: not answerable from the corpus; needs port-time verification

## 