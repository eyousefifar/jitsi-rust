---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/VideobridgeExpireThread.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/VideobridgeExpireThread.java
lang: java
loc: 164
kind: source
priority: 1
target: bridge
subsystem: control.lifecycle
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
---
## Purpose

A periodic task that expires idle conferences and endpoints. Every interval it walks all conferences and runs `expireConference` or `endpoint.expire` on a separate executor when `shouldExpire` says so (VideobridgeExpireThread.java:138-163).

## In the system

Started and stopped by the bridge bootstrap (VideobridgeExpireThread.java:85-113). It is the only caller that expires conferences based on time; explicit expirations come from `Videobridge.expireConference` (colibri `expire=true`) or endpoint removal. Interval comes from `VideobridgeExpireThreadConfig.interval`; the emptiness grace itself lives in `Conference.shouldExpire` (Conference.java:1343-1349) and per-endpoint staleness in `AbstractEndpoint.shouldExpire` (AbstractEndpoint.kt:222).

## Behavior notes

1. The expire check runs on a shared `RecurringRunnableExecutor` at the configured interval; each actual expiration is dispatched to a cached-thread-pool executor so one slow teardown never blocks the sweep (46-56, 141-161).
2. Conferences are snapshotted via `videobridge.getConferences()` (a copy, Videobridge.java:294-300); a conference created after the snapshot is untouched this round (141).
3. If a conference should not expire, its endpoints are checked individually and expired one by one (152-160). Endpoint expiry therefore does not remove the conference; the conference goes when it is empty past the grace period.
4. A stopped instance keeps running until explicitly deregistered — the executor cannot de-register from inside `run()` (comment at 105-110). Harmless but worth not porting.

## Rust design

A `tokio::time::interval` task on the bridge handle. Each tick: snapshot the conference list (the `RwLock` read), and for each expiry spawn a `tokio::task::spawn` so teardown never blocks the sweep (fact 1). Port `shouldExpire` predicates where they live (Conference, AbstractEndpoint); this file contributes only the cadence and the off-thread dispatch. Decision: port as ~40 lines.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One sweep task with spawn-per-expiry (as upstream) instead of per-conference timers | One timer instead of N; no thundering herd on conference teardown | low | Checklist 3/S7: batch periodic decisions; per-conference timers would wake the runtime once each (docs/10#2 S7) |

## Tests and fixtures

No upstream unit test (`unverified` beyond a tree search). A Rust test can use a paused clock: conference with zero endpoints expires after grace; endpoint `shouldExpire=true` is expired while the conference stays. No fixtures.

## Open questions

1. The default sweep interval value from `VideobridgeExpireThreadConfig` — read the config default before fixing the Rust constant. Currently unverified. resolved: the sweep interval equals videobridge.entity-expiration.timeout (reference.conf:4-7: check-interval = ${videobridge.entity-expiration.timeout}); the Rust constant derives from the same config key
