---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt
lang: kt
loc: 74
kind: source
priority: 1
target: focus
subsystem: control.iq
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: ["`<jibri>`"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jibri-iq/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"

---
## Purpose

`JibriIqHandler` terminates `jibri` set IQs received on the client and service connections and hands each request to the conference that wants it (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt:32-48). It holds no jibri state.

## In the system

`XmppServices` constructs it over both client and service connections (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:88-92). Dispatch target is `conference.handleJibriRequest`, which routes to the `JibriRecorder`/`JibriSipGateway` of that conference (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2583-2599). The generic registration/dispatch machinery is [jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt].

## Behavior notes

1. Registration: element `jibri`, set type only, sync mode, on every connection in the set (jicofo:.../JibriIqHandler.kt:42-48; AbstractIqHandler registers one handler per (connection, type), AbstractIqHandler.kt:55-61).
2. Dispatch is a linear scan over all conferences; the first conference returning `AcceptedWithResponse`, `AcceptedWithNoResponse`, or `RejectedWithError` wins (jicofo:.../JibriIqHandler.kt:60-64).
3. When no conference accepts, the IQ is answered `item_not_found`, with a log naming missing jibri detectors (jicofo:.../JibriIqHandler.kt:67-72).
4. The scan is synchronized in the superclass contract to protect the plain list; the comment rejects copy-on-write for performance reasons (jicofo:.../JibriIqHandler.kt:55-57).
5. An upstream TODO notes the conference should be recognizable from the `to` address alone (jicofo:.../JibriIqHandler.kt:59-60) — the current `to`-based routing is not implemented.

## Rust design

One handler task per connection set in the focus IQ router. Conference lookup should implement the TODO's intent where safe: try the `to`-address conference first, then fall back to the scan (facts 2, 5) so wire behavior for clients that address the room directly stays identical. The scan iterates a snapshot of the conference registry; per-conference handling is an async call into that conference's actor. Error taxonomy: `item_not_found` when nothing accepts (fact 3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Index conferences by room JID and try `request.iq.to` first; keep the all-conference scan as fallback | O(1) lookup instead of O(n) per jibri IQ | low | Checklist item 5: at 10x scale (hundreds of conferences) the scan runs per recording start/stop; low rate, but trivially indexable |

## Tests and fixtures

No dedicated upstream test. Fixture (`jibri-iq/`): a start-recording `jibri` IQ addressed to a room and its accepted response, plus the no-conference `item_not_found` error. Low risk.

## Open questions

1. Whether any stock client sends jibri IQs with a `to` that is not the room JID; determines how often the fallback scan runs. Resolve against lib-jitsi-meet `recording.js` during the xmpp crate port. Unverified. blocked: needs a stock-client capture of jibri IQ addressing (no sendIQ jibri site found in the cloned lib-jitsi-meet tree)
