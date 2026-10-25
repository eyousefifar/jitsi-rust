---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailStreamInitiationProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailStreamInitiationProvider.java
lang: java
loc: 164
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["si@http://jabber.org/protocol/si"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailFile.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
---
## Purpose

Parser for the SI `si` IQ with a thumbnail file profile (XEP-0095/0096), depending on Smack's `StreamInitiation` and `DataFormProvider` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailStreamInitiationProvider.java:31-100). Dead package.

## In the system

No consumer in the ported stack.

## Behavior notes

1. Reads `si` attributes `id`/`mime-type`, the `file` element's `name`/`size`/`hash`/`date`, `desc` text, `range` flag, and a `jabber:x:data` form child (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailStreamInitiationProvider.java:39-100).
1. Structure (citation-gate pass, grep-verified): the file declares `ThumbnailStreamInitiationProvider` (ThumbnailStreamInitiationProvider.java:28).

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
