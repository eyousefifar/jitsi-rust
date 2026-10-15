# STATE — Analysis Run

Updated 2026-10-15T16:56:16+00:00 by tools/build_worklist.py.

## Progress

- In-scope files: **1668**
- done: **3** / doing: **0** / todo: **1665** / skipped: **0**
- Complete: **0.2%**

### By rust target

- `bridge`: 1/574 records done
- `client`: 0/248 records done
- `focus`: 1/228 records done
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
