---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt
lang: kt
loc: 113
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: high
requirements: [R-pr-001, R-xs-002]
touchpoints: ["xmpp stringprep (domainprep)"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/JidTest.kt"]
fixtures_needed: ["xmpp/jid-cases.txt"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/JidTest.kt]]"
---
## Purpose

Domain stringprep variant that accepts `_` and `%` in domain labels — required because `https://domain/tenant/room` URLs become `room@tenant.conference.domain` JIDs and tenants historically contain `_` and percent-escapes (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt:26-33). Installed globally by `Smack.initialize` (see that record).

## In the system

Every JID construction in jvb/jicofo/jigasi passes through this profile; the ConferenceIq room parsing depends on it.

## Behavior notes

1. `domainprep` enforces the IDN-with-underscore profile; failures become `XmppStringprepException` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt:34-40).
2. Label rules: IDN toASCII/toUnicode without STD3 rules, then each label must be non-empty, contain only LDH plus `_`/`%` ASCII, and have no leading/trailing hyphen (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt:52-84).
3. Mapping rules: width mapping, label separators (`.` `。` `．` `｡`) to `.`, lowercase, NFC (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt:86-94, 97-100).
4. The non-LDHU ASCII blacklist is an explicit codepoint-range list (0x00-0x24, 0x26-0x2C, 0x2F, 0x3A-0x40, 0x5B-0x5E, 0x60, 0x7B-0x7F are rejected) (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt:105-111).

## Rust design

`crates/protocol::jid::domainprep` implementing facts 2-4 exactly. Risk high: wire-visible JID acceptance differs from RFC 6123 defaults; a stricter port breaks tenant joins. `idna`/`stringprep` crates alone are not enough — port the label verifier verbatim. Fixture table is mandatory before the port merges.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache domainprep results for repeated room domains | Skips IDN work on the join storm path | low | Checklist item 5: docs/10 gate M5 (500 joins/s) re-preps the same conference domain per join. |

## Tests and fixtures

Port `JidTest.kt` (covers localpart/domain cases through this profile). Fixture `xmpp/jid-cases.txt`: underscore tenant, percent-escaped tenant, unicode domain, leading/trailing hyphen, label-separator dots.

## Open questions

none.
