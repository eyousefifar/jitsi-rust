---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java
lang: java
loc: 191
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: medium
requirements: [R-pr-001, R-pr-003]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [quick-xml, tracing]
perf_items: 2
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java"]
fixtures_needed: ["colibri2/unknown-element"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
---
## Purpose

Two jobs. First, `parseExtensions`: the generic child-element loop that fills a Colibri2 IQ with parsed extensions. Second, `registerProviders`: the one-shot Smack `ProviderManager` registration table for every colibri2 element and IQ provider.

## In the system

`registerProviders` is called once at startup by the bridge (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:75) and by the focus (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:170). `parseExtensions` is the tail of both IQ providers ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQProvider.java]] and the `conference-modified` sibling, IqProviderUtils.java:69 and ConferenceModifiedIQProvider.java). Every element class in this directory is registered here.

## Behavior notes

1. `parseExtensions` loops until an `END_ELEMENT` at `initialDepth`, parsing each `START_ELEMENT` through the provider registry and collecting results (jitsi-xmpp-extensions:.../IqProviderUtils.java:47-79).
2. Dispatch key is `(element name, namespace)` via `ProviderManager.getExtensionProvider` (IqProviderUtils.java:57-60, 84-85).
3. Unknown elements are forward-compatible: log a warning, skip the whole subtree with `throwAway` (depth-matched to the element's end tag), keep parsing (IqProviderUtils.java:88-97, 117-127). This is R-pr-003's upstream behavior.
4. `registerProviders` is idempotent: a class-monitor plus a boolean flag guards double registration (IqProviderUtils.java:130-142). Registration is process-global mutable state and must happen before the first stanza.
5. The table (IqProviderUtils.java:144-190): IQ providers for `conference-modify`/`conference-modified`; extension providers for `endpoint`, `relay`, `endpoints`, `sources`, `media-source`, `media`, `transport`, `parameter` (colibri v1), `force-mute`, `initial-last-n`, `connect`, `connects`, `capability`, `sctp`, `error`, and `trace-parent`. Instantiating `JingleIQProvider` registers the shared jingle extensions (candidates, fingerprints, payload types, header extensions, source elements) that colibri2 reuses (IqProviderUtils.java:172-174).
6. Colibri v1 elements with odd namespaces are re-registered explicitly here (IqProviderUtils.java:176-177), notably `force-mute` (v1 history) — the colibri2 `ForceMute` namespace is `jitsi:colibri2`, not the v1 one (ForceMute.java:37).

## Rust design

`decision: replace`. The Smack registry becomes static dispatch: one `match (local_name, ns)` in the `crates/protocol` parser over the fact-5 element set, calling each element's parse function. Unknown `(name, ns)` pairs skip the subtree with a depth counter and emit `tracing::warn!` — port fact 3 exactly, because stock components may add elements. The `registerProviders` pattern disappears: no registry, no init order constraint. Shared jingle/colibri-v1 elements (source, ssrc-group, payload-type, rtp-hdrext, candidate, fingerprint, web-socket) get parse functions in the same crate, keyed by their real namespaces; reuse them from the colibri2 match arms. The IQ-type registration order does not survive; parse targets are chosen by root element name.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Static `match` dispatch instead of a runtime registry lookup per child element | Removes a hash lookup plus boxing per parsed child | low | Checklist item 1: one lookup and one `ExtensionElement` allocation per child, per control IQ; join storm multiplies it (docs/10#6 gate M5) |
| Subtree skip without token materialization for unknown elements | Unknown elements cost O(depth) events, no allocations | low | R-pr-003 paths hit exactly when a newer peer sends newer elements; make the compat path the cheap path |

Checklist answers: per message, the loop allocates one list plus one object per child (fact 1). Copies: parser event to model, once. Locks: `ProviderManager` lookups are internally synchronized per child (fact 2) — gone with static dispatch. Syscalls: none. At 10x scale nothing breaks here; cost sits in the `sources` and transport children. No section 2-4 technique applies (S6 is JSON, not XML).

## Tests and fixtures

`src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java` (worklist item) round-trips the registered elements. Required fixture `colibri2/unknown-element`: an IQ with one unknown child (and one unknown grandchild) that must parse with the known siblings intact. The registration-table completeness itself needs no test in Rust: the match is exhaustive over the colibri2 element set.

## Open questions

1. The exact jingle element set that `new JingleIQProvider()` registers as a side effect (fact 5). Enumerate by reading JingleIQProvider before writing the shared-elements module; currently unverified. resolved: enumerated: JingleIQProvider registers 20 extension providers (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java:46-180); the port enumerates the exact element/namespace pairs from that file when writing the shared-elements module
