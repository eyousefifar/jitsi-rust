# 05 — Client Integration: React Native and Nitro Modules

| Field | Value |
|---|---|
| Document | 05-client-integration-rn |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | The React Native app architecture; server API surface |

## 1. Purpose

This document defines how our React Native apps talk to the jitsi-rust servers. Project decision: we use the Jitsi client stack, and we add Nitro Modules for native speed. This document inventories the server surface the client needs. It defines the Nitro acceleration design. It records limits.

## 2. Client ecosystem map

| Component | Repo | Role |
|---|---|---|
| Meet app | `jitsi-meet/react/` | One React codebase. `.web.js` and `.native.js` splits build web and mobile from the same code. The full app ships as `@jitsi/react-native-sdk`. |
| Client library | `lib-jitsi-meet` | TypeScript API: `JitsiMeetJS`, `JitsiConnection`, `JitsiConference`, `JitsiTrack`. Wraps XMPP (strophe), Jingle, and the bridge channel. |
| RN WebRTC | `react-native-webrtc` | Native WebRTC for Android and iOS. Unified plan. Simulcast supported. Built on Jitsi libwebrtc binaries (M155). |
| XMPP for JS | `xmpp.js` | Runs in React Native. Has SASL, WebSocket transport, stream management. Has no MUC and no Jingle. We would build those. |

Key facts:

1. Web and mobile share one codebase and one `lib-jitsi-meet` dependency.
2. E2EE runs in a Web Worker with insertable streams. This is browser-only. E2EE is not available in React Native today, whatever the server does (`lib-jitsi-meet/doc/e2ee.md`).
3. The RN SDK mounts the whole stock app. UI customization is config-level only.

## 3. Server-facing surface (what every meet client needs)

From `jitsi-meet:config.js` and `lib-jitsi-meet:modules/xmpp/`:

| Config key / endpoint | Purpose |
|---|---|
| `hosts.domain` | XMPP virtual domain |
| `hosts.muc` | Conference MUC (`conference.<domain>`) |
| `hosts.focus`, `focusUserJid` | Focus routing. The conference IQ result returns the real `focusjid`. |
| `serviceUrl` | XMPP WebSocket or BOSH URL. The client appends `?room=<room>` and `?token=<jwt>`. The `bosh` option alone is rejected by current lib-jitsi-meet. |
| `websocketKeepAliveUrl`, `conferenceRequestUrl` | Keepalive and pre-join request endpoints |
| Colibri WebSocket URL | Delivered in the Jingle transport by the bridge, not configured statically |
| XEP-0215 services | TURN/STUN credentials delivered by the server at bind (`mod_jiconop`) |
| `p2p.*` | `enabled`, `backToP2PDelay` (5 s), `stunServers` fallback |
| `e2ee.*` | Labels and key management (web only) |
| `startAudioMuted`, `startVideoMuted` | Sent to the focus as conference IQ properties |

Handshake order: XMPP connect → SASL → bind → (server pushes TURN services) → join MUC → conference IQ → MUC join → Jingle with focus → open colibri WebSocket → media flows. Document 03, section 3 gives the full sequence.

## 4. Integration options

| Option | Description | Verdict for us |
|---|---|---|
| A. Embed `@jitsi/react-native-sdk` | Mount the full stock app (`JitsiMeeting` component). Full features day one. Config-level customization only. | Good fallback. Good reference. |
| B. lib-jitsi-meet + react-native-webrtc in our own app | Same stack upstream uses. Undocumented path. Known pain: audio sessions, screen share broadcast extension, track attach order. No E2EE. | Possible but fragile. |
| C. Custom client library on the same wire protocols | Build XMPP + Jingle + colibri logic ourselves on `xmpp.js`. Large surface, full control. | Too much client work for equal behavior. |
| D. **Chosen: Jitsi client stack + Nitro Modules** | Use the stock client stack for protocol fidelity. Add Nitro native modules for the hot paths. | This document's design. |

## 5. Nitro Modules acceleration design

### 5.1 What Nitro Modules are

Nitro Modules (`react-native-nitro-modules`, by Margelo) is a framework for React Native native modules built on JSI. A Nitro module binds native code to JavaScript with generated C++ glue. Calls are synchronous across the JSI boundary. Buffers can pass with zero copies. This removes the classic bridge (JSON serialization) overhead.

### 5.2 Where the client is slow today

| Hot path | Today | Cost |
|---|---|---|
| XMPP stanza parsing | JS DOM/String processing per stanza | CPU on the JS thread; visible with 100+ participants |
| Colibri JSON messages | JSON.parse per message | Same |
| RTP stats aggregation | JS loops over per-packet stats | Same |
| Track rendering | native views (already native) | Fine |
| Audio capture/session | native modules | Fine |

### 5.3 Nitro module set (proposed)

| Module | Native role | JS contract |
|---|---|---|
| `xmpp-core` (Nitro) | WebSocket socket, XML tokenizer, SASL, SMACKS state machine. Emits parsed stanzas as structured objects over JSI. | `connect()`, `send(stanza)`, event callbacks |
| `colibri-channel` (Nitro) | Colibri WebSocket, JSON decode to typed structs, sequence stats. | `open(url)`, `send(msg)`, typed events |
| `stats` (Nitro) | RTP stats ring buffers and aggregation in native. | `snapshot()` returns typed struct |
| `media-device` (Nitro) | Thin wrapper over platform audio session management (CallKit / AudioFocus). | `setAudioRoute()`, interruptions events |

react-native-webrtc stays the media engine. We do not replace libwebrtc.

### 5.4 Rules

1. [R-cl-001] The Nitro layer must not change wire bytes. It is an implementation detail under the Jitsi client stack. Servers must not detect it.
2. [R-cl-002] JS fallback implementations must exist for each Nitro module. Development without a native build must stay possible.
3. [R-cl-003] Protocol logic (Jingle state machines, source signaling, P2P decisions) stays in TypeScript. Nitro moves bytes, parsing, and stats only.
4. [R-cl-004] Every Nitro module needs a benchmark note in its README: calls per second and allocation counts versus the JS path.

## 6. What the server must guarantee for full "meet" support

| Feature | Signaling the client exercises |
|---|---|
| Audio/video | XMPP WS, disco+caps, conference IQ, MUC, Jingle with focus, colibri WS, XEP-0215 |
| Screen share | Same as audio/video plus a desktop source in source signaling; RN needs a broadcast extension (client side) |
| P2P 1:1 | Jingle client-to-client through the MUC; TURN for NAT; no focus; no bridge |
| Chat | MUC message stanzas; file-sharing component |
| Polls | Custom MUC message payloads + polls component |
| Mute / AV moderation | Mute IQs, roles, avmoderation component |
| Lobby | Lobby MUC + 407 gating + invitations |
| Breakout rooms | Breakout component IQs |
| Speaker stats / room metadata | Components via disco |
| Recording / livestream | jibri IQ path through focus; recorder joins hidden |
| JWT auth | `?token=` on the XMPP URL; claims flow to focus and plugins |
| E2EE | Client-side only; server untouched; not available on RN today |

Every row maps to requirements in documents 03 and 04. The conformance matrix (document 06) tracks each row per milestone.

## 7. Server-side simplification opportunity

The wire protocols stay stock. On top, the Rust servers may add a simple REST/WS control API (join, leave, mute, lobby) for our own tooling. This is additive. Stock clients never need it. We do not gate milestones on it.

## 8. Web targets: Expo and react-native-web

Project requirement: the apps also run as web apps (Expo web, react-native-web).

1. On web, `react-native-webrtc` is replaced by the browser WebRTC API through `react-native-webrtc-web-shim`. The stock Jitsi web app proves the same stack works in browsers.
2. Browser clients support E2EE (insertable streams in a Worker). Native clients do not. The server is indifferent to this difference; feature detection happens at signaling (XEP-0115 caps).
3. The Nitro modules of section 5 exist only on native. On web, their JS fallback implementations run instead. This is why R-cl-002 exists.
4. Expo specifics: use a development build or config plugin for the native WebRTC dependency. Expo Go does not support it. Unverified against the current Expo SDK; verify at client-workstream start.

### 8.1 E2EE frame format (server must pass it unmodified)

The browser E2EE worker (lib-jitsi-meet `modules/e2ee/Context.ts`) encrypts each encoded frame as `header | ciphertext | IV | trailer`:

- Cleartext header: first bytes of the codec payload stay unencrypted — VP8 key frame 10, VP8 delta frame 3, audio (Opus TOC) 1 byte.
- IV: 12 bytes (AES-GCM 96-bit), sent in plain.
- Trailer: 2 bytes at the end, `[IV_LENGTH, keyIndex]`; the 4-bit key id bounds the key ring to 16 slots.
- Total per-frame overhead is 24 bytes worst case (VP8 key frame), 17 (VP8 delta), 15 (audio). Key rotation ratchets with a window of 8 retries before the frame is dropped.

(`analysis/records/lib-jitsi-meet/modules/e2ee/Context.md` facts 1-5, 9, 12; `reference/lib-jitsi-meet/modules/e2ee/Context.ts:16-30, 104-124`.) Identity keys and the enable flag ride presence as the dotted `jitsi_participant_e2ee.*` children (docs/04 sections 5 and 9.3); the server relays both unmodified.

## Sources

- `jitsi-meet:react-native-sdk/README.md`, `react-native-sdk/index.tsx`
- `jitsi-meet:config.js`, `react/features/base/connection/`
- `lib-jitsi-meet`: `JitsiConference.ts`, `modules/xmpp/xmpp.ts`, `modules/xmpp/moderator.js`, `modules/RTC/BridgeChannel.ts`, `doc/e2ee.md`
- `react-native-webrtc` README (platforms, M155), `react-native-webrtc-web-shim`
- `xmpp.js` README (React Native support)
- Nitro Modules: `react-native-nitro-modules` documentation (Margelo)
