---
id: jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt
lang: kt
loc: 41
kind: source
priority: 1
target: recorder
subsystem: recorder.health
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [serde, serde_json, axum]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri-http/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
---
## Purpose

The JSON body jibri answers on `GET /jibri/api/v1.0/health`: its overall `JibriStatus` plus, when busy, the environment it is working in (jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt:31-41). This is a wire-visible API surface; monitoring (jitsi-meet load balancers, jibri checkers) parses it.

## In the system

Only `HttpApi` constructs it, per health request: `JibriHealth(jibriStatusManager.overallStatus, jibriManager.currentEnvironmentContext)` (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:92-99). `currentEnvironmentContext` is set when a service starts and cleared on stop (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:101, 289, 329). XmppApi builds the context string as `"<environment name>-<muc client id>"` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:527-528).

## Behavior notes

1. Serialization shape: `@JsonAutoDetect(fieldVisibility = ANY)` serializes the private fields by name, so the JSON keys are `status` and `environmentContext` (JibriHealth.kt:24-41). `EnvironmentContext` serializes its private `name` field the same way (JibriHealth.kt:24-27).
2. `status` is a `JibriStatus`: `busyStatus` (`BUSY`, `IDLE`, or `EXPIRED`) and `health` (`OverallHealth` = `healthStatus` plus a `details` map) (jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt:38-49; enum at jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt:21-31).
3. `@JsonInclude(NON_NULL)` on `JibriHealth` (JibriHealth.kt:29): when idle, `environmentContext` is absent from the JSON, not null. Field names are camelCase.
4. The class itself holds no logic; it is a data carrier. Health computation lives in `JibriStatusManager` (fold of per-component health, JibriStatusManager.kt:78-83).

## Rust design

- `#[derive(Serialize)]` structs mirroring the exact JSON keys of facts 1-3: `{"status": {"busyStatus": "...", "health": {...}}, "environmentContext": {"name": "..."}}`, with `skip_serializing_if = "Option::is_none"` for the context. Verify nested key spelling of `OverallHealth`/`ComponentHealthDetails` in the JibriStatusManager record when it is written; this record pins the top level.
- Served from the recorder's HTTP API as `GET /jibri/api/v1.0/health`, built on demand from the status manager's watch channel state — no caching needed, one JSON per poll.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One small JSON per health poll; polling is low-rate. Checklist: no per-message hot path, no locks beyond a status snapshot.

## Tests and fixtures

Reason tests_to_port is empty: no upstream unit test targets this file. Fixtures (`jibri-http/`): the health JSON for three states — idle (no `environmentContext`), busy (with context), expired. These pin the wire shape for parity checks against a stock jibri deployment.

## Open questions

1. Exact serialized field names inside `OverallHealth` and `ComponentHealthDetails` are unverified here. Resolve in the `JibriStatusManager` record and update fact 2. blocked: not answerable from the corpus; needs port-time verification

## 