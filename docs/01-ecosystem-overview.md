# 01 — Jitsi Ecosystem Overview

| Field | Value |
|---|---|
| Document | 01-ecosystem-overview |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | The jitsi-rust port project |

## 1. Purpose

This document maps the Jitsi ecosystem. It names every component the jitsi-rust project must port or replace. It gives sizes, languages, and licenses. Later documents use this map as their base.

## 2. Project scope statement

The jitsi-rust project ports the full Jitsi server stack to Rust. The stack has three servers: the video bridge (SFU), the conference focus, and the XMPP server with its Jitsi plugins. The port targets full feature parity. The port keeps wire compatibility with stock Jitsi clients: web, `@jitsi/react-native-sdk`, and `lib-jitsi-meet`.

The port does not touch the client codebase. Our React Native apps use the Jitsi client stack with Nitro Modules for native speed. Document 05 covers that design.

## 3. Ecosystem map

```
                      +---------------------------+
                      |   Your React Native apps  |
                      |  (Jitsi client + Nitro)   |
                      +-------------+-------------+
                                    | XMPP (WS/BOSH), Jingle, colibri WS
                                    | DTLS-SRTP media (P2P or SFU)
                                    v
+-------------------+    control   +----------------+    media     |
|   XMPP server     |<------------>|  Focus (focus  |------------->|
|   (Prosody today) |   XMPP IQs   |  crate; jicofo |  DTLS-SRTP   |
|   MUC, JWT auth,  |              |  today)        |              |
|   lobby, polls... |              +-------+--------+              |
+---------+---------+                      | Colibri2 IQs            |
          ^                                v                         v
          |                        +---------------+        +---------------+
          |  brewery MUC           | Video bridge  |        | Other bridges |
          +------------------------| (SFU; Rust    |<------>| (relays)      |
                                   | bridge crate) |  relay |               |
                                   +-------+-------+        +---------------+
                                           |
                                   +-------v-------+
                                   | Recorder, SIP |
                                   | (jibri/jigasi)|
                                   +---------------+
```

## 4. Server components (the port targets)

| # | Component | Upstream | Language | Role |
|---|---|---|---|---|
| S1 | Video bridge (SFU) | `jitsi-videobridge` (modules: `jvb`, `rtp`, `jitsi-media-transform`) | Kotlin/JVM | Receives all participant media. Forwards selected streams. Terminates ICE, DTLS, SRTP, SCTP. Runs congestion control. |
| S2 | Conference focus | `jicofo` (modules: `jicofo`, `jicofo-selector`, `jicofo-common`) | Java/Kotlin | Creates conferences. Sends Jingle offers. Allocates bridges. Enforces mute and roles. Controls recorder and SIP. |
| S3 | XMPP server | `prosody` + `jitsi-meet/resources/prosody-plugins/` | Lua | Client connections. MUC rooms. JWT auth. Lobby, breakouts, AV moderation, polls, speaker stats, room metadata, visitors, reservations. |
| S4 | Protocol library | `jitsi-xmpp-extensions` | Java/Kotlin | XML models for all custom IQs, Jingle, and Colibri2. Shared by S1, S2, and clients. |
| S5 | Recorder | `jibri` | Java + Chrome + ffmpeg | Joins conferences as a hidden participant. Records or live-streams. |
| S6 | SIP gateway | `jigasi` | Java | Bridges SIP calls into conferences. |
| S7 | TURN server | `coturn` (external) | C | NAT traversal for P2P and restricted clients. We keep coturn as an external service in phase 1. |

## 5. Client-side components (reference, not port targets)

| Component | Repo | Role |
|---|---|---|
| Meet app (web + RN) | `jitsi-meet` | One React codebase builds both. Directory `react/` holds the app. `react-native-sdk/` packages it for other RN apps. |
| Client library | `lib-jitsi-meet` | Low-level TypeScript API. Wraps XMPP (strophe), Jingle, and the colibri bridge channel. Both web and RN use it. |
| WebRTC for RN | `react-native-webrtc` | Native WebRTC for Android and iOS. Uses Jitsi-built libwebrtc binaries (M155 at the time of writing). |
| Media transport lib | `jitsi-videobridge/jitsi-media-transform` | Kotlin. See note below. |

Note: the name `jitsi-media-transport` is wrong. The real module is `jitsi-media-transform`. It is Kotlin, not Rust. No Rust exists anywhere upstream. We verified this from source. Our port is a from-scratch Rust implementation.

## 6. Support libraries (replace with Rust crates)

| Library | Upstream | Rust replacement candidates |
|---|---|---|
| ICE/STUN/TURN | `ice4j` (Java) | `str0m` ICE or `webrtc-rs/ice` |
| SRTP crypto | `jitsi-srtp` (Java + C/JNI OpenSSL) | `str0m` SRTP or `webrtc-rs/srtp` or `openssl` bindings |
| SCTP data channels | `dcsctp4j` (C++ JNI around libwebrtc dcsctp) | `webrtc-rs/sctp` or `str0m` data channels |
| DTLS | BouncyCastle (Java) | `str0m` DTLS or `webrtc-rs/dtls` (rustls-based) |
| RTP/RTCP model | `jitsi-videobridge/rtp` + `jitsi-media-transform` | custom port on top of `webrtc-rs/rtp` or fully custom |
| Config | HOCON via `jitsi-metaconfig` | `config-rs` or custom |
| HTTP/metrics | Jetty/Jersey + Prometheus | `axum` + `metrics` crates |
| XMPP client | Smack (Java) | `xmpp-rs` or custom on `quick-xml` |

## 7. Sizes

We counted source files and lines in the cloned references (shallow clones, 2026-10-15, `master` branches):

| Repository | Source files | Lines |
|---|---|---|
| `jitsi-videobridge` | 574 | 106,594 |
| `jicofo` | 228 | 38,792 |
| `jitsi-meet` | 2,369 | 307,960 |
| `lib-jitsi-meet` | 250 | 73,521 |
| `jitsi-xmpp-extensions` | 233 | 33,514 |
| `ice4j` | 225 | 62,654 |
| `jitsi-srtp` | 33 | 8,050 |
| `dcsctp4j` | 17 | 2,156 |
| `docker-jitsi-meet` (config) | 10 | 2,520 |

The server-side port surface is roughly S1 + S2 + S4 = about 180,000 lines of Java/Kotlin. The Prosody plugin layer adds several thousand lines of Lua across about 78 plugin files. These numbers size the effort. They do not translate 1:1 to Rust lines.

## 8. Licenses

| Component | License | Consequence for us |
|---|---|---|
| `jitsi-videobridge`, `jicofo`, `jitsi-xmpp-extensions`, `jitsi-meet`, `lib-jitsi-meet` | Apache-2.0 | We can study and port. We keep attribution. |
| `react-native-webrtc` | MIT | Free use in apps. |
| Prosody | MIT | Free use; plugin ports must note origin. |
| libwebrtc (inside RN WebRTC binaries) | BSD-3 | Client side only; not our server concern. |

The Rust port is a new codebase. Apache-2.0 permits derivative implementations. We keep NOTICE-style attribution to the Jitsi project in our repository.

## 9. Scale targets

Community measurements report 100 to 250 active video participants per upstream bridge. Jitsi publishes horizontal scaling as the official growth path (more bridges, not bigger bridges). Document 07 sets the M9 benchmark target: match or exceed the low end of this range on equal hardware. Mark these community numbers `unverified` until we run our own benchmark.

## 10. Key facts that shape the port

1. No Rust exists upstream. The port is from scratch.
2. The wire surface is fully documented by source. Compatibility is testable without porting client code.
3. The media plane is the hard part. Document 02 covers it.
4. The control plane is wide but shallow. Document 03 covers it.
5. The XMPP server replacement is the widest single investment. Document 03 gives the requirements checklist.
6. P2P mode bypasses the bridge and the focus completely. Document 06 gives the topology decision.

## Sources

- `reference/` clones, `master` branches, 2026-10-15: jitsi-videobridge, jicofo, jitsi-meet, lib-jitsi-meet, jitsi-xmpp-extensions, jitsi-srtp, ice4j, dcsctp4j, docker-jitsi-meet.
- https://github.com/jitsi (organization page).
- https://jitsi.org/jitsi-videobridge-performance-evaluation (community scale; unverified).
