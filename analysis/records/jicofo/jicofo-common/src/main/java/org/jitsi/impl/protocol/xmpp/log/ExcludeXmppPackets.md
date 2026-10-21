---
id: jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java
repo: jicofo
path: jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java
lang: java
loc: 33
kind: source
priority: 1
target: focus
subsystem: control.logging
status: done
decision: adapt
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java]]"
---

## Purpose

A `java.util.logging` filter. It rejects log records from the `PacketDebugger` logger (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java:29-32). It keeps raw XMPP stanza dumps off the normal console log.

## In the system

`lib/logging.properties` sets it as the console handler filter (`java.util.logging.ConsoleHandler.filter`) (jicofo:lib/logging.properties:12). It is the inverse of [[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java]], which the file handler uses (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java:35). Together the two filters split traffic: stanza dumps go only to the file handler.

## Behavior notes

1. `isLoggable` returns false exactly when the record's logger name equals `PacketDebugger`'s class name (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java:29-32).
2. All other records pass. The filter does not check levels.

## Rust design

No port. `java.util.logging` filters become `tracing` layer composition (docs/07-rust-port-architecture.md#3). The Rust focus crate logs XMPP dumps through a dedicated tracing target, and normal output layers filter that target out. The behavior to keep: stanza dumps never appear on the default log output unless packet debug is on.

## Performance opportunities

none applies. The filter runs once per log record on a debug-configured process, not on any data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream tests exist for this file, so nothing to port. Acceptance: a Rust log test asserts a stanza-dump event with the xmpp target does not render in the default layer output.

## Open questions

none.
