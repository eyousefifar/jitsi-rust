---
id: jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/AudioModeration.java
lang: java
loc: 699
kind: source
priority: 1
target: sip
subsystem: sip.moderation
status: done
decision: port
risk: medium
requirements: [R-fc-008]
touchpoints: ["mute@http://jitsi.org/protocol/audio-mute", "av-moderation@http://jitsi.org/protocol/av-moderation", "json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, tracing, serde_json]
perf_items: 2
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["av-moderation/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/RaiseHandExtension.java]]"
---
## Purpose

`AudioModeration` handles all mute logic for the SIP leg of a session: start-muted, remote mute from the focus (`mute` IQ), mute requests arriving over SIP JSON (the IVR), and AV moderation state (moderators may unmute, visitors raise a hand). It mirrors mute state between the two legs: XMPP presence extensions one way, SIP INFO JSON the other.

## In the system

`JvbConference` constructs one per session (skip for transcribers) and exposes it (jigasi:.../JvbConference.java:473-480, 525-528). The conference registers its mute IQ handler before joining the room and its presence extension set (jigasi:.../JvbConference.java:1052-1055; jigasi:.../AudioModeration.java:174-193). SIP-side JSON arrives via `SipGatewaySession.onJSONReceived` routing into `onJSONReceived` (jigasi:.../AudioModeration.java:220-305). `JvbConference` discovers the AV moderation component address and feeds it in (jigasi:.../JvbConference.java:879-887). The stop path cleans listeners (jigasi:.../JvbConference.java:678-682).

## Behavior notes

1. Feature `http://jitsi.org/protocol/audio-mute` is advertised only when `org.jitsi.jigasi.ENABLE_SIP_STARTMUTED` is on, via `JigasiBundleActivator.isSipStartMutedEnabled` (jigasi:.../AudioModeration.java:55, 132-141, 208-211; jigasi:.../JigasiBundleActivator.java:176-180).
2. A static shared `initialAudioMutedExtension` (value false) is added to the join presence, then removed before any real mute update so it cannot overwrite it (jigasi:.../AudioModeration.java:81-85, 179, 321-323). A static `lowerHandExtension` is likewise reused and added on unmute (112, 326-328).
3. `notifyWillJoinJvbRoom` registers the `MuteIqHandler` before the invite and join so no mute IQ is missed (174-193). `clean()` must unregister it from the connection or Smack weak references leak connections (161-167).
4. `onJSONReceived` parses the SIP JSON protocol. `t == REQUEST_ROOM_ACCESS` forwards the room password to `JvbConference.onPasswordReceived` (237-241). `type == "muteResponse"` with status OK updates presence (256-273). `type == "muteRequest"`: as a visitor an unmute becomes `raiseHand()`; otherwise `mute(bAudioMute)` and a SIP response with OK or failure (274-298).
5. `mute(false)` is refused while AV moderation is enabled and we are not allowed to unmute; instead the hand is raised and false returned (351-360). Otherwise it mutes the gateway session (the actual SIP audio), and when AV moderation is on, sends a `mute` IQ set to the focus room JID and blocks on the result (362-405).
6. `setChatRoomAudioMuted` sends the `AudioMutedExtension` presence extension through `OperationSetJitsiMeetToolsJabber` (313-341).
7. `maybeProcessStartMuted` acts only when the start-muted flag is set, muting is supported, and both the JVB call and the SIP call are `CALL_IN_PROGRESS`; it sends the SIP INFO mute request and resets the flag so a reconnect does not repeat it (414-440).
8. `MuteIqHandler` accepts only requests whose resource equals `focusResourceAddr`; anything else gets `item_not_found` (596-607). A mute request mutes the session and notifies the IVR via SIP INFO (609-616).
9. AV moderation messages arrive as `json-message` from the component address; only `mediaType == "audio"` is processed (631-660). `enabled` sets the flag and notifies the IVR unless we are OWNER or MODERATOR (662-679); `removed` denies unmute; `approved` allows it (680-689).
10. `localUserRoleChanged` flips `isAllowedToUnmute` on role grants and revocations and notifies the IVR either way (528-561).
11. `setAvModerationAddress` adds an async stanza listener filtered by the component's from address; `cleanXmppProvider` removes it only at teardown, deliberately surviving lobby moves (489-526).

## Rust design

A `Moderation` actor per session, owned by the `JvbConference` task. Inputs: `MuteIq` from the XMPP client, SIP JSON messages from the SIP leg, role-change and AV-moderation events from the MUC, and the start-muted flag. Outputs: presence extension sends, SIP JSON sends, and `SessionMute(bool)` calls on the SIP leg.

State: `av_moderation_enabled: bool`, `allowed_to_unmute: bool` (default true), `start_audio_muted: bool`. The XMPP `mute` IQ send becomes a request/response over the XMPP client with a timeout; the upstream blocking `StanzaCollector.nextResultOrThrow` (jigasi:.../AudioModeration.java:386-388) becomes `await`ing a `oneshot`, matching the docs/09 pattern of never parking a thread for a reply.

Presence bookkeeping (facts 2, 6) ports as a small presence-extension map per occupant publication in the `sip` crate's MUC client; the remove-before-send ordering is observable to other clients and must be kept.

SIP JSON protocol encoding lives in [jigasi:src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java] and ports with serde; this file keeps only the dispatch.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Async await instead of blocking `StanzaCollector` for the mute IQ reply | No parked thread per mute operation | low | Checklist item 3: the blocking reply wait leaves the shared XMPP thread pool idle-parked (jigasi:.../AudioModeration.java:386-388) |
| Parse SIP JSON with `serde_json` into typed messages once | One parse, no `JSONObject` tree churn | low | Checklist item 1: mute control messages are low-rate; gain is small but the typed model removes the cast-and-fail paths of facts 4 and 9 |

Checklist (docs/10#5): 1. allocations: per control message, small. 2. copies: JSON string copies, reduced above. 3. locks: none beyond session actor. 4. syscalls: none. 5. at 10x: N/A, one moderation channel per session, low rate. 6. techniques: async state machine; none of the packet-path sections apply.

## Tests and fixtures

No upstream unit test covers this file; `CallsHandlingTest` touches mute only indirectly. Port-level tests: focus mute IQ accepted, non-focus rejected with `item_not_found` (fact 8), unmute refusal with raised hand (fact 5), start-muted sequencing (fact 7). Fixture `av-moderation/`: one `mute` IQ set/result pair, one `json-message` with `av_moderation` enabled payload, one SIP JSON mute request/response pair. Required because behavior is wire-visible (risk:medium gate).

## Open questions

1. The `MuteIq`/`MuteIqProvider` classes live in sip-communicator (`net.java.sip.communicator.impl.protocol.jabber`), which is not in `reference/`; the exact IQ XML shape is `unverified` here. Resolve from the upstream sip-communicator clone or a captured stanza before building the `av-moderation/` fixture. blocked: needs live capture or deployment survey — not statically answerable
2. Whether the `muteResponse` path should also lower the raise-hand extension (only the unmute side adds it at jigasi:.../AudioModeration.java:326-328); confirm on a live conference. blocked: needs live capture or deployment survey — not statically answerable

## 