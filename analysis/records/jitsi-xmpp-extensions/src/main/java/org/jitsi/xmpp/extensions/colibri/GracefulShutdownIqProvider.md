---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIqProvider.java
lang: java
loc: 56
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-xs-001]
touchpoints: ["graceful-shutdown@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/shutdown-iq.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]]"
---
## Purpose

Provider for `graceful-shutdown` over `EmptyElementIqProvider`, with a self-registration helper `registerIQProvider()` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIqProvider.java:28-49). Used by jicofo's bridge MUC handling.

## In the system

See [GracefulShutdownIQ.md](GracefulShutdownIQ.md).

## Behavior notes

1. Parse gate and skip loop come from `EmptyElementIqProvider` (exact element+namespace match; children skipped) — jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java:59-84.
2. Registration is element `graceful-shutdown` / colibri namespace (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIqProvider.java:34-40).

## Rust design

Shared with the force variant: one `parse_shutdown_iq(input, element)` in `crates/protocol` keyed on the element name; the registry table replaces Smack registration.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: rare lifecycle stanza. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
