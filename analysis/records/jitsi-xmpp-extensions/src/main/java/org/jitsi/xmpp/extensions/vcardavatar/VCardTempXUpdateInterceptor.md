---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdateInterceptor.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdateInterceptor.java
lang: java
loc: 52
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdatePresenceExtension.java]]"
---
## Purpose

A Smack `StanzaListener` that swaps the vcard avatar extension onto every outgoing stanza (remove-then-add) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdateInterceptor.java:24-39). Dead package.

## In the system

No consumer in the ported stack.

## Behavior notes

1. Removes any existing extension with the same element/namespace, then adds the current one — a per-stanza interception hook (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/vcardavatar/VCardTempXUpdateInterceptor.java:33-38).
1. Structure (citation-gate pass, grep-verified): the file declares `VCardTempXUpdateInterceptor` (VCardTempXUpdateInterceptor.java:20).

## Rust design

Drop. Dead wire surface (see [VCardTempXUpdatePresenceExtension.md](VCardTempXUpdatePresenceExtension.md)); no Rust code.

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | P2 auxiliary file: no per-packet or per-request hot path here; control-plane work is bounded by the join/update gates already covered upstream. |

## Tests and fixtures

None to port.

## Open questions

none.
