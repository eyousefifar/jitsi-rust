---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonPacketExtension.java
lang: java
loc: 200
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jingle (XEP-0166)", "reason@urn:xmpp:jingle:1"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jingle/session-terminate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/Reason.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---
## Purpose

The `reason` child of the `jingle` IQ (XEP-0166). It says what prompted the IQ's action, with an optional human-readable text and an optional foreign-namespace child (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonPacketExtension.java:22-42).

## In the system

`JinglePacketFactory.createSessionTerminate` builds one and attaches it to every `session-terminate` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java:180-190). `JingleIQ` holds at most one (JingleIQ.java:94-102) and serializes it as a direct child after the contents (JingleIQ.java:146, 161-164). Parsing is not done through the provider registry: `JingleIQProvider` constructs a fresh `ReasonProvider` per parse and calls it from its own `parse` when it sees a `reason` element (JingleIQProvider.java:291, 321-325). The reason vocabulary lives in [jitsi-xmpp-extensions:.../Reason.java].

## Behavior notes

1. State is three fields: a `Reason` enum value, an optional `text`, and an optional other-namespace extension. The class comment quotes XEP-0166: the reason MAY carry a foreign-namespace child with machine-readable detail (ReasonPacketExtension.java:52-65).
2. The namespace is the jingle namespace itself, not a private one: `NAMESPACE = JingleIQ.NAMESPACE`, which is `urn:xmpp:jingle:1` (ReasonPacketExtension.java:33-37; JingleIQ.java:39).
3. Wire shape: `<reason><busy/><text>...</text></reason>`. The reason value serializes as a self-closing child element named after the enum string (`emptyElement(getReason().toString())`), not as an attribute (ReasonPacketExtension.java:179-182).
4. `text` serializes only when non-null, as a child element after the reason element (ReasonPacketExtension.java:184-188).
5. The other extension serializes last, appended raw (ReasonPacketExtension.java:190-194). The Rust model needs a generic extension slot here to satisfy R-pr-003.
6. The constructor takes all three values; there is no default state and no builder (ReasonPacketExtension.java:80-87).

## Rust design

`enum Reason` (port of Reason.java, one variant per wire string) and `struct Reason { reason: Reason, text: Option<String>, other: Option<UnknownElement> }` in `crates/protocol`. Serialization mirrors fact 3-5 exactly; keep the self-closing reason element and the child ordering. `UnknownElement` is the crate's escape hatch for foreign-namespace children (R-pr-003). No async, no errors on the build path; parse errors surface from the provider record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize straight into the IQ writer; no intermediate string | One fewer allocation per terminate | low | Checklist item 1: control-plane, per-message cost, but terminate storms after a bridge failure hit every endpoint at once (docs/10 gate M5) |

## Tests and fixtures

No upstream unit test exists for this class (jitsi-xmpp-extensions test tree has only PayloadTypePacketExtensionTest.java in the jingle package). Acceptance is the round-trip fixture `jingle/session-terminate.xml`: a `session-terminate` IQ with `reason` + `text`, parsed and re-serialized byte-equal (R-pr-002). This written reason replaces a `tests_to_port` entry.

## Open questions

1. Which reasons the server stack actually emits: `session-terminate` callers pick from Reason.java. Resolve by grepping `createSessionTerminate` call sites in jicofo and jigasi when porting the focus terminate path. resolved: the focus path sends Reason.UNDEFINED (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:366 -> JingleSession.kt:238-245 createSessionTerminate); jigasi terminates through jicoco's JingleSession which is not cloned — its reason set stays blocked on the missing jicoco clone for the sip crate
