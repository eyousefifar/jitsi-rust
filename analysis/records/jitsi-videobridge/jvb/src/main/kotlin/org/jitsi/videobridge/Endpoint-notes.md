# Endpoint.kt — notes sidecar

Companion to `Endpoint.md`. This file holds per-line material that exceeds the record's line budget. All citations are `jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt` (short form `Endpoint.kt`) unless noted.

## 1. Construction and wiring order

1. `Conference.createLocalEndpoint` builds an `Endpoint` and calls `addLocalEndpoint` (Conference.java:867-889). The constructor takes `iceControlling`, `doSsrcRewriting`, `doMidDemux`, `visitor`, `supportsPrivateAddresses`, `diarize` (Endpoint.kt:115-139). These flags come from the colibri2 connect spec; the handler that maps them is `Colibri2ConferenceHandler`.
2. The `init` block subscribes to `conference.encodingsManager`, wires ICE and DTLS, and bumps `totalEndpoints`/`totalVisitors` metrics (Endpoint.kt:429-440).
3. Ownership graph: `Endpoint` owns one `Transceiver` (jitsi-media-transform), one `BitrateController`, one `EndpointMessageTransport`, one `IceTransport`, one `DtlsTransport`, optional `DcSctpHandler`/`DcSctpTransport` + `DataChannelStack`, `VideoSsrcCache` + `AudioSsrcCache`, one `BandwidthProbing`, and two bounded queues. It is the composition root for the per-endpoint media path.

## 2. Data path, receive direction

1. ICE data enters `IceTransport.IncomingDataHandler.dataReceived`. DTLS-looking bytes go to `dtlsTransport.enqueueBuffer` (which copies); everything else becomes an `UnparsedPacket` `PacketInfo` with `PacketOrigin.Routed` and enters `transceiver.handleIncomingPacket` (Endpoint.kt:470-484).
2. After the transceiver receive pipeline parses/decrypts, the terminal `ConsumerNode` calls `Endpoint.handleIncomingPacket` (Endpoint.kt:319-325). Visitors may emit only PLI/FIR; all other packets are returned to the pool (Endpoint.kt:846-857).
3. `conference.handleIncomingPacket(packetInfo)` then routes the packet into the conference (Endpoint.kt:856). `PotentialPacketHandler.wants` gates that fan-out per destination (Endpoint.kt:1005-1034).

## 3. Data path, send direction

1. `Conference` calls `Endpoint.send(packetInfo)` (the `PotentialPacketHandler` contract), which forwards into `transceiver.sendPacket` (Endpoint.kt:949).
2. `rtpSender.preProcesor = ::preProcess` runs per outgoing packet inside the sender pipeline (Endpoint.kt:329). `preProcess` applies `bitrateController.transformRtp` (source projection), then SSRC rewriting for video, audio, and RTCP SR (Endpoint.kt:337-367). `videoSsrcs.rewriteRtp(packet, start)` is passed `start = packet !is ParsedVideoPacket || (isKeyframe && isStartOfFrame)` (Endpoint.kt:346-349).
3. When ICE becomes writable, the transceiver's outgoing handler is set to enqueue into `outgoingSrtpPacketQueue`; the DTLS handshake starts on the IO pool at the same moment (Endpoint.kt:486-495).
4. `doSendSrtp` drains the queue: `iceTransport.send(buffer, offset, length)`, `PacketTransitStats.packetSent`, `ByteBufferPool.returnBuffer` (Endpoint.kt:613-625). The queue error handler counts drops and exceptions into Prometheus counters `srtp_send_queue_dropped_packets` and `srtp_send_queue_exceptions` (Endpoint.kt:1182-1203).

## 4. Bandwidth estimation, probing, and constraints

1. `TransceiverEventHandlerImpl.bandwidthEstimationChanged` updates `latestBandwidth`, `bitrateController.bandwidthChanged`, and `bandwidthProbing.bandwidthEstimationChanged` (Endpoint.kt:1314-1320).
2. `BandwidthProbing` is registered on a shared static `RecurringRunnableExecutor` and disabled on expire (Endpoint.kt:369-380, 1158-1159). `sendProbing` delegates to `transceiver.sendProbing` and the allocator snapshot comes from `bitrateController.getStatusSnapshot` (Endpoint.kt:370-374).
3. `effectiveVideoConstraintsChanged` (from the BitrateController event handler) removes/adds source receivers on owning endpoints via `conference.findSourceOwner`, and in rewriting mode computes the active source list, pre-populating disabled-but-enabled-type sources into the SSRC cache while map space remains (Endpoint.kt:659-698). The unlocked `activeSources` read is safe because BitrateController serializes these calls (comment at Endpoint.kt:692).
4. `wantsStatsFrom` filters forwarded endpoint stats above `videobridge.stats-filter-threshold`: recent or ranked speakers and on-stage/selected or non-zero-constraint sources pass (Endpoint.kt:1039-1067).

## 5. Message transport lifecycle

1. `scheduleEndpointMessageTransportTimeout` fires 30 s after the DTLS handshake; it logs and increments `numEndpointsNoMessageTransportAfterDelay` when the transport is still down (Endpoint.kt:735-748).
2. `endpointMessageTransportConnected` resends full state: all max receiver constraints, forwarded sources, and all SSRC mappings (Endpoint.kt:638-643). This is the reconnect-state-resync invariant cited by SsrcCache.md.
3. `setInitialLastN` only applies before the first `ReceiverVideoConstraintsMessage` (`initialReceiverConstraintsReceived`, set in `setBandwidthAllocationSettings`) (Endpoint.kt:214-215, 896-899, 1172-1179). Consumed by the colibri2 `initial-last-n` handling (see [[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]).

## 6. Transports and SSE details

1. `setTransportInfo` collects DTLS fingerprints grouped by lowercased hash, applies cryptex gating (`cryptex = cryptex && extension.cryptex` only when `CryptexConfig.endpoint`), takes the `setup` attribute from the first fingerprint, then starts ICE connectivity establishment (Endpoint.kt:787-807).
2. `requestIceRestart` is make-before-break: a new ice4j Agent runs alongside the established one; the return value tells the caller what to signal (Endpoint.kt:809-820; IceTransport record holds the mechanism).
3. `describeTransport` merges ICE + DTLS descriptions and appends one `WebSocketPacketExtension` per colibri WebSocket URL built from the endpoint's `webSocketPassword` (Endpoint.kt:822-840). The password is stable for the endpoint lifetime because reconnects reuse the URL (Endpoint.kt:178-183).
4. SCTP: `createSctpConnection` starts `DcSctpTransport` only when `sctpConfig.enabled`; `SctpCallbacks.OnMessageReceived` deliberately defers parsing into `incomingDataChannelMessagesQueue` to avoid holding the SCTP socket lock (deadlock note at Endpoint.kt:1265-1270). `OnConnected` waits for the remote side to open the data channel (Endpoint.kt:1284-1296). The data-channel stack's send callback goes straight back into `sctpTransport.send` (Endpoint.kt:153-165).

## 7. Audio level and stats plumbing

1. `audioLevelReceived` calls `conference.levelChanged` on the same thread to avoid a thread switch per audio packet; the comment demands the conference audio-level code never blocks (Endpoint.kt:1304-1310).
2. The first positive RTT update unsubscribes the listener and seeds ICE stats via `iceTransport.updateStatsOnInitialRtt` (Endpoint.kt:298-306).
3. `updateStatsOnExpire` runs exactly once at expire: it folds transceiver counters into the shared `VideobridgeMetrics` (bytes, packets, keyframes, layering changes, active-video ms, keyframe-budget counters) and detects "ICE connected, DTLS failed" endpoints (Endpoint.kt:1074-1110).

## 8. Send SSRC allocation

1. `getNextSendSsrc` loops under `synchronized(sendSsrcs)`: random (masked to 31 bits, `0xFFFF_FFFFL`) or serial from 777000001, retrying on collision (Endpoint.kt:934-947, 405, 1238-1243). Random is on (`useRandomSendSsrcs = true`).
2. These SSRCs back the rewriting slots of SsrcCache (`SsrcRewriter.getNextSendSsrc` interface at SsrcCache.kt:251).

## 9. Expire sequence

`expire` is idempotent (`super.isExpired` guard, Endpoint.kt:1133-1137). Order: bitrateController expire, stats fold, transceiver stop/teardown, messageTransport close, SCTP stop, probing/connections-stats deregistration, encodingsManager unsubscribe, DTLS/ICE stop, queue close (Endpoint.kt:1133-1170). `shouldExpire` fails fast on ICE failure, then on 2 min without any activity since creation, then on `inactivityTimeout` without incoming activity (Endpoint.kt:954-983).
