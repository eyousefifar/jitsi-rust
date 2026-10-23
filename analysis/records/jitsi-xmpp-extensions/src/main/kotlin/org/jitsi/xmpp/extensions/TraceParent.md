---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/TraceParent.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/TraceParent.kt
lang: kt
loc: 59
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["traceparent@jitsi:opentelemetry"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/TraceParentTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/TraceParentTest.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java]]"
---
## Purpose

W3C trace-context propagation over XMPP: element `traceparent` in namespace `jitsi:opentelemetry` with required attributes `trace_id`, `parent_id`, `trace_flags` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/TraceParent.kt:33-39).

## In the system

Attached to signaling stanzas for cross-component distributed tracing (jvb/jicofo/jigasi tracing utilities).

## Behavior notes

1. All three attributes are required; missing any throws `RequiredAttributeMissingException` naming the attribute (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/TraceParent.kt:44-57).
2. Values are opaque strings here — no hex/format validation at parse time (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/TraceParent.kt:25-31).

## Rust design

`crates/protocol::TraceParent { trace_id, parent_id, trace_flags }` with fact 1's strict required-attribute parse.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one tiny element per traced stanza, opaque strings kept as-is. |

## Tests and fixtures

Port `TraceParentTest.kt`.

## Open questions

none.
