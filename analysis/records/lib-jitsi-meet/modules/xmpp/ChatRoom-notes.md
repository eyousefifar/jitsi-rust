# ChatRoom-notes — deep material for ChatRoom.ts

This sidecar holds the detail that does not fit the 150-line record. All citations are `lib-jitsi-meet:modules/xmpp/ChatRoom.ts` unless marked.

## 1. Event routing into ChatRoom

`MucConnectionPlugin` (strophe.emuc.ts) registers the strophe handlers once per connection and fans out to per-room `ChatRoom` instances:

| Stanza | Handler | Routing |
|---|---|---|
| `presence` | `onPresence` (strophe.emuc.ts:114-134) | room looked up by bare from-jid; `room.onPresence(pres)` |
| `presence type=unavailable` | `onPresenceUnavailable` (strophe.emuc.ts:143-151) | `room.onPresenceUnavailable(pres, from)` |
| `presence type=error` | `onPresenceError` (strophe.emuc.ts:160-168) | `room.onPresenceError(pres, from)` |
| `message` | `onMessage` (strophe.emuc.ts:177-186) | `room.onMessage(msg, from)` |
| `iq type=set` ns `http://jitsi.org/jitmeet/{audio,video,desktop}` | `onMute`/`onMuteVideo`/`onMuteDesktop` (strophe.emuc.ts:56-60) | delegates to the room's `onMute*` |
| `iq type=set` ns `jitsi:visitors` | `onVisitors` | lobby/visitor flow |
| `iq type=set` ns `jitsi:client-requirements` | `onClientRequirements` (strophe.emuc.ts:63-64) | `ChatRoom.onClientRequirements` |

`createRoom` refuses duplicate bare jids (strophe.emuc.ts:73-80). One `ChatRoom` per joined room; the main room and the lobby room coexist as two instances.

## 2. Join and presence state machine

1. `join()` first sends the conference IQ through `moderator.sendConferenceRequest` unless `options.disableFocus` (532-559; lib-jitsi-meet:modules/xmpp/moderator.js:301-310 deduplicates with `conferenceRequestSent`). Only after the pre-join resolves does it send the initial MUC presence (548-556).
2. Initial presence carries `<x xmlns='http://jabber.org/protocol/muc'/>`, optional `<password>`, optional `<billingid>` (the settings machine id, only when `moderator.targetUrl` is set), and `<flip_device>` when `replaceParticipant` (565-597).
3. After the join presence it calls `connection.flush()` so the stanza is on the wire immediately (605-611).
4. A connection-status listener re-sends the cached presence when the connection reconnects and `presenceUpdateTime > presenceSyncTime` (470-475, 550-554).
5. `addOrReplaceInPresence` stores one node per tag name, deduplicates by deep equality (`isEqual`), and stamps `presenceUpdateTime` (2266-2281). `removeFromPresence` also stamps (2299-2304). Join re-sends presence once when local state changed during the join window (958-960).
6. Self-presence (`from === myroomjid`) with role from `muc#user item@role` (default `none`) drives `joined`, `MUC_JOINED`, `LOCAL_ROLE_CHANGED`, and a deferred `discoRoomInfo()` (936-977). Status code 110 marks authoritative self-presence; with 110 the room also parses `<permissions xmlns='http://jitsi.org/jitmeet'>` into a name/value map and emits `PERMISSIONS_RECEIVED` (979-993).
7. `MUC_JOIN_IN_PROGRESS` fires once on the first presence, for timing (927-934).

## 3. onPresence member fields (per occupant)

`IRoomMember` fields and their presence sources (43-61, 823-925):

| Field | Presence source | Notes |
|---|---|---|
| `affiliation`, `role`, real `jid` | `muc#user > item` attributes | 842-849 |
| `isFocus` | `moderator.isFocusJid(item@jid)` | lib-jitsi-meet:modules/xmpp/moderator.js:129 |
| `isHiddenDomain` | real jid domain equals `options.hiddenDomain` | 851-854 |
| `botType` | `<bot type=...>` | 877-887 |
| `nick` (display name) | `<nick>` text | 888-890 |
| `isSilent` | `<silent>` text | 891-893 |
| `id` | `<userId>` text | 894-896 |
| `statsID` | `<stats-id>` text | 897-899 |
| `identity` | `<identity>` with `<user>` and `<group>` children; `hidden-from-recorder` / `video-hidden-from-recorder` only parsed when `hiddenFromRecorderFeatureEnabled` | 269-302 |
| `features` | `<features><feature var=.../></features>` | 441-453, 903-906 |
| `region` | `<jitsi_participant_region>` | 907-910 |
| `version` | `<stat name='version' value=...>` | 911-923 |
| `isReplaceParticipant` | `<flip_device>` present | 839-840 |

The whole presence is converted to a JSON tree (`packet2JSON`, 206-229) and stored in `lastPresences[from]` (871). `SignalingLayerImpl` reads that cache for source-name and legacy media state (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts:242, 268, 273).

New-member event: `MUC_MEMBER_JOINED` carries 12 arguments in fixed order: from, nick, role, isHiddenDomain, statsID, status, identity, botType, real jid, features, isReplaceParticipant, isSilent (1008-1021). The focus occupant never fires it; it calls `_initFocus` instead (1002-1003).

Update path differences worth porting: role change emits `MUC_ROLE_CHANGED` (1032-1036); the focus jid can arrive late because of a prosody race, handled at 1052-1069; features changes are compared with `isEqual` and emit `PARTICIPANT_FEATURES_CHANGED` (1092-1095).

## 4. Second presence pass (extension nodes)

After join/member events, a second loop over the same nodes fires per-node events (1102-1193):

- `nick` → `DISPLAY_NAME_CHANGED` (skipped for focus) — 1106-1119.
- `silent` → `SILENT_STATUS_CHANGED` — 1120-1125.
- `bridgeNotAvailable` (focus only) → `BRIDGE_DOWN` once — 1126-1131.
- `conference-properties` (focus only) → key/value map → `CONFERENCE_PROPERTIES_CHANGED` — 1132-1146. Jicofo pushes `audio-limit-reached`, `video-limit-reached`, `bridge-count`, and similar keys here (consumed at lib-jitsi-meet:JitsiConference.ts:2236-2294).
- `transcription-status@status` — accepted only from a hidden-domain member with the transcriber feature — 1147-1167.
- `call-control@phone,pin` → `PHONE_NUMBER_CHANGED` — 1168-1178.
- `etherpad` (focus only) → tag-presence handlers — 1179-1183.
- Any tag starting `jitsi_participant_` is batched into one map and delivered through the single `participantPropertyListener` callback, resource-participant-id keyed — 1184-1202, 1221-1223. The lobby room has no listener, and an exception here would tear down the strophe handler, hence the optional call (1199-1201).
- Everything else goes to `presHandlers` tag listeners via `_processNode`, which swallows handler exceptions — 482-494.

## 5. Leave, kick, destroy

`onPresenceUnavailable` order of checks (1500-1611):

1. `<ignore xmlns='http://jitsi.org/jitmeet/'>` → return, no event (1503-1505).
2. `muc#user > destroy` → `MUC_DESTROYED(reason, alternate jid)` and emuc cleanup (1509-1523).
3. Status 307 → `KICKED(isSelfPresence, actorNick, kickerResource, reason, isReplaceParticipant)`; fired for self and remote kicks (1526-1558).
4. Status 110 → delete every member and last presence, notify `MUC_MEMBER_LEFT` for each non-focus, emuc cleanup, then `MUC_LEFT` only when not kicked (kick carries both 110 and 307) (1560-1579).
5. Otherwise → delete the member, `MUC_MEMBER_LEFT(from, reason)`; if the member was a hidden-domain transcriber and transcription was on, reset transcription status with `exited abruptly`; if the member was the focus, `FOCUS_LEFT` (1580-1610).

`leave()` disposes the six sub-components, waits for `MUC_LEFT` with a 5000 ms timeout, cleans up on timeout, and returns `Promise.allSettled` (2719-2766). `doLeave` double-flushes around the unavailable presence on BOSH to win the unload race (618-647).

## 6. Room administration IQs

- `kick`: `muc#admin` set, `item nick={resource} role='none'` plus reason (2025-2045).
- `setAffiliation`: `muc#admin` set, `item affiliation=... jid={bare}` plus fixed reason text (1993-2018).
- `lockRoom`: get `muc#owner` form; only acts when `muc#roomconfig_roomsecret` exists; submits `roomsecret`, `passwordprotectedroom` 0/1, `muc#roomconfig_membersonly true` when members-only, and `muc#roomconfig_whois=anyone` as a prosody 0.9 workaround (2056-2149).
- `setMembersOnly`: first grants `member` affiliation (single IQ, multiple items) to every present occupant whose real jid is known and whose affiliation is not already owner/admin/member (MEMBERS_AFFILIATIONS, 257); then submits `muc#roomconfig_membersonly`; re-submits the password fields when the room is locked (2160-2255).
- `createNonAnonymousRoom`: submits `muc#roomconfig_whois=anyone` (766-816).
- Errors in these IQ paths go through `handleStropheError` (StropheErrorHandler), which only logs and reports (unverified detail; see its record).

## 7. Messages (send and receive matrix)

Send paths: `sendMessage` (groupchat; `body` or custom element with xmlns `http://jitsi.org/jitmeet`; `stripXMLInvalidChars`; optional XEP-0461 `<reply to=.../>`; optional explicit stanza id) 1232-1261; `sendPrivateMessage` (chat type, `roomjid/nick` or direct jid) 1299-1326; `sendReaction` (`urn:xmpp:reactions:0` with `id`, one emoji per `<reaction>` after regex match, plus `urn:xmpp:hints` store; private reactions use type `chat`) 1269-1287; `sendMessageCorrection` (XEP-0308 `<replace id=.../>` + store hint) 1345-1389; `sendMessageRetraction` (`urn:xmpp:message-retract:1` + fallback body + store hint) 1391-1439; `setSubject` (groupchat `<subject>`, deduplicated locally) 1447-1461; `moderateMessage` (`urn:xmpp:fasten:0` `<apply-to id=...>` wrapping `urn:xmpp:message-moderate:1` `<moderated>` with `urn:xmpp:message-retract:1` `<retract>` and optional `<reason>`) 1469-1492.

Receive order in `onMessage` (1619-1845), first match wins:

1. type `error` → `SETTINGS_ERROR_RECEIVED` (custom `<settings-error>`) or `CHAT_ERROR_RECEIVED` (1619-1637).
2. `<reactions>` → filter each child through the emoji regex, emit `REACTION_RECEIVED(from, list, id)` (1639-1660).
3. `<subject>` → update + `SUBJECT_CHANGED` (1663-1675).
4. Delay stamps: XEP-0203 `<delay@stamp>` or legacy `jabber:x:delay` reformatted to ISO (1677-1694). Delayed messages suppress the JSON delivery (fact below) and carry the stamp to chat events.
5. From the bare room jid only: status 104 → re-run `discoRoomInfo()`; `muc#user > invite` → `INVITE_MESSAGE_RECEIVED` with optional room password (1696-1713).
6. `<json-message xmlns='http://jitsi.org/jitmeet'>` → parse and emit `JSON_MESSAGE_RECEIVED` only when not delayed (subtitles rule) (1715-1730).
7. `<apply-to xmlns='urn:xmpp:fasten:0'>` with `moderated` + `retract` → `MESSAGE_MODERATED`, but only from the bare room jid; a stanza with a resource is an occupant's relayed request and is ignored (1732-1759).
8. `<replace xmlns='urn:xmpp:message-correct:0'>` → `MESSAGE_CORRECTED` (1761-1777).
9. `<retract xmlns='urn:xmpp:message-retract:1'>` → `MESSAGE_RETRACTED` (1779-1795).
10. `<body>` → `PRIVATE_MESSAGE_RECEIVED` (type chat) or `MESSAGE_RECEIVED` (type groupchat) with visitor display-name handling: `<display-name xmlns='http://jitsi.org/protocol/display-name' source='visitor'>` plus XEP-0033 `address[type='ofrom']` is honored only when from is the bare room jid, because only the visitor relay rewrites from (1797-1845).

## 8. onPresenceError classification

Errors on presence (1854-1986), first match wins:

| Condition (element under `<error>`) | Emitted | Extra behavior |
|---|---|---|
| type `auth` + `not-authorized` | `PASSWORD_REQUIRED` | none |
| type `cancel` + `not-allowed`, to-domain is anonymousdomain | `ROOM_JOIN_ERROR` | rejoin path hint |
| type `cancel` + `not-allowed` with text `Room creation is restricted` or `room-does-not-exist` (jitmeet ns) | `ROOM_CONNECT_NOT_ALLOWED_ERROR` with `AUTH_ERROR_TYPES.ROOM_CREATION_RESTRICTION` | retries join up to 3 times with `getJitterDelay(retry, 500, 1.5)` (1-3 s), resets `conferenceRequestSent` first |
| `authentication-required` (jitmeet ns) | `ROOM_CONNECT_NOT_ALLOWED_ERROR` with `ROOM_UNAUTHENTICATED_ACCESS_DISABLED` | none |
| `no-main-participants`, `promotion-not-allowed`, `no-visitors-lobby` (`jitsi:visitors`) | same error event with matching `AUTH_ERROR_TYPES` | visitor flow |
| generic `not-allowed` + own jid + is breakout room | emits `BREAKOUT_ROOMS_MOVE_TO_ROOM(mainRoomJid)` | routes back to main room instead of hard failure |
| `resource-constraint` | `ROOM_TIME_LIMIT_ERROR` | dead end, no retry |
| `service-unavailable` | `ROOM_MAX_USERS_ERROR` with visitors flag | none |
| type `auth` + `registration-required` | `ROOM_CONNECT_MEMBERS_ONLY_ERROR(lobbyRoomJid, waiting-for-host)` | lobby entry; `<lobbyroom>` custom child carries the lobby jid |
| type `modify` + `displayname-required` (jitmeet ns) | `DISPLAY_NAME_REQUIRED(@lobby)` | lobby flow |
| anything else | `ROOM_CONNECT_ERROR` | none |

Any presence error on our own jid resets `moderator.conferenceRequestSent` so the next attempt re-sends conference-iq (1857-1862).

## 9. Focus-directed mute and client requirements

- `muteParticipant` sends `iq set` to `focusMucJid` with `<mute jid=... xmlns='http://jitsi.org/jitmeet/{mediaType}'>true|false</mute>` (2533-2558). Same shape for audio, video, desktop.
- `onMute`/`onMuteVideo`/`onMuteDesktop` accept only `from === focusMucJid`, require text `'true'`, and emit `AUDIO_MUTED_BY_FOCUS` / `VIDEO_MUTED_BY_FOCUS` / `DESKTOP_MUTED_BY_FOCUS` with the `actor` attribute (2566-2711). Unmute (text `'false'`) is ignored with a warning.
- `onClientRequirements` accepts only the focus; ns `jitsi:client-requirements`; attributes `action` (`reject`/`warn`), children `missing-feature` with required `var` and `level` (`hard`/`soft`) plus optional `name`, `details`, `url`; unknown actions and elements without var/level are dropped; emits `CLIENT_REQUIREMENTS_RECEIVED` (2596-2657). With `action=reject` the client stays in the room but is never invited to a media session (83-90, 2588-2591).

## 10. Misc

- `IQ_TIMEOUT` is 10000 ms (185).
- `getShortTermCredentials` sends XEP-0215 `credentials` (`urn:xmpp:extdisco:2`) with `<service host type='short-lived-token'>` to the XMPP domain, caches the password, and invalidates 10 s before `expires` (2792-2839).
- `end()` refuses in a breakout room and sends `<message to={endConferenceComponentAddress}><end_conference/></message>` (2771-2784).
- `getMediaPresenceInfo` reconstructs `codecType`, `videoType`, and muted state from cached legacy presence nodes (`audiomuted`, `videomuted`, `videoType`, `jitsi_participant_codecType`) for endpoints without source-name signaling (jigasi, old mobile) (2373-2420).
- `dial`/`hangup` delegate to the rayo plugin with the room password and focus jid (2448-2459).
