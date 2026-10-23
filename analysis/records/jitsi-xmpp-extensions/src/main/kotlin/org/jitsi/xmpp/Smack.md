---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/Smack.kt
lang: kt
loc: 65
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["smack bootstrap"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---
## Purpose

Shared Smack bootstrap: JVM XML parser limits, stringprep override, parse-exception policy, SOCKS5 off, mute-IQ provider registration (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:34-65). Called by jvb's `Main` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt) and jicofo's Smack bootstrap.

## In the system

The `registerMuteIqProviders` piece is already covered by the MuteIq record; this record owns the global initialization semantics.

## Behavior notes

1. Parser limits: entity expansion 0/unlimited, maxOccur 0, elementAttributeLimit 524288, maxXMLNameLimit 524288, entityReplacement 0 (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:37-44). Note `entityExpansionLimit=0` means unlimited in the JAXP convention — an XXE-hardening inversion, mitigated by Smack's own parser.
2. `JitsiXmppStringprep` is installed as the global JxmppContext stringprep, after forcing jxmpp to load first (work-around for jxmpp PR #44) (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:46-52).
3. Parsing exceptions log and drop the stanza instead of breaking the connection (`ExceptionLoggingCallback`); SOCKS5 proxy disabled (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:54-57).

## Rust design

The Rust XMPP stack needs an equivalent "connection policy" module in `crates/xmpp`: parse errors log and drop, never kill the connection (fact 3); the XML crate's limits set generous attribute-count/name caps mirroring fact 1's intent (large stanzas are legal in jitsi). Fact 2 maps to our JID crate's domainprep rules — see the JitsiXmppStringprep record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one-time init. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
