---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/Main.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/Main.java
lang: java
loc: 147
kind: source
priority: 2
target: focus
subsystem: focus.runtime
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt]]"
---
## Purpose

The focus process entry point: config bootstrap, service construction, POSIX signal handling, and the ordered shutdown sequence (jicofo:jicofo/src/main/java/org/jitsi/jicofo/Main.java:38-121).

## In the system

Called once by the JVM. It constructs `JicofoServices` (all wiring happens there) and shuts down `TaskPools` last. No other code calls into this class.

## Behavior notes

1. Startup refuses to run without the `-Dconfig.file` system property and logs a warning instead (Main.java:54-58).
2. After loading config it sets password-redaction properties so config logging hides `pass*` system properties and the `user_password` command-line argument (Main.java:60-65).
3. A shutdown hook counts down a latch; SIGTERM, SIGHUP, and SIGINT are handled the same way, and the exit code becomes 128 plus the signal number (Main.java:68-69, 85-104).
4. `JicofoServices` construction failure logs the error, shuts down the task pools, and returns without exiting nonzero (Main.java:71-81).
5. Normal shutdown order: await latch, `jicofoServices.shutdown()`, `TaskPools.shutdown()`, `System.exit(exitStatus)` (Main.java:107-120).
6. A default uncaught-exception handler logs the thread and exception (Main.java:51-52).

## Rust design

`fn main` in the `focus-server` binary (docs/07, apps/): load config from a `--config` argument or env path, build the service graph, then `tokio::select!` over `tokio::signal::unix` TERM/HUP/INT handlers and run graceful shutdown in reverse construction order. Exit code 128+signal preserved for supervisor compatibility. Startup-failure semantics: log and return; decide the exit code at port time (upstream returns 0, which is arguably a bug — keep it unless ops says otherwise).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Process glue; runs once (docs/10-performance-playbook.md#5). |

## Tests and fixtures

No upstream test exists; the behavior is process orchestration. decision: port with this written reason — acceptance is the shutdown-order integration test added with the `focus-server` binary (services stop before the runtime drops).

## Open questions

1. Upstream exits 0 when `config.file` is missing or startup fails; supervisors expect nonzero. Confirm whether to fix the exit code in the Rust binary. blocked: product call: choose whether the Rust binary exits nonzero on missing config (recommended) — upstream behavior is fact, the deviation is a decision
