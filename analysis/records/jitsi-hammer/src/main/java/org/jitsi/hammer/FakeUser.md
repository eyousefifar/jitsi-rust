---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/FakeUser.java
lang: java
loc: 1114
kind: source
priority: 2
target: shared
subsystem: hammer.core
status: done
decision: reference
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java]]"
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewJingleIQ.java]]"
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQ.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/stats/FakeUserStats.java]]"
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/NewJingleUtils.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/utils/HammerUtils.java]]"

---
## Purpose

One simulated conference participant: XMPP login (BOSH), MUC join, conference IQ, jingle session-accept, ICE/DTLS setup, and RTP send/receive.

## In the system

The unit of load. `Hammer` creates N of these; each answers the bridge's session-initiate with a real media stack (ice4j + libjitsi) and pumps audio/video.

## Behavior notes

1. Registers the `conference` IQ provider and joins the MUC with a Nick presence (jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java:266-273, 508-527).
2. Sends a `conference` IQ to the focus with room/property parameters after joining (jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java:443-455).
3. On session-initiate it builds a session-accept via the jingleutils mapping, wires ICE candidates into an ice4j Agent, and sets DTLS on the transport (jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java:843-945).
4. Media streams are created per media type and started to pump RTP; ICE setup timeout is 30 s (jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java:70, 911-945).
5. Stats per stream feed `FakeUserStats` (jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java:120-128 area).

## Rust design

The Rust analogue is our own load-test bot (docs/10 M3 gate uses these semantics), not a port: a tokio task per fake user speaking XMPP via `crates/xmpp` and media via `crates/bridge`-adjacent stacks. Keep the behavioral contract: join -> conference IQ -> session-accept -> ICE/DTLS -> RTP.

## Performance opportunities

A load generator must scale to hundreds of users per process: per-user allocations (media buffers, ICE agent) dominate. Note for the future harness design, not for shipped code.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
