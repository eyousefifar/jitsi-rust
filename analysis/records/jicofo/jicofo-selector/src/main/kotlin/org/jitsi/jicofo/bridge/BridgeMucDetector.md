---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt
lang: kt
loc: 54
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: ["stats presence (http://jitsi.org/protocol/colibri)"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["brewery-presence/"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---
## Purpose

`BridgeMucDetector` discovers jitsi-videobridge instances in the brewery MUC and forwards their presence stats to the `BridgeSelector` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt:28-54). It is the bridge-side instance of the generic brewery pattern (R-fc-006; docs/03-control-plane.md#3 step 5).

## In the system

`JicofoServices` constructs it when `jicofo.bridge.brewery-jid` is set, on the XMPP connection chosen by `xmpp-connection-name` (default `Service`), and calls `init()` to join the MUC (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:91-100). It extends `BaseBrewery`, which tracks occupants through MUC presence and member events and filters presence by element `stats` in namespace `http://jitsi.org/protocol/colibri` (BridgeMucDetector.kt:41-47; jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java:44, 360, 399; jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java:48-54).

## Behavior notes

1. A presence carrying a `stats` extension calls `bridgeSelector.addJvbAddress(jid, stats)`; the selector creates or updates the `Bridge` (BridgeMucDetector.kt:49-51; BridgeSelector.kt:87-103).
2. An instance going offline calls `bridgeSelector.removeJvbAddress(jid)` (BridgeMucDetector.kt:53).
3. `BaseBrewery` supplies the MUC join/leave, presence filtering, and the logger context `type=bridge`; the detector adds no logic of its own (BridgeMucDetector.kt:41-47; BaseBrewery.java:44).

## Rust design

A thin `BridgeBrewery` task in the `focus` crate on top of the shared brewery client (R-fc-006): subscribe to presence from the configured brewery room, filter by the `stats` child element, parse to a typed `ColibriStats` once, and send an mpsc message (`BridgeUp(jid, stats)` / `BridgeDown(jid)`) to the selector actor. No state of its own. This keeps the generic brewery logic shared with jibri/jigasi detectors.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse the `stats` extension once into a typed struct at the brewery layer and share it with `Bridge::set_stats` | One XML parse per presence instead of repeated string lookups per key | low | docs/10-performance-playbook.md#5 item 2: removes repeated string-keyed lookups; presence arrives every 5-10 s per bridge, so gain is modest but free |

Checklist items 1, 3, 5: one message per bridge presence period; nothing breaks at 10x. No S1-S9 technique applies.

## Tests and fixtures

No dedicated upstream test exists for `BridgeMucDetector`; behavior is covered indirectly by `BridgeSelectorTest`. Port: a brewery-client test that pushes a presence fixture and asserts `addJvbAddress`/`removeJvbAddress` effects. Fixture `brewery-presence/`: one MUC presence with the `stats` extension (shared with the [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]] record).

## Open questions

1. Whether `BaseBrewery` treats a member leaving and a presence without `stats` identically. Resolve when porting the shared brewery client (BaseBrewery.java). Currently unverified. resolved: the BaseBrewery record documents member-leaving vs missing-stats handling (corpus complete)
