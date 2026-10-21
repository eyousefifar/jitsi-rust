# xmpp.ts notes

Sidecar for [xmpp.md](xmpp.md). Deeper reference material that does not fit the 150-line record budget.

## 1. Client-advertised disco features (initFeaturesList, xmpp.ts:461-532)

| Feature | Condition | Consumer on the server |
|---|---|---|
| `urn:xmpp:jingle`, `urn:xmpp:rtp:media`, ICE-UDP, DTLS-SRTP, SCTP, RTP audio/video | always | jicofo capability check |
| `http://jitsi.org/json-encoded-sources` | always | jicofo/bridge source signaling choice |
| `urn:ietf:rfc:4588` (RTX) | `!disableRtx && browser.supportsRTX()` | bridge sender stripping |
| `http://jitsi.org/opus-red` | `enableOpusRed && browser.supportsAudioRed()` | bridge audio config |
| `http://jitsi.org/remb` | default on | bridge REMB |
| `http://jitsi.org/tcc` | off on Firefox < 115 | bridge TWCC |
| `urn:xmpp:rayo:client:1` | rayo plugin attached | jigasi/jicofo SIP feature check (Features.kt:63) |
| `https://jitsi.org/meet/e2ee` | `E2EEncryption.isSupported` | jicofo E2EE |
| `http://jitsi.org/source-name` | always | bridge/jicofo source-name signaling |
| `http://jitsi.org/receive-multiple-video-streams` | always | bridge simulcast/svc mode |
| `http://jitsi.org/ssrc-rewriting-1` | FeatureFlags | bridge ssrc-rewriting path |
| `http://jitsi.org/rtp-mid-demux` | FeatureFlags | bridge mid demux |
| `http://jitsi.org/visitors-1` | always | jicofo visitors |
| `http://jitsi.org/start-muted-room-metadata` | always | room metadata component |
| `http://jitsi.org/client-requirements-1` | always | jicofo client-requirements IQ |
| `http://jitsi.org/protocol/audio-translation` | `options.audioTranslation.enabled` | translation feature |

The `ver` hash over these features is what jicofo and the bridge read from presence caps (Caps.ts:59, 179).

## 2. Domain disco#info identity types consumed by the client (xmpp.ts:639-745)

| Identity type | Meaning | Client effect |
|---|---|---|
| `av_moderation` | AV moderation component JID | `avModerationComponentAddress`, private-message routing |
| `end_conference` | end-conference component JID | `endConferenceComponentAddress` |
| `audio-translation` | translation component JID | `audioTranslationComponentAddress` |
| `speakerstats` | speaker stats component JID | `speakerStatsComponentAddress` |
| `lobbyrooms` | lobby support | `lobbySupported = true`; queries the lobby JID for features; a feature ending in `#displayname_required` fires `DISPLAY_NAME_REQUIRED` |
| `shard` | shard name | rewrites `deploymentInfo.shard` and `connection.shard` |
| `region` | region name | rewrites `deploymentInfo.region` and `connection.region` |
| `release` | backend release | stats only |
| `breakout_rooms` | breakout component JID | `breakoutRoomsComponentAddress`; features ending in `#rename` set `breakoutRoomsFeatures.rename` |
| `filesharing` (FileSharing.IDENTITY_TYPE) | file sharing component JID | `fileSharingComponentAddress` |
| `room_metadata` | room metadata component JID | `roomMetadataComponentAddress`; sets `sendDiscoInfo = false` (TURN info arrives via metadata instead of XEP-0215) |
| `visitors` | visitors component JID | added to `_components` only |
| `polls` | polls component JID | `pollsComponentAddress` |

All matched JIDs are appended to `_components`, which gates which private messages the client accepts (xmpp.ts:545-549, 741-744).

## 3. Connection-failure classification (xmpp.ts:1047-1123)

| Strophe status / condition | Client event | Server-side requirement |
|---|---|---|
| CONNFAIL `x-strophe-bad-non-anon-jid` | `CONNECTION_FAILED(PASSWORD_REQUIRED)` after DISCONNECTED | Prosody guest-vhost mismatch marker; `crates/xmpp` must emit the same CONNFAIL condition for an anonymous JID hitting an auth-only vhost [R-xs-002] |
| CONNFAIL `giving-up` | immediate `CONNECTION_FAILED(OTHER_ERROR)` | retry exhaustion marker from Strophe maxRetries |
| DISCONNECTED after anonymous fail | `PASSWORD_REQUIRED` | |
| DISCONNECTED after CONNFAIL | `OTHER_ERROR` + details `{shard_changed, suspend_time, time_since_last_success}` | `shard_changed` comes from the last BOSH response headers' `x-jitsi-shard` (xmpp.ts:929-950) |
| DISCONNECTED, intentional | `CONNECTION_DISCONNECTED` | |
| DISCONNECTED, unexpected, lastErrorStatus 5xx | `SERVER_ERROR` | BOSH endpoint must use 5xx for server-side refusal (strophe.util.ts:25-42, 74-81) |
| DISCONNECTED, unexpected, otherwise | `CONNECTION_DROPPED_ERROR` | |
| AUTHFAIL | `PASSWORD_REQUIRED` with message parsed from the SASL `<failure><not-allowed/><text>` raw stanza (xmpp.ts:165, 753-762) | JWT auth failures must put the human reason in `<text>` inside the SASL failure [R-xs-002] |

## 4. Private message JSON types (xmpp.ts:552-573)

`json-message` in `http://jitsi.org/jitmeet` namespace, sent from a known component JID, with a `type` field: `speakerstats` (with `users`), `av_moderation`, `breakout_rooms`, `filesharing`, `room_metadata`, `visitors`, `polls`. Each maps to one XMPPEvents event. HTML entities are unescaped before parsing because jigasi encodes them (xmpp.ts:1387-1390). The `crates/xmpp` component ports must emit exactly this shape [R-xs-023].

## 5. jiconop push at bind (xmpp.ts:803-811, 828-842)

A system-level `message` handler is armed before `connect`. Any message containing `services` or `query` children is parsed as disco info and fed into `_processDiscoInfoIdentities`; the handler deletes itself after the first informative message. This is the `mod_jiconop`-style push at bind ([R-xs-005], docs/03-control-plane.md#2.2). The push carries region/shard/component info without a client disco#info round trip.

## 6. Room JID and nickname rules (xmpp.ts:1197-1222)

`roomjid = <roomName>@<muc domain lowercased>/<nickname>`; the nickname is `onCreateResource(connection.jid, authenticatedUser)` or a random 8-char lowercase hex string. The endpoint id conventions of JitsiConference (JitsiConference.ts:610-637) are produced here.
