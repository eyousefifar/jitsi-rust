---
id: jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt
lang: kt
loc: 219
kind: source
priority: 1
target: recorder
subsystem: sip.gateway
status: done
decision: port
risk: medium
requirements: [R-fc-009]
touchpoints: [SIP]
rust_crates: [tokio, tracing, tokio-util]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/SipClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/Error.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
---
## Purpose

Runs the `pjsua` SIP client as an external process and supervises it: builds the pjsua command line from the request params, maps process exits to component states, and shuttles DTMF commands from pjsua to the service over a named FIFO (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:53-66). It is the only `SipClient` implementation (SipClient.kt:74-84).

## In the system

`SipGatewayJibriService` constructs it with an `onDtmfCommand` callback that routes `*6`/`*7` into selenium (SipGatewayJibriService.kt:98-113), registers it as subcomponent "Pjsua" (PjsuaClient.kt:69), starts it in `start()` (auto-answer first, otherwise after selenium runs), and stops it first in `stop()` (SipGatewayJibriService.kt:147-158, 178). The process plumbing is `JibriSubprocess`, the same wrapper ffmpeg uses (JibriSubprocess.kt:45-109). The pjsua.sh script and `DISPLAY=:1` are deployment contracts outside this tree (PjsuaClient.kt:50-51).

## Behavior notes

1. Process state mapping in `init`: exit 0 means the remote side hung up and publishes `Finished`; exit 2 publishes `Error(RemoteSipClientBusy)`; any other exit publishes `Error(PjsuaExitedPrematurely(code))` (jibri:.../PjsuaClient.kt:72-87; errors at pjsua/util/Error.kt:22-26). Any non-exited state publishes `Running` (lines 89-91).
2. Config: optional `jibri.sip.outbound-prefix`, required `jibri.sip.dtmf-fifo-path` (lines 60-65).
3. `start()` creates and reads the DTMF FIFO only when a callback was given (lines 96-99).
4. Command assembly (lines 101-153): the script path, then, when both `userName` and `password` are set, `--id=<displayName> <scheme:userName>`, `--registrar=<scheme:domain>`, `--realm=*`, `--username=<local part>`, `--password=<raw>`. Then optional `--contact` and `--proxy`.
5. Auto-answer mode appends `--auto-answer-timer=<n>` and `--auto-answer=200` and no target (lines 133-135). Normal mode appends a default proxy `<scheme>:<domain>;transport=tcp;hide` when no explicit proxy but a user exists (lines 139-147), then the target `<scheme>:[prefix]<sipAddress>` (lines 149-153).
6. `pjsua.launch(command, DISPLAY=:1)` (line 156). `JibriSubprocess.launch` masks `--password=...` in its log line (JibriSubprocess.kt:47), so the raw password appears only in the child's argv, not in logs.
7. `createDtmfFifo` deletes any old FIFO and runs `mkfifo`; failures are logged and swallowed (lines 159-168), so start continues even without a FIFO.
8. The FIFO reader opens the file read-only, which blocks until pjsua's script opens the write end, then streams lines; lines starting with `DTMF_COMMAND:` invoke the callback with the remainder; EOF or error just logs (lines 170-190).
9. `stop()` stops the process then the reader (lines 192-195). The reader shutdown opens the FIFO's write end to unblock the open/read, waits 2 s on both tasks, then deletes the FIFO; every failure is swallowed (lines 197-218).
10. Graceful-stop escalation lives in `JibriSubprocess.stop`: 10 s polite stop, then forceful destroy with another 10 s wait, then the log pump join (JibriSubprocess.kt:90-109).
11. There is no restart logic: a pjsua crash is a component error, and the service state machine turns that into a session failure via the service record.

## Rust design

`struct PjsuaClient` in `crates/sip/src/pjsua.rs`, an external-process supervisor like the ffmpeg capturer, per the recorder/sip crate split in docs/07-rust-port-architecture.md#2. `start()` builds the argv vector exactly as facts 4-5 state (a snapshot test pins the vector per params permutation) and spawns `tokio::process::Command` with `DISPLAY=:1` in the env.

- State: a `tokio::select!` supervision task awaits `child.wait()`; on exit, codes 0/2/other map to `Finished` / `Error(RemoteSipClientBusy)` / `Error(PjsuaExitedPrematurely)` on the component state channel (fact 1). `ProcessFailedToStart` maps from spawn failure (JibriSubprocess.kt:71-75).
- DTMF: replace the named FIFO with an `async` reader on the same FIFO path (`tokio::fs::File::open` blocks in open_until_writer semantics via `OpenOptions` on a FIFO) or, simpler and behavior-compatible, keep `mkfifo` via `std::process::Command` and read through `tokio::io::BufReader::lines`, forwarding `DTMF_COMMAND:` payloads over an `mpsc` channel to the service task (facts 7-8). Delete-on-stop with a writer-side open to unblock, timeouts included (fact 9).
- Stop: SIGTERM, 10 s wait, SIGKILL (fact 10), then join the log pump.
- Password hygiene: build argv inside the struct and never log it; the log mask of fact 6 becomes "log argv with `--password` redacted".

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pipe pjsua stdout through one reader task into the tracing line writer instead of a thread per pump (upstream parks an ioPool thread per process, JibriSubprocess.kt:56-67) | No parked thread per session; same latency | low | Checklist item 3: blocking waits leave the hot path; sessions are long-lived so the saving is one thread per active gateway session |

## Tests and fixtures

No upstream unit test targets this class; `tests_to_port` is empty for that reason — `SipGatewayJibriServiceTest` exercises it through `PjsuaClientMockHelper` (SipGatewayJibriServiceTest.kt:186-204). The Rust tests need the `sip/` fixture set: a fake `pjsua.sh` that can exit 0, exit 2, or exit 5, write a `DTMF_COMMAND:*6` line to the FIFO, and dump its argv for the command-shape snapshot. Fixtures are the review gate for risk: medium.

## Open questions

1. The exact contract of the deployed `/opt/jitsi/jibri/pjsua.sh` (arg order, FIFO line format, when it opens the FIFO write end) lives outside the tree (line 50). Resolve by capturing the container image's script before M7; until then the line format `DTMF_COMMAND:<cmd>` is the only in-tree evidence (line 178). blocked: capturing the container image's script before m7; until then the line format `dtmf_command:<cmd>` is the only in-tree evidence (line 178) — not answerable statically in this pass
2. Exit code 2 is assumed to mean the remote SIP side is busy (fact 1). The constant's origin is pjsua itself; confirm against pjsua documentation when writing the sip crate's error map. blocked: not answerable from the corpus; needs port-time verification

## 