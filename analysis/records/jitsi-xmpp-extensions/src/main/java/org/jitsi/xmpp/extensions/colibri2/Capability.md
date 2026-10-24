---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Capability.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Capability.java
lang: java
loc: 103
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-003]
touchpoints: ["capability@jitsi:colibri2", "endpoint@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/CapabilityTest.java"]
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The `<capability name='...'/>` element: one advertised endpoint feature inside an `<endpoint>`. Its string constants are the Colibri2 feature negotiation vocabulary (docs/04-protocol-reference.md#4, `<capability>` row).

## In the system

The focus adds capabilities when building endpoints; the bridge queries them per endpoint create. Writer: `Extensions.kt` `toEndpoint` adds `source-names` always, then private-address, ssrc-rewriting, and rtp-mid-demux conditionally (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:109-122). Reader: `Colibri2ConferenceHandler.handleColibri2Endpoint` via `Colibri2Endpoint.hasCapability` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:195-201). Registered with Smack by `IqProviderUtils.doRegisterProviders` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:181).

## Behavior notes

1. Element `capability`, namespace `jitsi:colibri2`, single attribute `name` (Capability.java:16-31).
2. Five known names: `source-names`, `ssrc-rewriting`, `private-address-connectivity`, `rtp-mid-demux`, `synthetic-endpoint` (Capability.java:36-58).
3. `rtp-mid-demux` is only meaningful together with `ssrc-rewriting`; the bridge enforces this pairing itself (`midDemux = ssrcRewriting && hasCapability(...)`), the element does not (Capability.java:49-52; Colibri2ConferenceHandler.kt:199-201).
4. No capability gate on `source-names`: an endpoint without it is rejected for multi-stream handling by the bridge (Colibri2ConferenceHandler.kt:195-198).
5. The provider is the stock `DefaultPacketExtensionProvider` with no validation; any `name` value parses (Capability.java:96-102). Unknown names are forward-compatible payload (R-pr-003).
6. `synthetic-endpoint` (a transport-less bridge-side entity) is defined here but no main-tree writer or reader in jicofo or jitsi-videobridge references `CAP_SYNTHETIC_ENDPOINT` (grep over both repos returns no usage; unverified whether a newer jicofo client branch uses it).

## Rust design

`pub struct Capability { name: String }` on the endpoint model, plus a `CapabilityName` enum with `Known(CapabilityName)` and `Other(String)` variants so the five documented names get exhaustive matching and unknown names still round-trip as strings. Keep the constant values in one module with doc comments carrying the upstream semantics of facts 3-4. The pairing rule of fact 3 lives in the bridge crate, not in the model.

## Performance opportunities

none applies. One element with one attribute per endpoint create; allocation cost is trivial next to the transport XML (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test. Coverage comes from the jicofo session suite (capability negotiation on create) and `Colibri2ConferenceHandlerTest` (bridge-side capability reads). Fixture: an endpoint with all five capability names plus one unknown name, round-tripped without loss (R-pr-002, R-pr-003).

## Open questions

1. Who writes `synthetic-endpoint` in practice. Resolve by checking the jicofo clients workstream or the upstream `jitsi/voice` agent integration; until then the port treats it as a plain string name. resolved: grep over both consumer repos (jicofo, jitsi-videobridge main trees) finds no writer or reader of CAP_SYNTHETIC_ENDPOINT/synthetic-endpoint; the port treats it as a plain string name, as the record already states
