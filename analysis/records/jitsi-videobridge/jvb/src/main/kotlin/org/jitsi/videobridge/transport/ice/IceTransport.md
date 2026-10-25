---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt
lang: kt
loc: 1207
kind: source
priority: 0
target: bridge
subsystem: transport.ice
status: done
decision: adapt
risk: high
requirements: [R-mx-008]
touchpoints: [ice-udp, candidate]
rust_crates: [str0m, tokio, bytes, tracing]
perf_items: 3
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/transport/ice/IceTransportRestartTest.kt"]
fixtures_needed: ["ice/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceStatistics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt]]"
  - "[IceTransport-notes.md](IceTransport-notes.md)"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
---
## Purpose

`IceTransport` owns the ICE layer of one endpoint or relay transport. It creates an ice4j `Agent` with its single stream and component, applies the peer's credentials and candidates, tracks connectivity state, and hands received datagrams to the layers above. It also runs the bridge's peer-requested ICE restart as a make-before-break second Agent. The Rust port replaces ice4j with str0m (docs/07-rust-port-architecture.md#3.1), so this record extracts the observable behaviors: harvest timing, state and consent events, restart semantics, and stats fields — not the ice4j API shape.

## In the system

`Endpoint` constructs it in single-port mode (`useUniquePort=false`) at jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:186. `Relay` constructs it in unique-port mode at jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:214-221. `Endpoint.onTransportInfo` feeds it transport-info elements (Endpoint.kt:806) and `Colibri2ConferenceHandler` drives `requestIceRestart` from colibri2 `<transport ice-restart="true"/>` (jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:326). Received buffers are demultiplexed by the caller: DTLS-looking packets go to `DtlsTransport`, the rest to the transceiver (Endpoint.kt:469-482). `writeable` installs the SRTP send queue and starts the DTLS handshake (Endpoint.kt:485-496). Outbound DTLS and SRTP both call `send` (Endpoint.kt:525, 616). Config comes from `IceConfig`; harvesters from `Harvesters` (single-port UDP harvesters on `videobridge.ice.udp.port`, jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt:41-46). Consent feeds `PacketIOActivity.lastIceActivityInstant` (Endpoint.kt:504-506), which drives endpoint expiry.

## Behavior notes

Harvest and construction:

1. The initial Agent, one media stream named "stream", and one component are created eagerly in the constructor. Candidate harvest runs synchronously inside component creation; a bind failure surfaces as `IllegalStateException("Failed to create the initial ICE Agent")` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt:241-271).
2. Every Agent is created with: the `controlling` role from the constructor, consent freshness on (`performConsentFreshness=true`), the nomination strategy from `videobridge.ice.nomination-strategy`, and the keep-alive strategy from `videobridge.ice.keep-alive-strategy` (IceTransport.kt:257-264; config keys at jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt:44-67).
3. `useUniquePort=false` (endpoints): the Agent gets the shared single-port harvesters, and received data arrives by push callback (IceTransport.kt:121-129, 1002-1004). `useUniquePort=true` (relays): the Agent binds dynamic ports and this class runs its own blocking receive loop (IceTransport.kt:661-665, 726-764).
4. Single-port receive: each datagram is delivered to `incomingDataHandler`; with no handler, the packet is counted as dropped and its buffer returned to the pool (IceTransport.kt:305-312).
5. Unique-port receive: one reused 1500-byte datagram buffer; each packet is copied into a pooled buffer with RTP headroom (`BYTES_TO_LEAVE_AT_START_OF_PACKET`) plus tail room, and carries its receive timestamp (IceTransport.kt:726-753).
6. Local candidates are advertised lazily by `describe()`, which reads them at call time. Private addresses (site-local IPv4 or `fc00::/7` IPv6) are omitted unless `advertisePrivateAddresses` (per-transport) or `videobridge.ice.advertise-private-candidates` (global) is set; a private related address is masked to `0.0.0.0:9`. An `rtcp-mux` child is always added (IceTransport.kt:827-857, 1165-1207).

Connectivity establishment:

7. `startConnectivityEstablishment` sets the remote ufrag and password, then defers the actual start until the transport info carries at least one usable remote candidate, or until credentials alone are known (`ufrag`+`pwd` without candidates also starts ICE) (IceTransport.kt:332-415).
8. Remote candidates are sorted host < reflexive < relayed before creation; candidates of the wrong agent generation are skipped; non-literal IPs (hostnames) are skipped unless `videobridge.ice.resolve-remote-candidates`; unreachable pairs (protocol/family mismatch via `TransportUtils.canReach`) are skipped (IceTransport.kt:863-911).
9. Updates arriving while the agent is RUNNING with no candidates are ignored; with candidates they update the checklists live (IceTransport.kt:372-393).

State, consent, and expiry (the str0m port must reproduce these observables):

10. `writeable` fires once, on the first candidate-pair validation — usually before `connected` (IceTransport.kt:148-152, 981-991).
11. `connected` fires once when the agent reaches COMPLETED; if the selected pair has a relayed candidate on either side, `ice_succeeded_relayed` also increments (IceTransport.kt:933-953).
12. `failed` fires once when the state reaches FAILED, or transitions RUNNING→TERMINATED (an agent freed before starting) (IceTransport.kt:955-964, 1148-1159).
13. Consent freshness changes on the selected pair fire `consentUpdated(timestamp)` — only from the bundle currently sent on (IceTransport.kt:981-999). The consumer chain: `transceiver.packetIOActivity.lastIceActivityInstant = time` (Endpoint.kt:504-506); `lastIncomingActivity = latest(lastRtp, lastIce)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt:56-57); `Endpoint.shouldExpire` returns true when ICE failed, or when inactivity exceeds `videobridge.epade.inactivity-timeout`, or when no activity ever arrived within the endpoint timeout (Endpoint.kt:950-981). So consent expiry is what keeps a silent-but-alive endpoint alive, and its loss is what expires the endpoint.
14. `send` always uses the established bundle — during a restart the pending agent only runs checks, media never moves to it before cutover (make-before-break) (IceTransport.kt:769-783). An IO error becomes a `RuntimeException`; sends after `stop` count as dropped (IceTransport.kt:776-782).
15. `stop` cancels the restart/transition tasks and frees current, pending, and retiring agents (IceTransport.kt:785-805).

ICE restarts (summary; full machine in [IceTransport-notes.md](IceTransport-notes.md)):

16. `requestIceRestart` returns `STARTED` (new agent, caller signals the new transport with the next `ice-generation`), `KEEP_EXISTING` (transport not established; signal unchanged), or `UNAVAILABLE` (restarts disabled, non-positive `videobridge.ice.restart.timeout`, transport stopped, or agent creation failed; caller signals nothing so the peer falls back to a full re-invite) (IceTransport.kt:64-83, 447-542).
17. Generations start at 1; the initial bundle carries no `ice-generation` attribute. Only a pending restart's credentials get the generation stamped in `describe()`, because the peer rejects a generation that is not newer than the last one it saw (IceTransport.kt:226-239, 841-851).
18. A generation-tagged transport update while a restart is pending applies the peer's new credentials and starts the pending agent's checks (once only); untagged updates always go to the established agent (IceTransport.kt:338-357, 551-614).
19. If the new agent connects, `cutOver` swaps it in and keeps the old agent answering on its socket for `videobridge.ice.restart.transition-window`; packets are routed to old or new agent by the peer's source address, not by ufrag (ice4j single-port demux) (IceTransport.kt:616-699).
20. A restart that fails or times out (`videobridge.ice.restart.timeout`) is abandoned; the established agent stays and the transport does not fail (IceTransport.kt:701-724).

Stats and metrics:

21. `getDebugState` exposes: `keepAliveStrategy`, `nominationStrategy`, `advertisePrivateCandidates`, `closed`, `iceWriteable`, `iceConnected`, `iceFailed`, `localUfrag`, `iceGeneration`, `restartPending` (+ `pendingIceGeneration`, `pendingLocalUfrag`, `pendingChecksStarted`), and packet counters `num_packets_received`, `num_incoming_packets_dropped_no_handler`, `num_packets_sent`, `num_outgoing_packets_dropped_stopped` (IceTransport.kt:807-825, 1099-1111).
22. Registered counters: `ice_failed`, `ice_succeeded`, `ice_succeeded_relayed`, `ice_restarts_started`, `ice_restarts_rejected`, `ice_restarts_not_established`, `ice_restarts_agent_creation_failed`, `ice_restarts_succeeded`, `ice_restarts_superseded`, `ice_restarts_failed`. Every started restart ends in succeeded, superseded, or failed; abandoned-without-failure does not imply endpoint loss (IceTransport.kt:1010-1096).
23. The first RTCP-measured RTT is recorded once per transport into `IceStatistics`, bucketed by harvester name: `host`, the mapping harvester's name, or `other` (IceTransport.kt:968-979; Endpoint.kt:295-305).

## Rust design

ice4j is replaced by str0m's ICE implementation (docs/07 section 3.1; analysis/STATE.md: ice4j is `crate` mode — extract protocol behaviors, not code). What is ported is this file's orchestration, not its API calls.

- `bridge::transport` (R-ar-010: the only module touching str0m types) gets `IceTransport { current: IceAgentSlot, pending: Option<IceAgentSlot>, retiring: Option<IceAgentSlot>, restart_generation: u32, flags... }` mirroring the current/pending/retiring bundle triple and the `restartLock` discipline as a plain per-transport task; no shared locks (S3).
- Each slot owns its str0m `IceAgent` with rotated local credentials per restart (RFC 8445 section 9 semantics, cited at IceTransport.kt:420-426). The restart state machine (facts 16-20) is plain logic and ports as-is; `IceTransportRestartTest` is its acceptance gate.
- Demultiplexing moves home: ice4j routed single-port packets to the owning agent by source address (IceTransport.kt:620-626, 431-438). In Rust the single-port UDP socket layer (R-mx-008) owns that map: unknown source → current agent first, then pending, then ufrag parse. This is the highest-risk new code; the transition-window behavior (old agent answers old-source checks) must survive.
- Events become an enum (`Writable`, `Connected`, `Failed`, `ConsentUpdated(Instant)`) delivered on the endpoint task; the consent→expiry chain (fact 13) is preserved by writing the same `last_ice_activity` timestamp into the endpoint activity tracker.
- Harvest: str0m gathers host candidates from the sockets we hand it; the observable to keep is fact 1 (construction either yields usable candidates or fails fast) and fact 6 (private-candidate filtering at describe time).
- Stats: same debug-state JSON keys and Prometheus counter names (facts 21-22), so dashboards keep working; RTT bucketing delegates to the IceStatistics port.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this file sits on the per-packet path in unique-port mode and owns the single-port hand-off in endpoint mode.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Unique-port receive: parse str0m packets in place inside pooled buffers; drop the DatagramPacket->pool copy (upstream copies every packet, IceTransport.kt:743-753) | One copy per relay packet removed | low | S1/S4: the 1500-byte datagram copy is pure overhead; a pooled `BytesMut` read target makes it zero |
| Single-port socket: `recvmmsg` batch reads with source-address demux in the same pass | 2-5x packet-rate headroom (typical; verify) | medium | S2: one syscall per packet is the first bottleneck at 100+ endpoints; batch amortizes it |
| Consent and state events delivered on the endpoint task, no `synchronized` blocks on the packet path | Removes lock traffic between ICE threads and media threads | low | S3: upstream already uses atomics/volatile for state (IceTransport.kt:153-175); a single-owner task model has no locks at all |

At 10x scale what breaks first: the per-packet source-address demux map lookup and syscall rate on the single-port socket — hence rows 2 and 3.

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/transport/ice/IceTransportRestartTest.kt` (Kotest ShouldSpec, 406 lines): before-establishment update handling, KEEP_EXISTING, no-generation describe, STARTED with generation stamping, send-on-established until cutover, deferred checks until peer credentials, duplicate-request re-describe, and timeout/supersede paths — driven through fake agents and a fake scheduler. Fixtures (`ice/`): a STUN binding-request/consent exchange trace and a transport-info element sequence (initial, trickle, restart-tagged with `ice-generation`). Risk is high, so these fixtures plus the test are the review gate.

## Open questions

1. Does str0m expose credential rotation and a second concurrent agent per socket the way this file needs (facts 16-19)? resolved: yes — `IceAgent::ice_restart(local_credentials, keep_local_candidates)` performs credential rotation (reference/str0m/crates/is/src/agent.rs:988-996), `set_local_credentials`/`set_remote_credentials` exist (agent.rs:414, 527), and `accepts_message` is explicitly documented for multiplexing multiple ICE agents over one shared UDP socket (agent.rs:1057-1061), so no webrtc-rs fallback is needed for these facts.
2. The exact ice4j consent-freshness interval (RFC 7675 timing) is set inside ice4j, not this file; the str0m equivalent must be measured against stock clients. Resolve with a live consent-timing capture in `fixtures/ice/`. blocked: static finding is that str0m has no RFC 7675 consent timer — it uses a Chrome-style STUN retransmit ladder (`StunTiming` defaults: initial_rto 250 ms, 9 retransmits, max_rto 3000 ms vs libwebrtc's 8000, reference/str0m/crates/is/src/stun.rs:12, 64-71; configurable via set_initial_stun_rto/set_max_stun_rto/set_max_stun_retransmits, agent.rs:428-465) — but matching it to ice4j's client-visible timing needs the live capture, which does not exist yet.
3. `ice-generation` is not yet listed in docs/04-protocol-reference.md's transport element row. blocked: the fix is an edit to docs/04 section 5, which is outside the analysis/records/ scope — orchestrator task per the docs/04 gap rule.
