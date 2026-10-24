---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQProvider.java
lang: java
loc: 73
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: low
requirements: [R-pr-001, R-pr-003]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt"]
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQProvider.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
---
## Purpose

Smack IQ provider that parses inbound `<conference-modify xmlns='jitsi:colibri2'>` IQs into [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]. It reads the five root attributes and delegates every child element to [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]].

## In the system

`IqProviderUtils.doRegisterProviders` binds this provider to element `conference-modify` in namespace `jitsi:colibri2` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:146-147; constants at ConferenceModifyIQ.java:29 and AbstractConferenceModificationIQ.java:30). Smack then routes every matching inbound IQ here. The bridge consumes the parsed IQ in `Colibri2ConferenceHandler.handleConferenceModifyIQ` ([[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]] facts 1-3). The focus only builds this IQ; it parses the `conference-modified` sibling ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQProvider.java]]).

## Behavior notes

1. `meeting-id` is required. A missing attribute throws `RequiredAttributeMissingException` before any child is parsed (jitsi-xmpp-extensions:.../ConferenceModifyIQProvider.java:41-45).
2. The `name` attribute is optional and copied verbatim; it stays null when absent (ConferenceModifyIQProvider.java:48). `rtcstats-enabled`, `create`, and `expire` are parsed only when present, with `Boolean.parseBoolean`; any non-"true" value silently parses as false (ConferenceModifyIQProvider.java:50-66).
3. Serialization defaults live in the IQ class, not here: `rtcstats-enabled` defaults true, `create`/`expire` false; attributes are emitted only when they differ from the defaults (jitsi-xmpp-extensions:.../ConferenceModifyIQ.java:39, 65, 70, 123-133). A parser and a serializer must agree on these defaults for round-trips.
4. After the attribute shell is built, all child elements (endpoint, relay, connects, trace-parent) are attached by `IqProviderUtils.parseExtensions` (ConferenceModifyIQProvider.java:68-69).
5. The provider performs no other validation. Endpoint-level rules (mixing endpoints and relays, batch restrictions) are enforced by the bridge, not here (Colibri2ConferenceHandler.kt:556-581).

## Rust design

`decision: replace`. The Smack provider registry and `XmlPullParser` disappear. `crates/protocol` gets one `parse_conference_modify` over a `quick-xml` event stream, returning a typed `ConferenceModify` struct plus parsed child extensions. Error type: `MissingAttribute("meeting-id")` for fact 1. Child dispatch and unknown-element skipping follow the [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]] design (unknown children are skipped, never fatal — R-pr-003). The Rust side must reject a blank `meeting-id` the way the Java builder does (ConferenceModifyIQ.java:104-107).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass streaming parse that borrows attribute bytes instead of allocating a String per attribute | Fewer allocations per control IQ | low | Checklist item 1: per-message work multiplied by the join-storm gate M5 (docs/10-performance-playbook.md#6). One stream-to-model copy per IQ; no locks or syscalls; no section 2-4 technique applies (S6 is the JSON path, not XML). |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt` (worklist item) for round-trip parity. Fixture `colibri2/`: one create IQ in the docs/04-protocol-reference.md#4 shape (meeting-id, name, endpoint with transport), one malformed IQ without `meeting-id` for the error path.

## Open questions

1. Whether upstream Smack tolerates unknown root attributes silently (the provider never reads them). Confirm with a stock-component wire capture; R-pr-003 currently covers unknown children only. blocked: Smack parser tolerance for unknown root attributes; needs Smack sources or a stock-component wire capture
