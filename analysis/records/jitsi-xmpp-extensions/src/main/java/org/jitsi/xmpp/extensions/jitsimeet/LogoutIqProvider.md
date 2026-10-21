---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIqProvider.java
lang: java
loc: 90
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["logout@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/logout.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---

## Purpose

Smack parser for the `logout` IQ; sibling of LoginUrlIqProvider. It registers under element `logout` and the `conference` namespace and parses `session-id` plus `logout-url` into [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java]] (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIqProvider.java:40-43, 66-80).

## In the system

jicofo constructs it at startup for the registration side effect (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:87). Error conversion flows through [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]] like every SafeParse provider.

## Behavior notes

1. Wrong namespace returns null (LogoutIqProvider.java:52-58).
2. The element check is a suffix match, not equality: `LogoutIq.ELEMENT.endsWith(rootElement)` (LogoutIqProvider.java:62). `"logout"` matches, but so would `"gout"` or `"t"`. Upstream quirk; no known sender relies on it (unverified). The Rust port must use equality; that change is safe because matching a shorter suffix only widens acceptance of malformed input.
3. Attributes parse only when non-empty (:66-80); `logout-url` is URL-decoded in the setter (LogoutIq.java:124-135).
4. Parsing consumes to the end tag of the initial depth (:87).

## Rust design

Fold into `fn parse_logout(...)` on the `LogoutIq` model in `crates/protocol` with the same `Result<Option<_>, ParseError>` shape as the login parser. Registration disappears; the stanza router keys on element plus namespace.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: two attribute reads per logout IQ; no hot path. |

## Tests and fixtures

Reuse the `xmpp/logout.xml` fixture set from the LogoutIq record; add a wrong-namespace null case (fact 1) and a wrong-element case to pin the equality fix (fact 2, R-pr-003).

## Open questions

none.
