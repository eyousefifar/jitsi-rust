---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/EndExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/EndExtension.java
lang: java
loc: 118
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["end@urn:xmpp:rayo:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/ReasonExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java]]"
---
## Purpose

Rayo `end` extension carried on an unavailable presence when a rayo call ends, with a `ReasonExtension` child (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/EndExtension.java:25-33, 66-76).

## In the system

Not parsed by `RayoIqProvider` (that block is commented out — see the provider record fact 5); `createEnd` builds the presence but no in-scope server sends or consumes it. jigasi's CallControl uses its own end handling. Effectively dead on the server wire.

## Behavior notes

1. Valid reason names: `hangup`, `hangup-command`, `timeout`, `busy`, `rejected`, `error` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/EndExtension.java:36-43).
2. `setReason` replaces any previous reason child (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/EndExtension.java:53-61).
3. `createEnd` builds `<presence type='unavailable'>` with the end extension (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/EndExtension.java:63-76).

## Rust design

Drop. The server-side rayo surface is the IQ family only (`dial`/`ref`/`hangup`); `end` presence flows client-to-client through the MUC and never touches our server logic. If the focus ever needs to observe call end, it can parse the presence generically.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: no server data path. |

## Tests and fixtures

None to port.

## Open questions

none.
