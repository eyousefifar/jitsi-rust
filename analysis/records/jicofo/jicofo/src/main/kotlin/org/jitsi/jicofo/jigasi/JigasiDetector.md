---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt
lang: kt
loc: 167
kind: source
priority: 1
target: focus
subsystem: control.brewery
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: ["Rayo `dial`/`ref`/`hangup`"]
rust_crates: [tokio, tracing, metrics]
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/jigasi/JigasiSelectorTest.kt"
fixtures_needed: ["brewery-presence/"]
links:
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jigasi/JigasiSelectorTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt]]"

---
## Purpose

`JigasiDetector` tracks the pool of Jigasi instances. It joins the jigasi brewery MUC through `BaseBrewery` and reads each instance's status from the `ColibriStatsExtension` presence payload (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt:38-48). It selects a SIP gateway or a transcriber for dial requests.

## In the system

`XmppServices` constructs it when `JigasiConfig.config.breweryJid` is set, on the configured XMPP connection, and registers `updateMetrics` as a periodic task (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:75-86). `JigasiIqHandler` calls `selectTranscriber`/`selectSipJigasi` and uses `xmppConnection` to forward dial IQs (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt:140-142, 166). The instance list comes from `BaseBrewery` (CopyOnWriteArrayList, jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java:68).

## Behavior notes

1. Selection filters out excluded JIDs, instances in graceful shutdown, and instances without the requested capability, then picks the least loaded (jicofo:.../JigasiDetector.kt:114-117, 166-167). "Least loaded" is minimum `participants` stat (jicofo:.../JigasiDetector.kt:162-167).
2. Region preference has four tiers: preferred regions, then their region groups (`BridgeConfig.config.getRegionGroup`), then the local region, then any; each tier picks least-loaded and returns early (jicofo:.../JigasiDetector.kt:119-136).
3. Capability flags and region are parsed as strings from the stats extension: `shutdown_in_progress`, `supports_transcription`, `supports_sip`, `region`, `participants` (jicofo:.../JigasiDetector.kt:154-165). Boolean parse failures mean "false" (jicofo:.../JigasiDetector.kt:154-159).
4. The brewery presence itself (join, presence parsing, instance add/remove) is `BaseBrewery` behavior (jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java:44-68, 296-343); this class only overrides two empty notification hooks (jicofo:.../JigasiDetector.kt:51-52).
5. Metrics are three long gauges: sip count, sip in graceful shutdown, transcriber count; `updateMetrics` recomputes them by filtering the instance list (jicofo:.../JigasiDetector.kt:96-100, 139-150).
6. `stats` and `debugState` build Jackson JSON on read, one node per instance with per-instance capability flags and participant count (jicofo:.../JigasiDetector.kt:74-94). Consumed by `JicofoServices` debug output (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:217, 246).
7. The transcriber selection path and the SIP path differ only in the capability flag (jicofo:.../JigasiDetector.kt:61-72, 117).

## Rust design

A `JigasiDetector` struct holds the shared instance list from the generic brewery task (see [jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java] record for that shape): `Arc<RwLock<HashMap<Jid, JigasiStats>>>`, updated by presence events. `select(capability, exclude, preferred_regions)` is a pure function over a snapshot; keep the four-tier region order and the min-participants tie-break exactly (facts 1-2). Parse the stats extension in `crates/protocol`. Selection is sync, no await. Metrics via the `metrics` crate gauges, updated on presence change instead of a poll timer (safe: same observable values).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Compute capability/region tuples once on presence update instead of re-parsing strings on every selection | Removes repeated string parses per dial request | low | Checklist item 1: parse-once; selection is user-triggered, not hot, but dial retries (jicofo:.../JigasiIqHandler.kt:183-187) multiply it |

Section 2/3 packet-path techniques do not apply. What breaks first at 10x: nothing here; the brewery list is tens of instances.

## Tests and fixtures

Port `JigasiSelectorTest.kt` (capability filter, exclusion, region tiers, graceful shutdown). Fixture: a brewery MUC presence stanza carrying `ColibriStatsExtension` with region/supports/participants values (`brewery-presence/`). Risk medium; fixture is the gate.

## Open questions

1. `getRegionGroup` semantics in `BridgeConfig` (group expansion) need the BridgeConfig record; confirm exact matching when porting selection. Unverified beyond the call site (jicofo:.../JigasiDetector.kt:124-126). resolved: the BridgeConfig record documents getRegionGroup (corpus complete — see analysis/records/jicofo/jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.md)
