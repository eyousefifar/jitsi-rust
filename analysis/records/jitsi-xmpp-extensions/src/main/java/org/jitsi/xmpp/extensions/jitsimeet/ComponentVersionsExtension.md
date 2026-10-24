---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ComponentVersionsExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ComponentVersionsExtension.java
lang: java
loc: 140
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["versions@http://jitsi.org/jitmeet"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
---
## Purpose

The `versions` presence extension broadcast by the focus: a wrapper of `<component name='...'>version</component>` children, one per system component (focus, xmpp, videobridge) (jitsi-xmpp-extensions:.../ComponentVersionsExtension.java:22-54; docs/04-protocol-reference.md#5 row `componentversions`).

## In the system

jicofo builds it in its presence assembly and in the periodic presence refresh, with `focus` set from `CurrentVersionImpl` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:641-644, 2187-2189). No parser registration for element `versions` exists in either Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:85-170; jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:60-63), and the client presence switch does not handle it (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1126-1189). So today it is serialize-only; consumers are ops tooling or old clients (unverified beyond this grep).

## Behavior notes

1. Element `versions`, namespace `http://jitsi.org/jitmeet` (jitsi-xmpp-extensions:.../ComponentVersionsExtension.java:36, 59).
2. `addComponentVersion(name, version)` appends a `Component` child with `name` attribute and version text (jitsi-xmpp-extensions:.../ComponentVersionsExtension.java:78-86).
3. Component name constants: `focus`, `xmpp`, `videobridge` (jitsi-xmpp-extensions:.../ComponentVersionsExtension.java:42-54).
4. The inner `Component` is itself an `AbstractPacketExtension` with one `name` attribute (jitsi-xmpp-extensions:.../ComponentVersionsExtension.java:93-138).
5. Child order follows insertion order; the port should preserve it for stable output (jitsi-xmpp-extensions:.../ComponentVersionsExtension.java:78-86).

## Rust design

A `ComponentVersions { components: Vec<(String, String)> }` in `crates/protocol` with element constants `FOCUS`, `XMPP`, `VIDEOBRIDGE`. Serialize as `<versions xmlns='http://jitsi.org/jitmeet'><component name='...'>...</component>...</versions>`. Parsing is optional; implement it anyway for R-pr-001 completeness, as a plain child-list parse (R-pr-003 tolerance for extra attributes).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: sent on join and periodic presence refresh; one small element per focus presence. |

## Tests and fixtures

No upstream test. Fixture (`muc/`): a focus presence with `<versions>` carrying `focus` and `videobridge` components, for the round-trip check (R-pr-002).

## Open questions

1. Who reads `versions` today (client? jitsi-meet react feature? ops dashboards?). Resolve by searching the client UI tree when the client records pass covers it; currently unverified. resolved: no reader in the client trees (grep over lib-jitsi-meet and jitsi-meet/react = 0 hits); consumers are external ops tooling — the focus/bridge keep advertising for parity
