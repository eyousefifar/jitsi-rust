---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java
lang: java
loc: 405
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jingle@urn:xmpp:jingle:1"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "jingle/session-terminate.xml", "jingle/transport-info.xml", "jingle/source-add.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleAction.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/MuteSessionInfoPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JingleUtils.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSession.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IceStatePacketExtension.java]]"
---
## Purpose

The Smack `IQ` shell of the `jingle` element (XEP-0166, namespace `urn:xmpp:jingle:1`). It holds the action, session id, initiator/responder JIDs, a list of `content` elements, an optional `reason`, and an optional session-info payload. Every client-focus media negotiation IQ is one of these.

## In the system

`JingleIQProvider.doParse` constructs it (JingleIQProvider.java:259-386); `JinglePacketFactory` and jicofo's `JingleUtils.kt` build all outgoing variants from it. The focus's whole Jingle surface is methods on this type: dispatch on action in `JingleSession.doProcessIq` (jicofo:.../JingleSession.kt:117-210, dispatch at :168), `terminate` via `JinglePacketFactory.createSessionTerminate` (JingleSession.kt:222-245), and source add/remove IQ builders (JingleSession.kt:289, 315, 385). `Participant` generates the sid (jicofo:.../Participant.kt:370). Serialization of the child element happens in `getIQChildElementBuilder` (JingleIQ.java:139-174).

## Behavior notes

1. Attributes: `action`, `initiator`, `responder`, `sid`. `action` and `sid` are always written; initiator/responder only when set (JingleIQ.java:139-144). XEP-0167 restricts initiator/responder to `session-accept`, per the field javadoc (JingleIQ.java:74-84).
2. Empty-element rule: with no contents, no reason, and no session-info, the `jingle` element serializes as an empty element (JingleIQ.java:146-150).
3. Serialization order is fixed: contents, then reason, then session-info (JingleIQ.java:156-170). The comment marks session-info as RTP-specific and suggests a subclass; the port should model it as one optional payload.
4. `generateSID` is a random 64-bit number rendered in base 32 (JingleIQ.java:194-197). XEP-0167 calls it the SIP Call-ID analog (JingleIQ.java:87-91).
5. `contentList` is guarded by the object monitor; readers get a defensive copy (JingleIQ.java:290-310).
6. Lookup helpers: `containsContentChildOfType`, `getContentForType` (first content whose child matches a class), `getContentByName` (JingleIQ.java:325-381).
7. `reason` and `sessionInfo` are single slots; a parsed second `reason` would overwrite the first (setter, JingleIQ.java:267-270).

## Rust design

`struct JingleIq { action: JingleAction, sid: String, initiator: Option<Jid>, responder: Option<Jid>, contents: Vec<Content>, reason: Option<Reason>, session_info: Option<SessionInfo>, extensions: Vec<Unknown> }` in `crates/protocol`, with the XMPP crate owning the generic IQ envelope.

- The `extensions` bucket holds the parse-side children the provider appends generically: `transfer`, `conference-info`, `callid`, `group` (JingleIQProvider.java:327-349). Serialize them in arrival order after the typed fields to match the provider's ordering.
- Keep fact 1's optional-attribute rule and fact 2's empty-element rule in the serializer; round-trip tests pin both.
- `generate_sid` uses `rand::rngs::OsRng`-backed 64-bit base32; format must match `BigInteger.toString(32)` (lowercase digits, no padding).
- Drop the per-access synchronization and the defensive copies: Rust ownership replaces them (one builder, then immutable).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize once at send time from borrowed children; no intermediate XML string per `toXML` call (upstream builds child XML strings recursively, JingleIQ.java:156-170) | One pass per sent IQ instead of nested string building | low | Checklist items 1-2: control plane; docs/10 gate M5 (join storm) sends one initiate + several transport-info per participant |

## Tests and fixtures

No upstream test for this class. Fixtures gate it: `jingle/session-initiate.xml` (full contents), `jingle/session-terminate.xml` (reason + text), `jingle/transport-info.xml` (contents with transport only), `jingle/source-add.xml` (Jitsi action), plus an empty-element case (fact 2). Round-trip each against the Rust model (R-pr-002).

## Open questions

1. Whether any sender relies on attribute order inside `jingle`; the base writer emits attributes in insertion order (AbstractPacketExtension.java:93), but `getIQChildElementBuilder` writes action, initiator, responder, sid in code order (JingleIQ.java:141-144). Resolve by capturing stock-client stanzas. blocked: needs a stock-client capture to decide attribute-order tolerance (M2 conformance replay)
