# 16 — Security and Authentication

| Field | Value |
|---|---|
| Document | 20-platform/16-security-auth |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | All modules; live and meets |

## 1. Purpose

This document defines authentication, authorization, transport security, secrets, rate limits, and abuse controls. It is not a legal or compliance document.

## 2. Identity

- Users have a stable `user_id`.
- Devices may have a `device_id`.
- Guests may have a temporary `guest_id`.
- Rooms/broadcasts have an owner.
- Roles: owner, host, guest, moderator, viewer.
- Tokens carry roles and scopes.

## 3. Authentication

### 3.1 App authentication

- The app authenticates to the control plane with the product's existing identity system.
- The control plane mints short-lived media tokens.
- Do not reuse the app session token for media.
- Refresh tokens are separate.

### 3.2 Meets

- Keep the Jitsi auth flow: XMPP SASL, JWT, or anonymous guest.
- The focus does not verify JWT signatures; Prosody does.
- If `xmpp` replaces Prosody, implement JWT verification with HS256/RS256, JWK cache, `aud`/`iss`, `context.*`.
- Do not change the wire.

### 3.3 Live

- Ingest token: `role=host`, `scope=publish`, bound to broadcast.
- Viewer token: `role=viewer`, `scope=subscribe,chat`, bound to broadcast.
- Guest token: `role=guest`, `scope=publish,subscribe` in the studio only.
- Moderator token: `role=moderator`, `scope=moderate`.
- Tokens are short-lived; media sessions may outlive the token if the grant allows.
- Revocation list in Redis by `jti`.

## 4. Authorization

- Ingest: only the broadcast owner/host.
- Studio: only invited guests.
- Playback: public, unlisted, or private per broadcast.
- Chat: authenticated viewers; read-only mode optional.
- Moderation: host/moderator.
- Admin: internal only.

Enforce at the control plane and at the media edge. The edge validates the token with the auth service or a cached grant.

## 5. Transport security

- Meets: DTLS-SRTP, TLS for XMPP/WS.
- Live: QUIC TLS 1.3, HTTPS for control, TLS for HLS.
- Cluster: mTLS for relay links.
- No plaintext media on the public Internet.
- No custom crypto.
- Use `rustls` and `aws-lc-rs`/`ring`.
- Enable HSTS, secure cookies where applicable.
- Certificate rotation and OCSP stapling where relevant.

## 6. Relay authentication

`moq-relay` auth model:

- The relay calls an auth URL or uses a static grant.
- The auth service validates the JWT and returns grants.
- Cluster links use mTLS; client links use JWT.
- Public subscribe can be anonymous for public broadcasts, but only with a scoped token.
- Private broadcasts require a token.

Rules:

- Never trust a client-provided broadcast ID without checking the token.
- Never allow a publish grant for a broadcast the user does not own.
- Cache grants briefly; revoke on logout/ban.
- Log auth failures with rate limiting.

## 7. Secrets

- Use a secrets manager (Vault, cloud KMS, Kubernetes secrets with encryption).
- No secrets in env vars if avoidable; use files with restricted permissions.
- Rotate JWT keys and mTLS certs.
- Separate keys per environment.
- No tokens in logs.
- No media keys in logs.

## 8. Rate limits and abuse

- Ingest connection attempts per user/IP.
- Token mint rate.
- Chat messages per user/second.
- Reactions per user/second.
- API requests per user/IP.
- Viewer connections per IP.
- Concurrent broadcasts per user.
- Egress quota per broadcast.

Abuse controls:

- Block lists.
- Report queue.
- Auto-moderation for spam links.
- Read-only chat mode.
- Disable chat for a broadcast.
- Ban viewer/guest.
- Host approval for guests.

## 9. Media security

- SRTP for meets.
- QUIC/TLS for live.
- Per-viewer tokens for playback.
- Signed HLS URLs.
- No shared session IDs in URLs.
- Short expiry and rotation.
- Do not expose internal relay addresses.
- Do not allow open relays or open TURN.
- Validate SDP and candidates.
- Limit SDP size, candidate count, and session count.

## 10. Input validation

- XML: size limits, depth limits, entity expansion off.
- JSON: size limits, schema validation.
- SDP: line limits, attribute limits.
- RTP: header limits, payload size limits.
- MoQ: object size limits, track name limits.
- HLS: playlist size limits.
- JWT: size and algorithm allowlist.

## 11. Fuzzing and testing

- Fuzz XML, JSON, SDP, RTP, RTCP, MoQ, HLS.
- Property tests for token validation.
- Auth bypass tests.
- Rate limit tests.
- Replay tests.
- Cross-tenant isolation tests.
- TLS/mTLS tests.
- Secret leakage scan.

## 12. Incident response

- Kill switch per broadcast.
- Revoke tokens by broadcast/user.
- Drain an edge.
- Block an IP/ASN.
- Rotate keys.
- Preserve audit logs.
- Post-incident review.

## 13. Acceptance gates

- A viewer cannot publish without a host token.
- A viewer cannot watch a private broadcast without a token.
- A guest cannot join a different studio.
- An expired token stops a new session.
- A revoked token stops a session at the next auth check.
- Cluster links reject clients without mTLS.
- No secret appears in logs.
- Fuzzers run clean for 24 hours.

## 14. Open decisions

1. External identity provider or built-in auth?
2. JWT signing algorithm and key rotation policy.
3. Anonymous public viewing or token-only?
4. Token lifetime and refresh strategy.
5. Managed secrets vs self-hosted Vault.
6. WAF/CDN DDoS provider.
