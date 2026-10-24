---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java
lang: java
loc: 320
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["endpoint@jitsi:colibri2", "conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2", "force-mute@jitsi:colibri2", "initial-last-n@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2EndpointTest.java"]
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Capability.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The `<endpoint>` element of Colibri2 (docs/04-protocol-reference.md#4). It is the per-participant payload of both `conference-modify` and `conference-modified`: endpoint-specific attributes (`stats-id`, `muc-role`, `diarize`) on top of the shared entity attributes and children.

## In the system

Written by the focus in `Extensions.kt` `toEndpoint` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:98-132) and read by the bridge in `Colibri2ConferenceHandler.handleColibri2Endpoint` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:180-260). The bridge also emits a bare endpoint (id only) inside the endpoint-not-found error (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt:45-53). Parsed through `Colibri2Endpoint.Provider`, registered by `IqProviderUtils` (IqProviderUtils.java:151-152).

## Behavior notes

1. Element `endpoint`, qualified name in `jitsi:colibri2` (Colibri2Endpoint.java:38-43).
2. Attributes `stats-id`, `muc-role`, `diarize`; each is omitted from the XML when the builder field is null (Colibri2Endpoint.java:48-58, 75-88).
3. `diarize` is tri-state: absent attribute means null, and null means "use the default" at the consumer (Colibri2Endpoint.java:123-130). Do not model it as a plain bool.
4. `muc-role` round-trips through Smack's `MUCRole`: written as `toString()` (Colibri2Endpoint.java:80-83), validated on parse with `MUCRole.fromString` (Colibri2Endpoint.java:305-316). An invalid value throws `SmackParsingException` with the message `muc-role:<reason>`. The accepted value set is Smack's, not this repo's (unverified exact strings; jicofo uses `MUCRole.visitor` per [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]).
5. Children in builder order: one optional `ForceMute`, then all `Capability` elements, then one optional `InitialLastN` (Colibri2Endpoint.java:90-103).
6. `hasCapability` is a linear scan with `String.equals` (Colibri2Endpoint.java:169-172).
7. The builder offers `setForceMute(audio, video)` constructing `ForceMute` inline and `setInitialLastN(int)` or null (Colibri2Endpoint.java:244-279).
8. `id`, `create`, `expire` come from [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]] with the same omit-when-default and required-id rules (Colibri2Endpoint.java:33, 71-73).
9. docs/04-protocol-reference.md:63 lists `ice-controlling`, `visitor`, `ready` as endpoint attributes. The current code has none of these: `ice-controlling` lives on `transport`, and visitor state rides `muc-role` (this file plus Colibri2Session.kt:139-158). Treat docs/04's row as stale; the code is the authority.

## Rust design

`pub struct Colibri2Endpoint { common: EntityCommon, stats_id: Option<String>, muc_role: Option<MucRole>, diarize: Option<bool>, force_mute: Option<ForceMute>, capabilities: Vec<Capability>, initial_last_n: Option<i32> }` in `crates/protocol::colibri2`. `MucRole` is an enum with an `Other(String)` fallback so unknown future values parse instead of failing (the upstream parser would reject them; accepting them is a deliberate loosening, still wire-safe because we never emit unknown values). `diarize: Option<bool>` preserves fact 3. quick-xml serde with `skip_serializing_if = "Option::is_none"` mirrors fact 2. `has_capability` becomes a match over the capability enum, replacing the scan of fact 6. `InitialLastN` stays a typed child element with text content per InitialLastN.kt.

## Performance opportunities

Checklist answers: per-message path only (endpoint create/update per IQ). 1: upstream allocates three attribute strings plus a child list per endpoint; the typed struct allocates once per present field. 3-4: no locks or syscalls. 5: at 100 endpoints per join batch the entity parse is the dominant part of the endpoint stanza cost. 6: no section 2-4 technique applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Model capability names as an enum with fallback; `has_capability` becomes a match | Removes per-query string compare and per-element `String` churn for known names | low | Checklist 1: capability checks run once per endpoint per IQ on both sides |

## Tests and fixtures

No dedicated test in this repo. Round-trip acceptance comes from fixtures: (a) a full create endpoint as in docs/04-protocol-reference.md#9.2, (b) an endpoint with only `id`, (c) an endpoint with `muc-role` set to each Smack value and one invalid value, (d) tri-state `diarize` present true, present false, absent. Fixture set `colibri2/` gates risk: medium (docs/11 section 3.1 rule 4). Behavior also covered by [[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt]].

## Open questions

1. The exact string values Smack's `MUCRole` accepts. Resolve by reading the Smack jar sources in the build environment and record them here; the fixture in (c) depends on it. blocked: Smack jar is not cloned under reference/ (only the corpus repos are); the MUCRole value set needs the Smack sources or the colibri2/ fixture review at M1
