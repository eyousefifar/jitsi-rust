---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIqProvider.java
lang: java
loc: 104
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["login-url@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProviderTest.java"]
fixtures_needed: ["xmpp/login-url.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---

## Purpose

Smack parser for the `login-url` IQ. It registers itself under element `login-url` and the `conference` namespace, then parses the four attributes into [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java]] (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIqProvider.java:43-45, 65-95).

## In the system

jicofo constructs it at startup to run the registration side effect (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:86). It extends [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]], which wraps `doParse` and rethrows parser errors, other exceptions as `OtherSmackParsingException` (SafeParseIqProvider.java:33-48). The class javadoc still mentions ConferenceIq from a copy-paste (LoginUrlIqProvider.java:28-31); ignore it.

## Behavior notes

1. Registration happens in the constructor, not a static method (LoginUrlIqProvider.java:40-45).
2. Wrong namespace returns null (LoginUrlIqProvider.java:54-60); wrong root element returns null (:96-99). Smack then treats the IQ as unhandled.
3. Each attribute parses only when non-empty (`StringUtils.isNotEmpty`, :69-94). `room` goes through `JidCreate.entityBareFrom` (:79-80); an invalid JID raises and SafeParseIqProvider converts it to `OtherSmackParsingException`.
4. `popup` uses `Boolean.parseBoolean`, so `"yes"` reads as false (:86-87).
5. Parsing consumes to the end tag of the initial depth (`forwardToEndTagOfDepth`, :101), so nested content never derails the reader.

## Rust design

No separate type. `fn parse_login_url(...)` on the `LoginUrlIq` model in `crates/protocol` returns `Result<Option<LoginUrlIq>, ParseError>`: `Ok(None)` for wrong namespace or element (fact 2), a typed error for a bad JID (fact 3). Registration disappears; the stanza router dispatches by element plus namespace directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: four attribute reads per auth IQ; parsing cost sits in the shared stanza layer. |

## Tests and fixtures

`testParseLoginUrlIq` (ConferenceIqProviderTest.java:105-141) already covers the happy path. Add a null-return case for a wrong namespace to the `xmpp/login-url.xml` fixture set (fact 2, R-pr-003).

## Open questions

none.
