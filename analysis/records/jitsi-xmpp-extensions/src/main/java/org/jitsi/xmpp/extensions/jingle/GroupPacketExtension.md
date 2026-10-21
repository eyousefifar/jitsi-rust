---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/GroupPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/GroupPacketExtension.java
lang: java
loc: 173
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["group@urn:xmpp:jingle:apps:grouping:0"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
---

## Purpose

The XEP-0338 group element: groups Jingle contents by semantics, in practice always `BUNDLE`. On the Jitsi wire it lists the bundled contents by name only.

## In the system

The focus attaches a BUNDLE group to every `session-initiate` and `transport-replace` it sends (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:269, 356). Two parse paths exist: a registered generic provider (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java:107-112) and a dedicated `parseExtension` call for `group` children of `jingle` (JingleIQProvider.java:344-349). The class also defines its own pull parser for that path (GroupPacketExtension.java:137-172).

## Behavior notes

1. Element `group`, namespace `urn:xmpp:jingle:apps:grouping:0`; attribute `semantics`; constant `BUNDLE` (GroupPacketExtension.java:37-52).
2. `createBundleGroup` sets semantics to `BUNDLE` and adds one child per content (GroupPacketExtension.java:72-82).
3. The writer strips each content to its `name` attribute only: group children never carry description or transport on the Jitsi wire (GroupPacketExtension.java:118-128). Wire shape: `<group xmlns='urn:xmpp:jingle:apps:grouping:0' semantics='BUNDLE'><content name='audio'/><content name='video'/></group>`.
4. `getContents` returns typed content children filtered by class (GroupPacketExtension.java:107-110).
5. The dedicated parser reads `semantics`, then parses each `content` child through the content provider, and stops at the group end tag (GroupPacketExtension.java:137-172). Unlike the writer, it keeps whatever attributes the content child had.
6. Semantics is a free string on set; only `BUNDLE` is used in this codebase (grep of jicofo and jitsi-videobridge; `FEC`/`SIM` grouping for sources lives in `SourceGroupPacketExtension`, a different element).

## Rust design

```rust
pub struct Group {
    pub semantics: Option<String>,   // serialize when set
    pub contents: Vec<String>,       // content names, order preserved
}
```

Serialize name-only children (fact 3); the parse side keeps names and discards other content attributes, matching what any consumer reads. Tolerate `semantics` values other than `BUNDLE` by passing them through (R-pr-003). The element belongs to the jingle IQ model's extension list, next to sources and session-info.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Two-to-three-attribute element built once per jingle IQ; cost is in the IQ assembly, covered by the ContentPacketExtension record. |

## Tests and fixtures

No upstream test; this is the written reason for an empty `tests_to_port`. Fixture: `jingle/session-initiate.xml` must contain the BUNDLE group naming its contents in order; assert the name-only child form (facts 2-3, R-pr-002).

## Open questions

- none.
