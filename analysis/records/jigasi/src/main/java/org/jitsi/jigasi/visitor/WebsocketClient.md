---
id: jigasi:src/main/java/org/jitsi/jigasi/visitor/WebsocketClient.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/visitor/WebsocketClient.java
lang: java
loc: 426
kind: source
priority: 1
target: sip
subsystem: sip.visitor
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: ["STOMP 1.2 over WebSocket (visitors queue)", "visitors queue JSON MESSAGE (status=live, randomDelayMs)"]
rust_crates: [tokio, tokio-tungstenite, jsonwebtoken, rand, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: ["visitors/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/visitor/StompUtils.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
---
## Purpose

`WebsocketClient` is the STOMP-over-WebSocket client that jigasi uses while it waits for a not-yet-live conference: it connects to the visitors-queue service, authenticates with an ASAP JWT, subscribes to the conference topic, and on the `status=live` message triggers the visitor join with a random delay (WebsocketClient.java:38-44, 358-408).

## In the system

`JvbConference` constructs and connects it when the conference is not live, and its `joinConferenceRoom()` callback drives the later join (JvbConference.java:1245-1255, 1139-1144; callback registration at WebsocketClient.java:133-139, 388-395). It sets `CallContext.requestVisitor` so the rejoin asks for visitor status (WebsocketClient.java:381; consumed in JvbConference.java:2386-2389). This pairs with `JvbConference`'s visitor mode (see its record, facts 5, 8). The STOMP frames come from `StompUtils`; the JWT from `Util.generateAsapToken` (WebsocketClient.java:223).

## Behavior notes

1. Config: the RSA private key path and key id come from `org.jitsi.jigasi.VISITOR_QUEUE_SERVICE_PRIVATE_KEY_PATH` and `..._KEY_ID`, read once statically (WebsocketClient.java:53-73).
2. One shared single-thread scheduler serves heartbeats for all clients, and one shared static `Timer` serves delayed connects and reconnects (WebsocketClient.java:78-79, 131).
3. `connect` starts a Jetty client, connects with a 5 s future timeout, and only logs failures; it never retries by itself (WebsocketClient.java:144-159).
4. `disconnect` closes the session and cancels pinger and ponger (WebsocketClient.java:161-176).
5. Close code 1006 (local close) and `ClosedChannelException` are logged-then-ignored; other errors trigger `reconnect()` (WebsocketClient.java:179-188, 199-210).
6. `sendConnect` re-reads the PEM key file on every connect, builds an RS256 token with `aud=jitsi`, `iss=jitsi` via `Util.generateAsapToken` (WebsocketClient.java:215-236, Util.java:372-398), then sends the STOMP CONNECT.
7. `onWebSocketText` stamps `lastServerActivity`, treats a message with no lines as a server ping, scans header lines for `heart-beat`, reassembles the body by concatenating the remaining lines, and dispatches on the command word (WebsocketClient.java:243-286). Note: `String.split` on an empty message yields one empty element, so the zero-length ping branch never fires; binary `\n` pings are not delivered to `onWebSocketText` at all (no `onWebSocketBinary` override). `unverified`: whether the queue service sends heartbeats as text, which would keep `lastServerActivity` fresh.
8. `processHeartbeat` takes the max of the local default and the remote value per direction; a remote 0 disables that direction (WebsocketClient.java:293-322).
9. `setupHeartbeat` schedules a binary `\n` ping every `heartbeatOutgoing` ms, and a checker every `heartbeatIncoming` ms that reconnects when no server activity was seen for twice the interval (WebsocketClient.java:327-356).
10. On CONNECTED it subscribes to `/secured/conference/visitor/topic.<roomJid>` (WebsocketClient.java:358-367).
11. On a MESSAGE whose JSON body has `status == "live"`: it sets `requestVisitor` on the call context, disconnects, and joins the conference room after a random delay in `[0, randomDelayMs)` (WebsocketClient.java:368-398). A JSON parse error only logs (399-402).
12. `reconnect` disconnects and reconnects after a random delay in `[0, 5000)` ms (WebsocketClient.java:410-425).

## Rust design

One tokio task per waiting session in `crates/sip`: a `tokio-tungstenite` connection, STOMP framing from the `StompUtils` port, and heartbeats as two `tokio::time::interval` tasks instead of the shared scheduler and `Timer` (fact 2). The `status=live` handling becomes a message to the owning `JvbConference` actor: set `request_visitor`, drop the socket, then `sleep` a random delay before the join (fact 11). Reconnect backoff keeps the uniform random 0-5 s (fact 12). Fix the fact 7 hazard deliberately: count any inbound frame (text or binary) as server activity, and note the deviation. The PEM re-read per connect (fact 6) becomes a startup-loaded key.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace per-client scheduled heartbeat tasks with tokio intervals in the connection task | No thread-pool tasks per waiting session; scales to many parked visitor waits | low | Checklist item 3: two fixed-rate tasks per client today (fact 9); at 10x conferences that is hundreds of pinned tasks on one shared thread (fact 2). |

Checklist (docs/10#5): 1. allocations: per-message string split and body reassembly (fact 7) — negligible at STOMP rates. 2. copies: body reassembly copies the body once; harmless. 3. locks: none; state is single-threaded by construction. 4. syscalls: socket work lives in the websocket client. 5. at 10x: the shared heartbeat scheduler and static `Timer` break first (facts 2, 9). 6. techniques: docs/09#3.2 async state machine; no packet-path technique applies.

## Tests and fixtures

No upstream test covers the visitor client. Port-level tests: CONNECT/SUBSCRIBE byte shape (with the `StompUtils` tests), heart-beat max-negotiation table (fact 8), `status=live` → `request_visitor` set plus delayed join (fact 11), reconnect on heartbeat timeout (fact 9). Fixtures (`visitors/`, shared with `JvbConference`): a captured CONNECTED frame with `heart-beat` header and one live MESSAGE body.

## Open questions

1. Fact 7: confirm the queue service sends heartbeats as text frames; if binary, upstream's `lastServerActivity` goes stale and the ponger reconnects every 2x interval. Resolve with a captured STOMP session (`visitors/` fixture) before porting the heartbeat logic. blocked: needs live capture or deployment survey — not statically answerable
2. Whether `randomDelayMs` can be absent in the live message; the code would then schedule at delay 0 (`(long)(Math.random() * null-unbox)` throws). `unverified`. Resolve from the visitors component spec in `crates/xmpp`. blocked: needs live capture or deployment survey — not statically answerable

## 