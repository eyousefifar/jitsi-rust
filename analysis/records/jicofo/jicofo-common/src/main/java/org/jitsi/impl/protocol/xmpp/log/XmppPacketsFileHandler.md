---
id: jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java
repo: jicofo
path: jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java
lang: java
loc: 56
kind: source
priority: 1
target: focus
subsystem: control.logging
status: done
decision: adapt
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: [tracing, tracing-appender]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt]]"
---
## Purpose

A `java.util.logging` `FileHandler` that writes XMPP stanza dumps to a dedicated file (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java:24-27). Its formatter prints `timestamp: message`.

## In the system

Operators enable it by adding it to the `handlers` property in `lib/logging.properties` (jicofo:lib/logging.properties:5, 17). The properties also set the PacketDebugger logger's level to `ALL` (the handler's own level is unset), its file pattern `/var/log/jitsi/jicofo-xmpp.log`, `append=true`, `limit=200000000`, and `count=3` (jicofo:lib/logging.properties:18-22). It consumes the output of [[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java]] through the [[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java]] filter.

## Behavior notes

1. The constructor installs the include-only filter, a custom formatter, and `Level.ALL` (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java:32-38).
2. The formatter stamps each record with `SimpleDateFormat("yyyy-MM-dd HH:mm:ss.SSS")` and appends the raw message with `String.format("%s: %s%n")` (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java:43-55). The record message already contains the `RCV PKT`/`SENT PKT` prefix and redacted XML.
3. Rotation and size limits come from the `FileHandler` properties `pattern`, `append`, `limit`, and `count`, not from this class (jicofo:lib/logging.properties:19-22).

## Rust design

No direct port. The Rust focus crate writes the stanza dump stream with a dedicated `tracing` file layer (`tracing-appender` rolling file) that enables only the `xmpp_dump` target. The behavior contract to keep: one file per stanza stream, the `yyyy-MM-dd HH:mm:ss.SSS: ` line prefix, append mode, size-based rotation at 200 MB with 3 files. Timestamp formatting ports exactly, because operators diff these logs.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Write dump lines through a non-blocking writer (`tracing_appender::non_blocking`) on a dedicated thread | Stanza dump I/O never blocks the XMPP read/write tasks | low | Checklist item 3: upstream formats and writes on the logging caller thread; with dumps enabled, every stanza pays one file write inline (docs/10-performance-playbook.md#5 item 3) |

No other items apply. This is logging plumbing, not a data path.

## Tests and fixtures

No upstream tests exist, so nothing to port. Acceptance: a Rust test formats one dump event and asserts the exact `2026-10-21 12:00:00.000: SENT PKT (shard): ...` line shape, and a rotation test asserts size-based file rollover.

## Open questions

none.
