---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BandwidthProbingConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BandwidthProbingConfig.kt
lang: kt
loc: 37
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]]"
---

## Purpose

Holds the single congestion-control probing setting: how often the bridge checks whether to send padding. One metaconfig property, `paddingPeriodMs`, with a legacy and a new key (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BandwidthProbingConfig.kt:23-31).

## In the system

The only consumer is `BandwidthProbing`, which passes `config.paddingPeriodMs` to the `PeriodicRunnable` superclass and uses it again in the per-tick byte calculation (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt:37, 104). Defaults live in `jvb/src/main/resources/reference.conf:65`. See the [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]] record for the loop itself; this record covers the key mapping only.

## Behavior notes

1. `paddingPeriodMs` resolves the legacy key `org.jitsi.videobridge.PADDING_PERIOD_MS` first, then the new key `videobridge.cc.padding-period`, converted from a HOCON `Duration` to milliseconds (BandwidthProbingConfig.kt:27-31).
2. The default is 15 ms, set by `padding-period = 15ms` in reference.conf (jitsi-videobridge:jvb/src/main/resources/reference.conf:65).
3. The class is a singleton: a private constructor plus one `companion object` field `config` (BandwidthProbingConfig.kt:23, 33-36).
4. metaconfig semantics: the first key that exists in the loaded config wins; a missing legacy key is not an error (unverified — delegated to the jicoco `metaconfig` library, not in this tree).

## Rust design

One constant with a two-key lookup in the `bridge` crate config loader: `padding_period_ms: u64` read from `videobridge.cc.padding-period` with fallback to the legacy `org.jitsi.videobridge.PADDING_PERIOD_MS` string property. Use the `config` crate layering already chosen for jicofo's `BridgeConfig` port (docs/07 section 3). No struct or singleton needed; a plain field on the bridge `CcConfig` struct. The value feeds the shared probing ticker described in the BandwidthProbing record's Rust design.

## Performance opportunities

None applies. The file runs once at startup; it has no packet or message path. Checklist (docs/10-performance-playbook.md#5) item 6: the cost lives in the consumer's 15 ms tick, covered by the BandwidthProbing record's S7 opportunity.

## Tests and fixtures

No upstream test targets this file (grep over `jvb/src/test` finds none). The written reason for the empty `tests_to_port` (docs/11 section 3.1 rule 2): a unit test of the key mapping is meaningless until the config loader exists; acceptance is the ported `BandwidthProbing` behavior at the default 15 ms period.

## Open questions

none
