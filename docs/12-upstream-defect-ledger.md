# 12 — Upstream Defect Ledger

| Field | Value |
|---|---|
| Document | 12-upstream-defect-ledger |
| Status | Live (append-only; updated by the analysis loop and the port pass) |
| Purpose | Every upstream Jitsi defect the records verified, with the port stance. A port agent MUST check this table before replicating any listed behavior. |

## Port stance legend

- **replicate**: the defect is wire-visible or client-visible; the Rust port reproduces it exactly.
- **fix**: the defect is not observable on the wire (or only via a stats field we choose to correct); port the corrected behavior and note the deviation in the module PR.
- **decide**: open question — needs a wire capture or a product call before M-port touches the file.

## Verified defects

| # | Location | Defect | Visibility | Stance |
|---|---|---|---|---|
| 1 | jmt `RtcpReportBlock.java:64` + fold ctor | extended-highest folds with sign-extended Short; corrupts cycle bits when seqNum >= 32768 and cycles > 0 | wire (RR bytes) | replicate |
| 2 | jmt `RtcpSdesPacket.java:54` | chunk walk compares absolute offset against relative length — mis-parses SDES at non-zero packet offset | wire | replicate (or fix + fixture both) |
| 3 | jmt `FieldParsers.kt:40` via `RtcpReportBlock.kt:125` | cumulative-lost read as unsigned 24-bit (RFC says signed) | wire | replicate |
| 4 | rtp `RtcpFbTccPacket.kt:338` | `dropLast(1)` result discarded (Kotlin non-mutation of libwebrtc `pop_back`) | none (behavior-neutral) | drop with comment |
| 5 | rtp `RtpUtilsTest.kt:114-117` pins | `sequenceNumbersBetween` includes 65535 but excludes 65534 — off-by-one quirk | wire (NACK ranges) | decide |
| 6 | jmt `AudioLevelHeaderExtension.kt:60-73` | pending ext objects shallow-shared by `RtpPacket.clone`; `addToPacket` must encode immediately | trap for port | replicate guard |
| 7 | jmt `NackHandler.kt:98` | publishes `numNackedPackets` under stat key `num_nack_packets_received`; real received counter never published | stats JSON | fix (keep old key too) |
| 8 | jmt `AbstractMuteIq.java:84` | NPE at serialization when mute field missing (jicofo works around with a comment at MuteIqHandler.kt:112) | wire (500 vs error IQ) | replicate guard |
| 9 | jitsi-xmpp `RtpDescriptionPacketExtension.java:233-234` | extmap-allow-mixed parse branch casts field not child; parsed element silently dropped | wire (parse tolerance) | fix + document (R-pr-002 deviation) |
| 10 | jitsi-xmpp `EncryptionPacketExtension.java:68-74,121-126` | cryptos added via `addCrypto` never serialize (child-list split) | wire (parse only) | fix + document |
| 11 | jitsi-xmpp `LogoutIqProvider.java:62` | element check uses `endsWith` not equality (`"gout"` matches) | parse tolerance | fix |
| 12 | jitsi-xmpp `SctpMapExtension.java:102,104` | `String.valueOf(int)` never null; defaults serialize as `number="-1"`, `streams="-1"`, `protocol=""` | wire | replicate |
| 13 | jitsi-xmpp `JitsiXmppStringprep` | underscore/percent domain labels accepted (xmpp/jid-cases.txt) | wire (JID parsing) | replicate (risk high) |
| 14 | jicofo `JigasiIqHandler.kt:134-138` | transcriber `conflict` error IQ built but never sent | client-visible | decide |
| 15 | jicofo `VisitorsManager.kt:113` | endpoint promotion IQs received but never routed to conference (upstream TODO) | feature gap | decide (feature incomplete upstream) |
| 16 | jicofo `AbstractAuthAuthority.java:122-132` | O(sessions) linear scan per join IQ; `getSessionForJid`/`getUserIdentity` | perf only | fix (O(1) index) |
| 17 | jicofo `ParticipantInviteRunnable.java:215` | `c.getName() == "data"` reference equality instead of equals | latent | fix |
| 18 | jicofo `JibriSession.java:729-734` | recursive synchronized retry re-enters `start()`; monitor held across blocking IQ send | deadlock-shaped | fix (single-owner task) |
| 19 | jibri `JibriManager.kt:364-368 vs :224` | stop metric tag `GATEWAY` differs from start tag `STREAM` for streaming sessions | metrics | replicate until dashboards confirm |
| 20 | jibri `XmppApi.kt:320-352` | without `supports_bad_request`, bad start gets PENDING then async error after 200 ms (old-jicofo compat) | wire | replicate |
| 21 | jibri `FileRecordingJibriService.kt:114 vs 171-177` | injected finalizer always overwritten (dead parameter) | none | drop |
| 22 | jigasi `Transcriber.java:884-887` | `getRoomUrl()` returns `roomName` | transcript headers | decide |
| 23 | jigasi `Participant.java:647-650` | buffer overflow drops the buffered 500 ms, sends only current frame | transcript accuracy | decide (port plan: flush-then-current) |
| 24 | jigasi `Participant.java:786-797` | unchecked cast to `ChatRoomMemberJabberImpl` — CCE for non-jabber members | robustness | fix (return false) |
| 25 | jigasi `GoogleCloudTranscriptionService.java:390-401` | `addSpeechContexts` streams lack terminal ops — phrase boosts never reach API | accuracy | decide |
| 26 | jigasi `WhisperWebsocket.java:301-305 vs 354,367` | `onClose` nulls maps read unsynchronized by send/onMessage — NPE race | robustness | fix (owner task) |
| 27 | jigasi `TranscriptEvent.java:150-154` | equals is timestamp-only; HashMap keying collides same-instant events | transcripts | fix (key by index) |
| 28 | jvb `ColibriWebSocket.java:145-146` vs reference.conf | keepalive ping sent when NOT idle (inverted vs comment) | wire (WS pings) | replicate-first, flag |
| 29 | jvb `Videobridge.java:527` | getDebugState synchronizes on `conferences` while building JSON | perf only | fix (snapshot) |
| 30 | jvb `SipGatewaySession` dial-out | dial happens on `notifyConferenceLive(false)`; live=true only sends INFO — counter-intuitive but wire-visible | wire (SIP INVITE timing) | replicate |
| 31 | prosody `mod_firewall conditions.lib.lua:215,256` | DAY condition compares weekday names against day-of-month (sun=0,mon=2...sat=7, no 1) | firewall rules | decide |
| 32 | prosody `definitions.lib.lua:26-33` | `evict_only_unthrottled` always returns false — rate-limit cache eviction blocked | memory | fix (real LRU) |
| 33 | prosody `mod_visitors_component.lua:632` | `not affiliation == 'owner'` precedence — owner check dead | visitor promotion | decide |
| 34 | prosody `mod_reservations.lua:321` | pending conference IQs drained LIFO (table.remove from end) | wire ordering | decide |
| 35 | jvb `SsrcCache`/`RandomUtils.kt` | xmpp_username_override charset a-z0-9 8 chars — client-visible in stats | wire (stats) | replicate |
| 36 | jvb `DataChannelStack.java:87-93` + `OpenChannelMessage.java:65/75 vs 106-109` | parse label/protocol with platform charset, serialize UTF-8; no bounds checks; null parse still bumps counter | wire (DCEP) | fix bounds, replicate charset |
| 37 | lib-jitsi-meet `XMPPEvents.ts` | `MUC_DENIED_ACCESS = 'xmpp.muc_denied access'` — literal space in event name | client event bus | replicate |
| 38 | lib-jitsi-meet `PreCallTest.ts:5-17` | IPreCallResult field comments rotated one position vs fields | docs only | drop (comments) |
| 39 | jicofo `ChatRoomMemberImpl.kt:245-252` | codec list frozen after first presence for ALL members (not just visitors) | wire (member counts) | replicate |
| 40 | jvb `VideoParser` H264 fall-through | H264 has no dedicated depacketizer path (dead Java code; generic passage) | wire | drop h264 depacketizer |

## Sources

Record `Open questions` sections (711 records, 683 items) and wave review notes in STATE.md batches 1-107.
