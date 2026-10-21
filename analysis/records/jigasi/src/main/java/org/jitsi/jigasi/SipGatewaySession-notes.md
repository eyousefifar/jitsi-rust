# SipGatewaySession — deep walkthrough (sidecar)

Companion to [SipGatewaySession.md](SipGatewaySession.md). All cites are `jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java` unless marked.

## 1. State machine

Two entry modes share one lifecycle. `destination == null` means dial-in (SIP arrived first); `destination != null` means dial-out (XMPP arrived first, 268-271, 505-511).

```
Dial-out: createOutgoingCall -> [MUC join via JvbConference]
          -> (conference live?) --no--> dial immediately via notifyConferenceLive(false) (599-645, 1239-1255)
          -> onConferenceCallStarted(null|jvbCall)
          -> tele.createCall(prefix+destination) (645) -> initSipCall (647)
          -> SIP CALL_IN_PROGRESS -> established, end span (1543-1555)
          -> SIP CALL_ENDED -> maybe 5 s delay -> sipCallEnded (1562-1602, 708-745)
          -> onJvbConferenceStopped -> hangUp or allCallsEnded (688-701)

Dial-in:  initIncomingCall -> initSipCall (948-961)
          -> waitForRoomName (963-973)
             -> onJoinJitsiMeetRequest maps headers -> joinJvbConference (747-782)
             -> 1 s timeout -> default room prop or BUSY_HERE hangup (1694-1713)
          -> JVB invite -> onConferenceCallInvited (505)
          -> onConferenceCallStarted(jvbCall) -> CallManager.acceptCall(sipCall) (565)
          -> same SIP state path as dial-out
```

Resume mode (fact 7 of the record): the SIP call is up and the XMPP side reconnects; `onConferenceCallStarted` accepts the JVB call instead of the SIP call and marks the reconnection stat (576-597). `hasCallResumeSupport() == true` enables it (1307-1310).

Notable asymmetry: `onJvbConferenceStopped` hangs up the SIP leg only when a SIP call exists; otherwise it ends the session (693-700). `sipCallEnded` stops the `JvbConference` only when it still exists, else ends the session (732-739). Whichever leg ends last calls `allCallsEnded` (420-430), which nulls `callContext` after notifying the gateway.

## 2. Thread and lock inventory (what the Rust actor replaces)

| Construct | Lines | Purpose | Rust replacement |
|---|---|---|---|
| `waitLock` + `WaitForJvbRoomNameThread` | 281-287, 1674-1752 | 1 s room-name wait on an incoming call | `tokio::time::sleep` in the session task |
| static `EXECUTOR` (`RecurringRunnableExecutor`) | 225-226, 1078, 1569 | shared scheduler for `ExpireMediaStream` (2 s interval) | per-session interval task |
| `heartbeatExecutor` (new pool per call) | 937-941, 741-744 | SIP INFO heartbeat | per-session interval task |
| 5 s delay thread on `CALL_ENDED` | 1586-1597 | let the MUC show the reason before leaving | `sleep(5 s)` task |
| `jsonToSendLock` + `LinkedList` | 313-318, 1344-1356, 1652-1656 | ordered SIP INFO JSON while connecting | owned `VecDeque` in the actor |
| `RegisterThread` (upstream caller of this class's gateway) | RegisterThread.java:55-60 | registration on its own thread | spawned register future |

None of these threads touches media bytes; all are control-plane timers or queues.

## 3. INVITE header map (dial-in)

| Context field | Default header | Config property | Lines |
|---|---|---|---|
| room name | (required arg) | `JITSI_MEET_ROOM_HEADER_NAME` is dial-out only | 755-757 |
| room password | `Jitsi-Conference-Room-Pass` | `JITSI_MEET_ROOM_PASS_HEADER_NAME` | 64-78, 758 |
| domain base | `Jitsi-Conference-Domain-Base` | `JITSI_MEET_DOMAIN_BASE_HEADER_NAME` | 121-142, 759 |
| tenant | `Jitsi-Conference-Domain-Tenant` | `JITSI_MEET_DOMAIN_TENANT_HEADER_NAME` | 144-161, 760 |
| auth token | `Jitsi-Auth-Token` | `JITSI_AUTH_TOKEN_HEADER_NAME` | 87-102, 761 |
| auth user id | `Jitsi-User-ID-Token` | `JITSI_AUTH_USER_ID_HEADER_NAME` | 104-119, 762 |
| visitor flag | `Jitsi-Visitor` | `JITSI_MEET_VISITOR_HEADER_NAME` | 163-176, 765 |

Dial-out adds the room name as `Jitsi-Conference-Room` (default) plus the context's extra headers, including `JigasiCallDirection` set by the gateway (606-645; SipGateway.java:41-51, 185).

## 4. SIP INFO JSON message types

Sent through `SipInfoJsonProtocol.sendJson` (jigasi:src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java:114-158). Types observed from this class:

| Message | Trigger | Lines |
|---|---|---|
| `SIP_CALL_HEARTBEAT` | heartbeat timer | 1794; protocol 305-317 |
| heartbeat response detection | incoming `t == SIP_CALL_HEARTBEAT` | 852-857 |
| `SIP_CALL_VISITOR` (enabled=true) | joined room as visitor | 1184-1193; protocol 319-332 |
| `SIP_CALL_IS_LIVE` | `notifyConferenceLive` | 1232; protocol 334-341 |
| `LOBBY_JOINED` / `LOBBY_LEFT` / `LOBBY_ALLOWED_JOIN` / `LOBBY_REJECTED_JOIN` | `notifyLobby*` methods | 1364-1443; protocol 160-208 |
| av-moderation enable/approve/deny | via `AudioModeration.onJSONReceived` and `muteViaSIPInfo` | 859-866, 1195-1199; AudioModeration record |

Queue rule (fact 11): queue while no call, no peers, or a non-empty queue; flush all at peer `CONNECTED` when the call is outgoing (1627-1634). Dial-in sessions have `destination == null`, so their `CONNECTED` does not flush — the queue flush condition keys on the outgoing case only. `unverified` whether this asymmetry is intentional; port it literally and add a test.

## 5. Sound notifications routing

`SoundNotificationManager` receives: MUC member presence updates (1131), focus-or-member join presence (1142-1154), member left (1165-1168), room joined (1179-1182), peer state changes (1636), lobby wait review (1212-1220), and max-occupants (1262-1265). The focus-vs-member split at join (1146-1152) exists because the focus presence carries start-muted info the sound manager must process, while member joins play the join sound.

## 6. Port checklist reminders

- Keep the dial-out "wait for live conference" behavior (fact 5); a stock focus relies on jigasi not dialing before `live=true` for non-live rooms (docs/03-control-plane.md#3 step 17).
- Keep `participantsCount` accumulation semantics from `AbstractGatewaySession` (its record fact 7); this file only triggers joins (1175-1201).
- `gatewayMediaDropped` (fact 9) is read by the health check through the base class (AbstractGatewaySession record fact 11); the Rust health probe must read the same flag.
- The 5 s delayed teardown shows the SIP hangup reason to MUC occupants (1575-1597); fixture must capture the presence status update order.
