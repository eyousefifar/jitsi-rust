---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt
lang: kt
loc: 137
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/util/ErrorResponse.java]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt]]"
---
## Purpose

Base class for Smack IQ handlers registered on a fixed set of connections. It hides the Smack `IQRequestHandler` API. Subclasses implement one typed `handleRequest` and receive the concrete IQ type plus the connection it arrived on (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt:30-35, 74).

## In the system

Constructed by every focus IQ handler: `JingleIqRequestHandler` (jingle/JingleIqRequestHandler.kt:35-37), the three mute handlers (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt:40, 63, 86), `JibriIqHandler` (JibriIqHandler.kt:42), and `JigasiIqHandler` (JigasiIqHandler.kt:44). `XmppServices` constructs these at startup and calls `shutdown()` on all of them (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:88-116, 157-163). `ConferenceIqHandler` and `AuthenticationIqHandler` (AuthenticationIqHandler.kt:30-33, registered at XmppServices.kt:146-147) bypass this base class and register directly (XmppServices.kt:138-140).

## Behavior notes

1. The constructor registers one `IQRequestHandlerImpl` per (connection, iqType) pair; defaults cover `get` and `set`, sync mode (jicofo:.../AbstractIqHandler.kt:48-61).
2. `shutdown()` unregisters every registration (jicofo:.../AbstractIqHandler.kt:63).
3. `handleRequest` returns an `IqProcessingResult`; a null response means the handler owns the later response, and the javadoc requires swapped `from`/`to`, matching `id`, and type `result` (jicofo:.../AbstractIqHandler.kt:65-74).
4. The inner handler casts the IQ to the type parameter unchecked; a mismatch throws `IllegalArgumentException` early by design (jicofo:.../AbstractIqHandler.kt:84-94).
5. `IqProcessingResult` has four variants: `AcceptedWithResponse`, `AcceptedWithNoResponse`, `RejectedWithError` (with two convenience constructors that build the `ErrorIQ`), and `NotProcessed` (jicofo:.../AbstractIqHandler.kt:113-137).
6. `NotProcessed` produces a `feature_not_implemented` error response (jicofo:.../AbstractIqHandler.kt:103-105).

## Rust design

Port as a trait plus a registry: `trait IqHandler: Send + Sync { fn handle(&self, req: IqRequest) -> IqProcessingResult; }`, with `IqRequest` carrying the typed IQ enum value and the connection handle. The connection actor keeps `HashMap<(String, String, IqType), Arc<dyn IqHandler>>` keyed by (element, namespace, type); register and unregister happen under the connection's own state. `IqProcessingResult` becomes an enum with the same four variants; `RejectedWithError` builders keep the two constructor shapes. Generics over the IQ type are unnecessary in Rust: the single connection parser produces one `Iq` enum, and each handler matches on its variant. Behavior parity: unknown handlers answer `feature_not_implemented` (fact 6), and dispatch happens on the connection's receive task (sync mode here means inline on the Smack reader thread; the Rust port keeps dispatch on the receive task, which fixes ordering rather than changing it).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. This file runs once per handler at startup and once per incoming IQ (a map lookup and an enum match). Checklist items 1-5 are all trivially minimal here.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt`. It covers registration, dispatch, the four result variants, and the `feature_not_implemented` fallback. No fixtures needed; the port needs a fake connection with a handler registry instead of a fake Smack connection.

## Open questions

none
