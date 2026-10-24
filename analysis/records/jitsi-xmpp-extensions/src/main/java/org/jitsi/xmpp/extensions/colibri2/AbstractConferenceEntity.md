---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java
lang: java
loc: 263
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-003]
touchpoints: ["endpoint@jitsi:colibri2", "relay@jitsi:colibri2", "conference-modify@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 1
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

Abstract base of the two Colibri2 conference participants: `<endpoint>` and `<relay>`. It owns the shared attribute set (`id`, `create`, `expire`) and the shared child-element slots (`Media` list, one `Transport`, one `Sources`) in namespace `jitsi:colibri2` (docs/04-protocol-reference.md#4).

## In the system

`Colibri2Endpoint` and `Colibri2Relay` extend it and share its builder and its generic `Provider` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java:177, 288; Colibri2Relay.java:94, 135). The focus side fills it through `Extensions.kt` `toEndpoint` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:98-132). The bridge reads it in `Colibri2ConferenceHandler.handleColibri2Endpoint` / `handleColibri2Relay` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:180-260, 420-440).

## Behavior notes

1. Namespace is `ConferenceModifyIQ.NAMESPACE` = `jitsi:colibri2` (AbstractConferenceEntity.java:37; AbstractConferenceModificationIQ.java:30).
2. Attributes: `id` (required), `create` (default false), `expire` (default false) (AbstractConferenceEntity.java:42-62).
3. `create`/`expire` are written to XML only when non-default; the attribute is omitted when false (AbstractConferenceEntity.java:82-90).
4. `id` must be set at build time or the builder throws `IllegalArgumentException` (AbstractConferenceEntity.java:76-79).
5. On parse, a missing `id` throws `SmackParsingException.RequiredAttributeMissingException` (AbstractConferenceEntity.java:254-258).
6. Reading `create`/`expire` uses `Boolean.parseBoolean` with false when the attribute is absent (AbstractConferenceEntity.java:144-157). This accepts any casing of "true"; every other value parses as false.
7. Builder child order is fixed: all `Media` first, then one `Transport`, then one `Sources` (AbstractConferenceEntity.java:92-105). Getter `getMedia` returns the list; `getTransport` and `getSources` return the first child of the type (AbstractConferenceEntity.java:120-139).
8. Children of unknown types are allowed by the Smack extension model and ignored by these typed getters (unverified at this file alone; see links to the endpoint record).

## Rust design

A shared struct `EntityCommon { id: String, create: bool, expire: bool, media: Vec<Media>, transport: Option<Transport>, sources: Option<Sources> }` embedded in the `Endpoint` and `Relay` models of `crates/protocol`. quick-xml serde: `#[serde(default)]` for the two booleans, `#[serde(skip_serializing_if)]` predicates that mirror fact 3, so an absent attribute and `false` are the same wire state. Parse errors on missing `id` become a typed error variant mapped to `bad-request` at the stanza layer. Serialize children in the fixed order of fact 7; upstream relies on this order for readability only, so deviations are safe, but keep it identical for fixture equality (R-pr-002).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this is a per-message (per-IQ) path, not per-packet. 1-2: upstream keeps a `String`-valued attribute map plus a string builder per element; the Rust model parses borrowed events into typed fields once. 3-4: no locks, no syscalls. 5: at 500 joins/s (docs/10 gate M5) each join carries several entities; allocation count per entity drops from dozens of `String`s to one per field. 6: no section 2-4 technique applies here.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse and serialize the entity from one typed struct (no intermediate attribute map) | Fewer allocations and one representation per entity per IQ | low | Checklist 1-2: join storms multiply per-entity allocation cost |

## Tests and fixtures

No dedicated upstream test covers this class alone. Its parse validation and attribute defaults are exercised through [[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt]] and the handler suites. Required fixtures (`colibri2/`): an endpoint entity with all children, an endpoint with only `id`, and a relay with `mesh-id` and `Endpoints` child; each round-tripped (R-pr-002).

## Open questions

1. Whether any jicofo or bridge code depends on `Media` child order inside an entity. Nothing in this file guarantees semantics beyond list order. Resolve by grepping the bridge media-diff records when they exist. resolved: no order-sensitive consumer found: the bridge handler applies entities per id (create/expire/update), not by child order (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:180-260); media children ride entity diffs keyed by id
