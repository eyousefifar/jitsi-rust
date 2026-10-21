# CallControlMucActivator — deep walkthrough (sidecar)

Companion to `CallControlMucActivator.md`. All citations are `jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java` unless noted.

## 1. Startup and brewery wiring

`Main` lists this activator last in its activator chain (Main.java:338), so config and protocol factories exist first. `startWithServices` (99-132):

1. Grabs `ConfigurationService`, adds an OSGi service listener.
2. Enumerates every registered `ProtocolProviderService` and calls `initializeNewProvider` (106-114).
3. Fetches `SipGateway` and `TranscriptionGateway` if present, adds itself as `GatewayListener`, and constructs `CallControl(configService)`, then sets the gateways on it (116-131).

`initializeNewProvider` (222-244) filters to XMPP providers with a non-null `BREWERY` account property, adds a registration-state listener, and starts a `RegisterThread` with the account password. The comment at 296-300 explains a load-bearing assumption: IQ handlers are added to the connection object, so a reconnect that creates a new connection gets fresh handlers; none need removal.

`serviceChanged` (174-216) handles late registration of providers and of the two gateways, in both orders. `CallControl` may therefore be constructed three different ways (config-only, with SIP, with transcription) depending on arrival order.

## 2. Brewery room lifecycle

`registrationStateChangedInternal` (258-278): REGISTERED → `joinCommonRoom`, UNREGISTERING → `leaveCommonRoom` (348-375, null room name returns early — the authorized common account case).

`joinCommonRoom` (284-342) in order: register `DialIqHandler` and `HangUpIqHandler` on the connection (302-303), capture the connection resource and join the MUC as that nick (305-321), read the BOSH session id by reflection for logs (323-330), then push initial stats presence for that one provider (336). The `Statistics` writer (Statistics.java:830-890) only touches non-anonymous, registered providers with a `BREWERY` property and writes `conferences`, `participants`, `shutdown-in-progress`, `stress`, optional `region`, `version`, and transcriber stats into a `ColibriStatsExtension` presence. This presence is the load-balancing contract with the focus: `JigasiDetector`/`JigasiIqHandler` on the focus side read these stats to pick an instance (jicofo record, facts 5, 7).

## 3. The dial flow, end to end

1. Focus sends `<iq type="set"><dial ... xmlns="urn:xmpp:rayo:1">` with `Header` children to a jigasi brewery occupant. `RayoIqHandler.handleIQRequest` (802-814) builds the `CallContext` from account properties (`DOMAIN_BASE`, `BOSH_URL_PATTERN`, `MUC_DOMAIN_PREFIX`; CallContext.java:72-83) and dispatches.
2. `DialIqHandler.processIQ` (590-624) enqueues to the pool and returns null — Smack sends no synchronous reply. Pool rejection answers `internal_server_error` inline.
3. `processIQInternal` (626-654) calls `CallControl.handleDialIq` (see the CallControl record, facts 2-8): authorize, headers, `dial.out` span, gateway `createOutgoingCall`, `RefIq` with `xmpp:<callResource>`.
4. `setDialResponseAndRegisterHangUpHandler` (670-710) then waits for the session's MUC join via `WaitToJoinRoom` (716-772): a one-shot latch fired by `onJvbRoomJoined`, by `notifyConferenceLive(false)` (the not-live dial-out path, paired with `WebsocketClient` and `SipGatewaySession` fact 5), or by `onLobbyWaitReview` (lobby room captured in `lobbyRoom`). Timeout is `org.jitsi.jigasi.MUC_JOIN_TIMEOUT` (167-172). Room null → lobby room; still null → warn and reply with the unrewritten URI.
5. Reply `RefIq` URI is rewritten to `xmpp:<room identifier>/<nickname>` (700), and a fresh `HangUpIqHandler` is registered on the room provider's connection (704). Handler leak is accepted: the provider is unregistered with OSGi (663-666).
6. The focus receives the rewritten ref and stores it as the hangup target (jicofo `JigasiIqHandler` fact 6 relays it back to the requester).

## 4. Hangup

`HangUpIqHandler` (774-789) resolves `ctx.getCallResource()` through `CallControl.getSession` (SIP first, then transcription; CallControl.java:399-410) and calls `session.hangUp()` with no null check — a stale or forged hangup NPEs (fact 10 of the record). It runs synchronously on the Smack IQ thread, not the pool. Transcription sessions are reachable through `getSession` here even though `CallControl.handleHangUp` refuses them (CallControl.java:319-320) — an inconsistency to resolve deliberately in the port.

## 5. Account CRUD (REST-driven)

`addCallControlMucAccount` (428-480): dedupe by config id (same `ACCOUNT_UID` → no-op warn; different → remove first), write the id-pinned config prefix, set `ATLEAST_ONE_CONNECTION_PROP` so the reconnect plugin never gives up (473-475), then `loadAccount`. `removeCallControlMucAccount` (488-520) resolves the stored uid, uninstalls (which unregisters first), and cleans the reconnect flag. `listCallControlMucAccounts` (526-543) and `describeProvider` (550-574) scan the full config property list per call — O(all properties), acceptable only because they are admin-path or debug-path.

## 6. Rust actor mapping summary

- One task per brewery account: MUC join/leave, stats presence, IQ routing (facts 2-4, 13-14).
- One call-control actor: session table keyed by call resource, gateway handles, dial tasks (facts 5-9).
- Dial task: `tokio::spawn` + `oneshot` for the join wait (replaces latch + pool thread, facts 6, 8); reply sent by the owning account task to keep per-connection ordering.
- Deliberate deviations: hangup null-check answers an error IQ (fact 10); transcription hangup allowed or refused consistently (section 4); stats presence debounced (record, perf table).
