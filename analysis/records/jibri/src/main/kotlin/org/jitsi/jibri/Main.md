---
id: jibri:src/main/kotlin/org/jitsi/jibri/Main.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/Main.kt
lang: kt
loc: 245
kind: source
priority: 1
target: recorder
subsystem: recorder.bootstrap
status: done
decision: port
risk: medium
requirements: [R-fc-006, R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, axum, clap, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jibri/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/internal/InternalHttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/extensions/SchedulerExecutorServiceExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt]]"
---
## Purpose

`Main` is jibri's composition root. It builds `JibriStatusManager`, `JibriManager`, `WebhookClient`, `XmppApi`, and the two HTTP servers, wires the status flow between them, and owns shutdown exit codes (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:51-164).

## In the system

No other file constructs the top-level objects. `Main` is the only caller of `JibriStatusManager` wiring and of the shutdown handlers passed to `InternalHttpApi` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:57-136).

## Behavior notes

1. Status wiring: `JibriManager` statuses go into `JibriStatusManager` (busy -> `busyStatus`, health -> `updateHealth`) (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:59-73). `JibriStatusManager` statuses go to the webhook client and to metrics (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:80-85).
2. A recurring task refreshes the webhook status every minute, so dropped webhooks self-heal (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:87-92).
3. Exit codes are part of the deployment contract: config-change exit uses 0 (restart wanted); graceful shutdown and forced shutdown use 255 (no restart) (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:107-128). The docker tooling relies on this (docker-jitsi-meet:jibri/rootfs/opt/jitsi/shutdown.sh notifies the autoscaler sidecar hook at :5, then delegates to /opt/jitsi/jibri/shutdown.sh at :9; whether that inner script curls the internal API is unverified — the script is not in reference/).
4. Config-change and graceful shutdown defer exit via `jibriManager.executeWhenIdle`; forced shutdown stops the service immediately and exits (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:107-128).
5. Startup order: internal HTTP server first (so the orchestrator can always reach shutdown), then XMPP environments, then the external HTTP API (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:132-163).
6. `jibriId` comes from legacy config key `JibriConfig::jibriId` or `jibri.id` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:166-173).
7. CLI flags `-c/--config`, `--internal-http-port`, `--http-api-port` map into a `MapConfigSource` that participates in normal config resolution (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:175-209).
8. The XMPP environment list comes from `jibri.api.xmpp.environments` or the legacy `xmppEnvironments` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:138-146).

## Rust design

A `recorder` binary crate: `#[tokio::main]`, `clap` for the three flags, `config` crate for TOML/HOCON with the same key names (`jibri.id`, `jibri.api.http.external-api-port`, `jibri.api.http.internal-api-port`, `jibri.api.xmpp.environments`) to keep deployment compatibility. Status wiring becomes `tokio::sync::watch` fan-out: manager -> status manager -> webhook task + metrics. The three shutdown handlers become commands to the manager task; `executeWhenIdle` defers as upstream does; `std::process::exit(code)` reproduces facts 3-4 (exit 0 restart, 255 no restart). Servers start in upstream's order (fact 5): internal axum listener, XMPP tasks, external axum listener. No upstream unit test targets `main`; acceptance is the shutdown-matrix integration test below, so `decision: port` carries this written reason in place of `tests_to_port` (docs/11 section 3.1 rule 2).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drive the minute webhook refresh from a `tokio::time::interval` in the webhook task instead of a pool task | One fewer timer thread; same behavior | low | Checklist item 3: periodic work belongs on the runtime, not a scheduler thread pool |

No other item applies: startup and shutdown are one-shot control-plane work (docs/10#5 checklist items 1-6 have no per-packet or per-message dimension here).

## Tests and fixtures

Fixture `jibri/`: the config-file pair (legacy config.json and new TOML) used to boot the recorder in integration tests, plus the internal-API shutdown script inputs. An integration test boots the recorder binary, posts `gracefulShutdown` and `shutdown`, and asserts exit codes 0/255 (fact 3). This is the risk:medium gate.

## Open questions

1. The autoscaler sidecar hook (`/hook/v1/shutdown`) is docker-layer, not this file; confirm the sidecar's expectations when porting deployment (docker-jitsi-meet:jibri/rootfs/opt/jitsi/shutdown.sh:1-8). Resolve during the deployment milestone. blocked: deferred by design — resolve the deployment milestone

## 