---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java
lang: java
loc: 401
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["conference@http://jitsi.org/protocol/focus", "property@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml, xmpp-rs]
perf_items: 2
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProviderTest.java"]
fixtures_needed: ["xmpp/conference-iq.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ReservationErrorPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeNotAvailablePacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceProperties.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IceStatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/ClientVersionPacketExtension.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
---

## Purpose

`ConferenceIq` is the data model for the conference-request IQ. A stock client sends it to the focus to ask for conference allocation. It carries eight attributes (`room`, `ready`, `focusjid`, `session-id`, `machine-uid`, `identity`, `vnode`, `token`) and `<property name value>` children. Namespace: `http://jitsi.org/protocol/focus` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java:39-44). Docs place it as the first custom IQ of the lifecycle (docs/04-protocol-reference.md#3, docs/03-control-plane.md#3 steps 2 and 4).

## In the system

- jicofo receives it. `ConferenceIqHandler` registers an IQ handler for `ConferenceIq.ELEMENT`/`NAMESPACE` at type `set`, mode sync (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:50-59). It validates `room`, reads `token`, and builds a result `ConferenceIq` with `focusjid` plus `authentication`/`externalAuth`/`sipGatewayEnabled` properties (jicofo:.../ConferenceIqHandler.kt:86-113).
- Clients build the same IQ with Strophe, not this class: `moderator.js` `_createConferenceIq` writes `machine-uid`, `room`, `token`, `session-id` and one `<property>` per config key (lib-jitsi-meet:modules/xmpp/moderator.js:217-252).
- `ConferenceIqProvider` parses the wire form into this model and registers itself in Smack's `ProviderManager` under the same element/namespace (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:46-51).
- The jicofo HTTP mirror serializes the same shape. `ConferenceRequest.kt` maps `sessionId`, `machineUid`, `identity`, `vnode`, `token`, and properties onto a `ConferenceIq` for `POST /conference-request/v1` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt:55-64; docs/03-control-plane.md#3 step 2).
- jigasi sends the IQ to join a conference (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:2071, grep only).

## Behavior notes

1. All eight attributes are optional on both parse and serialize. `optAttribute` writes an attribute only when the value is non-null (jitsi-xmpp-extensions:.../ConferenceIq.java:131-137). `ready` uses a nullable `Boolean`, distinct from the boolean primitive it wraps (jitsi-xmpp-extensions:.../ConferenceIq.java:93, 139-142).
2. Serialization order is fixed: `room`, `focusjid`, `session-id`, `machine-uid`, `identity`, `vnode`, `token`, then `ready` (jitsi-xmpp-extensions:.../ConferenceIq.java:131-144). Order does not matter on the wire for XML attributes, but tests may compare strings.
3. `room` is typed `EntityBareJid`; every other JID-ish field (`focusjid`) is a plain `String` (jitsi-xmpp-extensions:.../ConferenceIq.java:87-98).
4. Properties are packet extensions named `property` under the same namespace, with `name`/`value` attributes (jitsi-xmpp-extensions:.../ConferenceIq.java:322-342). `getPropertiesMap()` folds the list into a `Map<String,String>`; duplicate names keep the last value (jitsi-xmpp-extensions:.../ConferenceIq.java:244-253).
5. The provider parses only attributes of the root and `<property>` children. Other child elements are skipped without error, which gives forward compatibility (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:67-120, 128-155). A wrong namespace or root element makes the provider return null (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:54-62, 120-124).
6. Empty vs absent attribute is not distinguished on parse: the provider uses `StringUtils.isNotEmpty`, so `session-id=""` parses as absent (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:76-112).
7. Property values on the client side can be non-string (booleans, numbers) but always serialize as strings (lib-jitsi-meet:modules/xmpp/moderator.js:239-252). Rust must accept any text in `value`.

## Rust design

Port as a plain struct in `crates/protocol`, per docs/07 line 66: own stanza model, `quick-xml` first.

```rust
pub struct ConferenceIq {
    pub room: Option<Jid>,          // EntityBareJid; validate bare + no resource
    pub ready: Option<bool>,
    pub focus_jid: Option<String>,  // kept as String to match the wire, not parsed
    pub session_id: Option<String>,
    pub machine_uid: Option<String>,
    pub identity: Option<String>,
    pub vnode: Option<String>,
    pub token: Option<String>,
    pub properties: Vec<Property>,  // ordered, duplicates preserved
}
pub struct Property { pub name: Option<String>, pub value: Option<String> }
```

Choices:

- `Option<T>` per attribute. This matches the null-vs-set semantics exactly; do not use `Default` or empty strings (fact 6).
- `properties` stays a `Vec`, not a map. The map fold is a consumer concern; jicofo reads fixed keys (jicofo:.../ConferenceIqHandler.kt:104-113). Preserve order for round-trip tests (R-pr-002).
- `room` validates as an XMPP JID at parse time; return a typed error like the provider's null. Other JID fields stay `String` (fact 3).
- Parser and serializer are two functions on the struct (`fn parse(...)` / `fn to_xml(...)`), no trait objects, no Smack-style extension registry. Unknown children: skip silently to satisfy R-pr-003, fact 5.
- The IQ envelope (type `set`/`result`, to/from, id) lives in the shared stanza layer of `crates/protocol`, not here. This type models the child element only.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Zero-copy attributes: parse from `&[u8]` slices or `Cow<str>` instead of `String` per field | 8 fewer heap allocs per request IQ; join storms allocate once per client (docs/10 gate M5: 500/s) | low | Checklist item 1: allocations per message. Borrowed lifetimes work because parse consumes the input buffer before the struct escapes. |
| Fixed-capacity small map for properties instead of `HashMap` in `getPropertiesMap` | Removes 1 alloc + hashing per call; typical IQ has 2-5 properties | low | Checklist item 1 and 5: at 10x scale the fold is O(n) either way, but the map alloc per call is avoidable. Keep the Vec; let callers scan. |
| none applies (syscalls, locks) | - | - | Checklist items 3-4: pure data model, no locks, no syscalls. Parsing cost sits in the shared stanza layer. |

## Tests and fixtures

- Port `jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProviderTest.java`. It covers parse of `room`, `ready`, and properties, and round-trip serialization. Required by decision `port` (docs/11 section 3.1 rule 2).
- Fixture: `analysis/fixtures/xmpp/conference-iq.xml` with one `set` IQ (request) and one `result` IQ (focus answer with `focusjid` + `authentication` properties), matching docs/04-protocol-reference.md#9.1. Needed before the port passes (R-pr-002).

## Open questions

- Does any consumer depend on `ready` being exactly `Boolean.parseBoolean` (invalid text -> false) vs strict parse? The provider uses `Boolean.valueOf` (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:84-89). A wire-capture conformance test would resolve it.
- `vnode` and `token` are newer than the original 8-attribute set (jitsi-xmpp-extensions:.../ConferenceIq.java:80-82). Confirm old clients omit them; a stock-client replay fixture would resolve it.
