---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt
lang: kt
loc: 1127
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2", "connect@jitsi:colibri2"]
rust_crates: [tokio, quick-xml, tracing]
perf_items: 4
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt"
fixtures_needed: ["colibri2/"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ParticipantInfo.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Exceptions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Error.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranscriptionConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt]]"
---
## Purpose

`ColibriV2SessionManager` owns all Colibri2 state of one conference: its sessions (one per bridge), its participants, and the transcriber/translator connects. It runs bridge selection, the allocation and re-invite flows, force-mute, ICE restarts, Octo cascade links, and session failure recovery. It implements `ColibriSessionManager` for the conference layer (jicofo:.../ColibriV2SessionManager.kt:105-118). The session class it manages is covered by [[jicofo:.../Colibri2Session.kt]]; this record covers the manager only.

## In the system

Constructed lazily by `JitsiMeetConferenceImpl.getColibriSessionManager` with the XMPP service connection, bridge selector, room name, meeting id, rtcstats flag, and pinned jvb version (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:399-407). `ParticipantInviteRunnable` calls `allocate` and maps the three exception families to "cancel the invite" (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:220-243). The conference consumes events through `ColibriSessionManagerListener`: `bridgeRemoved` and `endpointRemoved` trigger re-invites, `bridgeSelectionFailed` adds a presence extension, `connectsChanged` re-arms the single-participant timeout (JitsiMeetConferenceImpl.java:3106-3178, 3118-3139). All state (`sessions` by bridge relayId, `participants`, `participantsBySession`) is guarded by one `syncRoot` lock (jicofo:.../ColibriV2SessionManager.kt:169-189). This manager is the focus side of docs/03-control-plane.md#3 steps 6-12 and 18, and docs/02-media-plane.md#8.

## Behavior notes

1. Events are fired asynchronously on the ioPool via `AsyncEventEmitter` (jicofo:.../ColibriV2SessionManager.kt:122-124). `hasConnects()` reads a volatile `lastHasConnects`, so member joins do not take `syncRoot` (jicofo:.../ColibriV2SessionManager.kt:158-164, 408).
2. `expire()` expires every session, clears all maps, resets `connectSession`, and fires `bridgeCountChanged(0)` (jicofo:.../ColibriV2SessionManager.kt:194-206).
3. `removeSession` expires the session, removes it from the cascade mesh with topology repair (`removeNode` plus the configured `repairMesh`), expires its relay on every other session, resets `connectSession` if it hosted the connects, and reconciles connects on the survivors (jicofo:.../ColibriV2SessionManager.kt:218-242).
4. Removing the last participant of a session removes the session; otherwise it expires the endpoints and, for non-visitors, expires the matching relayed endpoints on other sessions via `getPathsFrom` (jicofo:.../ColibriV2SessionManager.kt:244-283).
5. `mute` sets the muted flag optimistically before sending (`updateForceMute` per session) and skips participants already in the target state (jicofo:.../ColibriV2SessionManager.kt:285-325).
6. `getBridges` returns only operational bridges, with participant count, visitor flag, and the session's `recentlyAddedEndpointCount` as `ConferenceBridgeProperties` for selection (jicofo:.../ColibriV2SessionManager.kt:538-551; Colibri2Session.kt:97).
7. `getOrCreateSession` creates a session keyed by relayId; if connects are desired but unhosted, the new session becomes `connectSession` and the connects go out in the create request (jicofo:.../ColibriV2SessionManager.kt:336-352).
8. Connects: one chosen session hosts the transcriber and, in `SINGLE_BRIDGE` mode, the translator; `PER_SOURCE` mode places a sender's translator connects on the sender's own session, chunked by `maxLanguagesPerConnect` with ids `translator-<sourceName>-<index>` (jicofo:.../ColibriV2SessionManager.kt:386-444, 83-99, 471-494; jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt:66-69, 93-98).
9. `connectsDesired` is true with a transcriber URL or with a translator URL plus non-empty requests; desired does not mean signaled (jicofo:.../ColibriV2SessionManager.kt:410-427). Text-translation languages are stored sorted so equal sets produce no delta (jicofo:.../ColibriV2SessionManager.kt:372-383). Changing to a different transcriber URL is rejected (jicofo:.../ColibriV2SessionManager.kt:362-365). Transcriber URL params are URL-encoded and appended to the resolved URL (jicofo:.../ColibriV2SessionManager.kt:496-505).
10. `doAllocate` runs under `syncRoot`: it rejects duplicate participants, selects a bridge (with version pinning), rejects a new bridge when Octo is disabled or a bridge lacks a relayId, creates or reuses the session, sends the allocation request, registers the participant, and then either connects the new session into the mesh or signals the endpoint to the other sessions' relays (jicofo:.../ColibriV2SessionManager.kt:592-666).
11. The response wait happens outside the lock, then re-takes it; responses for a session or participant already removed throw with `removeBridge=false` (jicofo:.../ColibriV2SessionManager.kt:667-697).
12. On an allocation error with `removeBridge=true`, the manager removes the whole session and fires `bridgeRemoved`, which makes the conference re-invite all affected participants (jicofo:.../ColibriV2SessionManager.kt:709-713; JitsiMeetConferenceImpl.java:3172-3178).
13. `handleResponse` error taxonomy: timeout and wrong response type mark the bridge non-operational; `bad_request` does not flag or re-invite; `item_not_found` with `conference_not_found` throws `ColibriConferenceNotFoundException`, otherwise no re-invite; `conflict` without a Colibri2 reason re-invites, `conference_already_exists` throws `ConferenceAlreadyExistsException`, other bridge conflicts re-invite; `service_unavailable` with `graceful_shutdown` sets `isInGracefulShutdown`, otherwise non-operational (jicofo:.../ColibriV2SessionManager.kt:733-824). This implements docs/02-media-plane.md#8 item 8.
14. On success of a created session, feedback sources are parsed and stored; the endpoint transport and SCTP port are validated (SCTP requested implies port present) and returned in a `ColibriAllocation` (jicofo:.../ColibriV2SessionManager.kt:826-844).
15. `sessionFailed` (called by the session after a fatal send error, with 15 s timeouts in mind) removes the session if that instance is still active (jicofo:.../ColibriV2SessionManager.kt:847-854).
16. ICE restart guards: `endpointIceRestarted` drops unknown endpoints, transports with no `ice-generation` (bridge kept its Agent; counted `notNeeded`), and stale generations; the first accepted generation updates `lastRelayedIceGeneration` and fires the event outside the lock (jicofo:.../ColibriV2SessionManager.kt:856-901). `endpointIceRestartFailed` (bridge answered without a transport) escalates to a re-invite (jicofo:.../ColibriV2SessionManager.kt:903-912).
17. `stampIceGeneration` tags the participant's transport answer with the outstanding restart generation when the endpoint did not echo it; only the first credentials of a round are tagged (jicofo:.../ColibriV2SessionManager.kt:987-1033).
18. `updateParticipant` stamps the ICE generation, updates the local session unless suppressed, and fans `updateRemoteParticipant` out to other sessions when sources changed (jicofo:.../ColibriV2SessionManager.kt:954-985). `setRelayTransport` routes a relay transport to the peer session, ignoring stale sessions and relays (jicofo:.../ColibriV2SessionManager.kt:1080-1100).

## Rust design

One `ColibriV2SessionManager` actor per conference, replacing the single `syncRoot` monitor: a struct holding `HashMap<Option<String>, Arc<Colibri2Session>>`, `HashMap<String, Arc<ParticipantInfo>>`, and the per-session participant lists, owned by a `tokio::sync::Mutex` or a single owning task with an mpsc command channel. Keep upstream's critical lock discipline as the invariant: build and send under the lock, `await` the response outside it (fact 11). Allocation returns `Result<ColibriAllocation, AllocError>` where `AllocError` mirrors the exception taxonomy of [[jicofo:.../Exceptions.kt]] with an explicit `remove_bridge` flag. Events become an enum streamed over a `tokio::sync::mpsc` to the conference task, replacing `AsyncEventEmitter`; the conference side keeps fact 1's "re-evaluate, do not trust the argument" pattern. Port facts 16-17 unchanged: they are the wire-visible ICE restart behavior. The connects engine (facts 7-9) keeps `ConnectSpec` ([[jicofo:.../ConnectSpec.kt]]) as the desired-state type and uses `sameAs` for deltas. Bridge counters (`endpointAdded`/`endpointsRemoved`) stay on the `Bridge` type ([[jicofo:.../Bridge.kt]]). Spans (`colibri.allocate`, `colibri.update-participant`) map to `tracing` spans.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Await a per-request oneshot instead of thread-blocking `stanzaCollector.nextResult()` (jicofo:.../ColibriV2SessionManager.kt:673-679) | No pooled thread parked per in-flight allocation; 15 s timeouts stop pinning threads | low | docs/10 section 5 item 3: blocking waits move off the hot path; gate M5 (500 joins/s) multiplies concurrent allocations |
| Cache or incrementally maintain the `getBridges()` selection map (jicofo:.../ColibriV2SessionManager.kt:538-551) | Removes a map rebuild per allocation under the manager lock | medium | Section 5 item 1: per-message allocations under a global lock; join storms serialize on it |
| Keep upstream's volatile `lastHasConnects` as a lock-free read (jicofo:.../ColibriV2SessionManager.kt:158-164) | Member-join path stays off the manager lock | low | Section 5 item 3: preserve an existing upstream optimization |
| Bound concurrent in-flight allocations per conference | Predictable memory and task usage during mass re-invite after a bridge failure | low | Section 5 item 5: unbounded concurrent IQ waits are what breaks first at 10x |

No section 2 packet-path technique (S1-S9) applies: this file never touches media. The blocking-collector replacement for non-allocation requests lives in [[jicofo:.../Extensions.kt]] and is already counted in the session record ([[jicofo:.../Colibri2Session.kt]]); do not double-count it here.

## Tests and fixtures

Port all four suites in `tests_to_port`: they cover allocation success and each error branch, transcription and translation connect placement (both modes), and ICE restart handling, against fake XMPP connections. Required fixtures (`colibri2/`): the `conference-modified` success shape used by fact 14 (feedback sources, endpoint transport, SCTP), each error response of fact 13, and a `service_unavailable` + `graceful_shutdown` response. Fixtures also gate `risk: medium`.

## Open questions

1. The exact Smack collector reply timeout (the "15 s" is a code comment, not a configured constant) must be matched by the Rust timeout. Resolve by grepping jicofo/jicoco for `StanzaCollector` timeout configuration. Currently unverified. resolved: the '15 s' comment corresponds to reply-timeout = 15 seconds in reference.conf:157,186 applied via XmppProvider.kt:262-263 — the Rust timeout matches the configured value
2. Whether `removeParticipantInfosBySession` ordering (session removal before relay expiry, fact 4) is observable on the wire during bridge removal. Resolve while porting `ColibriV2SessionManagerTest` cascade cases. blocked: port-time cascade tests (ColibriV2SessionManagerTest) for the removal-order observability
