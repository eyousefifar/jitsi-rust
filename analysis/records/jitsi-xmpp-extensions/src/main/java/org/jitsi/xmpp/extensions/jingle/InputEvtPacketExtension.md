---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/InputEvtPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/InputEvtPacketExtension.java
lang: java
loc: 46
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["inputevt@http://jitsi.org/protocol/inputevt"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The empty `inputevt` marker element, namespace `http://jitsi.org/protocol/inputevt` (docs/04-protocol-reference.md section 3, "Remote control"). It rides inside a Jingle `content` to mark remote-control capability. Presence on the wire is the only information.

## In the system

No server component constructs or reads it. The only reference in the whole tree is the provider registration in `JingleIQProvider`'s constructor (JingleIQProvider.java:150-154), which makes parsing tolerant when a client includes the element. docs/04 lists the `input-evt` family as a client-focus surface, so the port must at least round-trip the element.

## Behavior notes

1. Element `inputevt`, namespace `http://jitsi.org/protocol/inputevt` (InputEvtPacketExtension.java:31-37).
2. No attributes, no children, no text. The serialized form is the empty element (base class, AbstractPacketExtension.java:142-186).
3. Parsing produces a bare instance; no provider-specific logic exists (JingleIQProvider.java:150-154).

## Rust design

A unit struct `InputEvt` with parse/serialize in `crates/protocol`, or a `bool` flag on the content model. Prefer the struct: it keeps the two-namespace marker pattern (`rtcp-mux` has the same shape) uniform and keeps the wire round-trip explicit.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Constant-size marker element; no allocation, locks, or syscalls. |

## Tests and fixtures

No upstream test exists for this element; that is the written reason for empty `tests_to_port`. Add the element to a `jingle/content` round-trip fixture and assert attribute preservation (R-pr-002), since the element is parse-tolerance-only in production.

## Open questions

- Whether any stock client still sends `inputevt` inside Jingle content. Resolve by capturing a live session or grepping `lib-jitsi-meet`; absence would downgrade this to parse-only tolerance.
