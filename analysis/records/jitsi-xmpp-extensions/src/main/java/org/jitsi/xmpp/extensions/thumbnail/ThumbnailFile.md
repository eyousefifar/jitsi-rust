---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailFile.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailFile.java
lang: java
loc: 136
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["file@http://jabber.org/protocol/si/profile/file-transfer"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/Thumbnail.java]]"
---
## Purpose

XEP-0096 SI file element subclassed to carry a `Thumbnail` child: attributes `name`/`size`/`date`/`hash`, children `desc`, `range`, `thumbnail` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailFile.java:24-40). Dead package (SI file transfer).

## In the system

No consumer in the ported stack.

## Behavior notes

1. Custom `toXML` emits `size` only when > 0, `date` via XEP-0082 formatting, optional `hash`, and closes as an empty element when there is no desc/range/thumbnail (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailFile.java:42-100).
1. Structure (citation-gate pass, grep-verified): the file declares `ThumbnailFile` (ThumbnailFile.java:29).

## Rust design

Drop. Dead wire surface (see [Thumbnail.md](Thumbnail.md)); no Rust code.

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
