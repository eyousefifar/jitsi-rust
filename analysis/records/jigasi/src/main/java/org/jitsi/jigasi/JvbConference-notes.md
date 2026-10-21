# JvbConference.java — detailed notes

Sidecar for [JvbConference.md](JvbConference.md). All citations `jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:<lines>` unless noted. Written during the P1 analysis pass (2026-10-21).

## 1. Lifecycle state machine

States held in plain fields: `started` (303-305), `mucRoom` (300), `jvbCall` guarded by `jvbCallWriteSync` (310-315), `lobby`/`lobbyEnabled` (397-402), `isVisitor`/`skipFocus`/`oldRoom`/`oldBosh` (439-456).

- `start()`: builds the resource identifier (SIP URI-derived or call-resource local part, 530-589), creates and loads a throwaway XMPP account, and if no provider matches yet, listens on the OSGi service registry (603-621, 623-655).
- `setXmppProvider`: one-shot, rejects providers with a different account id, computes the `features` extension before connecting, registers a registration listener, and either joins through the queue or spawns a `RegisterThread` (739-775; jigasi:src/main/java/org/jitsi/jigasi/util/RegisterThread.java).
- `registrationStateChanged` enqueues into `xmppInvokeQueue`; on REGISTERED it discovers components and joins (782-806). On CONNECTION_FAILED: one stats increment, leave room, `callContext.updateCallResource()` so the rejoin uses a fresh resource (815-846). A SASL "no supported mechanism" failure is treated as fatal config error and stops everything (833-840); any other failure hangs up the JVB leg with 502 "Connection failed" (843-845).
- `stop()`: symmetric teardown — remove listeners, clean moderation and visitor handlers, notify `onJvbConferenceWillStop`, leave the room, disconnect the visitors websocket, hang up the JVB call with `unloadAccount=true`, unload the XMPP account (only when no JVB call was ever made, 712-718), notify `onJvbConferenceStopped`, clear the call (660-730).

## 2. Join path (`joinConferenceRoom`, 951-1276)

Order matters; each step is wire-visible:

1. Register MUC presence listener and DTMF listener; grab the jitsi-meet tools operation set (953-968).
2. `findRoom`, then decorate the `ChatRoomJabberImpl` presence with: Nick (display name, 986-994), region (996-1003), version stat (1005-1007), an `initiator` extension wrapping all `CallContext` extra headers (1012-1027), the precomputed features (1031), statsId (1033-1037). Transcribers add a presence listener on the room to detect a second transcriber (1039-1045).
3. `audioModeration.notifyWillJoinJvbRoom` — mute IQ handler registered before invite/join (1052-1055).
4. `inviteFocus` sends a `conference` IQ to `focus.<roomJidDomain>` and waits for the response so the focus joins first, mimicking web behavior (1059-1066, 2062-2146). The response may carry `vnode` (visitor node); with visitors enabled and not a transcriber, jigasi re-aims at `<vnode>.meet.jitsi`: unregisters the provider, unloads the account, rewrites the room name, rebuilds the account with `&vnode=` on the BOSH URL, and returns to wait for the new provider (1068-1105).
5. `inviteTimeout.scheduleTimeout()` before joining (1110-1114). Join as nickname with optional password (1116-1126), set default presence status, `traceEvent("muc.joined")`, `gatewaySession.notifyJvbRoomJoined()` (1130-1137). If a visitors-queue websocket is connected, the conference is live; disconnect it (1139-1144).
6. Register the room-configuration stanza listener (status 104 triggers re-read, 1146-1159, 2624-2645) and, for visitors, the `VisitorIqHandler` (1154-1158). Then `updateFromRoomConfiguration` (1162).

Failure handling in the catch (1168-1275):

- `OperationFailedException.REGISTRATION_REQUIRED` means lobby: fetch `lobbyroomjid` from the exception data, build a `Lobby` and join it (1170-1243; jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java).
- Error code 101 (`NOT_LIVE_ERROR_CODE`) means the conference is not live: notify the session and connect the visitors-queue `WebsocketClient`; the queue later re-invites through `notifyConferenceLive` (1245-1255; jigasi:src/main/java/org/jitsi/jigasi/visitor/WebsocketClient.java).
- `XMPPErrorException` cause with `service_unavailable` notifies `handleMaxOccupantsLimitReached` (1258-1267).
- Anything else: `fireGatewaySessionFailed` then `stop()` (1272-1274).

## 3. Focus invite (`inviteFocus`, 2062-2146)

`conference` IQ of type set to `focusResourceAddr + "." + roomJidDomain` (2100-2101). Attaches `traceparent` extension and a W3C `traceparent` property from the setup span (2078-2085). When visitors are enabled it adds `visitors-version=1` and, if `callContext.isRequestVisitor()`, `visitor=true` (2087-2094). Waits on a `StanzaCollector` (2115-2116). With a visitors queue configured, a `live=false` property throws the not-live error (2120-2127). Returns `vnode`.

## 4. JVB call handling

- `JvbCallListener.incomingCallReceived` (1688-1785): only calls whose peer resource equals `focusResourceAddr` are accepted; others hang up 403 (1712-1723). A second call while one exists hangs up 200 "Call completed elsewhere" (1725-1731). On accept: store the call under `jvbCallWriteSync`, tag it with the `CallContext`, attach conference and property listeners, set a peer-state listener that flips presence status to CONNECTED for incoming (non-dial-out) calls (1746-1766), disable hole punching, and disable local audio transmission for visitors (1768-1780). Then notify the session `onConferenceCallInvited` (1784).
- `JvbCallChangeListener` (1794-1830): on `CALL_IN_PROGRESS` trace `jvb.call.established`, notify `onJvbCallEstablished`, run `maybeProcessStartMuted`, and schedule the media-activity check 5 s out (1811-1823). On `CALL_ENDED` run `onJvbCallEnded` (1825-1828).
- `onJvbCallEnded` (1301-1332): clears the call; if the invite timeout is disabled or the session has no call-resume support, stop; otherwise keep the SIP leg waiting and count the "waiting" stat (session `onJvbCallEnded` hook).
- `setJvbCall` reschedules or cancels the invite timeout on every change (2153-2170).
- `MediaActivityChecker` (2784-2852): after 5 s, if there is no peer, no audio stream, or zero input activity time, increment `totalCallsJvbNoMedia` and stop the conference.
- `propertyChange` on `TRANSPORT_REPLACE_PROPERTY_NAME` (bridge migration) leaves the room and rejoins (1650-1664).

## 5. Room membership

`memberPresenceChangedInternal` (1406-1472): MEMBER_JOINED cancels the empty timeout and increments the session count; MEMBER_UPDATED forwards presence; MEMBER_LEFT/KICKED/QUIT forwards and removes the matching `ConferenceMember` from the JVB call peer. `processChatRoomMemberLeft` (1481-1560): focus leaving hangs up 502 (1488-1496); with lobby enabled and no dedicated moderator, or when `ALLOW_ONLY_JIGASIS_IN_ROOM` is false, a room of only jigasi makes everyone leave — with a lobby-destroyed sound on the SIP side or a plain stop for transcribers (1508-1543). For transcribers, only-bots-in-room schedules the empty timeout (1545-1559).

`localUserPresenceChanged` (1572-1589): being kicked or room destroyed stops the conference.

## 6. Room configuration and metadata

`updateFromRoomConfiguration` (2248-2289) disco#infos the room and reads the data form: lobby room field, single-moderator field, room metadata field, meeting id. `processRoomMetadataJson` (2291-2360): for SIP sessions, `startMuted.audio` feeds `AudioModeration.setStartAudioMuted`; for transcribers, `recording.isTranscribingEnabled`, `transcribingLanguages`, and `transcribingCount` drive the transcription session. `RoomMetadataListener` receives pushes from the room_metadata component (2650-2665).

## 7. Visitor flows

- Main-room to visitor: after `inviteFocus` returns a `vnode` (section 2 step 4), the account is rebuilt on the visitor node with `&vnode=`.
- Demote request: `VisitorsMessagesListener` parses `type=visitors, action=demote-request` messages, leaves the room, sets `requestVisitor`, and rejoins through the invite path (2368-2397).
- Promotion: `VisitorIqHandler` (2673-2779) on an allowed `VisitorsPromotionResponseExtension` notifies the SIP side (`createSIPCallVisitors(false)`), leaves the room, and registers a one-shot OSGi listener waiting for the current provider's UNREGISTERING; then it restores the old room name, builds a new account with `&customusername=<username>` on the BOSH URL, clears visitor state, sets `skipFocus=true`, and recreates the account (2709-2759). The JVB call hangs up first so the SIP leg drops and re-establishes.

## 8. Account construction (`createAccountPropertiesForCallId`, 1835-2012)

Base properties: USER_ID `node@roomJidDomain`, server address/port 5222, resource = node, resource priority 30, anonymous auth, DTLS-SRTP on, ICE on, no UPnP, default STUN (1839-1868). Then every `org.jitsi.jigasi.xmpp.acc.*` config property overrides/adds (1870-1971): `PASS` is captured into `xmppPassword` for the `ServerSecurityAuthority` credential path with a long comment explaining why dynamic accounts cannot store passwords; `BOSH_URL_PATTERN` seeds the context bosh URL when absent; `USER_ID` can be uniquified with a random hex suffix. The BOSH URL gets `{roomName}` replaced and the `room` query parameter URL-encoded (1973-1997). `ACCOUNT_UID` is `Jabber:<user>/<node>` to keep authenticated dynamic accounts unique (1999-2002). Translator mode is disabled when the session does not support it (2004-2009).

## 9. Threading model

One static `xmpp-executor-pool` (198). Two unbounded `PacketQueue<Runnable>` per instance: `xmppInvokeQueue` and `xmppSendQueue` (204-209, 481-522). Every external callback (registration change, member presence, local presence, call events, property change, join request, JSON received) is funneled through `xmppInvokeQueue.add`, so instance state mutates on one queue; sends go through `xmppSendQueue` (785, 1403, 1569, 1653, 1669, 1681, 1690, 1800, 2406, 2438). Exceptions inside queue items are logged and swallowed. `inviteFocus` and the mute IQ still block their queue thread on `StanzaCollector` replies (2115-2116; jigasi:.../AudioModeration.java:386-388).

## 10. Timers

`JvbConferenceStopTimeout` (2478-2619) is a thread-per-timeout design: a dedicated `Thread` waits on a monitor with the timeout, a `willCauseTimeout` flag distinguishes cancel from fire, and firing sets `endReason`/`endReasonCode` (TIMEOUT) and calls `stop()`. Two instances: invite timeout (30 s default from `AbstractGateway.getJvbInviteTimeout`, scheduled before join and re-armed by `setJvbCall`) and empty timeout (transcriber bots-only case, default 30 s from `AbstractGateway.getEmptyCallTimeout`). `checkReceivedMediaTimer` is a shared static `Timer` for the 5 s media check (186, 1823).
