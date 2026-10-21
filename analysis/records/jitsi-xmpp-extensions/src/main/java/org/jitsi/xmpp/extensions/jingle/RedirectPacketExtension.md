---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectPacketExtension.java
lang: java
loc: 71
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: drop
risk: low
requirements: [R-pr-003]
touchpoints: ["redirect@http://www.google.com/session"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
---

## Purpose

A `redirect` extension in the legacy Google Talk session namespace (`http://www.google.com/session`) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectPacketExtension.java:25-36). It carries one redirect string as element text.

## In the system

Nobody. The class has no callers beyond its own provider pair. The `JingleIQProvider` constructor registers every jingle element of this package but not this one (JingleIQProvider.java:43-246). A repo-wide grep of `reference/jicofo` and `reference/jitsi-videobridge` finds no use of either redirect class.

## Behavior notes

1. Element `redirect`, namespace `http://www.google.com/session` (RedirectPacketExtension.java:31-36). This namespace is not in the docs/04-protocol-reference.md#2 protocol inventory.
2. `setRedir` stores the same string twice: in the generic text field and in the `redir` field (RedirectPacketExtension.java:56-60).
3. All other behavior (attribute map, text, children) is inherited from AbstractPacketExtension (RedirectPacketExtension.java:26, 46-49).

## Rust design

Drop. Reason: the element is dead code upstream. It is unregistered, unconsumed, and models a retired Google Talk pre-XEP-0166 dialect that stock Jitsi clients never send in a Jitsi deployment. Wire compatibility is not at risk: if some peer still sends `<redirect/>`, the generic unknown-child tolerance of the content/transport parsers covers it (R-pr-003). No Rust type is defined.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Dropped element; no code runs. |

## Tests and fixtures

None. Nothing to port; nothing to fixture.

## Open questions

- none.
