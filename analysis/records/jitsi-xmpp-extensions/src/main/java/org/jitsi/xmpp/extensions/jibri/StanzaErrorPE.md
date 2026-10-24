---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/StanzaErrorPE.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/StanzaErrorPE.java
lang: java
loc: 91
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: replace
risk: low
requirements: [R-pr-001]
touchpoints: ["error@jitsi.org/protocol/jibri (empty namespace child of jibri-recording-status)"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri/recording-status-error.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java]]"
---
## Purpose

An adapter, not a protocol element: it wraps a Smack `StanzaError` object in the `ExtensionElement` interface so it can sit in `RecordingStatus`'s child list (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/StanzaErrorPE.java:22-26). On the wire it contributes a standard `<error/>` child whose serialization is entirely delegated to Smack (lines 65-90).

## In the system

Used only by `RecordingStatus`: `getError`/`setError` wrap and unwrap through it ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java]]:143-185). No provider is registered for it anywhere (verified by grep in jicofo and jibri), so a parsed presence never yields a `StanzaErrorPE`; the class exists for the producer side only.

## Behavior notes

1. Element name `error`, empty namespace (StanzaErrorPE.java:65-81). The empty namespace means the child inherits no namespace of its own in serialization; `toXML` delegates wholly to `error.toXML()` (87-90).
2. Construction requires a non-null error (`Objects.requireNonNull`, StanzaErrorPE.java:39-63); there is no empty state.
3. The wrapper holds a mutable reference: `setError` swaps the inner error after the wrapper is already attached (RecordingStatus.java:167-179), so callers can update in place.
4. Parse behavior: because no provider is registered, an incoming `<error/>` child is handled by Smack's default machinery, and `RecordingStatus.getErrorPE` finds nothing (RecordingStatus.java:154-160). So `getError()` after a network parse is null even when an error element traveled on the wire. Unverified against Smack's default stanza-error parsing, but it follows from the missing registration and the type-based child lookup.

## Rust design

`decision: replace`. In Rust there is no Smack object model to adapt: `crates/protocol` models the error child directly as `Option<StanzaError>` on `RecordingStatus` (see its Rust design), serialized with the standard XMPP error syntax. The adapter pattern disappears; that is the change, and it is safe because the adapter added zero wire-visible behavior (facts 1-4). Keep one regression test that a round-tripped error child keeps its condition and text.

## Performance opportunities

None applies. Zero-per-message wrapper allocation in Rust by construction; upstream's wrapper is a single object per error case (docs/10-performance-playbook.md#5 items 1-5 trivially bounded).

## Tests and fixtures

No upstream unit test (verified by listing). Coverage rides on the `jibri/recording-status-error.xml` fixture of the [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java]] record: error child present with a condition, round-trip preserves it, and a parsed instance without the provider path yields `None` (fact 4) as the documented Rust behavior.

## Open questions

1. Confirm Smack's default handling of an unparsed `<error/>` child inside a custom extension (kept as a standard extension object vs dropped). Resolve when porting the XMPP parse loop; currently unverified. blocked: Smack parse-loop handling of <error/> inside custom extensions; needs Smack sources — resolve at the xmpp crate port
