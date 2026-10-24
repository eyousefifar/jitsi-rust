---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/Email.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/Email.java
lang: java
loc: 116
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["email@jabber:client"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarUrl.java]]"
---
## Purpose

The `email` presence extension: an email address string in a MUC presence. Namespace `jabber:client`, element `email`, value in the element text (jitsi-xmpp-extensions:.../Email.java:34-36; docs/04-protocol-reference.md#5).

## In the system

It implements `ExtensionElement` directly with its own `toXML` and inner `Provider`, byte-for-byte the same hand-rolled pattern as `AvatarUrl` (jitsi-xmpp-extensions:.../Email.java:31-33, 87-115; AvatarUrl.java:90-118). No consumer found in jicofo or lib-jitsi-meet main trees, and no provider registration in either Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:85-170; jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:60-63). Treat as legacy.

## Behavior notes

1. `toXML` writes element name plus the address as text; no attributes (jitsi-xmpp-extensions:.../Email.java:87-92).
2. The provider reads the first text node, then advances to the end element; extra children are skipped and only the first text survives (jitsi-xmpp-extensions:.../Email.java:100-114).
3. With no text node the provider can construct the extension with a null address (jitsi-xmpp-extensions:.../Email.java:104-113); no empty-string coercion.
4. The address is an opaque string; no validation of any kind (jitsi-xmpp-extensions:.../Email.java:38-63).

## Rust design

Same `TextPresenceElement` helper as [AvatarUrl.md](AvatarUrl.md) and [AvatarIdPacketExtension.md](AvatarIdPacketExtension.md); `email` is one constant. Parser keeps `Option<String>` (fact 3), preserves unknown children verbatim (R-pr-003), no validation (fact 4).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrow the text as `Cow<str>` from the input buffer | One fewer allocation per presence carrying it | low | Checklist item 1: join-storm presences parse several text elements. |

## Tests and fixtures

No upstream test. Fixture (`muc/`): presence with `<email>a@b.example</email>` plus an empty variant, pinning facts 1-3.

## Open questions

1. Which client versions still publish `email` in presence; the current lib-jitsi-meet tree has no writer (grep, unverified beyond that grep). Resolve with a stock-client presence capture. resolved: confirmed by grep: the current lib-jitsi-meet tree has no email writer (0 hits); older-client behavior stays a capture question
