---
id: jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java
repo: jicofo
path: jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java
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
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java]]"
---

## Purpose

A `java.util.logging` filter. It accepts only log records from the `PacketDebugger` logger (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java:29-32). It restricts the XMPP packet log file to stanza dumps.

## In the system

`XmppPacketsFileHandler` installs it in its constructor (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java:35). It is the exact inverse of [[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java]], which the console handler uses (jicofo:lib/logging.properties:12).

## Behavior notes

1. `isLoggable` returns true exactly when the record's logger name equals `PacketDebugger`'s class name (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java:29-32).
2. Records from other loggers fail the filter. `PacketDebugger`'s own `log()` output uses the same logger (PacketDebugger.java:36), so it passes through to the packet log file; it is excluded only from the console by ExcludeXmppPackets.

## Rust design

No port as a type. In the Rust focus crate, stanza dumps go to a tracing target such as `xmpp_dump`, and the file sink layer enables only that target. The behavior to keep: the packet log file contains stanza dumps in the `RCV PKT`/`SENT PKT` format and nothing else.

## Performance opportunities

none applies. The filter is log-config plumbing, not a data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream tests exist, so nothing to port. Acceptance: a Rust test asserts the xmpp-dump file sink records stanza events and rejects events from other targets.

## Open questions

none.
