---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.kt
lang: kt
loc: 114
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003, R-fc-003]
touchpoints: ["client-requirements@jitsi:client-requirements", "missing-feature@jitsi:client-requirements"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIqTest.kt"]
fixtures_needed: ["clientrequirements/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/MissingFeatureExtension.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
---
## Purpose

The `client-requirements` IQ the focus sends to a client that does not advertise every feature the deployment requires. Element `client-requirements`, namespace `jitsi:client-requirements`, one required attribute `action` (`reject` or `warn`), with `missing-feature` children (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.kt:34-64). IQ type is `set`, from the focus occupant JID to the client occupant JID (jitsi-xmpp-extensions:.../ClientRequirementsIq.kt:46-50).

## In the system

jicofo's `ClientRequirementsHandler` builds and sends these IQs from its sender closure (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt; see its record). Clients register a handler for `jitsi:client-requirements` iq set (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:63-64) and route to `ChatRoom.onClientRequirements`, which gates on the sender being the focus (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2596-2604). Supporting clients advertise the disco feature `http://jitsi.org/client-requirements-1` (jitsi-xmpp-extensions:.../ClientRequirementsIq.kt:68).

## Behavior notes

1. `RequirementsAction` has exactly two values, serialized as lowercase `reject`/`warn` (jitsi-xmpp-extensions:.../ClientRequirementsIq.kt:34-39). `reject` means at least one HARD feature is missing and the endpoint will not be invited; `warn` means only SOFT features are missing (lines 35-38).
2. `action` is mandatory at build time: the constructor throws when the builder left it null (jitsi-xmpp-extensions:.../ClientRequirementsIq.kt:52).
3. Serialization writes only the `action` attribute and opens the element; everything else is child extensions (lines 54-57).
4. `missingFeatures` is the typed view over the extension list (lines 59-60).
5. Parsing: wrong namespace or element returns null so the router can fall through (lines 101-103); a missing `action` throws `RequiredAttributeMissingException` (lines 105-106); an unknown action string throws `SmackParsingException` (lines 108-110) — unknown action values are a hard parse error, unlike the lenient boolean IQs elsewhere in this package.
6. Child elements parse through `IqProviderUtils.parseExtensions`; unknown children with no registered provider are dropped with a warning, not an error (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:87-95; R-pr-003).
7. Clients ignore a client-requirements IQ from any sender other than the focus MUC jid, and ignore IQs whose missing-features are all invalid (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2597-2604; ChatRoom.clientRequirements.spec.ts:145-181).

## Rust design

`ClientRequirementsIq { action: RequirementsAction, missing_features: Vec<MissingFeature> }` in `crates/protocol`. `RequirementsAction` is a two-value enum with lowercase wire strings; parse rejects unknown strings exactly (fact 5) so a typo'd action surfaces as a parse error like upstream. The IQ envelope lives in the shared stanza layer; children reuse the MissingFeature model.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: at most one IQ per member per conference lifetime (jicofo caches the verdict), no data path. |

## Tests and fixtures

Port `ClientRequirementsIqTest.kt`: valid parse with two features, reject/warn actions, serialization diff, invalid action and missing action errors. Fixtures (`clientrequirements/`): one `reject` IQ with a HARD feature and full attributes, one `warn` IQ with a SOFT feature, one IQ with an invalid action. Shared with the ClientRequirementsHandler record.

## Open questions

1. Whether the disco feature string `http://jitsi.org/client-requirements-1` is advertised in caps by stock clients (the constant is here; the advertisement is client-side). Confirm with a caps capture before the focus crate relies on it. resolved: verified: lib-jitsi-meet advertises the caps feature (lib-jitsi-meet:modules/xmpp/xmpp.ts:526 caps.addFeature('http://jitsi.org/client-requirements-1')); jicofo names the same string in Features.kt:71
