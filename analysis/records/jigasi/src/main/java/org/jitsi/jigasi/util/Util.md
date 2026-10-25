---
id: jigasi:src/main/java/org/jitsi/jigasi/util/Util.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/util/Util.java
lang: java
loc: 399
kind: source
priority: 1
target: sip
subsystem: sip.util
status: done
decision: adapt
risk: low
requirements: [R-fc-002, R-fc-006]
touchpoints: ["http://jitsi.org/protocol/jigasi (disco feature)", "http://jitsi.org/protocol/jibri (disco feature)", "http://jitsi.org/protocol/transcriber (disco feature)"]
rust_crates: [jsonwebtoken, md-5, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/visitor/WebsocketClient.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipCallTransformer.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
---
## Purpose

`Util` is jigasi's grab-bag utility class: disco feature constants and builders, presence-based recognition of jigasi/jibri/transcriber members, MD5 ids, an RTP padding-packet builder, thread-pool factory, a reflection-based BOSH session-id reader, and ASAP (RS256 JWT) token generation (Util.java:47-52).

## In the system

`JvbConference` is the biggest consumer: it adds the jigasi/transcriber features to its presence (JvbConference.java:226-238) and uses the member checks for empty-room and bot detection (JvbConference.java:1513-1553, 2898). `CallManager`, `CallControlMucActivator`, and the transcription/websocket clients create their thread pools and JWTs from here (CallManager.java:46, CallControlMucActivator.java:86, TranscriptionGateway.java:200, WebsocketClient.java:223). `SoundNotificationManager` and `SipCallTransformer` build RTP padding packets (SoundNotificationManager.java:384, SipCallTransformer.java:258).

## Behavior notes

1. Feature names: `http://jitsi.org/protocol/jibri`, `http://jitsi.org/protocol/jigasi`, `http://jitsi.org/protocol/transcriber` (Util.java:57-68).
2. `getFirstPeerMediaFormat` walks `MediaAwareCall` → first peer → audio stream and returns its format; null-safe at every step (Util.java:93-122).
3. `stringToMD5hash` zero-pads the hex digest to 32 chars; used for transcription participant ids from email/avatar (Util.java:133-162, Participant.java:280-296).
4. `getConnSessionId` reads the private `sessionID` field of `XMPPBOSHConnection` by reflection, walking superclasses (Util.java:170-214). Logging only.
5. `makeRTP` builds a zero-filled RTP packet: version, PT, SSRC, timestamp, sequence; the length must not exceed 12 + 0xFF because the rest is padding (Util.java:228-242).
6. `createNewThreadPool` builds a 1-to-1000-thread pool on a `SynchronousQueue` with 60 s keepalive and daemon threads (Util.java:249-256).
7. `createFeature` builds a `<feature var="..."/>` extension added to MUC presence (Util.java:263-269).
8. Trusted domains come from the JSON array config `org.jitsi.jigasi.TRUSTED_DOMAINS`, parsed once, cached forever; parse failure yields an empty list (Util.java:74-79, 272-302).
9. Feature checks require the member's domain-bare JID to be in the trusted list AND a matching `<feature>` in the presence (Util.java:304-316).
10. `isTranscriberJigasi(Presence)` uses the MUC `x` (`muc#user`) item JID for the domain check instead of the member object (Util.java:323-336). `isJigasi`, `isJibri`, and the member-based transcriber check all go through `checkForFeature` (Util.java:343-366).
11. `generateAsapToken` signs RS256 with a base64 PKCS8 RSA key, sets `kid`, `iat`, `aud`, `iss`, and a 5-minute expiry (Util.java:372-398).
12. `checkAuthorized`-style JID filtering elsewhere and this trust list are independent; nothing here is per-call. Unverified: whether the trust list is refreshed at runtime (code says no, fact 8).

## Rust design

Split the bag. Feature constants and the `<feature/>` builder move to `crates/protocol`. `makeRTP` moves next to the SIP media packet code in `crates/sip` (pooled buffers). Thread pools die; tokio tasks replace them. The reflection BOSH reader dies with the OSGi/Smack stack; connection state is owned. Trusted domains become a startup-loaded `HashSet<String>` from config. JWT becomes `jsonwebtoken` with RS256; keep `kid`, 5-minute expiry, and `aud=iss=jitsi` values identical, because the visitors-queue service and transcription services validate them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pool or reuse the `makeRTP` padding buffer | Zero per-packet allocation in sound/padding senders | low | Checklist item 1: `makeRTP` allocates a fresh array per packet (fact 5); senders such as `SoundNotificationManager.java:384` emit bursts of these. |

Checklist (docs/10#5): this file is not on a per-packet path except via `makeRTP` callers; MD5 and presence checks run once per member or per participant; the thread-pool factory is the main scale hazard and disappears in Rust. Techniques: none from docs/10 sections 2-4 apply directly.

## Tests and fixtures

No upstream unit test covers `Util` (checked `reference/jigasi/src/test`). Decision `adapt` because most helpers are deleted or replaced rather than ported. Port-level tests: MD5 zero-padding, trusted-domains JSON parse failure to empty list, feature-check domain gating, JWT claim shape (kid/aud/iss/exp).

## Open questions

1. Whether the trusted-domain list should be reloadable at runtime in the port; upstream caches forever (fact 8). Resolve with the deployment config story for `crates/sip`. blocked: needs live capture or deployment survey — not statically answerable

## 