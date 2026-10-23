---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java
lang: java
loc: 77
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["safe parse wrapper"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt]]"
---
## Purpose

Exception firewall for IQ parsing: any unexpected exception from `doParse` becomes `SmackParsingException` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java:31-49). IO/XmlPullParser/SmackParsing exceptions pass through unchanged.

## In the system

Superclass of `EmptyElementIqProvider` and `ConferenceIqProvider` (both registered in jicofo). Combined with `Smack.kt`'s `ExceptionLoggingCallback` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:54-56), a malformed IQ logs and drops instead of killing the connection.

## Behavior notes

1. Rethrow rule: `XmlPullParserException`, `IOException`, `SmackParsingException` propagate as-is; every other `Exception` wraps into `OtherSmackParsingException` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java:37-48).
2. Two `doParse` overloads let subclasses pick whether they need `IqData`/`XmlEnvironment`; the default throws "Not implemented" (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java:51-68).

## Rust design

No direct port: Rust has no unchecked exceptions. The contract is the error taxonomy: `ParseError` enum with `Io`, `Xml`, `Semantic` variants; `Semantic` covers what Java wraps here. Document this in the protocol crate's parse module doc; every provider record's Rust design assumes it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: try/catch dispatch is zero-cost on the happy path in both languages; not a data path. |

## Tests and fixtures

No upstream test. Acceptance: the ported provider tests must show malformed IQs returning errors, not panics (e.g. the `conference-iq` malformed-room fixtures).

## Open questions

none.
