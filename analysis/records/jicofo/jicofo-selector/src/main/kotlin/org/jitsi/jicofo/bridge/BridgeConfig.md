---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt
lang: kt
loc: 231
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: []
rust_crates: ["config"]
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt]]"
---
## Purpose

`BridgeConfig` holds every setting for the `org.jitsi.jicofo.bridge` package: participant limits, stress model, selection strategies, health checks, brewery JID, region groups, ICE failure detection, and load redistribution (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt:31-34). It maps legacy HOCON keys and new `jicofo.bridge.*` keys onto one typed surface.

## In the system

`BridgeSelector` reads `selectionStrategy` and `breweryJid` wiring happens in `JicofoServices` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:79-100). `Bridge` reads stress and ramp-up values; `JvbDoctor` reads health-check intervals; strategies read `maxBridgeParticipants*` and `regionGroups` (Bridge.kt:56-66; JvbDoctor.java:52-58; BridgeSelectionStrategy.kt:113, 329-341). Defaults live in jicofo:jicofo-selector/src/main/resources/reference.conf:3-120.

## Behavior notes

1. Every property resolves legacy key first, then new key, via metaconfig delegates (BridgeConfig.kt:35-38, 68-72). Legacy examples: `org.jitsi.jicofo.BridgeSelector.MAX_PARTICIPANTS_PER_BRIDGE`, `org.jitsi.jicofo.BRIDGE_MUC`, `org.jitsi.jicofo.HEALTH_CHECK_INTERVAL` (BridgeConfig.kt:35-38, 113-130, 140-147).
2. `selection-strategy`, `participant-selection-strategy`, `visitor-selection-strategy`, and `topology-strategy` instantiate a class by simple name inside the bridge package, falling back to a fully qualified class name (BridgeConfig.kt:78-110). Default `SingleBridgeSelectionStrategy` (reference.conf:51).
3. `healthChecksEnabled` derives from legacy `HEALTH_CHECK_INTERVAL > 0` (BridgeConfig.kt:112-116). `healthChecksRetryDelay` falls back to half the health-check interval (BridgeConfig.kt:124-130).
4. `breweryJid` is optional; when unset, `JicofoServices` logs an error and no bridge discovery happens (BridgeConfig.kt:140-147; JicofoServices.kt:91-100).
5. `xmppConnectionName` selects `Client` or `Service` (case-sensitive); default `Service` (BridgeConfig.kt:149-151; reference.conf:91-93).
6. `regionGroups` parses `jicofo.bridge.region-groups`, a list of lists of region strings, into region -> set-of-group-regions. `getRegionGroup(null)` is empty; an unknown region maps to the singleton set of itself (BridgeConfig.kt:153-172).
7. `IceFailureDetectionConfig` (`jicofo.bridge.ice-failure-detection.*`) and `LoadRedistributionConfig` (`jicofo.bridge.load-redistribution.*`) are nested config objects with defaults `enabled = false` (BridgeConfig.kt:185-231; reference.conf:96-120).
8. Key defaults: `max-bridge-participants = 80`, `max-bridge-participants-per-interval = -1` (disabled), `max-bridge-participants-interval = 1 minute`, `average-participant-stress = 0.01`, `participant-rampup-interval = 20 seconds`, `stress-threshold = 0.8`, `include-bridge-name-in-session-id = true`, `failure-reset-threshold = 1 minute` (reference.conf:7-38).

## Rust design

One `BridgeConfig` struct deserialized once at startup by the `config` crate, per docs/07-rust-port-architecture.md#3.2 (HOCON/TOML accepted). It is immutable after load; docs/07 section 3.3 point 6 says config loads at start and dynamic values (drain, strategy) change through the REST control surface, so no runtime reload here. Strategy fields become enums resolved by name through a registry (`"SingleBridgeSelectionStrategy"` etc.), replacing reflection; an unknown name is a startup error, matching metaconfig failure semantics. Legacy key aliases become alternate deserialization paths in the loader, not duplicated fields. `getRegionGroup` becomes a precomputed `HashMap<String, BTreeSet<String>>` built once at parse.

## Performance opportunities

None applies: this file runs once at startup. Checklist items 1-5 concern data paths; config parsing cost is negligible and one-shot.

## Tests and fixtures

Port `BridgeConfigTest.kt`: it covers strategy instantiation by name and legacy/new key resolution (jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:70-81). No wire fixtures needed.

## Open questions

1. Whether the Rust deployment keeps the legacy `org.jitsi.jicofo.*` key names for operator parity. Resolve during M1 config design in docs/07; the record assumes new-style `jicofo.bridge.*` keys only, with aliases optional. blocked: product call at M1 config design: keep legacy org.jitsi.jicofo.* aliases or not (docs/07)
