---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java
lang: java
loc: 147
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java"]
fixtures_needed: ["jibri/start-file.xml", "jibri/start-stream.xml", "jibri/start-sipgw.xml", "jibri/result-busy.xml", "jibri/start-bad-params.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
---
## Purpose

Parses the `jibri` IQ into the model ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]), including its child extensions (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java:31-33). The parse rules here are the accept/reject contract of the recorder's control plane.

## In the system

jibri registers it at start (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:148-152); jicofo registers its own instance in Smack setup (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:105). On jibri it feeds `XmppApi.handleIQRequest` ([[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]] fact 5); on jicofo it feeds `JibriSession` response classification (jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java:637-673).

## Behavior notes

1. Namespace guard first: a non-jibri namespace returns null, so Smack treats the IQ as unparsed rather than erroring (JibriIqProvider.java:41-47). Same for a root element other than `jibri` (53, 140-143).
2. Attributes are read with null-then-empty guards; only `action` and `status` are parsed unconditionally into their lenient enums (57-63); `recording_mode`, `room`, `streamid`, `you_tube_broadcast_id`, `session_id`, `app_data`, `failure_reason`, `should_retry`, `displayname`, `sipaddress`, `rtcstats_enabled`, `supports_bad_request` are set only when non-empty (65-138).
3. `room` is parsed to `EntityBareJid` through `JidCreate.entityBareFrom` (72-78). A malformed value raises, and the `SafeParseIqProvider` wrapper converts non-IO exceptions into `OtherSmackParsingException` — a parse failure, not a default ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]:36-43).
4. Booleans use `Boolean.valueOf`, so any value other than a case-insensitive `true` parses as `false` for `should_retry`, `rtcstats_enabled`, `supports_bad_request` (108-138). Unverified edge: `Boolean.valueOf` library semantics are assumed, not re-checked against the JDK.
5. After the attributes, `IqProviderUtils.parseExtensions` parses child elements into the IQ (144). This is how a nested `recording-params` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingParamsPacketExt.java]]) and `TraceParent` land on the parsed object. Unknown children are preserved generically, satisfying R-pr-003.
6. The class extends `SafeParseIqProvider<JibriIq>` (32): exceptions other than IO/parse exceptions are wrapped, so callers see one parse-error type (jitsi-xmpp-extensions:.../SafeParseIqProvider.java:34-43).

## Rust design

In `crates/protocol::jibri`, `JibriIq::parse` with `quick-xml`: check element name and namespace, then read attributes with the same presence guards as fact 2. `room` parse failure aborts with a typed `ParseError::BadRoomJid` (fact 3). Booleans accept only case-insensitive `true`/`false`, mirroring `Boolean.valueOf` (fact 4) — any other value becomes `false`, not an error; keep that quirk because stock jicofo may send `should_retry` in non-canonical case only by accident, but `supports_bad_request='True'` must still count. After attributes, loop child elements through the generic extension table (fact 5), so `recording-params` and unknown children both survive (R-pr-003).

The namespace/element guard returning "not mine" (fact 1) maps to a `None` return in the Rust dispatch table, not an error, so the XMPP layer can fall through to its unparsed-stanza handling.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass attribute read into the typed struct with no intermediate string map | Removes one allocation tier per IQ | low | Checklist item 1 (docs/10#5): per-message allocation; start/stop IQs arrive in storms only during mass recording churn |

Checklist: 1. allocations per IQ ~14 attribute reads; reducible to one struct. 2. copies: attribute strings once into the struct; fine. 3-4. no locks, no syscalls. 5. at 10x: parse cost is linear and trivial; dispatch table lookup dominates. 6. technique: S6-style typed decode (docs/10#2) adapted from JSON to XML.

## Tests and fixtures

Port `src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java` (worklist item; it is the only upstream test in this family). Fixtures extend the [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]] set with `jibri/start-bad-params.xml`: a start IQ with a malformed `room` that must fail the parse (fact 3), plus one carrying an unknown child element that must parse with the child preserved (fact 5). Risk:medium gate — the parse rules are the recorder's front door.

## Open questions

1. Confirm `EmptyElementIqProvider`-style child skipping in `IqProviderUtils.parseExtensions` for deeply nested unknown XML (malformed input robustness). Resolve by reading jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:38-60 when porting the parser; currently unverified beyond the entry point. resolved: verified: IqProviderUtils.parseExtensions attaches every parsed extension and skips unregistered tags (parseExtension returns null -> skipped; jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:46-53, 62-76), so deeply nested unknown XML is skipped element-by-element
