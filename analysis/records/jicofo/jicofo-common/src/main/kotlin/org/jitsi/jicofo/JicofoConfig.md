---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt
lang: kt
loc: 52
kind: source
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: []
rust_crates: [config, serde]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/ConfigHelpers.kt]]"
---
## Purpose

Focus-wide config knobs that live in jicofo-common because jicofo-common code needs them: the local region, the SCTP datachannel flag, and the visitor vnode join latency (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt:26-45).

## In the system

A private-constructor singleton `JicofoConfig.config` (JicofoConfig.kt:26, 50). Readers: `ChatRoomImpl` for `vnodeJoinLatencyInterval` (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt:98), `JigasiDetector` and `RegionBasedBridgeSelectionStrategy` for `localRegion` (jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt:41; jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt:62), and `JingleOfferFactory` for `enableSctp` (see [jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java] fact 1).

## Behavior notes

1. `localRegion` is optional: legacy key `org.jitsi.jicofo.BridgeSelector.LOCAL_REGION`, then new key `jicofo.local-region`; absent means null (JicofoConfig.kt:27-30).
2. `enableSctp` reads `jicofo.sctp.enabled`; default true is proven by the upstream test (JicofoConfigTest.kt, "Should be enabled by default") (JicofoConfig.kt:32-34).
3. When both legacy and new keys are set, the legacy value wins per the test's "With both new and legacy" case (JicofoConfig.kt:27-29; JicofoConfigTest.kt). This is metaconfig ordering; the port must reproduce the precedence.
4. `vnodeJoinLatencyInterval` reads `jicofo.visitors.vnode-join-latency-interval` (JicofoConfig.kt:42-44). The upstream comment notes it sits here only because `ChatRoom` lives in jicofo-common (JicofoConfig.kt:40-41).

## Rust design

Fold into the focus crate's config struct (docs/07: `config` crate, TOML accepted). Fields: `local_region: Option<String>`, `enable_sctp: bool` (default true), `vnode_join_latency_interval: Duration`. Keep the three key names in a legacy-key mapping table so operators' existing jicofo HOCON keys still resolve; the legacy-beats-new rule (fact 3) applies per key. No I/O at read time.

## Performance opportunities

none applies. Config reads happen once at startup; nothing per message (checklist item 5, docs/10-performance-playbook.md#5).

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt`: null default region, legacy-only, new-only, legacy-beats-new, SCTP default true, SCTP disable. In Rust the config-crate source becomes the test harness input. No fixtures.

## Open questions

1. Whether any deployment sets the legacy `LOCAL_REGION` key; if the answer is no, the port can drop legacy keys after an audit (resolve by grepping deployment templates at M1). blocked: needs an M1 audit of deployment templates for the legacy LOCAL_REGION key
