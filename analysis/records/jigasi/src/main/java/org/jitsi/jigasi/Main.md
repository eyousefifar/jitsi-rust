---
id: jigasi:src/main/java/org/jitsi/jigasi/Main.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/Main.java
lang: java
loc: 368
kind: source
priority: 1
target: sip
subsystem: sip.bootstrap
status: done
decision: adapt
risk: low
requirements: [R-ar-001, R-ar-002]
touchpoints: []
rust_crates: [clap, tracing, tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/cmd/CmdLine.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyHidServiceActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyMasterPasswordInputServiceActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/osgi/EmptyUiServiceActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/osgi/JigasiBundleConfig.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/RESTBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/TranscriptServerBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---
## Purpose

`Main` is the jigasi entry point. It parses command-line arguments, sets JVM and Smack system properties, disables unused Smack packages, boots the OSGi framework with the fixed bundle list, and installs the shutdown service. In the Rust port this becomes the `sip-server` binary's `main`, not a class to port.

## In the system

`Main.main` is the process entry (jigasi:.../Main.java:165-304). `start(protocols)` is also used by tests to boot the framework (jigasi:.../Main.java:306-356; jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java). The bundle list it installs defines the application wiring: core services, SIP and XMPP protocol stacks, then `JigasiBundleActivator`, REST, transcript server, and the brewery `CallControlMucActivator` (jigasi:.../Main.java:334-339).

## Behavior notes

1. CLI: `--max-port` (default 20000), `--min-port` (default 10000) bound both the Raw UDP and ICE-UDP media port ranges via system properties (81-101, 173-197); `--logdir`, `--configdir`, `--configdirname` (default `jigasi-home`), `--configwritable` (104-136, 211-240).
2. Signaling shortcuts: `SKIP_DISCO_INFO_ON_SESSION_INITIATE` and `SKIP_RINGING_ON_SESSION_INITIATE` are set true (199-205); the SIP stack skips re-invite on focus change because Asterisk does not answer re-invites (246-250).
3. Device systems (MacCoreaudio, PulseAudio, PortAudio) are disabled — jigasi is headless (252-256).
4. XML parser limits are relaxed for large conference stanzas (258-263).
5. Seventeen unused Smack packages are disabled before Smack loads, to drop weak hash maps and connection listeners (139-163, 261-266).
6. Smack tuning: reply timeout 15 s (269), async sends on (270-271), stream management off because reconnect is not accounted for (273-275).
7. Bundle order: core OSGi service bundles, then `SipActivator` and `JabberActivator` (the protocol stacks), then the four jigasi bundles (306-356). All bundles start at level 2, framework at 3.
8. `ShutdownService` lambda: stop the framework, sleep 3 s for teardown, then exit (284-302). `JigasiBundleActivator.maybeDoShutdown` calls it (jigasi:.../JigasiBundleActivator.java:401-407).

## Rust design

decision: adapt — the OSGi framework, bundle lifecycle, and system-property indirection do not port. The Rust equivalent is a `sip-server` app crate (docs/07 section 2 `apps/`): clap for the same flags, `tracing` for logging, config loaded once. Media port range flags stay (the `sip` crate's RTP stack needs them). The Smack tunings of facts 5-6 are decisions to re-make in the Rust XMPP client: keep a 15 s IQ reply timeout and no stream-management dependency, since reconnect semantics are conference-stop in jigasi.

The shutdown service (fact 8) maps to a tokio cancellation token plus a drain wait, matching the graceful-shutdown gate in `JigasiBundleActivator`. The fixed 3 s sleep becomes "await all session actors, then exit with timeout".

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | | | Startup path runs once; the checklist's per-item questions do not apply to boot code |

Checklist (docs/10#5): startup only; no per-message, per-packet, or per-connection cost lives here.

## Tests and fixtures

No upstream test targets `Main` directly; `CallsHandlingTest` boots through `Main.start` under OSGi (jigasi:.../Main.java:306). Port-level: an integration smoke test that the binary starts, loads a config with one SIP and one XMPP account, and serves the health endpoint. No fixture required.

## Open questions

1. Whether `--min-port`/`--max-port` semantics must match jigasi's per-call allocation model in the Rust RTP stack; resolve when the `sip` crate media module is designed. blocked: deferred by design — resolve the `sip` crate media module is designed

## 