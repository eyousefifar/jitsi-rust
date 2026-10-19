# STATE — Analysis Run

Updated 2026-10-19T22:24:34+00:00 by tools/build_worklist.py.

## Progress

- In-scope files: **1668**
- done: **60** / doing: **0** / todo: **1608** / skipped: **0**
- Complete: **3.6%**

### By rust target

- `bridge`: 30/574 records done
- `client`: 0/248 records done
- `focus`: 29/228 records done
- `protocol`: 1/233 records done
- `recorder`: 0/124 records done
- `shared`: 0/59 records done
- `sip`: 0/118 records done
- `xmpp`: 0/84 records done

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
