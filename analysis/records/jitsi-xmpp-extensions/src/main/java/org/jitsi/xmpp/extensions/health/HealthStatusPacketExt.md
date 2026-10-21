---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthStatusPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/health/HealthStatusPacketExt.java
lang: java
loc: 117
kind: source
priority: 1
target: protocol
subsystem: protocol.health
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["health-status@http://jitsi.org/protocol/health"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri/status-presence.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriStatusPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentHealthStatus.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---

## Purpose

A generic health-status extension: `<health-status xmlns='http://jitsi.org/protocol/health' status='healthy|unhealthy|undefined'/>` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthStatusPacketExt.java:42-52). The class doc says "component" means any logical component, not an XMPP component (lines 23-32). In this stack jibri nests it inside `jibri-status` presence.

## In the system

`JibriStatusPacketExt` holds it as a child and reads it in `isAvailable` (jitsi-xmpp-extensions:.../jibri/JibriStatusPacketExt.java:71-79, 87-91). jibri builds it from `ComponentHealthStatus` in `JibriStatusExts.toHealthStatusExt` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:39-42, 49-61); the record [[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]] documents that Kotlin mirror. jicofo registers the parse provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:109). jibri never registers a provider; it only constructs the object for outgoing presence, so the parse side is jicofo-only (registration list in jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:143-148 has no health-status entry).

## Behavior notes

1. Element `health-status`, namespace `http://jitsi.org/protocol/health`, single attribute `status` (jitsi-xmpp-extensions:.../HealthStatusPacketExt.java:42-47).
2. `Health` enum serializes lowercase strings `healthy`, `unhealthy`, `undefined` (HealthStatusPacketExt.java:73-90).
3. `parse` is lenient in two ways: an empty or null string yields `UNDEFINED`, and any unknown string yields `UNDEFINED` instead of an error (HealthStatusPacketExt.java:101-115). Note the parse uses `valueOf(health.toUpperCase())`, so wire values are matched case-insensitively.
4. `setStatus` stores the enum through the generic attribute map of `AbstractPacketExtension`; serialization writes it through `toString()` (HealthStatusPacketExt.java:68-71; [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]:91-93).
5. Availability rule lives in the parent, not here: healthy + idle means usable (JibriStatusPacketExt.java:87-91).
6. Provider registered with `DefaultPacketExtensionProvider` under the element/namespace pair; attributes and text are set generically (HealthStatusPacketExt.java:54-61; [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java]]:86-91, 154-155).

## Rust design

In `crates/protocol`: `struct HealthStatus { status: Health }` with `enum Health { Healthy, Unhealthy, Undefined }`. Serialize the attribute lowercase (fact 2). Parse: missing or empty attribute and unknown strings all map to `Undefined` (fact 3); never fail the parse, matching upstream leniency and R-pr-003. The jibri-side 1:1 mapping from its internal two-value health model is a `recorder` crate concern (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:39-42); the protocol crate keeps the three-value wire enum.

## Performance opportunities

None applies. One attribute on an extension published on status change only, not periodically (docs/10-performance-playbook.md#5 items 1-5 trivially bounded; the MUC broadcast cost is judged in [[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]).

## Tests and fixtures

No upstream unit test in jitsi-xmpp-extensions for this class (test tree has no health package; verified by listing). Fixture `jibri/status-presence.xml`: one MUC presence carrying `jibri-status` with nested `busy-status` and `health-status status='healthy'`, plus a variant with an unknown status value that must parse to `undefined` (fact 3).

## Open questions

none
