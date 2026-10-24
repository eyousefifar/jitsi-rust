---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt
lang: kt
loc: 173
kind: source
priority: 1
target: focus
subsystem: control.xmpp-stack
status: done
decision: adapt
risk: medium
requirements: [R-fc-001, R-fc-006]
touchpoints: ["`conference`", "Rayo `dial`/`ref`/`hangup`", "`mute`"]
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"

---
## Purpose

`XmppServices` is the composition root of jicofo's XMPP plane: it starts the client, service, and visitor connections, then builds every IQ handler, the jigasi detector, and the visitors manager over them (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:33-140). `JicofoServices` constructs it once (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:69).

## In the system

Owned by `JicofoServices`; its pieces are consumed by `FocusManager`, the bridge selector stack, and jibri/jigasi detectors (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:69-144). Shutdown tears everything down in reverse order (jicofo:.../XmppServices.kt:151-172).

## Behavior notes

1. Three connection classes: the client connection always starts; the service connection starts only if configured, else it aliases the client connection; visitor connections are a name-keyed list, disabled entries skipped (jicofo:.../XmppServices.kt:42-62).
2. `VisitorConnectionMonitor` wraps the visitor list and calls `FocusManager.visitorConnectionReset` on non-resumed reconnects (jicofo:.../XmppServices.kt:64-66; FocusManager.kt:393-399 fans out to all conferences).
3. `getXmppConnectionByName` maps the `Client`/`Service` enum; `getXmppVisitorConnectionByName` searches the visitor list by config name (jicofo:.../XmppServices.kt:68-73).
4. The jigasi detector exists only with a configured brewery JID; its metrics task registers with the global metrics updater (jicofo:.../XmppServices.kt:75-86).
5. Handler registration scopes are deliberate: jibri and jigasi handlers span client+service (jigasi adds visitor connections); the three mute handlers, av-moderation, room-metadata, visitors manager, conference handler, and auth handlers are client-connection only; the Jingle handler covers client plus all visitor connections (jicofo:.../XmppServices.kt:88-149, 113-115).
6. `ConferenceIqHandler` gets the room filter built from all four brewery JIDs (bridge, jibri, sip jibri, jigasi) and a `discoveryPending` closure requiring a configured XMPP domain and undiscovered components (jicofo:.../XmppServices.kt:118-140).
7. The auth handler pair exists only when an authentication authority was supplied (jicofo:.../XmppServices.kt:142-149).
8. `shutdown` is not idempotent about ordering: connections shut down first, then handlers unregister, then the conference handler unregisters (jicofo:.../XmppServices.kt:151-172).

## Rust design

`decision: adapt`. This becomes the `focus` startup function that owns a `ConnectionSet { client, service: Arc<Connection>, visitors: Vec<(String, Arc<Connection>)> }` and spawns one handler task per registered scope. Service aliasing (fact 1) is `Arc` aliasing, not duplication. Keep the per-handler connection scope table (fact 5) as data, because it defines which wire surfaces accept which IQs — a stock client sends mute IQs to the client connection only, and visitor participants dial through visitor connections. Shutdown is structured teardown with `CancellationToken`s and awaits (fixes fact 8's ordering looseness while keeping the observable "handlers stop before connections drop" order).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the (connection, element, namespace, type) dispatch table once instead of N Smack handler objects per pair (fact 5; AbstractIqHandler.kt:55-61 creates one object per pair) | One map lookup per inbound IQ; fewer allocations at startup | low | Checklist item 1: table is static after startup; per-IQ cost is a hash hit in the router |

## Tests and fixtures

No dedicated upstream test; integration coverage lives in the handler suites. Fixtures: none specific. The port's acceptance check is the scope table of fact 5 applied to the wire fixtures of the handler records.

## Open questions

1. Exact `JicofoServices` shutdown ordering relative to focus manager teardown (fact 8). Resolve when porting the application startup module. resolved: the JicofoServices record documents the shutdown ordering (corpus complete)
