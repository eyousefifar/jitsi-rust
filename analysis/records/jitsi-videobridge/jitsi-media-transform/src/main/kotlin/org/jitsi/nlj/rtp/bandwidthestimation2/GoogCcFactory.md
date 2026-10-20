---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt
lang: kt
loc: 47
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
---

## Purpose

Factory that creates the GoogCC2 network controller and fixes its processing period. It is the WebRTC `goog_cc_factory` shape with field trials removed (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt:21-27).

## In the system

`GoogCcTransportCcEngine` holds one static `factory` and calls `create` when the engine is built (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:61-72, 343). The engine also reads `getProcessInterval` to schedule its 25 ms process task (GoogCcTransportCcEngine.kt:252-260). The test fixture `NetworkControllerTextFixture` constructs the factory per test (jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt:118-126). docs/02-media-plane.md:164-165 names GoogleCc2 as one of the two engine choices (R-mx-003).

## Behavior notes

1. `GoogCcFactoryConfig` has two fields: `feedbackOnly = false` and `rateControlSettings = CongestionWindowConfig()` (GoogCcFactory.kt:29-33). The comment says the second field is a field-trial parameter in WebRTC (GoogCcFactory.kt:31-32).
2. `create` builds `GoogCcConfig(feedbackOnly = factoryConfig.feedbackOnly)` and passes it to the `GoogCcNetworkController` constructor (GoogCcFactory.kt:38-41).
3. `factoryConfig.rateControlSettings` is never copied into `GoogCcConfig`, so the controller always sees the default `CongestionWindowConfig` (GoogCcFactory.kt:39 against GoogCcNetworkController.kt:51-55). A custom rate-control config set on the factory is silently dropped.
4. `getProcessInterval` returns the constant `kUpdateIntervalMs = 25` ms (GoogCcFactory.kt:43-46).
5. Field trials are removed and defaults are inlined; features unused in Chrome are deleted (GoogCcFactory.kt:24-26).

## Rust design

Port as a plain constructor path, not a trait hierarchy. Only one controller exists, so `GoogCcNetworkController::new(config)` plus a `const PROCESS_INTERVAL_MS: u64 = 25` replaces the factory (GoogCcFactory.kt:44-45). Keep the `NetworkControllerFactory` trait shape from the NetworkController.kt record only if a second engine lands; docs/02-media-plane.md:164 keeps `GoogleCc` as a config choice, so an enum (`Engine::GoogleCc2`) selected at wiring time is enough. Preserve fact 3 deliberately: either replicate the drop (bit-exact) or wire the field through with a test proving the default equals `CongestionWindowConfig::default()`; wiring it through is safe because no caller sets it (GoogCcTransportCcEngine.kt:343 uses the default constructor). No async, no I/O, no error path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs once at engine construction; no per-packet or per-tick work (docs/10-performance-playbook.md#5 item 6) |

## Tests and fixtures

`GoogCcNetworkControllerTest.kt` is the acceptance test: its fixture builds the factory and creates a controller per scenario (GoogCcNetworkControllerTest.kt:118-130). The factory itself has no dedicated test. No wire fixture needed; the controller tests are pure logic.

## Open questions

none
