# 03 — Control Plane Architecture

| Field | Value |
|---|---|
| Document | 03-control-plane |
| Status | Approved |
| Date | 2026-10-15 |
| Applies to | The Rust `focus` and `xmpp` crates |

## 1. Purpose

This document describes the control plane: the focus (jicofo) and the XMPP server (Prosody plus the Jitsi plugins). It gives the full conference lifecycle. It ends with the requirement checklists for our two Rust crates.

## 2. Component map

### 2.1 jicofo (the focus)

| Area | Key sources (`jicofo` repo) | Role |
|---|---|---|
| Core | `jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java`, `FocusManager.kt`, `JicofoServices.kt` | Conference registry and wiring |
| Client protocol | `jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt` | Handles `conference` IQ from clients |
| Jingle | `jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java` | Builds media offers |
| Bridge selection | `jicofo-selector/.../bridge/` (BridgeSelector.kt, strategies) | Picks a bridge per conference |
| Colibri2 client | `jicofo-selector/.../bridge/colibri/Colibri2Session.kt` | Speaks `conference-modify` |
| Roles | `jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt` | Auto-owner and authenticated-owner |
| Mute | `jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt` | Audio/video/desktop mute |
| Recorder / SIP | `jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/`, `jigasi/` | Brewery discovery and control |
| Brewery | `jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java` | MUC-based service discovery |
| Health | `doc/health-checks.md`, `health/` | REST health and bridge pings |
| Visitors | `visitors/`, `xmpp/VisitorsManager.kt` | Large-meeting support |

Key behavioral facts:

1. The focus uses ordinary XMPP client logins, not components. It logs in as `focus@auth.<domain>`.
2. The focus uses two connections: a "client" connection for conference MUCs, and a "service" connection for the internal brewery MUC.
3. Colibri2 uses namespace `jitsi:colibri2`. Colibri v1 is deprecated.
4. The focus does not verify JWT signatures. It parses claims only (`JitsiToken.parseWithoutValidation`). Prosody verifies signatures at XMPP login.
5. Default bridge strategy is `SingleBridgeSelectionStrategy` (least loaded single bridge).

### 2.2 Prosody + Jitsi plugins

The plugins live in `jitsi-meet/resources/prosody-plugins/` (78 files). The canonical deployment defines these XMPP entities (source: `docker-jitsi-meet/prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua`):

| Entity | Type | Purpose |
|---|---|---|
| `<domain>` | VirtualHost | Client logins. JWT or internal auth. BOSH + WebSocket + SMACKS. |
| `guest.<domain>` | VirtualHost | Anonymous guests of authenticated users. |
| `auth.<domain>` | VirtualHost | Hosts the `focus` account. |
| `hidden.<domain>` | VirtualHost | Recorder and transcriber logins. |
| `internal-muc.<domain>` | MUC | Brewery rooms (`jvbbrewery`, `jibribrewery`, `jigasiBrewery`). |
| `conference.<domain>` | MUC | Conference rooms. |
| `lobby.<domain>` | MUC component | Lobby rooms. |
| `breakout.<domain>` | MUC component | Breakout rooms. |
| `focus.<domain>` | Component | Client proxy that forwards to the focus account. |
| `speakerstats.<domain>` | Component | Speaker stats. |
| `avmoderation.<domain>` | Component | AV moderation. |
| `metadata.<domain>` | Component | Room metadata. |
| `polls.<domain>` | Component | Polls. |
| `endconference.<domain>` | Component | Moderator ends the conference. |
| `visitors.<domain>` | Component | Visitor queue. |
| `filesharing.<domain>` | Component | File sharing. |

Key plugins (partial inventory):

| Plugin | Feature |
|---|---|
| `mod_auth_jitsi` / `mod_token_verification` / `luajwtjitsi.lib.lua` | JWT login. HS256 and RS256 through a JWK set. Claims `context.user`, `context.room`, `context.group`. |
| `mod_muc_lobby_rooms.lua`, `mod_persistent_lobby.lua` | Lobby gating with IQ error 407 and `<lobbyroom>` |
| `mod_muc_breakout_rooms.lua` | Breakout rooms |
| `mod_av_moderation_component.lua` | AV moderation; writes `startMutedMetadata` |
| `mod_polls_component.lua` | Polls over MUC messages |
| `mod_speakerstats_component.lua` | Dominant speaker totals |
| `mod_room_metadata_component.lua` | Room metadata JSON push |
| `mod_end_conference.lua` | Moderator ends conference |
| `mod_client_proxy.lua` | `focus.<domain>` proxy to `focus@auth.<domain>` |
| `mod_reservations.lua` | Room creation quota against an external HTTP API |
| `mod_visitors.lua`, `mod_visitors_component.lua`, `mod_fmuc.lua` | Visitor federation |
| `mod_jiconop.lua` | Pushes disco info (region, shard) and TURN services at bind |
| `mod_muc_meeting_id.lua`, `mod_jitsi_session.lua` | Meeting ID tagging |
| `mod_muc_rate_limit.lua`, `mod_muc_max_occupants.lua`, `mod_muc_hide_all.lua`, `mod_muc_filter_access.lua` | Abuse controls |
| `mod_muc_message_moderation.lua` | XEP-0425 message moderation |
| `mod_jibri_session.lua` | Recording session JWTs |
| `mod_turncredentials_http.lua`, `external_services` | TURN credential delivery (XEP-0215) |

## 3. Conference lifecycle

Numbered sequence. Each step names the XMPP exchange.

1. **Connect.** The client connects with XMPP over WebSocket (`wss://<domain>/xmpp-websocket`) or BOSH. SASL login. JWT when auth is enabled.
2. **Conference request.** The client sends IQ set `<conference xmlns='http://jitsi.org/protocol/focus' room='...'>` with `<property>` children. Usually it goes to the `focus.<domain>` proxy. An HTTP mirror exists at `POST /conference-request/v1`.
3. **Focus joins the MUC.** The focus joins `room@conference.<domain>` as owner. Presence carries component versions.
4. **Focus answers.** IQ result with `ready='true'`, `focusjid`, `session-id`, and properties. The client then joins the MUC.
5. **Bridge discovery.** The focus watches the brewery MUC. Bridges publish status in MUC presence. Health pings run every 10 seconds by default.
6. **Bridge allocation.** The focus picks a bridge with the configured strategy.
7. **Conference create on bridge.** Focus sends `<conference-modify xmlns='jitsi:colibri2' create='true'>`. The bridge answers `conference-modified`.
8. **Participant joins the MUC.** The focus checks client capabilities (disco, XEP-0115) and client requirements.
9. **Endpoint allocation.** Focus sends `conference-modify` with an `<endpoint create='true'>` element. The transport section sets `ice-controlling='true'` (hard-coded), media payloads, and initial sources.
10. **Jingle offer.** Focus sends `session-initiate` to the client. Contents: payload types, header extensions, BUNDLE group, ICE candidates, DTLS fingerprint, SCTP map.
11. **Jingle answer.** The client answers `session-accept` with its sources and SSRCs.
12. **Endpoint update.** Focus sends `conference-modify` with the endpoint's accepted transport and source map, plus `initial-last-n`.
13. **Bridge channel.** The bridge advertises its WebSocket URL in the transport. The client opens it. JSON messages flow (document 02, section 7).
14. **Source propagation.** Focus validates sources. It fans out `source-add` / `source-remove` Jingle IQs to every other participant.
15. **More participants.** Steps 8 to 14 repeat per participant.
16. **Moderation.** Mute: client IQ `mute` to focus, focus sends mute to the victim and `force-mute` to the bridge. AV moderation: client messages the `avmoderation` component; start-muted enforcement flows back through the focus.
17. **Recording / SIP.** Client sends `jibri` IQ to focus. Focus selects an idle jibri from the brewery and sends the start IQ. Jibri joins as hidden `recorder@hidden.<domain>`. SIP dial-out follows the same pattern (or Rayo IQs for jigasi).
18. **Teardown.** Last member leaves. Focus sends `conference-modify expire='true'` and stops auxiliary sessions. A moderator can destroy the room early via `end_conference`.

P2P mode bypasses steps 6 to 14. The two clients exchange Jingle directly through the MUC. Document 06 covers it.

## 4. Rust `focus` crate requirements

| ID | Requirement |
|---|---|
| R-fc-001 | The focus must implement the XMPP client stack: SASL, TLS, IQ routing, reconnection with conference stop semantics. |
| R-fc-002 | The focus must implement a MUC client: join, presence extensions, roster tracking with caps, role grants, room destroy, reconnect-join. |
| R-fc-003 | The focus must handle the `conference` IQ protocol with properties, JWT claim parsing, and the documented error mapping. |
| R-fc-004 | The focus must act as Jingle initiator: session-initiate, session-accept, transport-info, terminate, source-add/remove, session-info (mute, ICE restart). |
| R-fc-005 | The focus must implement the Colibri2 client: create/expire, endpoint create/update/expire, transport, sources, force-mute, initial-last-n, error handling. |
| R-fc-006 | The focus must implement the brewery pattern for bridges, jibri, and jigasi with presence-based tracking. |
| R-fc-007 | The focus must implement auto-owner election and authenticated-owner mode. |
| R-fc-008 | The focus must implement the three mute namespaces and AV moderation enforcement. |
| R-fc-009 | The focus must implement the jibri control state machine (start, pending, on, failure, retry). |
| R-fc-010 | The focus must serve `GET /about/health` and the optional conference-request REST mirror. |

## 5. Rust `xmpp` crate requirements (Prosody replacement)

The target is a drop-in replacement for the Prosody deployment described in section 2.2. Build order matters: sections 5.1 to 5.3 are the core. Section 5.4 is the Jitsi behavioral layer.

### 5.1 Core server

| ID | Requirement |
|---|---|
| R-xs-001 | Serve XMPP over WebSocket (RFC 7395) and BOSH (XEP-0124/0206). TCP with STARTTLS is optional for parity. |
| R-xs-002 | Implement SASL PLAIN plus pluggable auth backends: `internal_hashed`, JWT (`mod_auth_jitsi` semantics: HS256/RS256, JWK set, claims `context.*`, `aud`, `iss`), anonymous (guest vhost). |
| R-xs-003 | Implement stream management (XEP-0198) and resource binding. |
| R-xs-004 | Implement disco#info and disco#items (XEP-0030) and entity capabilities (XEP-0115) handling. |
| R-xs-005 | Implement XEP-0215 external services (TURN credential allocation) and the `mod_jiconop` push at bind. |
| R-xs-006 | Implement XEP-0199 ping. |
| R-xs-007 | Implement internal components (XEP-0114 style) or hardwired internal services for the component hosts in section 2.2. |
| R-xs-008 | Implement server-to-server federation only if visitors require it. Start without s2s. |

### 5.2 MUC (the core investment)

| ID | Requirement |
|---|---|
| R-xs-010 | Implement XEP-0045 MUC: roles, affiliations, config forms, admin and owner IQs, invitations, persistent rooms, room destroy, subject, history, status codes (104, 110, 307). |
| R-xs-011 | Provide a hook/event system around occupant join, affiliation change, config submit, message, and history. The Jitsi plugin behavior depends on these hooks. |
| R-xs-012 | Support mediated invitations and members-only rooms. |

### 5.3 Component services

Each component host in section 2.2 becomes a module of the `xmpp` crate or a separate service crate. Minimum behavior per component is defined by the corresponding `mod_*.lua` file. The analysis system (document 08) extracts exact behavior per plugin.

### 5.4 Jitsi behavioral layer

| ID | Requirement |
|---|---|
| R-xs-020 | Port lobby gating: members-only rooms, IQ error 407 with `<lobbyroom>`, moderator approvals, lobby MUC isolation. |
| R-xs-021 | Port breakout rooms. |
| R-xs-022 | Port AV moderation with `startMutedMetadata` integration to the focus. |
| R-xs-023 | Port polls, speaker stats, room metadata, end-conference, and file-sharing components. |
| R-xs-024 | Port rate limiting, max occupants, message filtering, and message moderation (XEP-0425). |
| R-xs-025 | Port the reservations HTTP client and the meeting-ID tagging. |

## 6. Rust `sip` crate requirements (transcription and translation gateway)

Added by the M0.9 doc-update pass: the jigasi transcription records previously carried `requirements: []` with a doc-gap note because no registry existed (STATE.md note, 2026-10-21). These IDs close that gap. The gateway joins conferences as a participant, captures its own audio mix, and publishes transcripts; the records under `analysis/records/jigasi/src/main/java/org/jitsi/jigasi/transcription/` are the behavior source.

| ID | Requirement |
|---|---|
| R-si-001 | The `sip` crate must run the transcription gateway session lifecycle: join/leave the conference as the transcriber, honor mute and translation start/stop controls, and provision the per-call XMPP account on its own thread (`RegisterThread`). |
| R-si-002 | The `sip` crate must implement the transcription pipeline: audio buffering into `TranscriptionRequest`s, `TranscriptionResult`/`TranscriptionAlternative` delivery to listeners, the silence filter, and the transcription started/ended events. |
| R-si-003 | The `sip` crate must implement pluggable transcription services with upstream-exact protocol behavior: Google Cloud, Vosk, Whisper WebSocket, and Oracle realtime (including the documented upstream defects, `docs/12-upstream-defect-ledger.md`). |
| R-si-004 | The `sip` crate must implement pluggable translation services: Bing, Google Cloud, LibreTranslate, and the `TranslationManager` fan-out to per-language listeners. |
| R-si-005 | The `sip` crate must implement transcript publishers with byte-exact output formats: the local JSON transcript handler, the REST transcript server, and the result/event publishers. |
| R-si-006 | The `sip` crate must implement transcription action handling (`action` messages over the `transcription-status` presence / json-message channels) and the `transcription-status`, `transcription-request`, `requestingTranscription`, `transcription-language`, `translation-language` presence payloads (docs/04 section 3). |

## 7. Build-order note

We build `focus` and `bridge` first. During M1 to M4 they run against a Prosody reference deployment. The `xmpp` crate grows in parallel (M5). Conformance tests compare Rust behavior against captured Prosody behavior (golden stanzas). Document 07 schedules this.

## Sources

- `jicofo` repository (modules and files in section 2.1), `master`, 2026-10-15.
- `jitsi-meet:resources/prosody-plugins/` (78 Lua files).
- `docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua`, `brewery.cfg.lua`, `visitors.cfg.lua`.
- `jitsi-xmpp-extensions` repository (protocol models).
- `jicofo:doc/conference-request.md`, `doc/health-checks.md`.
