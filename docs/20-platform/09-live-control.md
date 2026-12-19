# 09 — Live Control Plane

| Field | Value |
|---|---|
| Document | 20-platform/09-live-control |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | `live-control`, RN app, auth, storage |

## 1. Purpose

This document defines the live product's control plane: broadcast lifecycle, tokens, viewers, guests, moderation, and events. It does not touch media.

## 2. Responsibilities

- Create, update, start, end, and delete a broadcast.
- Mint ingest, viewer, guest, and moderator tokens.
- Track live state: started, ended, viewer count, health.
- Coordinate studio and program state.
- Issue playback URLs and edge selection hints.
- Emit events for the app, chat, notifications, and analytics.
- Enforce quotas and rate limits.
- Record audit events.

## 3. Data model

```sql
CREATE TABLE broadcasts (
  id            ULID PRIMARY KEY,
  owner_id      UUID NOT NULL,
  title         TEXT NOT NULL,
  description   TEXT,
  visibility    TEXT NOT NULL,      -- public | unlisted | private
  status        TEXT NOT NULL,      -- draft | live | ended | archived
  ingest_mode   TEXT NOT NULL,      -- whip | moq | srt | rtmp
  program_kind  TEXT NOT NULL,      -- solo | interview | panel
  created_at    TIMESTAMPTZ NOT NULL,
  started_at    TIMESTAMPTZ,
  ended_at      TIMESTAMPTZ,
  recording_id  UUID,
  settings      JSONB NOT NULL
);

CREATE TABLE broadcast_viewers (
  broadcast_id  ULID NOT NULL,
  viewer_id     UUID NOT NULL,
  joined_at     TIMESTAMPTZ NOT NULL,
  left_at       TIMESTAMPTZ,
  edge          TEXT,
  PRIMARY KEY (broadcast_id, viewer_id, joined_at)
);

CREATE TABLE broadcast_events (
  id            BIGSERIAL PRIMARY KEY,
  broadcast_id  ULID NOT NULL,
  kind          TEXT NOT NULL,
  payload       JSONB NOT NULL,
  created_at    TIMESTAMPTZ NOT NULL
);
```

Redis keys:

```
live:{id}:state           -> JSON status
live:{id}:viewers         -> approximate count
live:{id}:tokens          -> token jti -> claims, TTL
live:{id}:edge_hint       -> region/edge
live:{id}:chat            -> recent chat ring
live:{id}:reactions       -> sampled counters
```

## 4. API

### 4.1 Broadcast

```
POST   /v1/broadcasts
GET    /v1/broadcasts/{id}
PATCH  /v1/broadcasts/{id}
POST   /v1/broadcasts/{id}/start
POST   /v1/broadcasts/{id}/end
DELETE /v1/broadcasts/{id}
GET    /v1/broadcasts/{id}/stats
```

### 4.2 Tokens

```
POST /v1/broadcasts/{id}/ingest-token
POST /v1/broadcasts/{id}/viewer-token
POST /v1/broadcasts/{id}/guest-token
POST /v1/broadcasts/{id}/moderator-token
```

### 4.3 Studio

```
POST /v1/broadcasts/{id}/studio/start
POST /v1/broadcasts/{id}/studio/end
POST /v1/broadcasts/{id}/studio/layout
POST /v1/broadcasts/{id}/studio/scene
POST /v1/broadcasts/{id}/studio/overlay
POST /v1/broadcasts/{id}/studio/audio/{participant}
```

### 4.4 Playback

```
GET /v1/broadcasts/{id}/playback
```

Response:

```json
{
  "broadcast_id": "01J...",
  "moq_url": "https://edge.example.com/anon",
  "hls_url": "https://cdn.example.com/live/01J.../master.m3u8",
  "whep_url": "https://edge.example.com/whep/v1/live/01J...",
  "token": "...",
  "expires_at": "...",
  "edge_hint": "eu-west"
}
```

## 5. Lifecycle

```
draft → starting → live → ending → ended → archived
```

Rules:

- Only the owner or a moderator can start/end.
- Starting is idempotent.
- Ending is idempotent.
- A live broadcast cannot be deleted; end it first.
- A reconnect keeps the broadcast live.
- A broadcast with no publisher for N seconds is marked degraded, then ended.
- The archive finishes after the broadcast ends.

## 6. Tokens

Use short-lived JWTs:

```json
{
  "iss": "live",
  "sub": "user-id",
  "aud": "live",
  "broadcast": "01J...",
  "role": "host | guest | viewer | moderator",
  "scope": ["publish", "subscribe", "chat", "moderate"],
  "jti": "...",
  "iat": 0,
  "exp": 0
}
```

Rules:

- Ingest token: 15-60 minutes; publish scope; one active session.
- Viewer token: 1-6 hours; subscribe + chat; can be refreshed.
- Guest token: 1-2 hours; publish/subscribe in the studio only.
- Moderator token: short; moderate scope.
- Bind tokens to broadcast and user.
- Revoke by `jti` in Redis.
- Do not put secrets in the client.

Relay auth:

- The MoQ relay calls the auth service with the token.
- The auth service returns grants for publish/subscribe.
- Cluster links use mTLS and a separate grant.

## 7. Viewer count

- Each edge reports active subscribers per broadcast every 5 s.
- The control plane aggregates counts.
- De-duplicate by session ID, not by IP.
- Approximate is acceptable; show "1.2K" style.
- Reconcile with player telemetry daily.
- Do not block media on count accuracy.

## 8. Events

```
broadcast.created
broadcast.started
broadcast.ended
broadcast.degraded
broadcast.archived
viewer.joined
viewer.left
guest.joined
guest.left
studio.layout.changed
chat.message
reaction.sampled
```

Consumers:

- App WebSocket.
- Chat service.
- Notification service.
- Analytics.
- Moderation.

Use an internal event bus (NATS or Redis Streams). Do not make media depend on it.

## 9. Moderation

- Ban viewer, mute chat, delete message, slow mode, follower-only.
- Host controls.
- Moderator roles.
- Rate limits per user and per IP.
- Profanity filters optional.
- Report queue optional.

The user said no legal requirements now. Keep basic abuse controls; expand later.

## 10. Quotas and rate limits

- Concurrent broadcasts per user.
- Viewers per broadcast.
- Ingest minutes per month.
- Chat messages per second.
- Token mint rate.
- API request rate.

Enforce at the control plane; the media plane enforces token validity.

## 11. Module layout

```
crates/live-control/
  src/
    lib.rs
    api/
      broadcasts.rs
      tokens.rs
      studio.rs
      playback.rs
    model.rs
    store.rs        # Postgres
    cache.rs        # Redis
    events.rs       # NATS/Redis
    auth.rs
    quota.rs
    stats.rs
```

## 12. Tests

- Create/start/end/archive lifecycle.
- Idempotent start/end.
- Token mint/verify/revoke.
- Expired token rejected.
- Viewer count aggregation.
- Event delivery.
- Quota enforcement.
- API load: 10k requests/s.
- Failure: Postgres down, Redis down, event bus down.

## 13. Acceptance gates

- The RN app can create, start, watch, and end a broadcast.
- Tokens are scoped and expire correctly.
- Viewer count is within 1% of edge reports.
- Events reach the app in < 500 ms p95.
- Control plane outage does not stop an active broadcast.

## 14. Open decisions

1. REST only, or gRPC for internal calls?
2. Postgres only, or add a document store?
3. NATS or Redis Streams for events?
4. Is viewer count exact or approximate?
5. Are guest invites link-based or user-based?
6. Is chat history stored in Postgres or only in Redis?
