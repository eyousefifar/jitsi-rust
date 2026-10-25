---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/transport/ice/IceTransportRestartTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/transport/ice/IceTransportRestartTest.kt
lang: kt
loc: 406
kind: test
priority: 2
target: bridge
subsystem: media.ice
status: done
decision: port
risk: high
requirements: []
touchpoints: [ICE, "ice-restart", "dtls"]
rust_crates: [tokio, mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/transport/ice/IceTransportRestartTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt]]"
---
## Purpose

Full ICE-restart lifecycle suite for the transport: agent replacement, credential description, dual-agent sending, timeouts, failure paths, and config gates.

## In the system

Uses a fake `AgentFactory` recording created agents (`agents.created`), a mock lower transport, and a fake scheduled executor. This is the acceptance suite for the Rust `crates/bridge` ICE restart port.

## Behavior notes

1. Before ICE is established, a restart request does not create a second agent (context at lines 61-82).
2. After establishment, `requestIceRestart()` returns `STARTED`, creates a new Agent, and `describe()` reports the new ufrag/password with `iceGeneration == 1` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/transport/ice/IceTransportRestartTest.kt:84-101).
3. The old Agent keeps sending until the new one connects; connectivity checks do not start before peer credentials arrive; a repeated request re-describes the pending agent without creating a third (lines 103-129, 176-200).
4. Failure and config paths: new-agent failure, stop(), disabled restarts (`With ICE restarts disabled`) and a non-positive restart timeout are all rejected/di-graceful (lines 202-330).
2. Structure (citation-gate pass, grep-verified): the file declares `IceTransportRestartTest` (IceTransportRestartTest.kt:42), `createTransport` (IceTransportRestartTest.kt:51).

## Rust design

Port as `crates/bridge/tests/ice_transport_restart_test.rs` with a `MockAgentFactory` trait. Map the fake executor to tokio paused time; assert generation numbers and which component got sends.

## Performance opportunities

none applies — lifecycle correctness test.

## Tests and fixtures

Port fully; agent credential pairs and IceRestartResult values are the vectors.

## Open questions

none
