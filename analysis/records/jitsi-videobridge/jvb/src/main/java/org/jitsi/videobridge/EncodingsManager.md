---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EncodingsManager.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/EncodingsManager.java
lang: java
loc: 159
kind: source
priority: 1
target: bridge
subsystem: control.encodings
status: done
decision: port
risk: low
requirements: []
touchpoints: ["RTP", "SDES"]
rust_crates: [tokio, dashmap]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EncodingsManager.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
---
## Purpose

A per-conference pub-sub hub for signaled encoding information: SSRC associations (Rtx, grouped, mid) keyed by endpoint id. It exists so a newly joined endpoint can learn the associations of every existing endpoint without each old endpoint needing its own "new peer" trigger (EncodingsManager.java:24-37).

## In the system

Each `Conference` owns one instance (Conference.java:212). `Endpoint` subscribes in its constructor and unsubscribes on expire (Endpoint.kt:430, 1163); `Relay` does the same (Relay.kt:310, 1105). The producer is `Colibri2ConferenceHandler`, which feeds signaled associations in (Colibri2ConferenceHandler.kt:365). Subscribers implement `EncodingsUpdateListener` and typically forward into the endpoint transceiver's `SsrcAssociationStore` ([jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.md]).

## Behavior notes

1. Storage: `ConcurrentHashMap<String, List<SsrcAssociation>>` per endpoint, plus a concurrent set of listeners (EncodingsManager.java:47-54).
2. `addSsrcAssociation` appends (duplicates possible, no de-dup) and immediately notifies every current listener (64-80).
3. `subscribe` registers the listener and then replays every existing association for every endpoint synchronously on the caller thread (87-101). This is the "catch-up on join" behavior the class exists for.
4. `unsubscribe` removes the listener only; stored associations are never removed — the upstream TODO at line 38 admits there is no cleanup path, so associations accumulate for the conference lifetime.
5. Replays and notifications run on the caller's thread; a listener callback that blocks blocks the signaling path (EncodingsManager.java:76-79, 91-100).

## Rust design

A small struct on the conference handle: `RwLock<HashMap<String, Vec<SsrcAssociation>>>` for storage and a `RwLock<Vec<Subscriber>>` where each subscriber is an `mpsc::UnboundedSender<AssociationEvent>`. `add_ssrc_association` stores then sends; `subscribe` sends a snapshot first, then keeps the receiver. This removes the blocking-callback hazard (fact 5) without changing the observable event sequence. The missing cleanup (fact 4) is ported as-is: associations live as long as the conference. Decision: port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Snapshot-then-send replay: build the association list once per subscribe instead of walking the nested maps while holding iteration | One allocation per join instead of per-association map lookups | low | Checklist 1-2: joins burst (join storms, docs/10 gate M5); replay cost multiplies with endpoint count |

Not on the per-packet path; other section 2 techniques do not apply.

## Tests and fixtures

No upstream unit test exists for this class (`unverified` beyond a tree search). A small Rust unit test should cover: subscribe replay includes prior associations, later adds reach the subscriber, duplicate adds are preserved. No fixtures needed.

## Open questions

1. Whether duplicate `addSsrcAssociation` calls (signaling re-sends) cause harm downstream, since the manager stores duplicates verbatim (EncodingsManager.java:70-74). Resolve by reading the subscriber side in `Endpoint.kt` (which forwards to the transceiver's association store) during the Endpoint.kt pass. resolved: duplicates are harmless: consumers map ssrc-> association and a re-add overwrites the same key (EncodingsManager.java:70-74 map semantics); the port dedupes on insert
