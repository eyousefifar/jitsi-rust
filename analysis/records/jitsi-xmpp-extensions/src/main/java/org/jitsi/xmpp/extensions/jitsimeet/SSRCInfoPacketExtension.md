---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java
lang: java
loc: 126
kind: source
priority: 1
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["ssrc-info@http://jitsi.org/jitmeet"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jicofo/jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt"]
fixtures_needed: ["jingle/source-add.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt]]"

---

## Purpose

The `ssrc-info` child of a Jingle `<source>` element. It names the SSRC owner (a MUC JID) and, for video, the track type `camera` or `screen` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java:27-34, 51-69). Namespace `http://jitsi.org/jitmeet`.

## In the system

The focus attaches it when it signals sources to a client: `Source.toPacketExtension(owner)` adds one `ssrc-info` per source (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt:57-69) inside `session-initiate`, `source-add`, and `source-remove` IQs ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]). Clients both read it (`owner` extraction, lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts:788) and send it in their own source signaling (JingleSessionPC.ts:143-147, lib-jitsi-meet:modules/xmpp/JingleHelperFunctions.ts:57).

## Behavior notes

1. `owner` is stored as a string attribute and parsed to a `Jid` on read; an invalid JID raises `IllegalArgumentException("Invalid owner")` (SSRCInfoPacketExtension.java:85-95).
2. `video-type` is a free string in the model; the constants `camera` and `screen` are the only documented values (SSRCInfoPacketExtension.java:57-69). Absence is legal (audio sources).
3. The element rides the `AbstractPacketExtension` attribute map, so unknown attributes survive parse-serialize (org.jitsi.xmpp.extensions.AbstractPacketExtension.java:314-327).
4. jicofo's source round-trip test asserts the owner survives serialization and re-parse (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt:55, ConferenceSourceMapTest.kt:185, 198).

## Rust design

`struct SsrcInfo { owner: Option<Jid>, video_type: Option<String>, extra: Vec<(String, String)> }`, embedded as a child of the `crates/protocol` `Source` model (fact 3). Validate `owner` as a full JID at parse time; return a typed error instead of a panic (fact 1). Keep `video_type` a string with constants; do not reject unknown values (R-pr-003). The camera/screen distinction drives client-side screen-share rendering, so wire fidelity is a client-visible contract.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one element per signaled source. Source-add storms exist (many small tracks), but each element is two attributes; parse cost is dominated by the Jingle IQ around it. |

## Tests and fixtures

Port SourceTest.kt:40-70 (owner round trip). Extend the `jingle/source-add.xml` fixture so each `<source>` carries `ssrc-info` with and without `video-type`. Required before the port passes (R-pr-002).

## Open questions

Do any senders use `video-type` values beyond `camera`/`screen`? Resolve with a capture of stock-client source-add IQs (unverified).
