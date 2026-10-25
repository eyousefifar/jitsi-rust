Source: reference/jitsi-meet/tests/prosody/helpers/jwt.js (buildPayload lines 40-52: iss/aud/sub/iat/exp; mintAsapToken lines 95-111: sub '*' satisfies the mandatory sub claim check in process_and_verify_token and wildcard room-domain verification; mintAsapToken callers in tests/prosody/mod_muc_lobby_rooms_spec.js lines 266-267 pass room + context.user.moderator)
Record: analysis/records/jitsi-meet/resources/prosody-plugins/luajwtjitsi.lib.md ; analysis/records/jitsi-meet/resources/prosody-plugins/mod_auth_token.md ; analysis/records/jitsi-meet/resources/prosody-plugins/token/util.lib.md

ASAP login token payload shape (RS256, kid 'test-asap-key'):
- header.typ === "JWT", header.alg === signatureAlgorithm (HS256 in test config for "localhost")
- util.lib.lua additionally checks requireRoomClaim (room claim mandatory) and sets
  session.jitsi_meet_context_features from claims.context.features.
- The iat/exp values above are the helper's now/now+3600 shape with a representative unix
  timestamp; the exact values are runtime-dependent.
