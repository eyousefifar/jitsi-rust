---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdatePresenceExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdatePresenceExtension.java
lang: java
loc: 184
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["x@vcard-temp:x:update"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdateInterceptor.java]]"
---
## Purpose

The vCard-temp avatar update presence extension `<x xmlns='vcard-temp:x:update'>` with a `photo` child holding the avatar's SHA-1 hex (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdatePresenceExtension.java:24-33). Legacy Jitsi Desktop avatar mechanism; modern jitsi-meet carries avatar IDs in MUC presence via the `jitsi-meet` `AvatarIdPacketExtension` path instead, and the prosody plugins handle vcard legacy mapping server-side (prosody/plugins/mod_vcard_legacy.lua).

## In the system

Inserted into outgoing stanzas by `VCardTempXUpdateInterceptor`. No consumer in the ported stack (grep 2026-10-22).

## Behavior notes

1. `updateImage` recomputes SHA-1 and re-serializes only when the hash changed (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdatePresenceExtension.java:36-52).
2. Empty avatar serializes `<photo/>`; non-empty serializes the hex digest as text (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdatePresenceExtension.java:80-95).

## Rust design

Drop. Dead wire surface for our stack: our XMPP server maps vcards via the prosody-plugin logic already covered in the corpus; clients do their own vcard-temp:x:update handling. Note: XML is precomputed and cached in the object — irrelevant at drop.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

none.
