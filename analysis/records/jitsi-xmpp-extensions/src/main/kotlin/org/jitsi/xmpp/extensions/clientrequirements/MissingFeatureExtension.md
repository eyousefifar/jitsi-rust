---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/MissingFeatureExtension.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/MissingFeatureExtension.kt
lang: kt
loc: 96
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003, R-fc-003]
touchpoints: ["missing-feature@jitsi:client-requirements"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIqTest.kt"]
fixtures_needed: ["clientrequirements/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

One `<missing-feature/>` child of the client-requirements IQ: a feature the client was required to advertise but did not. Five attributes: `var` (the XEP-0030 feature, required), `name` (stable symbolic name, optional), `level` (`hard`/`soft`, required), `details` (human text, optional), `url` (link, optional) (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/MissingFeatureExtension.kt:43-73).

## In the system

jicofo's `ClientRequirementsHandler` creates one per missing requirement when notifying a member (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt; see its record). The client parses it in `ChatRoom.onClientRequirements` and ignores elements with no `var` or `level` or an unknown level (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2596-2657; ChatRoom.clientRequirements.spec.ts:145-181). Registration rides with the IQ provider (`ClientRequirementsIq.registerProviders`, jitsi-xmpp-extensions:.../ClientRequirementsIq.kt:70-77).

## Behavior notes

1. `RequirementLevel` is a two-value string enum: `hard` (endpoint is not invited) and `soft` (endpoint is invited anyway) (jitsi-xmpp-extensions:.../MissingFeatureExtension.kt:31-41).
2. Build-time all attributes are set in `init`; optional ones only when non-null (lines 57-63), so absent optional attributes never serialize.
3. Parse-time `var` is required and must be non-blank: an empty-string attribute is rejected with `RequiredAttributeMissingException` (lines 79-82).
4. `level` is required; an unknown level string throws `SmackParsingException` (lines 83-86) — strict, like the IQ's `action`.
5. `name`, `details`, `url` pass through verbatim, null when absent (lines 90-93).
6. The client is stricter about dropping than the parser: it ignores a whole IQ when no `missing-feature` child validates (lib-jitsi-meet:modules/xmpp/ChatRoom.clientRequirements.spec.ts:174-181), so a Rust focus must still emit well-formed elements even though the wire tolerates garbage.

## Rust design

`MissingFeature { feature: String, name: Option<String>, level: RequirementLevel, details: Option<String>, url: Option<String> }` in `crates/protocol` next to `ClientRequirementsIq`. `RequirementLevel` is a two-value enum with lowercase wire strings; parse errors mirror facts 3-4. Attribute order in output: `var`, `name`, `level`, `details`, `url` (fact 2) to keep fixture diffs stable.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: a handful of elements per notification IQ, once per member. No data path. |

## Tests and fixtures

Covered by `ClientRequirementsIqTest.kt` (same file lists the IQ's tests): full-attribute feature, SOFT feature without optional attributes, invalid level. Fixtures live with the ClientRequirementsIq record (`clientrequirements/`).

## Open questions

none.
