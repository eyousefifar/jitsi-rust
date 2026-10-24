---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt
lang: kt
loc: 82
kind: source
priority: 1
target: focus
subsystem: control.config
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: []
rust_crates: [serde, figment]
perf_items: 0
tests_to_port: []
fixtures_needed: ["config/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConnectionEnum.kt]]"
---
## Purpose

Configuration for the jibri feature: the two brewery MUC JIDs (recording and SIP), the pending timeout, retry count, start-request rate limits, which XMPP client connection the brewery uses, and private-address connectivity.

## In the system

A singleton (`JibriConfig.config`) read by `BaseJibri` (rate limits, jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt:66-71), `JibriRecorder`/`JibriSipGateway` (`pendingTimeout`, `numRetries`, JibriRecorder.kt:108-109; JibriSipGateway.kt:81-82), and `JibriSession` (pending timeout and retries, see [jicofo:.../JibriSession.java] record). `JicofoServices` reads `breweryJid`/`sipBreweryJid`/`xmppConnectionName` to construct the detectors.

## Behavior notes

1. `breweryJid` and `sipBreweryJid` are optional (nullable): legacy keys `org.jitsi.jicofo.jibri.BREWERY` and `org.jitsi.jicofo.jibri.SIP_BREWERY`, new keys `jicofo.jibri.brewery-jid` and `jicofo.jibri-sip.brewery-jid` (jicofo:.../JibriConfig.kt:30-46). Absent means the feature is disabled — no detector is created.
2. `pendingTimeout` (legacy seconds, new `Duration`) and `numRetries` (legacy `org.jitsi.jicofo.NUM_JIBRI_RETRIES`) feed the session retry state machine (lines 48-56).
3. Start-request rate limits: `start-request-rate-limits.min-interval`, `.max-requests`, `.interval`, new config only (lines 58-68). Used by the per-instance `RateLimit`s in `BaseJibri` (BaseJibri.kt:66-71).
4. `xmppConnectionName` (`XmppConnectionEnum`) and `privateAddressConnectivity` select the client connection and reachability mode (lines 70-76).

## Rust design

A `JibriConfig` struct in the `focus` crate loaded once at startup from the unified config file (`serde` + `figment`, matching the docs/07 config approach). Keep the two-name compatibility only for the brewery JIDs if the deployment config keeps legacy keys; otherwise accept only the new names and document it. Required-vs-optional mirrors upstream: brewery JIDs optional, everything else required with defaults in code.

## Performance opportunities

none applies: configuration is read once at startup; nothing runs per message.

## Tests and fixtures

No dedicated upstream test. Port decision: covered by the config-load unit test in the `focus` crate (defaults, missing brewery JIDs disable the feature). A `config/` fixture with a full jicofo TOML/YAML block pins the key names.

## Open questions

1. Default values when new-config keys are absent: upstream `config` (required) throws at first access. Confirm whether the port should fail fast or ship defaults; resolve against the deployment docs (docs/07 section on configuration). blocked: product call: fail-fast vs defaults when new-config keys are absent; resolve against docs/07 configuration section at M1
