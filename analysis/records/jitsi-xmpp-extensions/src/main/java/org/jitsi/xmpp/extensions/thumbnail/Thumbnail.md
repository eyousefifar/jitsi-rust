---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/Thumbnail.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/thumbnail/Thumbnail.java
lang: java
loc: 268
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["thumbnail@urn:xmpp:thumbs:0"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailFile.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/ThumbnailStreamInitiationProvider.java]]"
---
## Purpose

XEP-0097-ish `thumbnail` element (namespace `urn:xmpp:thumbs:0`): attributes `cid`, `mime-type`, `width`, `height` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/Thumbnail.java:35-60). Legacy Jitsi Desktop avatar/file-preview feature (SI file transfer).

## In the system

Embedded in `ThumbnailFile` (SI file element). Zero consumers in the ported ecosystem (grep 2026-10-22). Dead.

## Behavior notes

1. `toXML` hand-builds the element with string buffers; note the copy error: the `height` attribute is written from `getWidth()` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/Thumbnail.java:138-139 vs 169-186).
2. Element always self-closes; no children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/thumbnail/Thumbnail.java:128-143).

## Rust design

Drop. Dead wire surface: file transfer/ SI thumbnails are not part of any ported server component, and stock jitsi-meet clients never send them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

none.
