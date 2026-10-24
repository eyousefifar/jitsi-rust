---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java
lang: java
loc: 781
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: high
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java"]
fixtures_needed: ["jibri/start-file.xml", "jibri/start-stream.xml", "jibri/start-sipgw.xml", "jibri/result-pending.xml", "jibri/set-on-off.xml", "jibri/result-busy.xml", "jibri/stop.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/BadRequestPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingParamsPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/SipCallState.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/StanzaErrorPE.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
---
## Purpose

The `jibri` IQ: the full recording and SIP control protocol element `<jibri xmlns='http://jitsi.org/protocol/jibri' .../>` with 14 attributes and four nested enums (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java:43-66, 49-143). The class doc states the wire protocol: start gets a result with `status=pending`, then an out-of-band `set` IQ with `status=on`; stop answers `off` immediately or by a later `set` IQ (JibriIq.java:26-38). This is the wire-visible core of docs/03-control-plane.md#3 step 17 (R-fc-009).

## In the system

Three producers and two consumers share this one type. jicofo builds start/stop IQs in `JibriSession.sendJibriStartIq` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java:553-605) and classifies responses there (`isBusyResponse`/`isPendingResponse`/`isNotRetryableFailureResponse`, JibriSession.java:1028-1051; `BadRequestPacketExt` at 652-659). jicofo answers client-to-focus jibri IQs through `JibriIqHandler` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt:38-46) and builds results with the static `createResult` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt:119, JibriSipGateway.kt:96). jibri parses requests and builds the PENDING/ON/OFF responses ([[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]] facts 5-11; [[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt]] facts 1-3). Parsing is [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java]]. Namespace and element: docs/04-protocol-reference.md `<jibri>` row.

## Behavior notes

1. Element `jibri`, namespace `http://jitsi.org/protocol/jibri` (JibriIq.java:61-66). Attribute names, all wire-visible: `action`, `displayname`, `sipaddress`, `status`, `failure_reason`, `should_retry`, `streamid`, `you_tube_broadcast_id`, `session_id`, `app_data`, `rtcstats_enabled`, `supports_bad_request`, `recording_mode`, `room` (JibriIq.java:49-143).
2. Serialization omits UNDEFINED enums and null optionals: `action`, `status`, `recording_mode` are written only when not UNDEFINED (JibriIq.java:405-418); the rest use `optAttribute`, and `should_retry`, `rtcstats_enabled`, `supports_bad_request` are written only when non-null (JibriIq.java:420-439). The child element is always empty (`setEmptyElement`, JibriIq.java:441) — children such as `recording-params` are added as separate Smack extensions by the sender, not by this builder.
3. Four enums with identical parse contracts — empty/null gives `UNDEFINED`; `valueOf(upper)` means case-insensitive matching; any other string gives `UNDEFINED`, never an error: `Action` `start|stop|undefined` (JibriIq.java:539-589), `RecordingMode` `file|stream|undefined` (596-659), `FailureReason` `busy|error|undefined` (662-707), `Status` `on|off|pending|undefined` (712-780). Serialization is the lowercase `toString` of each.
4. `isFailure()` is defined as `failureReason != null` (JibriIq.java:394-397). The busy verdict on the jicofo side needs the conjunction `status=off` + failure + `failure_reason=busy` (jicofo:.../JibriSession.java:1028-1033); "do not retry" needs `status=off` + failure + `should_retry=false` (JibriSession.java:1043-1051).
5. `createResult(request, sessionId)` builds the ACK: type `result`, stanza id copied from the request, `to` = request `from`, `session_id` set (JibriIq.java:521-530). Note it copies only `session_id`; `sipAddress` echo is done by jibri's helper ([[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt]] fact 2).
6. `supports_bad_request` is the old-jicofo compatibility gate: jibri may reject a start synchronously only when the requester set it, because an old jicofo treats a non-pending synchronous result as unexpected and retries the doomed request on other instances (JibriIq.java:118-124; the send-side comment at jicofo:.../JibriSession.java:575-578). Null must be treated as false (JibriIq.java:224-228).
7. `recording_mode` defaults are decided by jicofo, not here: a present `streamid` forces `stream`, otherwise `file` (jicofo:.../JibriSession.java:562-576). The class doc confirms the default logic is a jicofo-level concern (JibriIq.java:127-137). jibri's dispatch re-derives the mode from the attributes ([[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt]] fact 3: non-blank `sipaddress` overrides to SIPGW).
8. `session_id` semantics: jicofo generates a UUID per session, sends it on start and every stop, and jibri echoes it in the ACK and all follow-ups; the jibri participant joins the MUC with the same id so signaling and presence associate (JibriIq.java:195-204).
9. `app_data` is an opaque JSON string; the class doc says it exists so new fields avoid new attributes (JibriIq.java:206-212). jibri parses it client-side ([[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]] fact 12).
10. `room` is typed `EntityBareJid` and serialized as an attribute; the provider parses it with `JidCreate.entityBareFrom` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java]]:72-78), so a malformed room JID fails the whole IQ parse (the wrapping into `OtherSmackParsingException` is verified at [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]:35-46; Smack's downstream error mapping is unresolved — missing Smack clone, tracked in open question 1).
11. The start/stop state machine that consumes these attributes (PENDING, ON, OFF + `failure_reason` + `should_retry`, busy, the 200 ms delayed error for old jicofo) is the jibri `XmppApi` record, facts 5-8, and the jicofo retry taxonomy is `JibriSession` `StartException`. This class is only the wire vocabulary (docs/03-control-plane.md#3 step 17).

## Rust design

In `crates/protocol::jibri`: one `JibriIq` struct with `action: Action`, `status: Status`, `recording_mode: RecordingMode` as non-optional enums defaulting to `Undefined` (fact 3), and `Option<...>` for the 11 remaining fields (fact 1). `is_failure()` as a method (fact 4). `create_result(request, session_id)` as a free function returning a builder (fact 5). Serialize with `quick-xml`, omitting `Undefined` and `None` exactly per fact 2 — attribute order must follow fact 1's list order to keep golden fixtures diffable. Parse is lenient per fact 3 except `room`, which fails the parse on a malformed JID (fact 10).

Split of concerns for the port: the protocol crate owns only facts 1-6 and 9-10. Facts 7-8 and 11 (mode defaults, session-id lifecycle, the PENDING/ON/OFF machine, the busy/retry taxonomy, the 200 ms rule) belong to the `focus` and `recorder` crates; do not fold them into the model. `supports_bad_request` defaults to `None` treated as `false` (fact 6) — encode as `Option<bool>` with an explicit `effective()` helper so the recorder cannot forget the default.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse once into the typed struct; serialize once on write. Upstream pays build-tree + `toXML` twice per direction (JibriIq.java:403-444 plus Smack's stanza serialization). | Halves XML work per jibri exchange | low | Checklist items 1-2 (docs/10#5): control plane, per-message not per-packet, but docs/10 gate M5 join storms multiply start/stop IQs |

Checklist (docs/10#5): 1. per-IQ allocations: one string map + one output buffer in Rust, versus attribute boxing in `AbstractPacketExtension`. 2. copies: two (parse, serialize); acceptable at IQ rates. 3. no locks. 4. no syscalls. 5. at 10x: IQ rate stays trivial; the MUC fan-out of status presence dominates, not this type. 6. technique: S6-style typed decode, here applied to XML.

## Tests and fixtures

Port `src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java` (worklist item, test_of the provider) — it exercises the full attribute set and child extensions. Fixtures, one per protocol shape in the class doc (JibriIq.java:26-38): `jibri/start-file.xml`, `jibri/start-stream.xml` (with `you_tube_broadcast_id`), `jibri/start-sipgw.xml` (`sipaddress`), `jibri/result-pending.xml` (ACK with `session_id`), `jibri/set-on-off.xml` (out-of-band `set` with `status=on`/`off` + `failure_reason` + `should_retry`), `jibri/result-busy.xml` (`off` + `busy` + `should_retry=true`), `jibri/stop.xml`. Round-trip each per R-pr-002. Risk:high gate — these fixtures are also the review artifacts.

## Open questions

1. Exact Smack error surfaced when `room` is a malformed JID (`XmppStringprepException` wrapped by `SafeParseIqProvider` into `OtherSmackParsingException`?) and how that maps to an IQ error on the wire. blocked: Smack provider-dispatch internals (XmppStringprepException wrapping); the Smack jar is not under reference/ — resolve when porting the xmpp crate parse loop
2. Whether any client-side parser depends on attribute order (fact 2 order preserved by `AbstractPacketExtension`'s `LinkedHashMap`, [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]:91-93). blocked: needs a live stock lib-jitsi-meet test against reordered attributes (M2 conformance replay)
