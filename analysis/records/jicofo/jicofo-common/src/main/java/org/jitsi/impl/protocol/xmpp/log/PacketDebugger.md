---
id: jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java
repo: jicofo
path: jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java
lang: java
loc: 104
kind: source
priority: 1
target: focus
subsystem: control.logging
status: done
decision: adapt
risk: low
requirements: [R-fc-001]
touchpoints: ["XMPP stream (RFC 6120)"]
rust_crates: [tracing]
perf_items: 1
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt"]
fixtures_needed: ["xmpp-debug/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt]]"
---
## Purpose

A Smack `SmackDebugger` that dumps every incoming and outgoing XMPP stream element at debug level (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java:27-30). The dump lines use the prefixes `RCV PKT` and `SENT PKT` and carry the connection name.

## In the system

`XmppProvider.createXmppConnection` installs it through `setDebuggerFactory` only when `PacketDebugger.isEnabled()` is true, and passes the config connection name as the `id` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:344-346). The two logging filters ([[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/ExcludeXmppPackets.java]] and [[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/IncludeXmppPackets.java]]) split its output between the console and the packet file ([[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java]]).

## Behavior notes

1. `isEnabled()` returns true when the `PacketDebugger` logger has debug level enabled. The comment says Smack must not get a debugger when nothing would log (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java:39-45).
2. The constructor sets the static `AbstractDebugger.printInterpreted = true`, so Smack prints interpreted forms of packets (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java:57-65). FindBugs flags the instance-to-static write.
3. `onIncomingStreamElement` logs `"RCV PKT (id): <xml>"`; `onOutgoingStreamElement` logs `"SENT PKT (id): <xml>"` (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java:67-77).
4. The XML passes through `RedactColibri.redactToken` before logging. This masks sensitive tokens, such as colibri WebSocket URL tokens (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java:79-82). The redaction helper lives in `jitsi-xmpp-extensions` (`org.jitsi.xmpp.util.RedactColibri`).
5. The inherited `AbstractDebugger` also calls `log(logMessage)` with Smack's own raw `RECV`/`SENT` lines. This class drops those lines at debug level to avoid duplicate output (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java:87-94).
6. The two-argument `log` variant logs Smack connection errors at warn level with prefix `Smack: ` (jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java:99-103).
7. `lib/logging.properties` sets `org.jitsi.impl.protocol.xmpp.log.PacketDebugger.level=ALL`, so one properties change turns packet dumps on (jicofo:lib/logging.properties:18).

## Rust design

No direct port. The Rust XMPP client (docs/07-rust-port-architecture.md#3, `crates/xmpp` transport) emits one `tracing` event per raw stanza on a dedicated target, with fields `dir` (in or out), `conn` (the connection name), and `xml`. The behavior contract to keep: the `RCV PKT`/`SENT PKT` line shape, the connection id in each line, the redaction pass before logging, and the enable gate that keeps stanza serialization off when packet debug is off (fact 1). Redaction ports as a shared helper in `crates/protocol`, because the bridge and recorder need the same masking.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize stanza XML lazily through a `tracing` value only when the dump layer is enabled | Zero serialization cost when packet debug is off; one serialization when on | low | Checklist item 1: upstream serializes every element to XML for logging regardless of level; the Rust gate makes the common case free (docs/10-performance-playbook.md#5 items 1-2) |

No other items apply. The dump runs per stanza on the control plane, not per media packet.

## Tests and fixtures

No upstream unit tests exist, so nothing to port. Fixture `xmpp-debug/`: one sample IQ stanza, its `RCV PKT`/`SENT PKT` dump lines, and a redacted variant for a colibri WebSocket token. The fixture gates the redaction behavior (risk: low, so this is a comfort check, not a required gate).

## Open questions

1. Which fields `RedactColibri.redactToken` masks exactly. Resolve by reading `jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/util/RedactColibri.kt` when porting the redaction helper. Currently unverified. resolved: RedactColibri.redactToken is an XSLT transform masking token attributes in focus-namespace stanzas (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/util/RedactColibri.kt:65-90)
