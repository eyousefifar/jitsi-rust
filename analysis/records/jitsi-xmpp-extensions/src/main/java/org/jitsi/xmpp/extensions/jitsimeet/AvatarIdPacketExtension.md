---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarIdPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarIdPacketExtension.java
lang: java
loc: 73
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-003]
touchpoints: ["avatar-id@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarUrl.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
---
## Purpose

The `avatar-id` presence extension: a free-text avatar identifier in a MUC presence. Namespace `jabber:client`, element `avatar-id`, value in the element text (jitsi-xmpp-extensions:.../AvatarIdPacketExtension.java:35-41).

## In the system

It subclasses `AbstractPacketExtension` like most presence extensions (jitsi-xmpp-extensions:.../AvatarIdPacketExtension.java:28-49). Neither jicofo nor lib-jitsi-meet consumes it today: a grep of both trees finds no reader and no provider registration (jicofo registers only the extensions listed in jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:85-170, and `avatar-id` is not among them). The client tree has no `avatar-id` reader (grep, unverified beyond that grep). Treat as legacy; docs/04 lists the profile trio `email`, `avatar-id`, `avatar-url` (docs/04-protocol-reference.md#5).

## Behavior notes

1. The value is plain text set through `setText` and read through `getText`; no validation (jitsi-xmpp-extensions:.../AvatarIdPacketExtension.java:57-72).
2. The one-arg constructor sets the text in the same statement (jitsi-xmpp-extensions:.../AvatarIdPacketExtension.java:57-62).
3. Serialization and parsing come from the generic `AbstractPacketExtension` machinery, not from this class (jitsi-xmpp-extensions:.../AbstractPacketExtension.java:470-489).
4. No parse provider registration found in either server repo's Smack bootstrap, so Smack would hand the raw element to a default parser (jicofo:.../Smack.kt:85-170; jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:60-63). Absence verified by grep only.

## Rust design

A `TextPresenceElement { element: &'static str, text: Option<String> }` model in `crates/protocol`; `avatar-id` is one constant. Keep round-trip byte parity for the text body only; do not add semantics. If conformance fixtures show clients still send it, the MUC presence parser must accept and preserve it verbatim (R-pr-003), not interpret it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: pass-through text element, no per-message arithmetic, no locks, no syscalls. |

## Tests and fixtures

No upstream test. One `muc/` fixture presence carrying `<avatar-id>abc</avatar-id>` for the round-trip check (R-pr-002), shared with the other profile elements.

## Open questions

1. Which client versions still send `avatar-id`; a stock-client presence capture resolves whether the Rust MUC presence layer must round-trip it or may document it as dead. resolved: no writer in the current trees: grep over lib-jitsi-meet finds no avatar-id writer and react only holds avatar constants (jitsi-meet:react/features/base/conference/constants.ts); whether older deployed clients still send it stays a stock-client capture question
