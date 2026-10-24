---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQProvider.java
lang: java
loc: 43
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["conference-modified@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQProvider.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
---
## Purpose

Smack IQ provider that turns the wire form of `<conference-modified xmlns='jitsi:colibri2'>` into a `ConferenceModifiedIQ`. It is the receive half of the Colibri2 IQ pair on the focus side.

## In the system

Registered under element `conference-modified` in `IqProviderUtils.doRegisterProviders` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:148-149), which both jicofo and the jvb call at startup. Its output flows to the focus response handler ([[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]], handleResponse at 722-845).

## Behavior notes

1. Extends `SafeParseIqProvider<ConferenceModifiedIQ>`: unexpected exceptions from `doParse` are wrapped into a `SmackParsingException`; XML/IO/Smack exceptions pass through unchanged (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java:34-48).
2. `doParse` builds the IQ from `iqData` (the stanza envelope attributes: type, id, from, to) and then parses child extensions generically (ConferenceModifiedIQProvider.java:32-42).
3. Child parsing goes through `IqProviderUtils.parseExtensions`: for each start element it looks up a `ProviderManager` extension provider by (name, namespace), recurses, and on a missing provider logs a warning and discards the element up to its matching end tag (IqProviderUtils.java:47-103, 117-127). This is the forward-compatibility mechanism behind R-pr-003.
4. No validation of its own: any child element that has a registered provider is accepted in any order; there is no schema check that relays appear only in responses (ConferenceModifiedIQProvider.java:32-42).

## Rust design

This class dissolves into the `crates/protocol` parse entry point: one `fn parse_conference_modified(bytes) -> Result<ConferenceModified, ParseError>` over quick-xml events. Port three behaviors exactly: (a) unknown children are skipped by depth tracking, never fatal (fact 3, R-pr-003); (b) parse failures surface as a typed error that the XMPP layer maps to a stanza-level failure, mirroring the Smack exception path (fact 1); (c) the envelope fields come from the stanza, not the child element (fact 2). No registry indirection is needed; Rust matches on element names directly.

## Performance opportunities

none applies. Parse cost is proportional to the payload, which the entity and sources records cover; the provider adds none (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated test. Acceptance is a fixture round-trip: a `conference-modified` with an endpoint, a relay, feedback sources, and one unknown child element; the unknown child must parse without error and disappear from the typed result (R-pr-002, R-pr-003). The sibling provider's behavior is pinned by [[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt]].

## Open questions

1. Does Smack call the provider for IQs of type `result` only, or also for `error` responses carrying a `conference-modified`-conditioned error? The focus reads errors from a different path (Colibri2Session.kt:443-500). Resolve by grepping the Smack IQ dispatch, or accept the XMPP crate's own routing in the port. blocked: Smack IQ dispatch internals; the Smack jar is not under reference/ — resolve when the xmpp crate's IQ routing is ported (own routing decision)
