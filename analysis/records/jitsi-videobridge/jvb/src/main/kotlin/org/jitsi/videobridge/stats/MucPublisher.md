---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt
lang: kt
loc: 60
kind: source
priority: 1
target: bridge
subsystem: control.bootstrap
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: ["colibri stats presence", "ColibriStatsExtension"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/colibri-stats-presence.xml"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/config/XmppClientConnectionConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
---

## Purpose

Periodically publishes bridge statistics into the brewery MUC as presence. On a fixed interval it builds a `ColibriStatsExtension` from the statistics shim — filtered by the configured whitelist when enabled — and sets it on the XMPP connection's presence (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt:50-59). This is how the focus's `BridgeSelector` sees bridge load.

## In the system

`Main` creates it on the scheduled pool with `XmppClientConnectionConfig.config.presenceInterval` and the process-wide `XmppConnection`, then starts it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:118-123). `publishPresence` is the only behavior: shim -> optional whitelist filter -> `xmppConnection.setPresenceExtension` (MucPublisher.kt:50-59). The consumer of the presence is the focus side (docs/03 brewery pattern, R-fc-006); the extension format is [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]].

## Behavior notes

1. `start` schedules at fixed rate with zero initial delay; `stop` cancels the task (MucPublisher.kt:35-48).
2. Whitelist mode: when `videobridge.stats-filter-enabled` (key name per `XmppClientConnectionConfig`), only whitelisted stat names are included; missing keys are skipped silently (MucPublisher.kt:51-55; filter implementation in VideobridgeStatisticsShim.kt:122-130).
3. Presence sending never blocks: the comment states stats come from Prometheus metrics, and the shim holds `Metrics.lock` while snapshotting (MucPublisher.kt:37; VideobridgeStatisticsShim.kt:136).
4. One connection, one publisher: the class has no per-MUC logic; `XmppConnection` fans the presence out to all joined brewery MUCs (see the XmppConnection record).

## Rust design

A `tokio::time::interval` task owned by the bridge's XMPP client. Each tick: snapshot the stats map (the shim port), optionally filter, build the `colibri` stats presence extension with `crates/protocol` types, and send through the XMPP client task. Interval from `presence-interval` config. Failure of one publish logs and waits for the next tick — no retry storm.

## Performance opportunities

none applies. One build-and-send per presence interval (seconds); the heavy part (stats snapshot) is covered by the shim record. Checklist items 1-6 do not engage.

## Tests and fixtures

No upstream unit test. Acceptance: unit test with a fake XMPP connection asserting the extension contents, whitelist filtering, and interval behavior; fixture `xmpp/colibri-stats-presence.xml` capturing the wire form of one presence (element names per `ColibriStatsExtension`).

## Open questions

none.
