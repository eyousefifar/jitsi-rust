---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectProvider.java
lang: java
loc: 73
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
---

## Purpose

Parses `redirect` elements into `RedirectPacketExtension` instances (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RedirectProvider.java:26-33).

## In the system

Nobody. A repo-wide grep finds no registration of this provider anywhere in `jitsi-xmpp-extensions`, `jicofo`, or `jitsi-videobridge`; `JingleIQProvider`'s constructor registers the rest of the package's providers but not this one (JingleIQProvider.java:43-246). The provider is unreachable in the server stack.

## Behavior notes

1. The parser reads the element's character data with `ParsingUtils.parseText`, then skips events until the matching `</redirect>` END_ELEMENT (RedirectProvider.java:53-66).
2. It sets both the generic text and the `redir` field to the same string (RedirectProvider.java:68-71), mirroring the extension's duplicated storage (RedirectPacketExtension.java:56-60).
3. Any nested child elements between the text and the end tag are skipped without error (RedirectProvider.java:57-66).

## Rust design

Drop, together with the extension it feeds. Reason: the pair is unreachable (no registration, no callers) and models the retired Google session dialect, which is absent from docs/04-protocol-reference.md#2. Unknown-element tolerance (R-pr-003) already defines what the Rust parser does if a peer sends `<redirect/>`: skip it. No Rust type is defined.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Dropped code; never runs. |

## Tests and fixtures

None. Nothing to port; nothing to fixture.

## Open questions

- none.
