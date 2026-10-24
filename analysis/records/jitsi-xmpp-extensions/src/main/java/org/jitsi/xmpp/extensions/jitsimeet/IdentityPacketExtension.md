---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IdentityPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IdentityPacketExtension.java
lang: java
loc: 310
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["identity@jabber:client"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/presence-identity.xml"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarIdPacketExtension.java]]"
---
## Purpose

The `identity` MUC-presence extension for authenticated deployments. It carries the JWT user profile: `<user>` with `<id>`, `<name>`, `<avatar>`, plus a top-level `<group>` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IdentityPacketExtension.java:30-42). Namespace `jabber:client` (IdentityPacketExtension.java:58), so the xmlns is omitted inside normal presence stanzas.

## In the system

Senders are clients: lib-jitsi-meet receives it per presence and folds it into the member state (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:900-903 via `extractIdentityInformation`, ChatRoom.ts:269). The transcription gateway reads all four fields from the last presence of each member: avatar (jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java:263-285), name (:312-321), id (:333-342), group (:369-378). jicofo does not reference this class in the reference checkout. The provider registration for jigasi's `getExtension(IdentityPacketExtension.class)` is unverified (no registration found in jigasi sources).

## Behavior notes

1. All four fields are nullable. Serialization always opens `<user>`, writes only non-null `id`, `name`, `avatar` inside it, and writes `group` only when set (IdentityPacketExtension.java:153-191).
2. The parser is a hand-written loop over pull events, not `AbstractPacketExtension`. It rejects a wrong namespace or root element with null (IdentityPacketExtension.java:250-257), maps text events by the current tag (`id`, `name`, `avatar`, `group`, IdentityPacketExtension.java:274-293), and stops when the current tag is again `identity` (IdentityPacketExtension.java:294-299).
3. Text assignment keys on the last seen start or end tag. Whitespace text between child elements lands on the previous tag, so a later child can overwrite an earlier value if the pull parser emits ignorable whitespace. Behavior depends on the Smack parser; unverified. A wire fixture must pin it.
4. Parse errors are caught, logged, and swallowed: the provider still returns a partially filled object (IdentityPacketExtension.java:301-306). Unknown children fall through the switch (IdentityPacketExtension.java:290-291), which satisfies R-pr-003.
5. Unlike sibling extensions, this class does not extend `AbstractPacketExtension` (IdentityPacketExtension.java:46-47); there is no attribute map, text slot, or child-extension list to port.

## Rust design

`struct Identity { user_id: Option<String>, user_name: Option<String>, avatar_url: Option<String>, group: Option<String> }` in `crates/protocol`, with `parse`/`to_xml` on it (docs/07 section 3.2: quick-xml, own stanza model).

- Serialize the `<user>` wrapper unconditionally and each child conditionally (fact 1) so round-trip output matches upstream byte for byte.
- Parse with a depth counter over quick-xml events instead of the tag-name loop; treat unknown children as skip (fact 4). Do not reproduce fact 3's tag-latch; parse text into the innermost open element. This is safe: the wire shape is nested elements, not an event stream contract.
- Lives in the presence-extension bucket next to [jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AvatarIdPacketExtension.java] (same family, jigasi reads both for avatar fallback, Participant.java:282-290).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse text nodes lazily into `Cow<str>` borrowed from the stanza buffer | Up to 4 fewer allocations per identity presence | low | Checklist item 1: one presence per member per join and per update; docs/10 gate M5 (join storm 500/s) multiplies it. Borrowed values work because parse consumes the buffer before the struct escapes. |

Checklist items 3-4: no locks, no syscalls in this file. Item 5 at 10x scale: parsing cost is linear and small; nothing breaks first here.

## Tests and fixtures

No upstream test for this class. `decision: port` needs coverage, so the fixture gates it: `analysis/fixtures/xmpp/presence-identity.xml` with a full identity presence (all fields), one with missing `group` and `avatar`, and one with an unknown child element. Round-trip each (R-pr-002). Fixtures also settle fact 3.

## Open questions

1. Does the Smack pull parser emit whitespace text between `</id>` and `<name>`? If yes, upstream corrupts earlier fields and the Rust port must decide parity versus fix. Resolve with a real presence capture (docs/08 section 8). blocked: needs a real presence capture (docs/08 section 8)
2. Which component registers `IdentityPacketExtension.Provider` so jigasi's class-based lookup works? Resolve by grepping jigasi runtime dependencies (unverified). resolved: the provider is a nested ExtensionElementProvider (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IdentityPacketExtension.java:234-239) registered via ProviderManager in the consumer's Smack bootstrap; jigasi's exact bootstrap call site was not found in xmpp/ (grep) — pin it at the sip crate port
