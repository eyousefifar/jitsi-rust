---
id: jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java
lang: java
loc: 417
kind: source
priority: 1
target: sip
subsystem: sip.bootstrap
status: done
decision: adapt
risk: medium
requirements: [R-fc-006, R-ar-002]
touchpoints: ["rayo@xmpp:jitsi.org:protocol/rayo", "conference@http://jitsi.org/protocol/jitsi-meet", "visitors@http://jitsi.org/protocol/visitors"]
rust_crates: [tokio, tracing, config]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rayo/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/Health.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceProperties.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/VisitorsPromotionResponseExtension.java]]"
---
## Purpose

`JigasiBundleActivator` is the OSGi bootstrap of jigasi: it registers the XMPP extension providers, constructs `SipGateway` and `TranscriptionGateway` per config, waits for the first SIP protocol provider, starts health checks, and implements graceful shutdown once all sessions drain. In the Rust port this becomes the `sip` crate's startup module, not a class to port.

## In the system

`Main` starts it as the last application bundle before REST/transcript/brewery activators (jigasi:.../Main.java:334-339). `CallControlMucActivator` fetches the two gateways from the OSGi service registry and wires them into `CallControl` (jigasi:.../CallControlMucActivator.java:109-131). `Health` is started here (jigasi:.../JigasiBundleActivator.java:321). `Statistics` and the REST handler read `getAvailableGateways` (jigasi:.../Statistics.java:493; jigasi:.../HandlerImpl.java:177). Config property names defined here (`ENABLE_SIP`, `ENABLE_TRANSCRIPTION`, `ENABLE_SIP_STARTMUTED`, `ENABLE_SIP_VISITORS`, `MUC_JOIN_TIMEOUT`) are read across the codebase, including `AudioModeration.isMutingSupported` (jigasi:.../AudioModeration.java:208-211).

## Behavior notes

1. `DependentActivator(ConfigurationService.class)`: startup blocks until the config service is available (jigasi:.../JigasiBundleActivator.java:50, 192-195).
2. Feature toggles with defaults: SIP on (79-80, 107), transcription off (72-73, 102), start-muted off (86-87, 112), visitors off (92, 189), MUC join timeout 10 s (65-66, 97).
3. `startWithServices` registers XMPP providers first: `StartMutedProvider`, `ConferenceIqProvider`, visitor IQ and promotion-response providers, features/feature extensions (203-223). The `conference` IQ and its properties wire to [jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java].
4. When SIP is enabled and start-muted is on, it additionally registers the `MuteIqProvider` (225-233). It also registers recording-status and conference-properties extension providers used to observe conferences (235-251).
5. Gateway construction wraps `notifyCallEnded` so every session end triggers `maybeDoShutdown` (254-287). Gateways register as OSGi services (265, 286-287).
6. Rayo IQ providers and the `TraceParent` extension register unconditionally (294-301).
7. SIP provider discovery: an OSGi `ServiceListener` plus an initial scan hand the first SIP provider to `SipGateway.setSipProvider` (303-319, 336-357).
8. `Health.start()` after wiring (321). `stop` stops gateways and health (324-334).
9. Graceful shutdown: `enableGracefulShutdownMode` latches the flag, updates XMPP presence status, and calls `maybeDoShutdown`; when no sessions remain across all gateways, gateways stop and `ShutdownService.beginShutdown` runs (374-408).

## Rust design

decision: adapt — OSGi does not exist in the Rust port. This file's logic splits by concern:

- Startup: a `sip::bootstrap` module reads config once (docs/07 section 3.2, `config` crate), builds the XMPP protocol registry (the equivalents of facts 3-4 as `crates/protocol` parser registrations), constructs the enabled gateways, and spawns them.
- Service discovery: the OSGi listener for the SIP provider (fact 7) becomes the `sip` crate's own account manager: SIP accounts load at startup; there is no dynamic "first SIP provider" wait. The observable behavior (gateway rejects calls until the SIP account registers) is preserved by `is_ready`.
- Graceful shutdown: a `shutdown` task latches a flag, and gateway session counters gate `begin_shutdown` exactly like fact 9; the drain check reads active-session counts from the two gateway actors.

Config keys keep the upstream names (`ENABLE_SIP`, ...) so deployment configs stay valid.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Read each config key once at startup into a typed struct | Removes a config-service lookup per call across gateways/sessions | low | Checklist item 1: upstream reads `getConfigurationService()` per query (jigasi:.../JigasiBundleActivator.java:153-190); callers hit these on every session |

Checklist (docs/10#5): 1. allocations: startup only. 2. copies: none. 3. locks: none. 4. syscalls: none. 5. at 10x: N/A, bootstrap code. 6. techniques: none apply; startup path.

## Tests and fixtures

No dedicated upstream test (`CallsHandlingTest` boots the activator through OSGi in its setup, jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:86-96, but the OSGi harness itself does not port). Port-level test: config toggles produce the right gateway set and graceful shutdown fires only when both gateways report zero sessions. Fixture `rayo/` shared with `CallControl` for the provider registrations of fact 3.

## Open questions

1. The presence status string used during graceful shutdown (`Statistics.updatePresenceStatusForXmppProviders`, jigasi:.../JigasiBundleActivator.java:384) and what brewery logic depends on it; resolve in the `Statistics.java` record. resolved: see analysis/records/jigasi/src/main/java/org/jitsi/jigasi/stats/Statistics.md (corpus complete)
2. Whether disabling SIP but enabling transcription changes the Rayo IQ registration behavior in ways `CallControl` relies on; confirm in the `CallControl.java` record. resolved: see analysis/records/jigasi/src/main/java/org/jitsi/jigasi/xmpp/CallControl.md (corpus complete)

## 