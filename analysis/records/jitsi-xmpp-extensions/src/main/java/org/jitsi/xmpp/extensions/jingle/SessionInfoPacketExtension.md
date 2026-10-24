---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java
lang: java
loc: 59
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["session-info@urn:xmpp:jingle:apps:rtp:info:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-info.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoType.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/MuteSessionInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---
## Purpose

A `session-info` info message of RTP-over-Jingle (`urn:xmpp:jingle:apps:rtp:info:1`): active, hold, mute, ringing, unhold, unmute. The element name itself is the info type (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java:21-48).

## In the system

`JingleIQ` holds at most one (JingleIQ.java:102) and serializes it as a direct child (JingleIQ.java:167-170). `JinglePacketFactory.createSessionInfo` builds the IQ variants; `createRinging` answers an invite with `ringing` (JinglePacketFactory.java:41-51, 73-100). The `MuteSessionInfoPacketExtension` subclass adds the `name` attribute for mute/unmute. Parsing is inlined in `JingleIQProvider.parse`, which routes mute/unmute to the subclass and everything else here (JingleIQProvider.java:351-370). The `session-info` jingle action carries no contents; a bare IQ with only the action is legal (JingleIQ.java:146).

## Behavior notes

1. Namespace `urn:xmpp:jingle:apps:rtp:info:1`; the element name equals `type.toString()` (SessionInfoPacketExtension.java:31, 44-48).
2. No attributes of its own; the generic attribute map stays empty. `MuteSessionInfoPacketExtension` adds `name` (MuteSessionInfoPacketExtension.java:22-40).
3. The IQ envelope serializes the info element when present, after contents (JingleIQ.java:167-170); with no contents and no reason the IQ is still valid (JingleIQ.java:146).
4. Parse dispatch: the provider reads the element name, resolves it with `SessionInfoType.valueOf`, and builds the matching extension; mute/unmute additionally read `name` (JingleIQProvider.java:351-370).
5. Server-side producer: `JinglePacketFactory.createRinging` only. No jicofo or jitsi-videobridge caller sends other info types (repo grep finds SessionInfoType only inside jitsi-xmpp-extensions and its factory; jigasi usage unverified).

## Rust design

`enum SessionInfo { Active, Hold, Mute, Ringing, Unhold, Unmute }` with `as_str`/`from_str` for the element name, carried in the `JingleIq` payload enum as `session_info: Option<SessionInfoPayload>` where the payload includes the optional `name` string of the mute variant. One enum replaces the class-plus-subclass split; the `name` attribute only exists on the wire for mute/unmute (fact 4).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Empty element inside a small IQ, at most once per session state change. |

## Tests and fixtures

No upstream unit test. Fixture `jingle/session-info.xml`: one `session-info` IQ with `<ringing/>` and one with `<mute name="..."/>`; round-trip both (R-pr-002). The mute case also pins the `name` attribute of the subclass.

## Open questions

1. Whether jigasi or jibri send any session-info types beyond ringing. Resolve by grepping those repos when the recorder/sip crates are analyzed; marked unverified here. resolved: neither jigasi nor jibri sends XMPP session-info types: jigasi's 'X-session-info' is an internal call property (jigasi:src/main/java/org/jitsi/jigasi/health/SipHealthPeriodicChecker.java:384), and jibri has no session-info writer (grep); only ringing remains evidenced
