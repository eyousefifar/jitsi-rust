# 10 — Chat, Reactions, and Viewer Count

| Field | Value |
|---|---|
| Document | 20-platform/10-chat-reactions |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `chat`, RN app, live control |

## 1. Purpose

This document defines the non-media real-time layer for live: chat, reactions, viewer count, and presence. It must scale to 1M viewers without loading the media plane.

## 2. Design principles

1. Chat is not media. It has its own service, storage, and rate limits.
2. Do not put mass viewers on XMPP.
3. Do not fan out every reaction to every viewer.
4. Do not block media on chat.
5. Keep history bounded; use a ring for live, a database for replay.
6. Moderation is server-side; the client is not trusted.

## 3. Transport

### 3.1 Phase 3: WebSocket + REST

- WebSocket for live chat, reactions, presence, viewer count.
- REST for history, moderation, and reports.
- One WebSocket per viewer.
- Shard by broadcast/room.
- Use a gateway that terminates TLS and routes to a chat shard.

### 3.2 Phase 5: MoQ JSON (optional)

MoQ can carry a `chat` or `json` track next to media. This unifies the connection and priority.

- Pros: one connection; chat and media share congestion control.
- Cons: chat history and moderation still need a service; fan-out of every message to 1M viewers is expensive; reactions should be sampled.
- Recommendation: keep WebSocket for chat; use MoQ JSON only for low-volume control/live data if needed.

## 4. Data model

```rust
pub struct ChatMessage {
    pub id: Ulid,
    pub broadcast: BroadcastId,
    pub user: UserId,
    pub name: String,
    pub text: String,
    pub kind: MessageKind,     // text | system | highlight | moderation
    pub created_at: Timestamp,
    pub reply_to: Option<Ulid>,
    pub deleted: bool,
}

pub struct Reaction {
    pub broadcast: BroadcastId,
    pub user: UserId,
    pub kind: ReactionKind,    // heart | clap | fire | ...
    pub at: Timestamp,
}
```

Redis:

```
chat:{broadcast}:ring       -> last N messages
chat:{broadcast}:rate:{user} -> token bucket
chat:{broadcast}:muted      -> set of user IDs
reactions:{broadcast}:{kind} -> sampled counter
presence:{broadcast}         -> viewer count
```

## 5. Fan-out

### 5.1 Chat

- Chat messages are low rate per viewer, high aggregate.
- Shard by broadcast.
- Use a pub/sub bus (NATS or Redis Streams) to distribute to gateway nodes.
- Each gateway holds the WebSocket connections for its viewers.
- A message is published once to the bus; gateways fan out to their local sockets.
- Do not send every message to every edge; only to gateways with viewers.
- Batch messages per 50-100 ms per connection.
- Drop or sample chat for viewers who are far behind.

### 5.2 Reactions

- Reactions are high rate and low value individually.
- Sample and aggregate per broadcast per second.
- Send a summary to viewers (e.g., "1,240 hearts").
- Keep a small set of "highlight" reactions for display.
- Do not persist every reaction; persist sampled counts.
- Rate limit per user.

### 5.3 Viewer count

- Edge reports active sessions every 5 s.
- Control plane aggregates.
- Broadcast to viewers at most every 5-10 s.
- Approximate is fine.

## 6. History and replay

- Live ring: last 200-500 messages in Redis.
- Persistent history: Postgres, partitioned by broadcast.
- Replay: chat is replayed alongside VOD with timestamps.
- Deleted messages: mark deleted; do not remove from storage until retention.
- Moderation audit: keep who deleted what and when.

## 7. Moderation

- Host and moderators can delete messages, mute users, ban users, enable slow mode.
- Rate limits: per user, per IP, per broadcast.
- Profanity filter optional.
- Report queue optional.
- Auto-moderation: link spam, repeated messages, caps.
- The client never decides moderation.

## 8. Scaling

- A chat gateway handles many idle WebSocket connections; measure per core.
- A busy broadcast with 1M viewers and 1% chat participation is 10k messages/s.
- Fan-out to 1M sockets is expensive; batch and sample.
- For very large broadcasts, use a read-only chat mode or a sampled chat.
- Use separate gateway pools per region.
- Use Redis/NATS for cross-node fan-out.
- Use backpressure: if a socket is slow, drop messages or disconnect.

## 9. Module layout

```
crates/chat/
  src/
    lib.rs
    ws.rs
    api.rs
    model.rs
    store.rs
    bus.rs
    rate_limit.rs
    moderation.rs
    fanout.rs
    stats.rs
```

## 10. Tests

- 10k WebSocket connections per gateway.
- 10k messages/s across 1M simulated viewers (sampled).
- Message ordering per broadcast.
- Rate limit and mute.
- History and replay.
- Gateway kill and reconnect.
- Slow consumer handling.
- Reaction sampling.

## 11. Acceptance gates

- Chat delivery p95 < 500 ms at 100k viewers.
- No media impact when chat is overloaded.
- History is available for replay.
- Moderation actions take effect within 1 s.
- Viewer count is within 1%.
- 1M viewers can receive sampled chat without a fan-out storm.

## 12. Open decisions

1. WebSocket only, or MoQ JSON later?
2. Is chat read-only for large audiences?
3. Is chat history required for replay?
4. Is profanity filtering required?
5. Is slow mode required at launch?
6. What is the max message rate per broadcast?
