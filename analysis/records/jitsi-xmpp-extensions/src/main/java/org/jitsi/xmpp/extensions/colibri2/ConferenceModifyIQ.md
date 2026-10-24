---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java
lang: java
loc: 284
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["conference-modify@jitsi:colibri2", "connects@jitsi:colibri2", "endpoint@jitsi:colibri2", "relay@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt", "src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java"]
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQProvider.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The request IQ of Colibri2: `<conference-modify>`. One IQ per bridge exchange; it names the conference (`meeting-id`, optional `name`), declares create/expire intent, and carries endpoints, relays, and teleconnection `Connects` (docs/04-protocol-reference.md#3-4, docs/03-control-plane.md#2.1).

## In the system

The focus builds every bridge request with it in [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]] (create at Colibri2Session.kt:126-164, updates, expires, connects, relays). The bridge validates and consumes it in `Colibri2ConferenceHandler.handleConferenceModifyIQ` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:63-110). Parsed by `ConferenceModifyIQProvider`, registered by `IqProviderUtils` (IqProviderUtils.java:146-147).

## Behavior notes

1. Element `conference-modify`, namespace `jitsi:colibri2` (ConferenceModifyIQ.java:29; AbstractConferenceModificationIQ.java:30).
2. Attributes on the child element, written in this order: `meeting-id` always, then `name` when set, then `rtcstats-enabled`, `create`, `expire` each only when non-default (ConferenceModifyIQ.java:113-139).
3. `rtcstats-enabled` defaults to true, unlike the other booleans: the attribute appears only when the value is false (ConferenceModifyIQ.java:39, 122-126). Missing attribute means enabled.
4. `create` and `expire` default false; missing attribute means false (ConferenceModifyIQ.java:65-70).
5. `meeting-id` is mandatory. Java-side `build()` throws `IllegalArgumentException` when it is blank (ConferenceModifyIQ.java:104-108). Parse-side, the provider throws `RequiredAttributeMissingException` when absent; the tests pin absent and blank-whitespace cases (ConferenceModifyIQProvider.java:39-42; src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt:42-64).
6. The child element is empty; payload rides as extensions: the entity list (endpoints, relays) plus one optional `Connects` element (ConferenceModifyIQ.java:99-102, 178-182).
7. `Connects` (`<connects>` with `<connect>` children, same namespace) carries teleconnection wiring; the builder creates the container lazily via `addConnect` or `setEmptyConnects` (ConferenceModifyIQ.java:233-247; Connects.kt:21-28). The bridge applies it with `conference.applyConnects` (Colibri2ConferenceHandler.kt:98).
8. `getConferenceName` returns null when the attribute was never set (ConferenceModifyIQ.java:110, 145-148). The focus sets it only on create (Colibri2Session.kt:275-298 (`setConferenceName` at :291)).
9. An expire-all request is just `expire='true'` with no entities; the bridge then auto-expires when the last endpoint or relay leaves (ConferenceModifyIQ.java:173-176; Colibri2ConferenceHandler.kt:71-81).

## Rust design

`pub struct ConferenceModify { meeting_id: String, name: Option<String>, rtcstats_enabled: bool, create: bool, expire: bool, entities: Vec<ConferenceEntity>, connects: Option<Connects> }` in `crates/protocol::colibri2`. Serde: `rtcstats_enabled` with `default = true` and `skip_serializing_if = "is_true"`; `create`/`expire` with `default` and skip-when-false, mirroring facts 2-4. `meeting_id` non-empty is an invariant enforced at construction (typed `MeetingId` newtype or a constructor check), replacing the two upstream failure points of fact 5 with one construction-time error. Serialization order follows fact 2 for fixture stability. The provider behavior (attribute parsing, unknown-child skipping) is specified in the sibling provider record.

## Performance opportunities

Checklist answers: per-message path, at most one per bridge per state change. 1-2: upstream builds a DOM of extensions, then `toXML` re-serializes it per send; the Rust model serializes once from typed fields when the stanza is written (one representation). 3-4: no locks, no syscalls. 5: join storms (docs/10 gate M5, 500/s) make IQ build cost visible across sessions, but it is second-order next to transport. 6: no section 2-4 technique applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize once from the typed struct (no DOM + rebuild pass) | One pass and half the allocations per sent IQ | low | Checklist 1-2: every request currently pays build plus `toXML` (ConferenceModifyIQ.java:114-140 plus the Smack envelope) |

## Tests and fixtures

Port [[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt]]: parse with `meeting-id`, fail on missing and on blank `meeting-id`, parse with a `traceparent` child (ConferenceModifyIQTest.kt:31-79). Add fixtures: the create IQ of docs/04-protocol-reference.md#9.2, an expire-all IQ, an IQ with connects, and an IQ with `rtcstats-enabled='false'`. The fixture set gates risk: medium (docs/11 section 3.1 rule 4).

## Open questions

1. `rtcstats-enabled` read side: the provider parses the attribute when present and the getter reports the effective value, but the bridge handler never reads it in the current tree (grep shows no use in Colibri2ConferenceHandler.kt). Confirm whether rtcstats handling moved elsewhere before dropping the field from the port. Resolve by grepping the jvb for `rtcstatsEnabled`. resolved: the bridge DOES read it: Videobridge.java:403 calls conferenceModifyIQ.isRtcstatsEnabled() at conference creation (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:403); the value feeds Conference.isRtcStatsEnabled (Conference.java:319-323), consumed by debug state (Conference.java:1586,1595) and the REST rtcstats gate (RestConfig.kt:82,107). The earlier 'no use in Colibri2ConferenceHandler.kt' observation was too narrow; keep the field in the port
