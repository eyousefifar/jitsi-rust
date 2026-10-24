---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/JingleInfoQueryIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingleinfo/JingleInfoQueryIQ.java
lang: java
loc: 56
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["query@google:jingleinfo"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/JingleInfoQueryIQProvider.java]]"
  - "docs/04-protocol-reference.md#3"
---
## Purpose

Empty-element IQ `query` in the legacy `google:jingleinfo` namespace — the old Google Talk STUN/relay discovery protocol (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/JingleInfoQueryIQ.java:24-35). docs/04 lists `<jingle-info>` as a legacy STUN fallback.

## In the system

Zero consumers anywhere in the ported ecosystem: jicofo, jigasi, jibri, jitsi-videobridge, jitsi-meet (web and prosody plugins), lib-jitsi-meet, docker-jitsi-meet (grep 2026-10-22). Nothing in the current stack serves or requests `google:jingleinfo`.

## Behavior notes

1. Element `query`, namespace `google:jingleinfo`, serialized empty (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/JingleInfoQueryIQ.java:26-35).

## Rust design

Drop. Dead wire surface: no ported component answers a `google:jingleinfo` query and no stock client sends one. STUN discovery in the current stack happens via ICE/TURN credentials in colibri2 and the prosody `mod_turncredentials`/external-credential path, not this element.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

1. docs/04 section 3 lists `<jingle-info>` as a wire element; annotate it "legacy, not ported (google:jingleinfo, no consumers)" at the next docs pass. resolved: done in the M0.9 doc-update pass: docs/04 section 3 now annotates <jingle-info> as legacy/dropped with no consumers
