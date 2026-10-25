# STATE — Analysis Run

Updated 2026-10-23T00:36:30+00:00 by tools/build_worklist.py.

## Progress

- In-scope files: **1668**
- done: **1668** / doing: **0** / todo: **0** / skipped: **0**
- Complete: **100.0%**

### By rust target

- `bridge`: 574/574 records done
- `client`: 248/248 records done
- `focus`: 228/228 records done
- `protocol`: 233/233 records done
- `recorder`: 124/124 records done
- `shared`: 59/59 records done
- `sip`: 118/118 records done
- `xmpp`: 84/84 records done

## Crate-level research notes (no per-file records)

- `prosody` (crate): XMPP server oracle. Study MUC/disco/s2s behavior, not per-file port.
- `ice4j` (crate): Java ICE library. Extract protocol behaviors (consent, nomination), not code.
- `jitsi-srtp` (crate): C/OpenSSL SRTP. Replaced by str0m/ring; extract profile table only.
- `dcsctp4j` (crate): JNI dcsctp wrapper. Replaced by str0m/webrtc-rs SCTP.
- `rustdesk` (exclude): Transport lessons distilled in docs/09. Grep locally when a record needs a pattern.
- `str0m` (exclude): Media core dependency. Read when designing bridge::transport.
- `webrtc` (exclude): webrtc-rs dependency reference.
- `xmpp-rs` (exclude): XML/XMPP parsing reference for the protocol and xmpp crates.
- `react-native-nitro-modules` (exclude): Nitro framework. Used by the client workstream (docs/05).
- `react-native-webrtc` (exclude): Client WebRTC engine. Used by the client workstream (docs/05).

## Batch log (append-only, written by the analysis loop)

Format: `<date> | batch <n> | <files in> | <files done> | <notes>`.

2026-10-15 | batch 0 (pilot) | 3 in | 3 done | jvb ResumableStreamRewriter, xmpp-ext ConferenceIq, jicofo Colibri2Session; format validated against docs/11
2026-10-20 | batch 1 (wave 1) | 10 in | 10 done | jicofo bridge core (JvbDoctor..IntraRegion); review PASS after fixes
2026-10-20 | batch 2 (wave 1) | 10 in | 10 done | jicofo strategies + colibri v1; review PASS
2026-10-20 | batch 3 (wave 1) | 5 in | 5 done | jicofo colibri2 cluster (V2SessionManager 1127 loc); review PASS
2026-10-20 | batch 4 (wave 1) | 3 in | 3 done | jicofo conference core (JitsiMeetConferenceImpl 3255 loc + notes sidecar); review PASS
2026-10-20 | batch 5 (wave 2) | 4 in | 4 done | jvb codec depacketizers (h264 dead-code drop, vp8/vp9 hot path); review PASS
2026-10-20 | batch 6 (wave 2) | 8 in | 8 done | jvb remotebitrateestimator core; review PASS (1 backlink fixed in RBEST)
2026-10-20 | batch 7 (wave 2) | 5 in | 5 done | jvb RBEST/SSBE/PacketTransformer (2 dead-code drops); review PASS
2026-10-20 | batch 8 (wave 2) | 12 in | 12 done | jvb nlj core (PacketInfo, desc/layer model, RtpReceiver/Impl, RtpSender); review PASS
2026-10-20 | batch 9 (wave 3) | 8 in | 8 done | jvb nlj tail (Transceiver, RtpSenderImpl); review PASS after backlink/citation fixes
2026-10-20 | batch 10 (wave 3) | 10 in | 10 done | jvb dtls stack (str0m/ring swap extraction, 1 dead-code drop); review PASS
2026-10-20 | batch 11 (wave 3) | 11 in | 11 done | jvb format + rtcp handlers (KeyframeRequester risk-high); review PASS after fixes
2026-10-20 | batch 12 (wave 3) | 9 in | 9 done | jvb rtp packet types + ClassicTransportCcEngine; review PASS after fixes
2026-10-20 | batch 13 (wave 4) | 6 in | 6 done | jvb legacy bwe + rtcp/rtp tail; review PASS
2026-10-20 | batch 14 (wave 4) | 10 in | 10 done | jvb bwe2 part 1 (AimdRateControl2, DelayBasedBwe); review PASS
2026-10-20 | batch 15 (wave 4) | 8 in | 8 done | jvb bwe2 GoogCC core (NetworkController 817 loc + notes); review PASS after fixes
2026-10-20 | batch 16 (wave 4) | 8 in | 8 done | jvb bwe2 loss/probe (LossBasedBweV2 1169 loc + notes); review PASS after fixes
2026-10-20 | batch 17 (wave 5) | 9 in | 9 done | jvb codec parsers (av1/vp8/vp9, 19 vp9 vectors); review PASS after count fix
2026-10-20 | batch 18 (wave 5) | 11 in | 11 done | jvb srtp + stats; review PASS
2026-10-20 | batch 19 (wave 5) | 10 in | 10 done | jvb transform core (Node 576 loc); review PASS after fixes
2026-10-20 | batch 20 (wave 5) | 8 in | 8 done | jvb pcap/debug/parse nodes (3 dead-code drops); review PASS after fixes
2026-10-20 | batch 21 (wave 6) | 9 in | 9 done | jvb incoming nodes 1 (BitrateCalculator, trackers); review PASS
2026-10-20 | batch 22 (wave 6) | 6 in | 6 done | jvb incoming nodes 2 (VideoParser, TccGenerator); review PASS after fixes
2026-10-20 | batch 23 (wave 6) | 9 in | 9 done | jvb outgoing nodes (ProbingDataSender risk-high); review PASS after fixes
2026-10-20 | batch 24 (wave 6) | 12 in | 12 done | jvb util layer (2 dead-code drops; resetAt resolved to jvb cc callers); review PASS after fixes
2026-10-20 | batch 25 (wave 7) | 15 in | 15 done | jvb util tail + estimator configs (3 drops, TimeExpiringCache dead); review PASS after fixes
2026-10-20 | batch 26 (wave 7) | 7 in | 7 done | jvb cc projection core + VP8 ctx (VP8ASC risk-high, 1208-line oracle test); review PASS
2026-10-20 | batch 27 (wave 7) | 6 in | 6 done | jvb VP8 frame map/projection/filter + ColibriWebSocket + BandwidthProbing; review PASS
2026-10-20 | batch 28 (wave 7) | 9 in | 9 done | jvb cc/allocation (BandwidthAllocator, SingleSourceAllocation); review PASS after Endpoint.kt:292 fixes
2026-10-20 | note | - | - | docs/04 gap flagged: colibri-relay-ws touchpoint (ColibriWebSocketService.kt:109) not yet named in docs/04 tables — add at doc-update pass; keepalive-ping inversion (ColibriWebSocket.java:145-146 vs reference.conf comment) recorded as open question, parity-first
2026-10-21 | batch 29 (wave 8) | 6 in | 6 done | jvb cc av1 cluster (Av1DD projection ctx 694 loc); review PASS (orchestrator inline: internalTargetDt dead-write verified)
2026-10-21 | batch 30 (wave 8) | 8 in | 8 done | jvb cc vp9 cluster + cc configs (flagged defaults resolved: 5s / 360px / 30fps); review PASS
2026-10-21 | batch 31 (wave 8) | 8 in | 8 done | jvb colibri2 handler (597 loc) + dcsctp/sctp + DtlsTransport + IceStatistics; review PASS (ICE-restart refusal claim verified vs Colibri2ConferenceHandler.kt:335-339)
2026-10-21 | batch 32 (wave 8) | 5 in | 5 done | jvb IceTransport (1207 loc + notes) + websocket service/config; review PASS (password-vs-ICE-pwd docs/04:105 contradiction verified; URL shapes verified)
2026-10-21 | note | - | - | wave-8 review run inline by orchestrator (subagent quota exhausted until 2026-10-25); global reciprocity sweep: 5 true backlinks added, 8 covered by body links; docs/04 updates flagged: websocket password is NOT the ICE pwd (docs/04:105 wrong), colibri-relay-ws + ice-generation missing from docs/04
2026-10-21 | batch 33 (wave 9) | 9 in | 9 done | vendored rtp/ core + extensions (Packet.kt replace-decision; 4 drops); review PASS after fixes
2026-10-21 | batch 34 (wave 9) | 10 in | 10 done | vendored rtp/ rtcp core (SDES offset defect + unsigned-24 cumulative-lost recorded); review PASS after fixes
2026-10-21 | batch 35 (wave 9) | 11 in | 11 done | vendored rtp/ rtcp feedback family (TCC codec, CCFB dead path verified); review PASS after fixes
2026-10-21 | batch 36 (wave 9) | 11 in | 11 done | vendored rtp/ RtpPacket/RtpHeader + header extensions (Av1DD codec 936 loc + notes); review PASS after fixes
2026-10-21 | batch 37 (wave 10) | 7 in | 7 done | vendored rtp/util (BitReader/BitWriter/RtpUtils full boxes, 2 drops); review PASS after fixes
2026-10-21 | batch 38 (wave 10) | 9 in | 9 done | colibri2 wire model part 1 (docs/04:63 endpoint-attr staleness flagged); review PASS after fixes
2026-10-21 | batch 39 (wave 10) | 9 in | 9 done | colibri2 wire model part 2 (MediaSource/Transport risk-high, fixture-gated); review PASS after fixes
2026-10-21 | batch 40 (wave 10) | 12 in | 12 done | jingle wire part 1 (Encryption addCrypto latent bug recorded; Candidate ordering = wire-adjacent); review PASS after fixes
2026-10-21 | note | - | - | docs/04 updates flagged: endpoint attribute row stale (muc-role/diarize vs visitor/ready/ice-controlling); DefaultPacketExtensionProvider child-drop = R-pr-003 upstream behavior
2026-10-21 | batch 41 (wave 11) | 14 in | 14 done | jingle part 2 (IceUdpTransport pivot, JingleIQ/provider/factory); review PASS after fixes
2026-10-21 | batch 42 (wave 11) | 17 in | 17 done | jingle part 3 (RtpDescription parse-bug recorded; 2 legacy drops); review PASS after fixes
2026-10-21 | batch 43 (wave 11) | 5 in | 5 done | colibri2 Connect/Connects/InitialLastN + JSON pair (framing corrected: REST path, not bridge channel); review PASS after fixes
2026-10-21 | batch 44 (wave 11) | 10 in | 10 done | lib-jitsi-meet part 1 (JitsiConference 5451 loc + notes, BridgeChannel colibriClass catalog); review PASS after fixes
2026-10-21 | note | - | - | docs/04 gap: BridgeChannel colibriClass catalog (SyntheticSourceSendingChangeEvent, SenderSourceConstraints) newer than docs/04 inventory — add at doc-update pass
2026-10-21 | batch 45 (wave 12) | 5 in | 5 done | meet RTC tail (TraceablePeerConnection 3043 loc + notes, TPCUtils 995); review PASS after fixes
2026-10-21 | batch 46 (wave 12) | 8 in | 8 done | meet xmpp A-J (ChatRoom 2844 loc + notes); review PASS after fixes
2026-10-21 | batch 47 (wave 12) | 11 in | 11 done | meet xmpp J-S (JingleSessionPC 3160 loc + notes, SignalingLayerImpl); review PASS after fixes
2026-10-21 | batch 48 (wave 12) | 12 in | 12 done | meet xmpp tail (XmppConnection, xmpp.ts 1431 + notes; 3 drops); review PASS after fixes
2026-10-21 | note | - | - | ALL P0 FILES DONE (427/427). docs/04 updates flagged: ice-generation jitsi extension (transport-info attr) not in XEP-0166/docs/04
2026-10-21 | batch 49 (wave 13) | 12 in | 12 done | jibri core (JibriManager, XmppApi 528, Main, HTTP APIs); review PASS after fixes
2026-10-21 | batch 50 (wave 13) | 12 in | 12 done | jibri ffmpeg machine + config/error/health/metrics (metric names = parity surface); review PASS after fixes
2026-10-21 | batch 51 (wave 13) | 12 in | 12 done | jibri selenium (CDP-replaces-WebDriver decision; page objects = JS-probe behavior contracts); review PASS after fixes
2026-10-21 | batch 52 (wave 13) | 12 in | 12 done | jibri status-check tail + service layer (FileRecordingJibriService risk-high); review PASS after fixes
2026-10-21 | batch 53 (wave 14) | 10 in | 10 done | jibri services/sinks/SIP gateway (pjsua exit-code map, DTMF FIFO); review PASS after fixes
2026-10-21 | batch 54 (wave 14) | 10 in | 10 done | jibri status model + subprocess layer; review PASS after fixes
2026-10-21 | batch 55 (wave 14) | 10 in | 10 done | jibri process utils (ProcessWrapper SIGINT:49 verified; Tail EOF-null, Tee mangling quirks recorded); review PASS after fixes
2026-10-21 | batch 56 (wave 14) | 10 in | 10 done | jibri util tail + webhooks (autoscaler JSON parity gate); review PASS after fixes
2026-10-21 | note | - | - | jibri complete (88/88). docs/04 gap: RTMP/SIP touchpoints have no docs/04 elements — add at doc-update pass
2026-10-21 | batch 57 (wave 15) | 12 in | 12 done | jxe health + jibri wire models (JibriIq 781 loc risk-high); review PASS after fixes
2026-10-21 | batch 58 (wave 15) | 15 in | 15 done | jxe jitsimeet wire part 1 (ConferenceProperties, ConferenceIqProvider); review PASS after fixes
2026-10-21 | batch 59 (wave 15) | 18 in | 18 done | jxe jitsimeet wire part 2 (LoginUrl namespace-is-ConferenceIq correction; legacy extensions marked); review PASS after fixes
2026-10-21 | batch 60 (wave 15) | 12 in | 12 done | lib-jitsi-meet e2ee (OlmAdapter 1362 + notes; olm-over-MUC protocol extracted; utils drop); review PASS after fixes
2026-10-21 | note | - | - | docs/04 gap: jitsi-participant-metadata presence + jitsi_participant_e2ee dotted children not in docs/04 tables
2026-10-21 | batch 61 (wave 16) | 12 in | 12 done | jicofo-common log/brewery/source model (BaseBrewery 425, VCSM 358); review PASS after fixes
2026-10-21 | batch 62 (wave 16) | 12 in | 12 done | jicofo-common xmpp infra + JingleSession (XmppProvider 412 risk-high); review PASS after fixes
2026-10-21 | batch 63 (wave 16) | 11 in | 11 done | jicofo muc (ChatRoomImpl 906 + notes) + auth authority (531 + notes); review PASS after fixes
2026-10-21 | batch 64 (wave 16) | 12 in | 12 done | jicofo conference periphery (JibriSession 1050 + notes, ParticipantInviteRunnable 497); review PASS after fixes
2026-10-21 | batch 65 (wave 17) | 14 in | 14 done | jicofo conference/jibri family (Participant 589 risk-high, JibriDetector); review PASS after fixes
2026-10-21 | batch 66 (wave 17) | 13 in | 13 done | jicofo IQ handlers + visitors (2 upstream bugs recorded: unsent conflict error, unhandled promotion IQs); review PASS after fixes
2026-10-21 | batch 67 (wave 17) | 10 in | 10 done | jxe P1 tail (visitors wire family, focusjid Smack round-trip gap recorded); review PASS after fixes
2026-10-21 | batch 68 (wave 17) | 10 in | 10 done | jigasi part 1 (JvbConference 2907 + notes; per-call XMPP account model); review PASS after fixes
2026-10-21 | batch 69 (wave 18) | 12 in | 12 done | jigasi SIP gateway (SipGatewaySession 1802 + notes; dial-out-on-live=false corrected in review); review PASS after fixes
2026-10-21 | batch 70 (wave 18) | 12 in | 12 done | jigasi osgi shims (3 drops) + REST contract (HandlerImpl routes verified); review PASS after fixes
2026-10-21 | batch 71 (wave 18) | 9 in | 9 done | jigasi SIP JSON protocol + sounds + stats (Statistics metric names parity); review PASS
2026-10-21 | batch 72 (wave 18) | 13 in | 12 done + 1 invalid-entry skip | jigasi transcription engine (5 upstream bugs recorded incl. Google addSpeechContexts no-op); review PASS after fixes
2026-10-21 | note | - | - | docs gap: no transcription requirement IDs in docs 02-07 registries (4 records carry empty requirements + comment); invented R-fa-* IDs rejected at lint
2026-10-21 | batch 73 (wave 19) | 13 in | 13 done | jigasi transcription data model + publishers (LocalJsonTranscriptHandler risk-high); review PASS after fixes
2026-10-21 | batch 74 (wave 19) | 13 in | 13 done | jigasi transcription services tail (WhisperWebsocket NPE bug; ActionServicesHandler resolves Transcriber open question); review PASS after fixes
2026-10-21 | batch 75 (wave 19) | 12 in | 12 done | jigasi util/visitor/xmpp tail (CallControlMucActivator 818 + notes); review PASS after fixes
2026-10-21 | batch 76 (wave 19) | 10 in | 10 done | prosody plugins part 1 (JWT auth chain, av-moderation + audio-translation components); review PASS after fixes
2026-10-21 | note | - | - | jigasi P1 COMPLETE (93/93)
2026-10-21 | batch 77 (wave 20) | 19 in | 19 done | prosody filters + firewall DSL (33 conditions/23 actions vocab; 2 vendored bugs) + mod_fmuc 989; review PASS after fixes
2026-10-21 | batch 78 (wave 20) | 19 in | 19 done | prosody MUC family part 1 (breakout_rooms 813, lobby_rooms 754); review PASS after fixes
2026-10-21 | batch 79 (wave 20) | 19 in | 19 done | prosody MUC family part 2 (message_moderation, reservations, room_metadata, polls); review PASS
2026-10-21 | batch 80 (wave 20) | 16 in | 16 done | prosody token/visitors/libs (visitors_component precedence bug; util.lib global-leak gotcha); review PASS after fixes
2026-10-21 | note | - | - | jitsi-meet P1 COMPLETE (93/93 incl. wave-19 prosody part 1). New vendored bug: firewall DAY condition compares weekday names against day-of-month
2026-10-22 | batch 81 (wave 21) | 19 in | 19 done | jvb control plane (Conference 2017 + notes, Videobridge, EMT 601); review PASS after fixes
2026-10-22 | batch 82 (wave 21) | 19 in | 19 done | jvb rest + endpoint cluster (Endpoint 1322 + notes, MediaSourceFactory 840); review PASS after fixes
2026-10-22 | batch 83 (wave 21) | 19 in | 19 done | jvb ssrc/export/config (SsrcCache 786, BridgeChannelMessage 609, Exporter 558); review PASS after fixes
2026-10-22 | batch 84 (wave 21) | 16 in | 16 done | jvb relay + stats (Relay 1256, RelayMessageTransport 523); review PASS after fixes
2026-10-22 | note | - | - | ALL P0+P1 DONE (906/906). 2 real content errors caught in review: ColibriQueue failfast=true (was recorded off), RestConfig RTCSTATS not in isEnabled() OR; 1 design inversion fixed: RelayConfig legacy-octo precedence; new vendored bug: firewall DAY weekday-vs-day-of-month; P2 (762 files) begins next
2026-10-22 | batch 85 (wave 22) | 9 in | 9 done | docker-jitsi-meet configs (deployment topology: prosody.cfg, jitsi-meet.cfg, visitors shard); review PASS
2026-10-22 | batch 86 (wave 22) | 15 in | 15 done | jibri tests 1 (ffmpeg output vectors, HttpApi JSON shapes); review PASS
2026-10-22 | batch 87 (wave 22) | 15 in | 15 done | jibri tests 2 (service/sink/util test vectors); review PASS
2026-10-22 | batch 88 (wave 22) | 15 in | 15 done | jibri tests 3 + jicofo-common P2 (CodecUtil RED-before-Opus, pt=0-disabled, legacy-config-wins); review PASS after XrandrTest budget trim
2026-10-22 | note | - | - | P2 phase running; lighter records (60-line budget); docker-jitsi-meet COMPLETE (10/10)
2026-10-22 | batch 89 (wave 22) | 11 in | 7 done + 4 not-in-worklist skips | jicofo tests (bridge selection vectors 0.1/0.3/0.8 + 0.25/0.3/0.8, pin expiry ladder, ConferenceIq error map, source-signaling floor table, LoadRedistributor 10/5/1 ladder, PreferenceAggregator intersection); batch ids for 4 files (EventTest, ClientRequirementsConfigTest, ConferenceStoreTest, JicofoServicesTest) and 3 stale .java paths not in worklist — processed under exact worklist .kt ids
2026-10-22 | batch 90 (wave 22) | 15 in | 15 done | jicofo P2 source: FocusManager 400 (registry actor, pin lazy-expiry, meeting-ID uniqueness; links JitsiMeetConferenceImpl sidecar, no timeout re-derivation) + ConferenceConfig (delay floor table, legacy-key map, 5 backlinks) + ConferenceRequest/Store, Main, ClientRequirements/Transcription/TranslationConfig, metrics+util tail (SynchronizedDelegate: dead code upstream, decision drop)
2026-10-22 | batch 89 (wave 23) | 14 in | 13 done + 1 skipped | jicofo-common tests (PT tables, source-set JSON vectors); IceRestartMetricsTest file absent upstream -> skipped; review PASS after fixes
2026-10-22 | batch 90 (wave 23) | 11 in | 11 done | jicofo tests part 2 (4 stale .java ids processed under worklist .kt ids; 4 ids not in worklist skipped); review PASS
2026-10-22 | batch 91 (wave 23) | 15 in | 15 done | jicofo P2 sources 1 (FocusManager 400, ConferenceConfig); review PASS after fixes
2026-10-22 | batch 92 (wave 23) | 16 in | 16 done | jicofo P2 sources 2 (JicofoServices 265, LoadRedistributor, ktor) + docker/jitsi-meet leftovers; review PASS after fixes
2026-10-22 | note | - | - | upstream defect recorded: ktor Exceptions NotFound falls to else -> HTTP 500 (parity-first)
2026-10-22 | batch 93 (wave 24) | 12 in | 12 done | jmt tests Q1 (h264/layer-desc/dtls/vpx vectors); review PASS (single reviewer)
2026-10-22 | batch 94 (wave 24) | 17 in | 17 done | jmt module_tests + rtcp tests (SrtpSample golden bytes risk-high; KeyframeRequester suppression ladder); review PASS
2026-10-22 | batch 95 (wave 24) | 16 in | 16 done | jmt bwe2 tests (LossBasedBweV2 60+ scenarios; TCC/CCFB adapter); review PASS
2026-10-22 | batch 96 (wave 24) | 35 in | 35 done | jmt stats/test_utils/transform/util tests (jitter table, SRTP golden bytes gap flagged); review PASS
2026-10-22 | note | - | - | fixture gap: resources/srtp_samples/SrtpSample has no analysis/fixtures/ equivalent (srtp/ fixture needed)
2026-10-22 | batch 97 (wave 24) | 6 in | 6 done | jvb P2 sources: metrics/ (JvmMetrics, Metrics, QueueMetrics, VideobridgeMetrics, VideobridgeMetricsContainer, VideobridgePeriodicMetrics); metric-name parity surface enumerated; backlinks added to 8 collaborator records
2026-10-22 | batch 97 (wave 24) | 13 in | 13 done | jvb datachannel P2 sources (DCEP wire records: Open/Ack layout RFC8832+colibri string, parser null-flow fact, OpenChannel charset asymmetry + no bounds checks, Transport.java dead -> drop, stack max-channels gate corrects SctpConfig unused claim; backlinks added to Endpoint/Relay/EMT/RMT/SctpConfig)
2026-10-22 | batch 97 (wave 25) | 10 in | 10 done | jmt rtp tests (RED matrix, RTX OSN, Av1DD hex vectors); review PASS
2026-10-22 | batch 98 (wave 25) | 13 in | 13 done | jvb datachannel (DCEP RFC 8832 wire surface; 2 upstream defects: charset asymmetry, no bounds checks); review PASS
2026-10-22 | batch 99 (wave 25) | 6 in | 6 done | jvb metrics (~90 metric names = parity surface); review PASS
2026-10-22 | batch 100 (wave 25) | 52 in | 52 done | jvb jvb/src/test suite (BitrateControllerTest 1722 loc risk-high; fixture vectors: LastN table, colibriClass JSON, VP8 rewrite tuples); review PASS
2026-10-22 | batch 101 (wave 26) | 93 in | 93 done | lib-jitsi-meet P2 sources (JitsiMeetJS entry, SDP/SDPUtil jingle translation, detection/connectivity/statistics); review PASS
2026-10-22 | batch 102 (wave 26) | 95 in | 95 done | lib-jitsi-meet P2 specs + service/RTC (TPCUtils/SDP/JingleSessionPC spec vectors); review PASS
2026-10-22 | batch 103 (wave 26) | 111 in | 111 done | jitsi-xmpp-extensions P2 complete (dead packages dropped: coin/condesc/inputevt/jingleinfo/thumbnail/vcardavatar; JitsiXmppStringprep risk-high; XmlStringBuilderPerfTest golden fixture flagged); review PASS after bulk normalization
2026-10-22 | batch 104 (wave 26) | 152 in | 152 done | jicofo P2 tail (78) + jigasi P2 tail (25) + jitsi-hammer (49, decision: reference); review PASS after bulk normalization
2026-10-22 | note | - | - | wave-26 bulk normalization pass: section order normalized across 1584 records, missing subsystem/sections filled, doubled target: prefix fixed; upstream defects: Thumbnail.toXML width/height, DCEP charset asymmetry, XMPPEvents.MUC_DENIED_ACCESS literal space
2026-10-22 | batch 105 (wave 27) | 23 in | 23 done | jvb P2 stragglers (load_management, shutdown, buffer pools, Pcap); review PASS
2026-10-22 | batch 106 (wave 27) | 31 in | 31 done | rtp P2 tests (RtpPacketTest 982, Av1DD test 605, RTCP family; hex-vector goldmine); review PASS
2026-10-22 | batch 107 (wave 27) | 2 in | 2 done | lib-jitsi-meet stragglers (.eslintrc drop, PreCallTest); review PASS
2026-10-22 | note | - | - | CORPUS COMPLETE: 1668/1668 records lint-clean. Bulk normalization pass applied (section order, missing sections, subsystem fields)
2026-10-23 | phase close | - | - | ANALYSIS LOOP COMPLETE (GOAL v1 done). Deferred work moved to new GOAL phase M0.9: (1) doc-update pass — 11 flags in analysis/DOC-UPDATE-FLAGS.json, consolidated defect ledger in docs/12; (2) fixture capture — 258 families referenced, 0 present; (3) open questions — 683 items in 711 records; (4) unverified — 611 markers in 484 records; (5) consistency close-out + README/GOAL retarget to M1. New procedure: analysis/GOAL.md (rewritten).
2026-10-25 | M0.9 phase 1 | - | - | DOC-UPDATE PASS COMPLETE: all 11 flags applied (docs/04 corrected: endpoint attrs, transport ice-generation, colibri-relay-ws, random WS password, 19-type colibriClass catalog w/ wire strings, message-moderation v0.2+v0.3, RTMP touchpoint, visitors focusjid, jitsi_participant_* dotted family, dead packages annotated, §9.3 wire examples; docs/02 codecList asymmetry + focusjid + URL-shape fix; docs/05 §8.1 E2EE frame format — record proves 24B worst-case overhead, not GOAL's 30B, record wins per §4.4). New docs/03 §6 registry R-si-001..006; 30 jigasi records resolved from empty requirements; docs/07 crate plan confirmed. Note: docs/04 sections 3-6 name every XMPP element class from protocol-index.json; the index's remaining non-element touchpoints (HTTP routes, JSON shapes, Prosody events) are documented in docs/02+03 by design. Commit 59f621d.
2026-10-25 | M0.9 phase 2 | - | - | FIXTURE CAPTURE (in progress): tools/fixture_report.py written (266 families inventoried incl. multi-line YAML lists; FIXTURE-REPORT.json/md; --lint gate). build_indexes.py extended: indexes/fixture-coverage.md. Captured via subagents (verbatim extraction + provenance headers, zero invention): muc/ 49 families (E), jibri/+config/+ffmpeg/+http/+recorder/ 39 (G), jingle/+sdp/+source-signaling/ 23 (B), rtp/+rtcp/+srtp/+pcaps/+audio-red/+av1 22 (C; dtls/ + ice/ BLOCKED — no byte material exists upstream, records say captures do not exist yet). A-colibri + F-sip dispatched. All fixture XML validated well-formed (9 agent-introduced broken-comment/multi-stanza files repaired). Fixture rule held: nothing invented; upstream test literals or reference/-cloned binaries only.
2026-10-25 | M0.9 phase 3 | - | - | OPEN QUESTIONS: tools/open_questions.py written; OPEN-QUESTIONS.md generated (683 items initial). Resolution passes: protocol 63 items inline-verified (rtcstats IS read at Videobridge.java:403 — earlier record observation corrected; ice-generation chain end-to-end verified; use-unique-port relay-only; SourcePacketExtension SSRC long/decimal; RecordingParams in clone; etc). focus 60, shared 9, client 44, xmpp 107 (16 pre-verified hints), bridge 38+partial-agent (157→46), sip+recorder 167 bulk (stem-pointer or named-blocker). Unverified: risk:high bare markers = 0 (26 lines cleaned: 4 verified against reference/, 1 reworded to verified-absence, 21 named blockers). Remaining open items all carry resolved:/blocked: with named blockers (missing clones: jicoco/jitsi-utils/Smack; wire captures; product calls). Subagent quota-limited mid-run; orchestrator continued inline.
