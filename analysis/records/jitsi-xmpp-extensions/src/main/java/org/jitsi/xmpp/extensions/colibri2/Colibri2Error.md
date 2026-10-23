---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Error.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Error.java
lang: java
loc: 115
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["error@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2ErrorExtensionTest.java"]
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
---
## Purpose

The Colibri2 `<error reason='...'/>` extension. It carries the machine-readable failure reason inside a stanza error IQ and is the contract the focus switches on when a `conference-modify` fails (docs/02-media-plane.md#8 item 8, docs/04-protocol-reference.md#4 `<error>` row).

## In the system

The bridge attaches it in the five factory functions of [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]] (Colibri2Util.kt:24-60). The focus reads it in `Colibri2Session.sendRequest` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:443-500). Registered with Smack by `IqProviderUtils.doRegisterProviders` (IqProviderUtils.java:183-185).

## Behavior notes

1. Element `error`, namespace `jitsi:colibri2`, single attribute `reason` (Colibri2Error.java:33-45).
2. The reason is serialized as the enum name lowercased: `conference_not_found`, `conference_already_exists`, `feature_not_implemented`, `graceful_shutdown`, `unknown_endpoint`, `unspecified` (Colibri2Error.java:47-51, 94-101).
3. The no-arg constructor produces `unspecified` (Colibri2Error.java:53-56).
4. Parse: a null attribute parses as `UNSPECIFIED`; any other value is uppercased and fed to `valueOf`, so an unknown reason throws `IllegalArgumentException` (Colibri2Error.java:104-113).
5. The provider validates the reason at parse time and rethrows as `SmackParsingException` naming the bad value (Colibri2Error.java:79-88). Unknown reason strings are therefore rejected by upstream, not ignored — a strictness the port must decide on (see Rust design).
6. The stanza condition (`item_not_found`, `conflict`, `service_unavailable`, `feature_not_implemented`) is separate from this extension; the pairing table lives in Colibri2Util.kt:24-60 and the focus consumes both (Colibri2Session.kt:443-500).

## Rust design

`pub enum Colibri2Reason { ConferenceNotFound, ConferenceAlreadyExists, FeatureNotImplemented, GracefulShutdown, UnknownEndpoint, Unspecified }` with lowercase kebab-case serde rename (snake_case with underscores here, matching fact 2 exactly: upstream writes `name.toLowerCase()` of the SCREAMING_SNAKE names). Serialize from the enum; parse accepts the five known values, maps absent to `Unspecified`, and keeps unknown values as a captured string (looser than fact 5). Rationale: rejecting an unknown reason kills the whole IQ parse for information the focus could ignore; R-pr-003 prefers forward compatibility. The Rust error type pairs `Colibri2Reason` with the stanza condition, mirroring the Colibri2Util table, so consumers never re-derive it.

## Performance opportunities

none applies. One attribute on an error path; cost is irrelevant (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated test in this repo. Fixtures: one error IQ per reason paired with its stanza condition, plus an unknown-reason sample, round-tripped (R-pr-002). The jicofo session tests assert focus-side handling of `conference_not_found` and `unknown_endpoint` ([[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt]]).

## Open questions

none.
