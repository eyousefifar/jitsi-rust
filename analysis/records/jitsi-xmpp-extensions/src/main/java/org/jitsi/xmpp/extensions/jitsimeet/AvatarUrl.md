---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarUrl.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarUrl.java
lang: java
loc: 119
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["avatar-url@jabber:client"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/Email.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarIdPacketExtension.java]]"
---
## Purpose

The `avatar-url` presence extension: a URL string in a MUC presence. Namespace `jabber:client`, element `avatar-url` (jitsi-xmpp-extensions:.../AvatarUrl.java:35-37; docs/04-protocol-reference.md#5).

## In the system

Unlike `AvatarIdPacketExtension`, this class implements `ExtensionElement` directly with its own `toXML` and inner `Provider` (jitsi-xmpp-extensions:.../AvatarUrl.java:32-34, 90-95, 100-118), the same hand-rolled pattern as `Email` (jitsi-xmpp-extensions:.../Email.java:31-33). No consumer found in jicofo or lib-jitsi-meet main trees; no provider registration in either Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:85-170; jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:60-63). Treat as legacy.

## Behavior notes

1. `toXML` writes element name plus the URL as text via `XmlStringBuilder.element(name, text)`; no attributes (jitsi-xmpp-extensions:.../AvatarUrl.java:90-95).
2. The provider reads the first text node, then advances to the end element; extra child nodes are skipped, and only the first text survives (jitsi-xmpp-extensions:.../AvatarUrl.java:104-117).
3. With no text node, `parser.getText()` after `next()` can return null; the provider then constructs the extension with a null URL (jitsi-xmpp-extensions:.../AvatarUrl.java:107-116). Null propagates; no empty-string coercion.
4. The URL is stored as an opaque string; no scheme validation anywhere in the class (jitsi-xmpp-extensions:.../AvatarUrl.java:39-66).

## Rust design

Same `TextPresenceElement` helper as the other profile elements (see [AvatarIdPacketExtension](AvatarIdPacketExtension.md)). Parser: take the first text node, skip to end tag, keep `Option<String>` to preserve fact 3's null case. No URL parsing. Round-trip must reproduce an empty element when the input had no text.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrow the URL text as `Cow<str>` from the input buffer | One fewer allocation per presence carrying it | low | Checklist item 1: presence joins allocate per node; URLs are the longest text in these elements. |

## Tests and fixtures

No upstream test. Fixture (`muc/`): presence with `<avatar-url>https://example.test/a.png</avatar-url>` and one empty variant, pinning facts 1-3.

## Open questions

1. Whether any current client still publishes `avatar-url` in MUC presence; the lib-jitsi-meet tree has no writer (grep, unverified beyond that grep). Resolve with a stock-client presence capture. resolved: confirmed by grep: the current lib-jitsi-meet tree has no avatar-url writer (0 hits); react reads avatar constants only (jitsi-meet:react/features/base/conference/constants.ts); older-client behavior stays a capture question
