# Conference.java — sidecar notes

Deep material for [[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]. Everything here cites `jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:<lines>` unless marked otherwise.

## 1. Concurrency model

Three locks and one flag coordinate everything:

| Guard | State | Protocol |
|---|---|---|
| `expired` (AtomicBoolean) | expiry flag | CAS false->true in `expire()` (748-753); fast-path checks in `handleColibriRequest` (396), `createLocalEndpoint` (876), `createRelay` (918), `endpointMessageTransportConnected` (1236) |
| monitor of `endpointsById` | endpoint map | `addEndpoints` checks `isExpired()` and inserts under the monitor (1189-1214); `expire()` takes the same monitor after setting the flag, so any insert that passed its check has completed (768-777) |
| monitor of `relaysById` | relay map | same pattern in `createRelay` (930-938) |
| `endpointsCacheLock` | snapshot list | `updateEndpointsCache` rebuilds the unmodifiable list under the lock (971-986); readers (`getLocalEndpoints`, `sendOut`) take the reference without the lock (1045-1048, 1382) |

The comment at 768-777 is the invariant contract: "Any new writer to these maps must follow the same pattern." The Rust port must keep this as a structural rule, not a convention.

## 2. The colibri request lifecycle

```
Videobridge.handleColibriRequest        (Videobridge.java:340-374)
  -> getOrCreateConference (create/expire semantics, Videobridge.java:376-416)
  -> conference.enqueueColibriRequest    (Conference.java:450-459)
     -> ColibriQueue (unbounded PacketQueue on IO_POOL, ColibriQueue.kt:33-46)
        -> handleColibriRequest          (Conference.java:386-439)
           expired? -> conference_not_found (396-403)
           colibri2Handler.handleConferenceModifyIQ (407)
           response callback (421); expire if requested (422)
```

Failure answers are always sent, never dropped: `releasePacket` answers `conference_not_found` for queued requests at close (ColibriQueue.kt:53-85), citing jitsi issue #2462 (an unanswered request makes jicofo mark the whole bridge dead; `conference_not_found` only re-invites one conference). The 100 ms processing-delay warning at 415-419 is the SLO signal for the control path.

## 3. The sendOut fan-out in detail

```
for each local endpoint (snapshot):
    skip source endpoint unless synthetic (1388-1391)
    if wants(): clone for previous handler, remember this one
for each relay (live map):
    if wants(): same
for each exporter handler:
    if wants() and not synthetic: same
send original to the last handler; else return buffer to pool (1427-1435)
```

Properties worth preserving:

- The last interested handler always gets the original `PacketInfo`; everyone else gets a clone (1374-1378). With `Bytes`, a clone is a refcount bump.
- `wants()` is delegated: `Endpoint.wants` gates on transport connectivity, accept flags, and `BitrateController.accept` for video (Endpoint.kt:1005-1035); `Relay.wants` additionally rejects packets whose `meshId` equals its own, which is the loop prevention for cascades (Relay.kt:968-990).
- Synthetic sources (bridge-generated translated audio) bypass self-echo suppression and export filtering, and are never fed back to the translator that produced them (1381-1391, 1413-1417).

## 4. PLI/FIR routing (the 1460-1500 block)

- PLI carries the media SSRC of the stream needing a keyframe; FIR carries the sender SSRC (1465-1467).
- If the requesting endpoint does SSRC rewriting, the bridge asks it to map the rewritten SSRC back to the owner (`unmapRtcpFbSsrc`, 1469-1482; Endpoint.kt:875).
- Otherwise a linear scan over all endpoints' received SSRCs finds the owner (1484-1488). The upstream TODO at 1486 admits a map would be better; `addEndpointSsrc` already maintains exactly that map (1264-1271).
- A target that is a `RelayedEndpoint` routes the feedback through its relay (1495-1498).
- The `pph == null` drop at 1500-1510 is not dead code: with 3+ bridges over Octo/relays, some PLI/FIR arrive whose target is also remote; forwarding them would loop.

## 5. Pre-emptive keyframe arithmetic

`maybeSendKeyframeRequest` (654-709):

1. Gather every on-stage source name of every endpoint except the new dominant speaker (662-668).
2. If none of those sources is a `CAMERA` type, everyone is in tile view, so no switch is coming: suppress and count the metric (686-691).
3. Otherwise schedule the request after `maxReceiverRtt(excluding speaker) - senderRtt + 10` ms (695-708). The 10 ms margin "reduces the risk of the keyframe arriving too early" (697). A `RelayedEndpoint` dominant speaker uses a hard-coded 100 ms RTT with a TODO (711-726).

The request itself is still subject to the per-endpoint `KeyframeRequester` budget and cost tracker ([jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]); this scheduler only decides *when* to ask.

## 6. Synthetic audio path (translated media)

`ExporterEventHandlerImpl.handleMediaEvent` (1719-1813):

- Resolve the named synthetic source through `AudioSubscriptionManager.findSyntheticSource`, not by scanning endpoints, because the manager's lock is authoritative for the synthetic-SSRC set used at routing time (1888-1899; AudioSubscriptionManager.kt:97).
- Drop media for removed sources silently (expected race) and unknown sources with a once-per-tag warning, via bounded LRU sets sized 1000 (248-267, 299-303).
- Build the RTP packet in a pooled buffer with `BYTES_TO_LEAVE_AT_START_OF_PACKET` headroom and zero the fixed header first, because pooled buffers are not zeroed (1756-1767).
- The endpoint id stays unset so `sendOut` does not treat the packet as the owner's own audio (1800-1806).
- `levelChanged` exempts synthetic sources from loudest-only drops and speech activity (1553-1558).
- Opus PT and the audio-level extension id are cached per conference, valid because the bridge never rewrites payload types or extension ids (1901-1947).

## 7. Rust notes carried from the record

- Snapshot lists via `ArcSwap` keep the per-packet read lock-free.
- The expiry handshake (flag + monitor) becomes: set `expired` under the map write lock, then drain.
- `conference_not_found` for every request accepted before expiry is a wire-visible behavior; test it in `ConferenceColibriQueueTest.kt`.
- The 20-second empty-conference grace and `shouldExpire` multi-mesh check (1343-1349) must match exactly or idle conferences will flap in a deployment.
