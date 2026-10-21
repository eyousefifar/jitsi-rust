---
id: jigasi:src/main/java/org/jitsi/jigasi/visitor/StompUtils.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/visitor/StompUtils.java
lang: java
loc: 75
kind: source
priority: 1
target: sip
subsystem: sip.visitor
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: ["STOMP 1.2 over WebSocket (visitors queue)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["visitors/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/visitor/WebsocketClient.java]]"
---

## Purpose

`StompUtils` builds the two STOMP frames jigasi sends to the visitors-queue service: CONNECT (with a bearer JWT and heart-beat negotiation) and SUBSCRIBE to the conference topic (StompUtils.java:22-30).

## In the system

Only `WebsocketClient` uses it, via a static import: `sendConnect` sends the CONNECT frame (WebsocketClient.java:235) and the CONNECTED handler sends SUBSCRIBE (WebsocketClient.java:364-366). The same file also defines the shared newline/NUL framing constants and the one-byte ping body (StompUtils.java:27-31).

## Behavior notes

1. Framing: header lines end with `\n`; a frame ends with an empty line then `\u0000` (StompUtils.java:27-29, 59, 73).
2. `buildHeader` writes `key:value\n` for present values and bare `key\n` for null values — used for the command line (StompUtils.java:33-43).
3. CONNECT declares `accept-version:1.2,1.1,1.0`, `heart-beat:<outgoing>,<incoming>` in ms, and `Authorization:Bearer <jwt>` (StompUtils.java:52-60).
4. SUBSCRIBE sets `destination:<topic>` and `id:1`; the comment states this is the first and only subscription (StompUtils.java:67-74).
5. `PING_BODY` is a single `\n` byte; the client sends it as a binary WebSocket frame (StompUtils.java:31, WebsocketClient.java:337).

## Rust design

Port as plain functions returning `String` (or `Bytes`) in the `sip::visitor` module of `crates/sip`. Keep byte-for-byte output: same header order, same `accept-version` list, same NUL terminator, because the queue service parses STOMP 1.2. The JWT value comes from the caller (facts 3, `Util` JWT port).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Two short strings per connection lifetime (facts 3-4); not a hot path. |

## Tests and fixtures

No upstream test exists for `StompUtils`. `decision: port` needs tests anyway: add Rust unit tests asserting the exact CONNECT and SUBSCRIBE frame bytes, including the NUL terminator, header order, and the bare-key command line (facts 2-4). The `visitors/` fixture set (shared with `JvbConference`) should capture one real CONNECT/CONNECTED exchange for byte comparison.

## Open questions

none.
