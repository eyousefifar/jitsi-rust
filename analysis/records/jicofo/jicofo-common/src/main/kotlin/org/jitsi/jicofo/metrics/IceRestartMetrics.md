---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/IceRestartMetrics.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/IceRestartMetrics.kt
lang: kt
loc: 67
kind: source
priority: 2
target: focus
subsystem: focus.metrics
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["Jingle (XEP-0166)"]
rust_crates: [metrics, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
---
## Purpose

Four counters for the in-place ICE restart flow: requested, relayed, not_needed, failed (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/IceRestartMetrics.kt:32-65). The names deliberately match jitsi-videobridge's `ice_restarts_*` metrics, which cover the bridge half of the same flow (IceRestartMetrics.kt:22-28).

## In the system

The file sits in jicofo-common because the flow spans modules: the request arrives in the `jicofo` module and the colibri2 exchange happens in `jicofo-selector` (IceRestartMetrics.kt:22-26). Increment sites: `Participant` requests and failures (jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:496, 500, 509, 517), `ColibriV2SessionManager` failures and not-needed (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt:876, 881, 891, 910, 917), and `JitsiMeetConferenceImpl` relays (jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:3221).

## Behavior notes

1. `ice_restarts_requested`: a participant asked for an in-place restart via session-info (IceRestartMetrics.kt:31-36).
2. `ice_restarts_relayed`: the bridge's rotated transport was signaled back to the participant in a transport-info (IceRestartMetrics.kt:38-43).
3. `ice_restarts_not_needed`: the bridge answered with its existing transport because its own transport never connected; explicitly neither completed nor failed (IceRestartMetrics.kt:45-54).
4. `ice_restarts_failed`: the request was rejected (disabled, rate-limited, stale bridge-session ID) or the response could not be relayed (no transport, stale generation, participant or Jingle session gone) (IceRestartMetrics.kt:56-65).
5. The doc comment is the authoritative state taxonomy for the restart flow; the port should keep the four-way split, not merge not_needed into failed (IceRestartMetrics.kt:45-54).

## Rust design

Four `metrics` counters in the focus crate, names kept identical (`ice_restarts_requested` etc.), exported under `jitsi_jicofo`. Increment sites live in the ported Participant, JitsiMeetConference, and colibri2 client modules; the counter definitions stay in one module so the naming contract of fact 5 is checkable in one place.

## Performance opportunities

none applies. Counter increments on rare control events.

## Tests and fixtures

`tests_to_port` is empty: no upstream test exists for this file. The counters are exercised by the ported ICE-restart tests of Participant and the colibri2 session manager; this record's acceptance is the metric names in Prometheus output plus a Rust unit test asserting the four names. decision: port is trivial.

## Open questions

1. Whether the bridge-side `ice_restarts_*` metric records (jitsi-videobridge) document the same taxonomy; cross-check when those records are written so dashboards can join the two halves. resolved: the jvb metrics records enumerate the ice_restarts_* names (STATE.md batch 97; jitsi-videobridge metrics records) — dashboards join the two halves on those names
